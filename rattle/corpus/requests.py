#!/usr/bin/env python3
"""requests.py

Picks what the patched programs read, from what their repositories' own tests sent and `third_party.sh tests` recorded once
all of them passed, and writes it to requests/PROGRAM.txt. patch.py puts that in the place of stdin. For each command it takes
a short and a middling request of each kind of answer, so refusals are there as well as successes. A program that keeps state
gets one whole run.
"""

import collections
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
RECORDED = HERE.parent.parent / ".tmp/third-party/recorded"
# The longest line to take. A certificate chain in hex takes 44,000 characters.
LONGEST = 45_000
# The most to take for a command, in characters, unless its first request is longer.
MOST = 60_000
# A command with more kinds of answer than this answers with data that looks like words.
KINDS = 12
# Programs whose lines mean something only in order, with what the answers of the run to take have to match.
WHOLE = {
    "acmecli": "sign-0",
    # It issues a certificate and validates it.
    "memrun": r"(?m)^valid$",
    "signer_check": "",
    # A handshake between their client and server, with data for both.
    "tlscli": r"(?s)(?=.*complete:client)(?=.*complete:server)(?=.*data:.*data:)",
}
# Commands of a session, which only the whole run has, one that makes a system call, and those that repeat an operation
# thousands of times, for which the interpreter runs out of steps.
LEFT_OUT = {"tlscli": "(client|server)-|event|state|log-len", "demo": "oskey|repeat|fillsign", "sha2cli": "monte|repeat", "mldsacli": "accumulate",
            "mlkemcli": "accumulate"}


def lines(path):
    # Some tests send what isn't UTF-8, which our constants can't hold.
    return path.read_bytes().decode(errors="replace").split("\n")[:-1]


def runs(program):
    """Each run of the program as its requests and answers, in an order that doesn't depend on the files' names."""
    found = []
    for path in RECORDED.glob(f"{program}.*"):
        if path.suffix != ".answers":
            found.append((lines(path), lines(Path(f"{path}.answers"))))
    return sorted(found, key=lambda it: (sum(map(len, it[0])), it))


def kind(request, answer):
    """The command, and the answer's first word unless that is data."""
    first = re.match(r"[A-Za-z][A-Za-z-]*(?=$|[ :])", answer)
    return request.split(" ")[0], "data" if not first or re.fullmatch(r"([0-9a-f]{2})+", first[0]) else first[0]


def picked(program):
    found = collections.defaultdict(lambda: collections.defaultdict(set))
    for requests, answers in runs(program):
        # A program stops at a line that it doesn't take, so the last one may have no answer.
        for request, answer in zip(requests, answers):
            word, first = kind(request, answer)
            if request and len(request) <= LONGEST and not re.match(LEFT_OUT.get(program, "$^"), word):
                found[word][first].add(request)
    chosen = []
    for _, kinds in sorted(found.items()):
        if len(kinds) > KINDS and "valid" not in kinds:
            kinds = {"data": set().union(*kinds.values())}
        # A command's successes come first, so that they are there.
        order = sorted(kinds, key=lambda it: (it not in ("data", "ok", "true", "valid"), it))
        groups = [sorted(kinds[it], key=lambda it: (len(it), it)) for it in order]
        size = 0
        for request in dict.fromkeys(it for group in groups for it in (group[0], group[len(group) // 2])):
            if size == 0 or size + len(request) <= MOST:
                chosen.append(request)
                size += len(request)
    return chosen


def whole(program):
    """The shortest run with such answers whose lines aren't too long."""
    for requests, answers in runs(program):
        if requests and len(answers) >= len(requests) and max(map(len, requests)) <= LONGEST and re.search(WHOLE[program], "\n".join(answers)):
            return requests
    raise SystemExit(f"error: no run of {program} answers so")


def main():
    (HERE / "requests").mkdir(exist_ok=True)
    for program in sorted({it.name.split(".")[0] for it in RECORDED.iterdir()}):
        chosen = whole(program) if program in WHOLE else []
        if program == "tlscli" or program not in WHOLE:
            chosen += picked(program)
        text = "".join(f"{it}\n" for it in chosen)
        (HERE / f"requests/{program}.txt").write_text(text)
        print(f"{program}: {len(chosen)} requests, {len(text):,} bytes")


main()
