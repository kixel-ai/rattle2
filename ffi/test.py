"""Compares Python with what the Rust answers: `test.py VECTORS`. `test.sh` puts the module on the path."""

import collections
import enum
import json
import pathlib
import sys

import rattle2_moq as moq

VERSIONS = {f"Lite0{number}": moq.Version[f"LITE0{number}"] for number in range(1, 8)} | {"Kixel": moq.Version.KIXEL}
KINDS = {"Group": moq.Kind.GROUP, "Probe": moq.Kind.PROBE, "Datagram": moq.Kind.DATAGRAM, "AuthError": moq.Kind.AUTH_ERROR}


def camel(name):
    """`OUT_OF_RANGE` is Rattle's `OutOfRange`."""
    return "".join(it.capitalize() for it in name.split("_"))


def option(value):
    return None if value is None else str(value)


def message(it):
    match it:
        case moq.Message.Group(it):
            return {"kind": "Group", "subscribe": str(it.subscribe), "key": str(it.key), "frame_start": str(it.frame_start)}
        case moq.Message.Probe(it):
            return {"kind": "Probe", "bitrate": option(it.bitrate), "rtt": option(it.rtt)}
        case moq.Message.Datagram(it):
            return {
                "kind": "Datagram",
                "subscribe": str(it.subscribe),
                "sequence": option(it.sequence),
                "timestamp": str(it.timestamp),
                "payload": bytes(it.payload).hex(),
            }
        case moq.Message.AuthError(it):
            return {"kind": "AuthError", "code": str(it.code), "reason": it.reason}
        case _:
            raise ValueError(f"a new kind: {it}")


def parsed(it):
    maybe = lambda value: None if value is None else int(value)
    match it["kind"]:
        case "Group":
            return moq.Message.Group(moq.Group(int(it["subscribe"]), int(it["key"]), int(it["frame_start"])))
        case "Probe":
            return moq.Message.Probe(moq.Probe(maybe(it["bitrate"]), maybe(it["rtt"])))
        case "Datagram":
            payload = bytes.fromhex(it["payload"])
            return moq.Message.Datagram(moq.Datagram(int(it["subscribe"]), maybe(it["sequence"]), int(it["timestamp"]), payload))
        case "AuthError":
            return moq.Message.AuthError(moq.AuthError(int(it["code"]), it["reason"]))


def written(version, it):
    try:
        return {"bytes": bytes(moq.write(version, it)).hex()}
    except moq.EncodeErrorException as error:
        return {"error": [camel(error.error.name)]}


def read(version, kind, data):
    try:
        it = moq.read(version, kind, data)
    except moq.ReadErrorException as error:
        match error.error:
            case moq.ReadError.TooLarge(limit):
                return {"error": ["TooLarge", str(limit)]}
            case other:
                return {"error": [type(other).__name__]}
    return {"consumed": str(it.consumed), "message": message(it.message), "written": written(version, it.message)}


class Steps:
    """Calls to a cache. A track and a group are found by the number of the call that gave them."""

    def __init__(self, it):
        self.cache = moq.Cache.new(it["slab_size"], it["slabs"], int(it["capacity"]))
        self.given = {}
        self.index = 0

    def step(self, call, on, given):
        cache, on, index = self.cache, self.given.get(on), self.index
        self.index += 1
        match call:
            case "open" | "begin":
                it = cache.open() if call == "open" else cache.begin(on)
                self.given[index] = it
                return it is not None
            case "advance":
                return cache.advance(int(given))
            case "expire":
                return cache.expire(int(given), 8)
            case "trim":
                return cache.trim()
            case "sizes":
                return [str(cache.used()), str(cache.kept()), str(cache.allocated())]
            case "push" | "append":
                return getattr(cache, call)(on, bytes.fromhex(given))
            case "close" | "finish" | "contains" | "touch" | "pin" | "unpin":
                return getattr(cache, call)(on)
            case "frame":
                it = cache.frame(on, given)
                return it and [it.first(), it.end(), it.is_finished()]
            case "chunk":
                it = cache.chunk(on, given)
                return None if it is None else bytes(it).hex()
            case _:
                sys.exit(f"a new call: {call}")


class Calls:
    """Any other call, by its name and the names of its parameters in the Rattle source."""

    def __init__(self):
        self.given = {}
        self.functions = set()

    def argument(self, it):
        if isinstance(it, list):
            return [self.argument(it) for it in it]
        if not isinstance(it, dict):
            return it
        ((kind, value),) = it.items()
        match kind:
            case "int":
                return int(value)
            case "hex":
                return bytes.fromhex(value)
            case "enum":
                return next(it for it in named(value[0]) if camel(it.name) == value[1])
            case "record":
                return named(value[0])(**{name: self.argument(it) for name, it in value[1].items()})
            case "pair":
                return tuple(self.argument(value))
            case "on":
                return self.given[value]
            case _:
                sys.exit(f"a new kind of argument: {kind}")

    def answered(self, it):
        match it:
            case None | bool() | str():
                return it
            case enum.Enum():
                return camel(it.name)
            case int():
                return {"int": str(it)}
            case bytes() | memoryview():
                return {"hex": bytes(it).hex()}
            case list() | tuple():
                return [self.answered(it) for it in it]
            case _:
                return {name: self.answered(getattr(it, name)) for name in it.__match_args__}

    def call(self, it):
        self.functions.add(it["call"])
        args = {name: self.argument(value) for name, value in it["args"].items()}
        space, *rest = it["call"].split(".")
        if "self" in args:
            function = getattr(args.pop("self"), rest[-1])
        elif len(rest) == 1:
            function = getattr(moq, f"{space}_{rest[0]}")
        else:
            function = getattr(named(f"{space}.{rest[0]}"), rest[1])
        try:
            answer = function(**args)
        except Exception as error:
            if not hasattr(error, "error"):
                raise
            return {"error": self.answered(error.error)}
        if "gives" not in it:
            return self.answered(answer)
        self.given[it["gives"]] = answer
        return None if answer is None else "given"


def named(name):
    """`auth.Claims` is `AuthClaims`."""
    space, name = name.split(".")
    return getattr(moq, space.capitalize() + name)


calls = Calls()
counts = collections.Counter()
for line in pathlib.Path(sys.argv[1]).read_text().rstrip("\n").split("\n"):
    it = json.loads(line)
    match it.get("op", "call"):
        case "call":
            answer = calls.call(it)
        case "read":
            answer = read(VERSIONS[it["version"]], KINDS[it["kind"]], bytes.fromhex(it["bytes"]))
        case "write":
            answer = written(VERSIONS[it["version"]], parsed(it["message"]))
        case "cache":
            answer, steps = None, Steps(it)
        case "step":
            answer = steps.step(it["call"], it["on"], it["given"])
        case other:
            sys.exit(f"a new op: {other}")
    if answer != it.get("answer"):
        sys.exit(f"Python: {answer} isn't the answer to {line}")
    counts[it.get("op", "call")] += 1
assert counts["read"] > 10_000 and counts["write"] > 500 and counts["step"] == 4000 and counts["call"] > 10_000, counts
assert len(calls.functions) >= 55, calls.functions
print("Python agrees on", dict(counts), "of", len(calls.functions), "functions")
