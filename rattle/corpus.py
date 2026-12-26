#!/usr/bin/env python3
"""corpus.py [--third-party] [NAME...]

Translates Rattle's own `language`, `library` and `programs` tests, and random programs from its generator, or with
--third-party the programs that corpus/fetch.sh got. Compares how each ends and all that it writes with Rattle's
interpreter. NAME picks the programs whose name has it. We trust none of them, so they are compiled, translated and run
only in the sandbox.

The interpreter's answers stay in .tmp/corpus or .tmp/third-party, as no change to `mir2rs` affects them. What each
program came to goes to report.json beside them. Fails if a program gives another answer, if nobody knows its answer, or
if `mir2rs` refuses one for a reason that isn't below.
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
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
WORDS = sys.argv[1:]
IS_THIRD_PARTY = WORDS[:1] == ["--third-party"]
NAMES = WORDS[IS_THIRD_PARTY:]
WORK = REPO / (".tmp/third-party" if IS_THIRD_PARTY else ".tmp/corpus")
SANDBOX = [REPO / "rattle/sandbox.sh", "--offline"]
# Other agents share the host.
JOBS = max(1, os.cpu_count() // 2)
THIRD_PARTY = REPO / "rattle/corpus/third_party.tsv"
if IS_THIRD_PARTY:
    RANDOM = 0
    PACKAGES = [f"@{line.split()[0]}//" for line in THIRD_PARTY.read_text().splitlines()]
else:
    # How many random programs there are of each of the generator's 21 topics.
    RANDOM = 15
    # The slowest come first, so that no other waits for them at the end.
    PACKAGES = ["//tests/library", "//tests/language", "//tests/programs"]
# All that `mir2rs` may refuse of these, by the name that it has to give.
UNSUPPORTED = [
    r"no translation for the system call `\w+`",
    r"no translation for `intrinsic (spawn|map_pages)`",
    r"no translation for `a coroutine`",
    r"no translation for a static of Rattle's runtime",
    r"no translation for a call of foreign code",
    # Rattle shares code between types, and we don't.
    r"no translation for [^ ]+, which needs a copy for each of endless types",
    # Rattle aborts where such a type's function begins.
    r"the type .* nests too deeply",
    r"a vector's alignment depends on the target",
]


def data(text):
    return zlib.decompress(base64.b64decode(text))


def answers():
    """The interpreter's answers, which depend on nothing but these files."""
    files = [REPO / "rattle" / it for it in ("steps.py", "corpus/answers.py", "corpus/join/src/main.rt")]
    files += [THIRD_PARTY, *sorted((REPO / "rattle/corpus").glob("**/*.txt")), REPO / "rattle/corpus/patch.py"] if IS_THIRD_PARTY else []
    files += sorted((REPO / "rattle/mirtext").glob("**/*.rt"))
    key = hashlib.sha256(f"{RANDOM} {PACKAGES}".encode())
    key.update(subprocess.run([REPO / "rattle/snek.sh", "pins"], check=True, stdout=subprocess.PIPE).stdout)
    for file in files:
        key.update(file.read_bytes())
    path = WORK / f"answers-{key.hexdigest()[:16]}.jsonl"
    if not path.exists():
        for old in WORK.glob("answers-*"):
            old.unlink()
        print("running Rattle's interpreter", file=sys.stderr)
        for step in ("mirtext", "corpus"):
            subprocess.run([*SANDBOX, "--proofs", "python3", "-I", "/ours/steps.py", step], check=True)
        new = path.with_suffix(".new")
        with new.open("wb") as output:
            folders = ["--ro-bind", WORK / "src", "/third_party"] if IS_THIRD_PARTY else []
            # A BUILD.bazel is a program too, and must not write to our proofs.
            command = [*SANDBOX, "--read-proofs", *folders, "python3", "-I", "/ours/corpus/answers.py", str(JOBS), str(RANDOM), *PACKAGES]
            subprocess.run(command, stdout=output, check=True)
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


def run(records, snek):
    """How each program ended, by name."""
    # The sandbox has the Nix store, and so the dev shell's compiler, but nothing else of ours.
    tools = [Path(shutil.which(it)).resolve() for it in ("rustc", "cc")]
    if any(not it.is_relative_to("/nix/store") for it in tools):
        sys.exit("error: rustc and cc have to be the dev shell's: nix develop --command just ...")
    path = ":".join([*(str(it.parent) for it in tools), "/usr/bin"])
    folders = ["--read-proofs", "--ro-bind", snek, "/mir2rs/snek", "--ro-bind", REPO / "mir2rs-rt/src", "/mir2rs-rt/src"]
    command = [*SANDBOX, *folders, "/usr/bin/env", f"PATH={path}", "/usr/bin/python3", "-I", "/ours/corpus/run.py", str(JOBS)]
    process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    with ThreadPoolExecutor(1) as pool:

        def send():
            with process.stdin:
                for it in records:
                    process.stdin.write(json.dumps({key: it[key] for key in ("name", "crate", "mir")}).encode() + b"\n")

        sent = pool.submit(send)
        found = {it["name"]: it for it in map(json.loads, process.stdout)}
        sent.result()
    if process.wait() != 0:
        sys.exit("error: the programs didn't run")
    return found


OVERFLOWED = re.compile(rb"\nthread 'main' \(\d+\) has overflowed its stack\nfatal runtime error: stack overflow, aborting\n")


def compare(record, found):
    if "step" in found:
        error = found["error"].strip().removeprefix("error: ")
        is_known = found["step"] == "mir2rs" and found["status"] == 2 and any(re.search(it, error) for it in UNSUPPORTED)
        return {"result": "refused" if is_known else "WRONG", "why": error[-2000:] if is_known else f"{found['step']}: {error[-2000:]}"}
    right, judge = expected(record)
    if right is None:
        return {"result": "unknown", "why": judge}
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
    records = [it for it in answers() if not NAMES or any(name in it["name"] for name in NAMES)]
    if not records:
        sys.exit("error: no program has that name")
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "snek"], cwd=REPO, check=True)
    snek = Path(os.environ.get("CARGO_TARGET_DIR", REPO / "target")) / "release/snek"
    ended = run([it for it in records if "mir" in it], snek)
    report = []
    for it in records:
        if "skipped" in it:
            it |= {"result": "skipped", "why": it["skipped"]}
        elif "failed" in it:
            it |= {"result": "WRONG", "why": it["failed"]}
        else:
            it |= compare(it, ended[it["name"]])
        report.append({key: it[key] for key in ("name", "kind", "result", "why", "judge", "source", "sources") if key in it})
    (WORK / ("report.json" if not NAMES else "part.json")).write_text(json.dumps(report, indent=1))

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
