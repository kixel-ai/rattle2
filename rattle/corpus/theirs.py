"""theirs.py JOBS [NAME...]

Runs in the sandbox, with /proofs from prove.py and the repositories at /third_party. Runs their own tests on the
executables that have our verdict, and prints a line for each: whether it passed, how long it took and the last line that
it wrote. What each program got on stdin and answered goes to /recorded, two files for each run of a program, from which
requests.py picks. NAME picks the tests whose `REPOSITORY/SCRIPT` has it.

These are their authors' checks, with their authors' copies of the vectors. audit/ checks the same programs without them.
"""

import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree

SECONDS = 1500
WORK = Path("/tmp/theirs")
# Each repository's program, where their tests look for it, and the tests with their arguments. {} is the program.
# Left out are those that plant bugs in a checkout, call Bazel, or test the harness and no program.
TESTS = {
    "rattle_x25519": ("cli/x25519cli", ["rfc7748 {}", "wycheproof {}", "acvp {}", "openssl {} 50 1", "protocol {}"]),
    "rattle_sha2": ("cli/sha2cli", ["cavp {}", "acvp {}", "wycheproof {}", "rfc4231 {}", "differential {} 4000 1", "protocol {}"]),
    "rattle_sha3": ("cli/sha3cli", ["kats {}", "differential {}", "protocol {}"]),
    "rattle_mlkem": ("cli/mlkemcli", ["vectors {}", "openssl {}"]),
    "rattle_mldsa": ("cli/mldsacli", ["vectors {}", "openssl {}"]),
    "rattle_x25519mlkem768": ("cli/hybridcli", ["vectors {}", "zero {}", "openssl {}", "protocol {}"]),
    "rattle_tls": (
        "cli/tlscli",
        ["aes_kat {}", "gcm_cavp {}", "wycheproof {}", "illustrated {}", "records {}", "differential {} 500 1", "matrix {}", "engine_events {}",
         "scripted {}", "handshakes {}", "reuse {}", "openssl_session {}", "protocol {}"],
    ),
    "rattle_jose": ("cli/josecli", ["b64", "pem", "json", "thumbprint", "rfc9964", "sign", "protocol", "jws", "interop", "obj"]),
    "rattle_pki": ("cli/pkicli", ["csr", "decode", "i1_chain", "issue", "offline_chain", "protocol", "spans", "validate"]),
    "rattle_http1": ("cli/http1cli", ["fixtures", "framing", "limits", "engine", "scans", "connection", "differential"]),
    "rattle_http_shared": ("cli/demo", ["capacity", "dns", "operations", "protocol", "purposes", "vectors"]),
    "rattle_cat": ("cli/acmecli", ["acme_traces"]),
    "rattle_cat#memrun": ("app/memrun/memrun", ["memrun"]),
    "rattle_cat#signer": ("app/signer/check/signer_check", ["signer_chain"]),
}
PLACES = {"rattle_http_shared": "shared"}
# Three of them want exactly the OpenSSL that their authors had. Ours is later.
VERSION = re.compile(r"FAIL OpenSSL (version: OpenSSL )?3\.5\.\d+\b")
# Keeps a copy of stdin, as it comes, since some tests wait for an answer before they send more.
WRAPPER = """#!/bin/bash
log=$(mktemp /recorded/{name}.{script}.XXXXXX) && tee "$log" | {program} "$@" | tee "$log.answers"
exit "${{PIPESTATUS[1]}}"
"""


def run(job):
    name, place, words = job
    script, *words = words.split()
    repository = name.partition("#")[0]
    # Each has its own checkout, whose program notes the test that ran it.
    root = WORK / f"{name}.{script}"
    own = root / PLACES.get(repository, "")
    copytree(Path("/third_party") / repository, root)
    program = own / "bazel-bin" / place
    program.parent.mkdir(parents=True)
    program.write_text(WRAPPER.format(name=program.name, script=script, program=f"/proofs/verdicts/{program.name}.run"))
    program.chmod(0o755)
    if repository == "rattle_http_shared":
        # Where their Bazel would put it.
        (own / "bazel-shared/external").mkdir(parents=True)
        (own / "bazel-shared/external/rattle_mldsa+").symlink_to("/third_party/rattle_mldsa")
    start = time.monotonic()
    command = ["python3", "-I", f"tests/{script}.py", *(word.format(program) for word in words)]
    variables = os.environ | {"PYTHONDONTWRITEBYTECODE": "1", "LD_LIBRARY_PATH": os.environ["OPENSSL_LIB"]}
    try:
        done = subprocess.run(command, cwd=own, env=variables, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=SECONDS)
        status, printed = done.returncode, done.stdout.decode(errors="replace").strip()
    except subprocess.TimeoutExpired:
        status, printed = "late", ""
    wrong = [line for line in printed.splitlines() if line.startswith("FAIL")]
    if status == 1 and wrong and all(VERSION.match(line) for line in wrong):
        status, printed = 0, "all but its check that OpenSSL is 3.5.5"
    return f"{name}/{script}", status, time.monotonic() - start, printed


def main():
    jobs, names = int(sys.argv[1]), sys.argv[2:]
    found = [(name, place, words) for name, (place, tests) in TESTS.items() for words in tests]
    found = [it for it in found if not names or any(name in f"{it[0]}/{it[2]}" for name in names)]
    failed = 0
    with ThreadPoolExecutor(jobs) as pool:
        for name, status, seconds, printed in pool.map(run, found):
            failed += status != 0
            print(f"{'passed' if status == 0 else f'FAILED ({status})'}  {seconds:6.1f} s  {name}: {printed.splitlines()[-1][:300] if printed else ''}", flush=True)
            if status != 0:
                print("\n".join(f"    {line[:300]}" for line in printed.splitlines()[-15:]), flush=True)
    print(f"{len(found) - failed} of {len(found)} of their tests passed")
    sys.exit(failed != 0)


main()
