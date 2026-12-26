"""bench.py

Runs in the sandbox, where most of these programs come from code we don't trust. Times the operations of bench/ as four
programs, and prints a table for each compiler:

- /verdicts/bench.run, which Rattle compiled at -O3 and whose verdict third_party.sh made
- the same MIR through `mir2rs` and rustc, at its highest level too
- /parity-crypto with `rind`, and with `aws-lc`

swole times functions of Rust, and the first is no Rust, so this times whole programs: the CPU time of many operations less
that of none, and the least of ROUNDS. The programs take turns, so that a busy host slows them all.
"""

import os
import subprocess
import sys
from pathlib import Path

sys.path[:0] = ["/ours", "/ours/corpus"]
import answers

ROUNDS = 7
# How long a program should run each time, against a few µs of noise from its start.
SECONDS = 0.1
OPERATIONS = ["X25519", "SHA-256, 16 KiB", "AES-256-GCM, 1,200 B", "AES-256-GCM, 16 KiB", "JWS check, ML-DSA-65", "TLS handshake, both sides"]
# These say how many of them succeeded, and the others give a byte of the last result.
COUNTED = [4, 5]
RUSTC = ["rustc", "--edition", "2024", "-Awarnings", "-Copt-level=3", "-Ccodegen-units=1", "-Clto=fat"]
MAIN = """mod mir; mod rt; mod simd;
fn main() {
    let words: Vec<u64> = std::env::args().skip(1).map(|it| it.parse().unwrap()).collect();
    println!("{}", unsafe { mir::run(words[0], words[1]) });
}"""


def translated():
    """The program that `mir2rs` and rustc make."""
    answers.OUT.mkdir()
    it = answers.target("@bench//:bench")
    answers.build(it)
    files = [answers.file(answers.target(label), "mir") for label in answers.below(it)] + [answers.file(it, "mir")]
    answers.run("/proofs/join", answers.OUT / "whole", "bench", *files)
    mir = answers.run("/proofs/mirtext", "program", answers.OUT / "whole", "bench::run")
    folder = Path("/tmp/rust")
    folder.mkdir()
    rust = subprocess.run(["/mir2rs/snek", "rs", "emit", "--entries", "bench::run"], input=mir, stdout=subprocess.PIPE, check=True).stdout
    (folder / "mir.rs").write_bytes(rust)
    for file in ("rt.rs", "simd.rs"):
        (folder / file).write_bytes(Path("/mir2rs-rt/src", file).read_bytes())
    (folder / "main.rs").write_text(MAIN)
    subprocess.run([*RUSTC, "-o", folder / "bench", folder / "main.rs"], env=os.environ | {"RUSTC_BOOTSTRAP": "1"}, check=True)
    return folder / "bench"


def seconds(command, operation, count):
    """The CPU time that this many operations take, and what the program printed."""
    process = subprocess.Popen([*map(str, command), str(operation), str(count)], stdout=subprocess.PIPE)
    printed = process.stdout.read()
    _, status, used = os.wait4(process.pid, 0)
    process.returncode = status
    if status != 0:
        sys.exit(f"error: {command} failed")
    return used.ru_utime + used.ru_stime, int(printed)


def count_for(command, operation):
    count = 1
    while (took := seconds(command, operation, count)[0] - seconds(command, operation, 0)[0]) < SECONDS / 4:
        count *= 2 if took < 0.001 else 4
    return max(1, int(count * SECONDS / took))


def microseconds(command, operation, count):
    start, _ = seconds(command, operation, 0)
    end, printed = seconds(command, operation, count)
    if operation in COUNTED and printed != count:
        sys.exit(f"error: {command} did {printed} of {count}")
    return (end - start) / count * 1e6


def main():
    rust = translated()
    # Some CPUs have cores of two kinds. The first is one of the fast ones.
    os.sched_setaffinity(0, {min(os.sched_getaffinity(0))})
    programs = {"Rattle": ["/verdicts/bench.run"], "mir2rs": [rust]}
    programs |= {it: ["/parity-crypto", "bench", it, "/third_party/bench/fixtures"] for it in ("rind", "aws-lc")}
    # Where no success is counted, all four have to compute the same.
    for operation in range(len(OPERATIONS)):
        found = {it: seconds(command, operation, 20)[1] for it, command in programs.items()}
        if len(set(found.values())) != 1:
            sys.exit(f"error: {OPERATIONS[operation]} gives {found}")
    times = []
    for operation in range(len(OPERATIONS)):
        counts = {it: count_for(command, operation) for it, command in programs.items()}
        rounds = [{it: microseconds(command, operation, counts[it]) for it, command in programs.items()} for _ in range(ROUNDS)]
        times.append({it: min(one[it] for one in rounds) for it in programs})
    cpu = next(it.partition(":")[2].strip() for it in Path("/proc/cpuinfo").read_text().splitlines() if it.startswith("model name"))
    print(f"µs for each, the least of {ROUNDS} rounds, on {cpu}. Load average: {os.getloadavg()[0]:.0f} on {os.cpu_count()} threads.")
    for compiler, title in [("Rattle", "Compiled by Rattle, -O3"), ("mir2rs", "Compiled by LLVM: mir2rs and rustc, -O3")]:
        print(f"\n| {title} | rattle-cat | rind | aws-lc | against rind | against aws-lc |\n| --- | --: | --: | --: | --: | --: |")
        for name, it in zip(OPERATIONS, times):
            ours, rind, aws = it[compiler], it["rind"], it["aws-lc"]
            print(f"| {name} | {ours:,.2f} | {rind:,.2f} | {aws:,.2f} | {ours / rind:.1f}x | {ours / aws:.1f}x |")
    print("\nRattle's code against LLVM's, of the same MIR: " + ", ".join(f"{name} {it['Rattle'] / it['mir2rs']:.2f}x" for name, it in zip(OPERATIONS, times)))


main()
