#!/usr/bin/env python3
"""Plants a bug in each of many functions of `kongest`, and checks that Rattle refuses those functions and no others.

Rattle checks a function against the contracts of those it calls, not their code, so one run tells all bugs apart.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path
from shutil import copytree

OURS = Path(__file__).resolve().parent
RATTLE = OURS.parent

# What Rattle calls the function: the file, what to replace, by what, and the goal that then can't be proved.
BUGS = {
    # The window falls below BBR.MinPipeCwnd.
    "bbr3-impl-Bbr3-bound_cwnd_for_model": (
        "bbr3.rt",
        "        cap = Ord::max(cap, self.min_pipe_cwnd);\n",
        "",
        "invariant_of-self",
    ),
    "bbr3-impl-Controller-for-Bbr3-on_loss": (
        "bbr3.rt",
        "            self.cwnd = self.min_pipe_cwnd;\n",
        "            self.cwnd = self.smss;\n",
        "invariant_of-self",
    ),
    "bbr3-impl-Controller-for-Bbr3-on_mtu_update": (
        "bbr3.rt",
        "        self.cwnd = Ord::max(self.cwnd, self.min_pipe_cwnd);\n        self.delayed_ack",
        "        self.delayed_ack",
        "invariant_of-self",
    ),
    "bbr3-impl-Bbr3-probe_rtt_cwnd": (
        "bbr3.rt",
        "Ord::min(probe_rtt_cwnd, self.probe_rtt_cwnd).max(self.min_pipe_cwnd)",
        "Ord::min(probe_rtt_cwnd, self.probe_rtt_cwnd)",
        "returns",
    ),
    # A burst smaller than a datagram, or larger than 64 KiB.
    "bbr3-impl-Bbr3-send_quantum_of": ("bbr3.rt", "Ord::max(quantum, self.smss)", "quantum", "returns"),
    "bbr3-quantum_at": (
        "bbr3.rt",
        "Ord::min(to_u64(pacing_rate / 1000.0), HIGH_PACE_MAX_QUANTUM)",
        "to_u64(pacing_rate / 1000.0)",
        "returns",
    ),
    # The bucket holds more than its burst.
    "pacer-impl-Pacer-resize": (
        "pacer.rt",
        "        self.tokens = capacity.min(self.tokens);\n",
        "",
        "invariant_of-self",
    ),
    "pacer-bucket-refill": (
        "pacer/bucket.rt",
        "tokens.saturating_add(earned - repaid).min(capacity)",
        "tokens.saturating_add(earned - repaid)",
        "returns",
    ),
    # The bucket earns too much: the product wraps.
    "pacer-impl-Speed-earned": ("pacer.rt", "product <= u64::MAX as u128 && self.nanos", "self.nanos", "cast-result"),
    # The pacer wakes up a nanosecond early.
    "pacer-impl-Speed-until": (
        "pacer.rt",
        "(product as u64).div_ceil(self.bytes)",
        "product as u64 / self.bytes",
        "returns-then-product-clause-enough",
    ),
    # A packet leaves before the one ahead of it is paid for.
    "pacer-impl-Pacer-delay_at_rate": (
        "pacer.rt",
        "level the bucket never reaches.\n        let target = Ord::min(bytes_to_send, self.capacity);\n        if self.debt == 0 && ",
        "level the bucket never reaches.\n        let target = Ord::min(bytes_to_send, self.capacity);\n        if ",
        "returns-then-tokens-target-clause-paid",
    ),
    # A payload leaves without paying.
    "pacer-payload-impl-Pacer-take": ("pacer/payload.rt", "            self.credit = left;\n", "", "returns-clause-paid"),
    # The window falls below two datagrams.
    "cubic-impl-Cubic-on_congestion": (
        "cubic.rt",
        "            self.state.window = self.minimum_window();\n",
        "            self.state.window = self.current_mtu;\n",
        "invariant_of-self",
    ),
    "cubic-impl-Controller-for-Cubic-on_mtu_update": (
        "cubic.rt",
        "        self.state.window = self.state.window.max(2 * current_mtu);\n",
        "",
        "invariant_of-self",
    ),
}


def main():
    with tempfile.TemporaryDirectory() as root:
        # The folder gives the crate its name.
        crate = Path(root) / "kongest"
        for part in ["src", "specs", "proofs"]:
            copytree(OURS / part, crate / part)
        for file, old, new, _ in BUGS.values():
            source = crate / "src" / file
            text = source.read_text()
            if text.count(old) != 1:
                sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
            source.write_text(text.replace(old, new))
        proved = subprocess.run(
            [RATTLE / "snek.sh", "prove", "--raw", RATTLE / "kio", RATTLE / "rand_pcg", crate], capture_output=True, text=True
        )
    printed = proved.stdout + proved.stderr
    refused = {
        name: re.findall(r"^    goal ([^,\s]+)", block, re.M)
        for name, block in re.findall(r"^error: `([^`]+)` has goals(.*?)(?=^error|\Z)", printed, re.M | re.S)
    }
    failures = [f"{name} has no bug, but was refused for {goals}" for name, goals in refused.items() if name not in BUGS]
    others = re.findall(r"^error: (?!`[^`]+` has goals|the theorem step of kongest\.theorem failed$).*", printed, re.M)
    failures += [f"no bug explains: {it}" for it in others]
    for name, (*_, reason) in BUGS.items():
        goals = refused.get(name, [])
        if any(it.startswith(reason) for it in goals):
            print(f"{name}: refused, with", *goals, sep="\n    ")
        else:
            failures.append(f"{name} should be refused for {reason}, and was for {goals}")
    if proved.returncode == 0 or failures:
        sys.exit("\n".join([*failures, printed]))


main()
