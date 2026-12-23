#!/usr/bin/env python3
"""bugs.py ROUTE_ALGEBRA

Plants each of these in a copy of `kixel_route`, writes what `just route-algebra` does, and checks that it is refused, and where:

- A difference between our rule and Agda's that none of the 649 cases shows, on either side. Ours is in both the code and
  its contract, so only the proofs that the two rules are equal can see it.
- A mistake in `agda.py`, or in what `Agda.antt` has by hand. The cases have to see it.
- Agda that `agda.py` doesn't know."""

import re
import subprocess
import sys
import tempfile
from pathlib import Path
from shutil import copytree, ignore_patterns

CRATE = Path(__file__).resolve().parent
RATTLE = CRATE.parent
RULE = "specs/Rule.antt"
ROUTE, CLAIM = {"proofs/BridgeRoute.antt"}, {"proofs/BridgeClaim.antt"}
CASES = re.compile(r"^\d+ \| +case-\d+ = refl", re.M)

# What it is, the files that Rattle refuses and no other, `CASES` if a case has to see it, or what `agda.py` says, and each file of the crate, `agda/` or `script/` with what to
# replace by what.
BUGS = [
    ("our cost stops one short of the metric", ROUTE, [
        ("src/offer.rt", "let cost = offer.cost.checked_add(port.cost)?;",
         "let cost = offer.cost.checked_add(port.cost)?;\n        if cost == u64::MAX {\n            return None;\n        }"),
        (RULE, "not (ltb (offer.cost + cost) (2 ^ 64))", "not (ltb (offer.cost + cost) 18446744073709551615)"),
        (RULE, "not (ltb (route.cost + link.cost) (2 ^ 64))", "not (ltb (route.cost + link.cost) 18446744073709551615)"),
    ]),
    ("we prefer no shorter path past 16 nodes", ROUTE, [
        ("src/offer.rt", "best.offer.path.len(), last, best.via)", "if best.offer.path.len() < 16 { best.offer.path.len() } else { 16 }, last, best.via)"),
        (RULE, "not (is_via best.via current), length best.offer.path,", "not (is_via best.via current), min (length best.offer.path) 16,"),
        # The code's own proof has to look at the new `if`.
        ("proofs/Rule.antt", "grind_qf only (ends, same,", "grind (ends, same,"),
    ]),
    ("we rank a claim that 32 relays took as one that 31 did", CLAIM, [
        ("src/claim.rt", "(rank, marked, taken, origin)", "(rank, marked, if taken < 31 { taken } else { 31 }, origin)"),
        (RULE, "claim.marked, length claim.chain, origin)", "claim.marked, min (length claim.chain) 31, origin)"),
        (RULE, "(joined claim route.now).1, length claim.chain + 1, origin)", "(joined claim route.now).1, min (length claim.chain + 1) 31, origin)"),
    ]),
    ("Agda's metric is one lower", ROUTE, [("agda/Route.agda", "metric = 18446744073709551615", "metric = 18446744073709551614")]),
    ("Agda sees no loop past 16 links", ROUTE | CLAIM, [
        ("agda/Increasing.agda", "  ... | yes _ | yes _ = invalid\n  ... | yes _ | no  _ = if refuses",
         "  ... | yes _ | yes _ = if 16 ≤ᵇ length (path v) then valid v else invalid\n  ... | yes _ | no  _ = if refuses"),
    ]),
    ("Agda ignores the drain of a link that costs over 999", CLAIM, [
        ("agda/Claim.agda", "; drains       = S.drains", "; drains       = λ f → S.drains f ∧ (S.cost f ≤ᵇ 999)"),
    ]),
    ("agda.py takes ∨ for ∧", CASES, [("script/agda.py", '"∨": (5, "right", "||")', '"∨": (5, "right", "&&")')]),
    ("agda.py gives each `with` its first row", CASES, [
        ("script/agda.py", 'if marks[0] == "_" or marks[0] in signs]', "]"),
    ]),
    ("newest is oldest", CASES, [("proofs/Agda.antt", "leb other one }", "leb one other }")]),
    ("a node is on a path only where it receives", CASES, [
        ("proofs/Agda.antt", "(eqb node edge.0 || eqb node edge.1)", "eqb node edge.0"),
    ]),
    ("an operator that agda.py doesn't know", "`∸`", [("agda/Route.agda", "L.cost f + cost v", "L.cost f ∸ cost v")]),
    ("a name that agda.py doesn't know", "`sum`", [("agda/Route.agda", "length (path v)", "sum (path v)")]),
    ("a change to an order that Agda.antt has by hand", "Order.agda", [("agda/Order.agda", "flip ℕᵇ._≤_", "ℕᵇ._≤_")]),
    ("a `with` that misses a case", "misses a case", [("agda/Increasing.agda", "  ... | no  _ | _     = invalid\n  ... | yes _ | yes _ = invalid\n  ... | yes _ | no  _ = if", "  ... | no  _ | _     = invalid\n  ... | yes _ | no  _ = if")]),
]  # fmt: skip


def check(edits, algebra):
    """What refuses a copy with these edits: the files of the crate where Rattle does, or what `agda.py` prints."""
    with tempfile.TemporaryDirectory() as root:
        root = Path(root)
        copytree(CRATE, root / "kixel_route", ignore=ignore_patterns("bugs.py"))
        copytree(algebra, root / "agda")
        for script in ["agda.py", "algebra.py"]:
            (root / script).write_text((RATTLE / script).read_text())
        for file, old, new in edits:
            source = root / file.removeprefix("script/")
            if not source.exists():
                source = root / "kixel_route" / file
            text = source.read_text()
            if text.count(old) != 1:
                sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
            source.write_text(text.replace(old, new))
        written = subprocess.run(["python3", "-I", root / "algebra.py", root / "agda"], capture_output=True, text=True)
        if written.returncode:
            return written.stderr, None
        below = [RATTLE / it for it in ("kio", "paths", "kixel_net")]
        proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", *below, root / "kixel_route"], capture_output=True, text=True)
        printed = proved.stdout + proved.stderr
        if proved.returncode == 0:
            return printed, set()
        return printed, set(re.findall(r"^ +--> /crates/kixel_route/(\S+?\.\w+):", printed, re.M)) or {"nothing named"}


def main():
    algebra = Path(sys.argv[1])
    if len(sys.argv) > 2:
        BUGS[:] = [bug for bug in BUGS if sys.argv[2] in bug[0]]
    printed, files = check([], algebra)
    if files != set():
        sys.exit(f"without a bug it isn't proved:\n{printed}")
    failures = []
    for what, where, edits in BUGS:
        printed, files = check(edits, algebra)
        if where is CASES:
            seen = files and where.search(printed) and "a case"
        elif isinstance(where, set):
            seen = files == where and " and ".join(sorted(where))
        else:
            seen = files is None and where in printed and f"agda.py, which says {where}"
        if seen:
            print(f"{what}: refused by {seen}", flush=True)
        else:
            failures.append(f"{what}: refused in {files}, not as it should be:\n{printed}")
    if failures:
        sys.exit("\n".join(failures))


main()
