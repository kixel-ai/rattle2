#!/usr/bin/env python3
"""corpus.py [NAME...]

Translates Rattle's own `language`, `library` and `programs` tests, and random programs from its generator. Compares how
each ends and all that it writes with Rattle's interpreter. NAME picks the programs whose name has it.

The interpreter's answers stay in .tmp/corpus, as no change to `mir2rs` affects them. What each program came to goes to
.tmp/corpus/report.json. Fails if a program gives another answer, if nobody knows its answer, or if `mir2rs` refuses one
for a reason that isn't below.
"""

import base64
import collections
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
WORK = REPO / ".tmp/corpus"
SANDBOX = [REPO / "rattle/sandbox.sh", "--offline"]
# Other agents share the host.
JOBS = max(1, os.cpu_count() // 2)
# How many random programs there are of each of the generator's 21 topics.
RANDOM = 15
# All that `mir2rs` may refuse of these, by the name that it has to give.
UNSUPPORTED = [
    r"no translation for the system call `\w+`",
    r"no translation for `intrinsic (spawn|map_pages)`",
    r"no translation for `a coroutine`",
    r"no translation for `vector (select|shuffle|swizzle|fold)`",
    r"no translation for a static of Rattle's runtime",
    r"no translation for a call of foreign code",
    # Rattle shares code between types, and we don't.
    r"no translation for [^ ]+, which needs a copy for each of endless types",
    # Rattle aborts where such a type's function begins.
    r"the type .* nests too deeply",
    r"a vector's alignment depends on the target",
]


# How long a program may take to translate, and then to compile.
SECONDS = 30, 120


def data(text):
    return zlib.decompress(base64.b64decode(text))


def answers():
    """The interpreter's answers, which depend on nothing but these files."""
    files = [REPO / "rattle" / it for it in ("pin.sh", "steps.py", "corpus/answers.py", "corpus/join/src/main.rt")]
    files += sorted((REPO / "rattle/mirtext").glob("**/*.rt"))
    key = hashlib.sha256(f"{RANDOM}".encode())
    for file in files:
        key.update(file.read_bytes())
    path = WORK / f"answers-{key.hexdigest()[:16]}.jsonl"
    if not path.exists():
        for old in WORK.glob("answers-*"):
            old.unlink()
        print("running Rattle's interpreter", file=sys.stderr)
        script = 'python3 -I /ours/steps.py mirtext && python3 -I /ours/steps.py corpus && exec python3 -I /ours/corpus/answers.py "$@"'
        new = path.with_suffix(".new")
        with new.open("wb") as output:
            subprocess.run([*SANDBOX, "--proofs", "bash", "-euc", script, "bash", str(JOBS), str(RANDOM)], stdout=output, check=True)
        new.rename(path)
    return [json.loads(line) for line in path.open()]


def answer(it):
    """The status and output of one run of the interpreter, or None if it didn't get to the program's end."""
    known = re.match(r"(?:returned|exited with status) (\d+)$|aborted", it["ended"], re.M)
    # Rattle's panic is an illegal instruction, and ours is an abort.
    return known and (int(known[1] or -6), data(it["stdout"]), data(it["stderr"]))


def expected(record):
    """What the program has to do, and who says so: a status, what it writes to stdout, and to stderr if we know. It is
    None if nobody knows, or if the interpreter gives more than one answer."""
    found = [answer(it) for it in record["answers"]]
    if None not in found:
        if any(it != found[0] for it in found):
            return None, "the interpreter's answer depends on its seed"
        return found[0], "interpreter"
    if "upstream" in record:
        it = record["upstream"]
        return (-6 if it["status"] in (132, 133) else it["status"], data(it["stdout"]), None), "Rattle's own test"
    return None, "the interpreter: " + "; ".join(it["ended"].split("\n")[0] for it in record["answers"])


def build(record, folder, mir2rs):
    """Leaves the program in `folder`/bin, or gives what went wrong."""
    try:
        return translate(record, folder, mir2rs)
    except subprocess.TimeoutExpired as error:
        return {"result": "WRONG", "why": f"{Path(error.cmd[0]).name} takes more than {error.timeout} s"}


def translate(record, folder, mir2rs):
    name = record["file"]
    own = folder / name
    own.mkdir()
    done = subprocess.run([mir2rs, "--entries", f"{record['crate']}::main"], input=data(record["mir"]), capture_output=True, timeout=SECONDS[0])
    if done.returncode != 0:
        error = done.stderr.decode(errors="replace").strip().removeprefix("error: ")
        is_known = done.returncode == 1 and any(re.search(it, error) for it in UNSUPPORTED)
        return {"result": "refused" if is_known else "WRONG", "why": error[-2000:] if is_known else f"mir2rs: {error[-2000:]}"}
    (own / "mir.rs").write_bytes(done.stdout)
    shutil.copy(REPO / "mir2rs/src/rt.rs", own / "rt.rs")
    (own / "main.rs").write_text("mod mir; mod rt; fn main() -> std::process::ExitCode { unsafe { mir::main() }.into() }")
    command = ["rustc", "--edition", "2024", "-Awarnings", "-Cdebug-assertions=on", "-Cstrip=symbols"]
    done = subprocess.run([*command, "-o", folder / "bin" / name, own / "main.rs"], capture_output=True, env=os.environ | {"RUSTC_BOOTSTRAP": "1"}, timeout=SECONDS[1])
    if done.returncode != 0:
        return {"result": "WRONG", "why": f"rustc: {done.stderr.decode(errors='replace')[:3000]}"}
    shutil.rmtree(own)
    return {}


def run(folder):
    """How each program ended. They come from Rattle's repository, so they run in the sandbox."""
    process = subprocess.Popen([*SANDBOX, "python3", "-I", "/ours/corpus/run.py", str(JOBS)], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    with ThreadPoolExecutor(1) as pool:

        def send():
            with process.stdin, tarfile.open(fileobj=process.stdin, mode="w|") as archive:
                for path in sorted(folder.iterdir()):
                    archive.add(path, path.name)

        sent = pool.submit(send)
        found = {it["name"]: it for it in map(json.loads, process.stdout)}
        sent.result()
    if process.wait() != 0:
        sys.exit("error: the programs didn't run")
    return found


OVERFLOWED = re.compile(rb"\nthread 'main' \(\d+\) has overflowed its stack\nfatal runtime error: stack overflow, aborting\n")


def compare(record, found):
    right, judge = expected(record)
    if right is None:
        return {"result": "unknown", "why": judge}
    if not isinstance(found["ended"], int):
        return {"result": "WRONG", "why": found["ended"], "judge": judge}
    # Only Rust says that a stack overflowed, so take that out, but the interpreter's has to as well.
    stderr, overflows = OVERFLOWED.subn(b"", data(found["stderr"]))
    own = (found["ended"], data(found["stdout"]), stderr)
    wrong = []
    if judge == "interpreter" and bool(overflows) != record["answers"][0]["ended"].startswith("aborted: StackOverflow"):
        wrong.append("only one of the two overflows its stack")
    for name, ours, theirs in zip(("status", "stdout", "stderr"), own, right):
        if theirs is not None and ours != theirs:
            wrong.append(f"{name} is {ours!r:.1500}, and not {theirs!r:.1500}")
    if wrong and found["stderr"]:
        wrong.append(f"stderr: {data(found['stderr'])!r:.1500}")
    return {"result": "WRONG" if wrong else "passed", "why": "\n".join(wrong), "judge": judge}


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    records = [it for it in answers() if not sys.argv[1:] or any(name in it["name"] for name in sys.argv[1:])]
    if not records:
        sys.exit("error: no program has that name")
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "mir2rs"], cwd=REPO, check=True)
    mir2rs = Path(os.environ.get("CARGO_TARGET_DIR", REPO / "target")) / "release/mir2rs"
    with tempfile.TemporaryDirectory(dir=WORK) as folder, ThreadPoolExecutor(JOBS) as pool:
        folder = Path(folder)
        (folder / "bin").mkdir()
        for index, it in enumerate(records):
            it["file"] = f"p{index}"
        translated = [it for it in records if "mir" in it]
        for it, outcome in zip(translated, pool.map(lambda it: build(it, folder, mir2rs), translated)):
            it |= outcome
        ended = run(folder / "bin")
    report = []
    for it in records:
        if "skipped" in it:
            it |= {"result": "skipped", "why": it["skipped"]}
        elif "failed" in it:
            it |= {"result": "WRONG", "why": it["failed"]}
        elif "result" not in it:
            it |= compare(it, ended[it["file"]])
        report.append({key: it[key] for key in ("name", "kind", "result", "why", "judge", "source", "sources") if key in it})
    (WORK / ("report.json" if not sys.argv[1:] else "part.json")).write_text(json.dumps(report, indent=1))

    for it in report:
        if it["result"] in ("WRONG", "unknown"):
            print(f"{it['name']}: {it['why'][:600]}\n")
    kinds = list(dict.fromkeys(it["kind"] for it in report))
    for kind in [*kinds, "all"]:
        counts = collections.Counter(it["result"] for it in report if kind in (it["kind"], "all"))
        print(f"{kind}: {sum(counts.values())} programs, " + ", ".join(f"{count} {name}" for name, count in counts.most_common()))
    reasons = collections.Counter()
    for it in report:
        if it["result"] in ("refused", "skipped"):
            reasons[f"{it['result']}: {it['why'].splitlines()[0][-160:]}"] += 1
    for reason, count in reasons.most_common(60):
        print(f"{count:5} {reason}")
    sys.exit(any(it["result"] in ("WRONG", "unknown") for it in report))


main()
