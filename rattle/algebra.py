#!/usr/bin/env python3
"""algebra.py ROUTE_ALGEBRA

Writes into `kixel_route/proofs`, from moq's `kixel-net/verify/route-algebra`:

- `Vectors.antt`, from `Vectors.agda` and `ClaimVectors.agda`. These are results of kixel-net's router that its Agda proof
  computes too. Here our rule has to. `Algebra.antt` says how.
- `AgdaRoute.antt` and `AgdaClaim.antt`, the rule of `Route.agda` and `Claim.agda` itself, which `agda.py` translates. It has
  to compute the same cases. `BridgeRoute.antt` and `BridgeClaim.antt` prove that our rule is that one."""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import agda  # noqa: E402

OUT = Path(__file__).resolve().parent / "kixel_route/proofs"
HEAD = """-- Written by `just route-algebra` from moq's `FILE` and `CASES`. Don't edit it. `Agda.antt` has what it uses.

from Prim.Native.Nat use suc, ℕ, ◌%◌, ◌+◌, ◌/◌
from Rattle.kixel_route.crate.proofs.Agda use
    Edge, Ordered, Path, any, bool, first_of_two, is_empty, is_on, keyed, leads_to, lex, list, mapped, nat, newest,
    second_of_two, unit, zipped
from native.Bool use eqb, leb, ltb
from native.List use length
from RattleGenerated.Prelude use max
from std.Bool use Bool, cond, false, not, true, ◌&&◌, ◌||◌
from std.List use List, [], ◌∷◌
from std.Option use Option, none, some
from std.Path use refl, ◌≡◌

"""


def parse(text):
    """A term as nested lists: an application, a `∷` list as ("list", ...), or a pair as ("pair", ...)."""
    tokens = re.findall(r"[()\[\],∷⊕≡]|[^\s()\[\],∷⊕≡]+", text)

    def term(at):
        items, kind, parts = [], None, []
        while at < len(tokens) and tokens[at] not in ")⊕≡":
            if tokens[at] == "(":
                inner, at = term(at + 1)
                assert tokens[at] == ")"
                items.append(inner)
            elif tokens[at] in ",∷":
                assert kind in (None, tokens[at]) and items
                kind = tokens[at]
                parts.append(items[0] if len(items) == 1 else items)
                items = []
            elif tokens[at] == "[":
                at += 1
                items.append(("list",))
            else:
                items.append(tokens[at])
            at += 1
        last = items[0] if len(items) == 1 else items
        if kind == ",":
            return ("pair", *parts, last), at
        if kind == "∷":
            return ("list", *parts, *last[1:]), at
        return last, at

    terms, at = [], 0
    while at < len(tokens):
        it, at = term(at)
        terms.append((it, tokens[at] if at < len(tokens) else None))
        at += 1
    return terms


def items(it, kind="list"):
    assert it[0] == kind, it
    return it[1:]


def listed(them):
    return f"[ {', '.join(them)} ]" if them else "[]"


def paren(it):
    return f"({it})"


def node(name):
    """`Named.agda` writes a marked identity as 1000 more than its relay."""
    marked, relay = divmod(int(name), 1000)
    assert relay and marked < 2
    return f"{relay} {'true' if marked else 'false'}"


# ---- Routes


def route(it, holder):
    """The route that `holder` holds, which begins with where it leads."""
    head, (name, _, draining, penalty, cost, marked, path, extra) = it
    assert head == "valid" and name == "route"
    edges, sessions = [items(edge, "pair") for edge in items(path)], items(extra)
    assert len(edges) == len(sessions)
    hops, at = [], holder
    for (near, far), session in zip(edges, sessions):
        assert near == at
        hops.append(f"hop {node(near)} {session}")
        at = far
    hops.append(f"hop {node(at)} 0")
    return f"route {draining} {penalty} {cost} {marked} {listed(hops[::-1])}"


def route_step(it):
    name, crossed, edge, held = it
    assert name == "extend"
    me, neighbour = items(edge, "pair")
    word, up, cost, penalty, drains, draining, floors, here, there, claimed, session = crossed
    assert word == "link" and up == "true"
    nodes = [f"(node {node(it)}, tt)" for it in items(draining)]
    pairs = [(int(near), int(far), closed) for _, near, far, closed in items(floors)]
    if int(neighbour) == int(me) + 1000:
        # Agda has a node's marked identity one link away from it. For us that route is the node's own.
        assert (cost, penalty, drains, here, there, session) == ("0", "0", "false", "true", "false", "0") and not items(held[1][6])
        return neighbour, f"cond {claimed} (own (node {node(me)}) (node {node(neighbour)}) false) None"
    # The order of the map's keys.
    assert pairs == sorted(pairs)
    closed = [f"((named {near}, named {far}), {session})" for near, far, session in pairs]
    return neighbour, (
        f"cross {claimed} (link {cost} {penalty} {drains} {listed(nodes)} {listed(closed)} {here} {there} {session})\n"
        f"      (node {node(me)}) ({route(held, neighbour)})"
    )


def route_case(terms):
    steps, wanted = [route_step(it) for it, _ in terms[:-1]], terms[-1][0]
    if len(steps) == 1:
        given = steps[0][1]
    else:
        given = "choose " + "\n    ".join(f"(node {node(neighbour)}) ({step})" for neighbour, step in steps)
    me = items(terms[0][0][2], "pair")[0]
    return f"{given}\n    ≡ {'None' if wanted == 'invalid' else f'Some ({route(wanted, me)})'}"


# ---- Claims


def claim(it, holder):
    """The claim that `holder` holds, whom it files it under, its key for the giver, and whether it is its publisher."""
    head, (name, lead, draining, penalty, cost, marked, path, extra) = it
    assert head == "valid" and name == "route"
    above, run = items(lead, "pair")
    assert run[0] == "just"
    (claimant, is_marked), giver = items(items(extra, "pair")[0], "pair"), items(extra, "pair")[1]
    edges = [items(edge, "pair") for edge in items(path)]
    assert all(one[1] == other[0] for one, other in zip(edges, edges[1:]))
    # The publisher is 2, and what it publishes 1. A holder isn't on the chain of a claim that another announces.
    nodes = [edge[0] for edge in edges]
    assert nodes[0] == holder and nodes[-1] == "2" and edges[-1][1] == "1"
    chain = nodes[:-1] if claimant == holder else nodes[1:-1]
    chain = [f"named {relay}" for relay in chain[::-1]]
    text = f"claim {run[1]} {above} {draining} {penalty} {cost} {marked} {listed(chain)}"
    return text, f"node {claimant} {'true' if is_marked == '1' else 'false'}", giver, len(nodes) == 1


def claim_step(it):
    name, taken, edge, held = it
    assert name == "extend"
    me, holder = items(edge, "pair")
    word, up, cost, penalty, drains, here, there, adopts, lowered, run, top, relay, key = taken
    assert word == "step" and up == "true" and run == "nothing" and relay == me
    above, epoch = items(top, "pair")
    given, claimant, _, is_published = claim(held, holder)
    best = f"{epoch[1]} {above}"
    if adopts == "true":
        assert not is_published or (there, lowered) == ("false", "0")
        giver = "None" if is_published else f"(Some (named {holder}))"
        return (
            f"adopt {best} (named {me}) {cost} {penalty} {here} {drains} {key}\n"
            f"      (told {giver} {there} {lowered} ({given}))"
        )
    assert (there, lowered, key) == ("false", "0", "0")
    return f"follow {best} (route {drains} {penalty} {cost} {here} []) ({claimant})\n      ({given})"


def claim_case(terms):
    steps, wanted = [claim_step(it) for it, _ in terms[:-1]], terms[-1][0]
    given = steps[0] if len(steps) == 1 else "pick " + "\n    ".join(map(paren, steps))
    if wanted == "invalid":
        return f"shown ({given})\n    ≡ None"
    text, claimant, giver, _ = claim(wanted, items(terms[0][0][2], "pair")[0])
    return f"shown ({given})\n    ≡ Some ({text}, {claimant}, {giver})"


def cases(file):
    found = re.findall(r"^_ : (.*?)^_ = refl$", file.read_text(), re.M | re.S)
    assert len(found) == file.read_text().count("refl\n") and found
    return found


def main():
    folder = Path(sys.argv[1])
    out = [
        """-- Written by `just route-algebra` from moq's `Vectors.agda` and `ClaimVectors.agda`. Don't edit it.

from Rattle.kixel_route.crate.proofs.Algebra use
    adopt, choose, claim, cross, follow, hop, link, named, node, pick, route, shown, told
from Rattle.kixel_route.specs.Rule use own
from RattleGenerated.Prelude use None, Some
from std.Bool use cond, false, true
from std.List use [], ◌∷◌
from std.Path use refl, ◌≡◌
"""
    ]
    for name, file, case in [("route", "Vectors.agda", route_case), ("claim", "ClaimVectors.agda", claim_case)]:
        for at, terms in enumerate(map(parse, cases(folder / file)), 1):
            out.append(f"{name}-{at} : {case(terms)}\n{name}-{at} = refl\n")
    (OUT / "Vectors.antt").write_text("\n".join(out))
    for name, file, named in [("Route", "Vectors.agda", "Named.agda"), ("Claim", "ClaimVectors.agda", None)]:
        head = HEAD.replace("FILE", f"{name}.agda").replace("CASES", file)
        (OUT / f"Agda{name}.antt").write_text(head + agda.translate(folder, f"{name}.agda", cases(folder / file), named))


main()
