"""Compares Python with what the Rust answers: `test.py VECTORS`. `test.sh` puts the package on the path, which `snek ffi` writes for
the library of `library.toml`: each crate has a module of it, and a value of Rattle's is made and read by calls."""

import collections
import enum
import json
import pathlib
import sys

from rattle2_moq import Bytes, String, Tuple_String_String, Vec_String, Vec_Tuple_String_String, auth, mux, slab, wire

MODULES = {"auth": auth, "mux": mux}
VERSIONS = {f"Lite0{number}": wire.Version[f"LITE0{number}"] for number in range(1, 8)} | {"Kixel": wire.Version.KIXEL}
KINDS = {"Group": wire.Kind.GROUP, "Probe": wire.Kind.PROBE, "Datagram": wire.Kind.DATAGRAM, "AuthError": wire.Kind.AUTH_ERROR}


def camel(name):
    """`OUT_OF_RANGE` is Rattle's `OutOfRange`."""
    return "".join(it.capitalize() for it in name.split("_"))


def option(value):
    return None if value is None else str(value)


def text(it):
    return String.view(it).clone()


def texts(all):
    """A list of texts, or of pairs of them."""
    is_pairs = bool(all) and not isinstance(all[0], str)
    made = (Vec_Tuple_String_String if is_pairs else Vec_String).new(len(all))
    for it in all:
        made.push(Tuple_String_String.from_fields(text(it[0]), text(it[1])) if is_pairs else text(it))
    return made


def message(it):
    Kind = wire.Message_Kind
    match it.which():
        case Kind.GROUP:
            it = it.get_group()
            return {"kind": "Group", "subscribe": str(it.get_subscribe()), "key": str(it.get_key()), "frame_start": str(it.get_frame_start())}
        case Kind.PROBE:
            it = it.get_probe()
            return {"kind": "Probe", "bitrate": option(it.get_bitrate()), "rtt": option(it.get_rtt())}
        case Kind.DATAGRAM:
            it = it.get_datagram()
            return {
                "kind": "Datagram",
                "subscribe": str(it.get_subscribe()),
                "sequence": option(it.get_sequence()),
                "timestamp": str(it.get_timestamp()),
                "payload": it.get_payload().read().hex(),
            }
        case Kind.AUTH_ERROR:
            it = it.get_auth_error()
            return {"kind": "AuthError", "code": str(it.get_code()), "reason": it.get_reason().copy()}
        case _:
            raise ValueError(f"a new kind: {it}")


def parsed(it):
    maybe = lambda value: None if value is None else int(value)
    Message = wire.Message
    match it["kind"]:
        case "Group":
            return Message.new_group(wire.Group.from_fields(int(it["subscribe"]), int(it["key"]), int(it["frame_start"])))
        case "Probe":
            return Message.new_probe(wire.Probe.from_fields(maybe(it["bitrate"]), maybe(it["rtt"])))
        case "Datagram":
            payload = Bytes.view(bytes.fromhex(it["payload"])).clone()
            sequence, timestamp = maybe(it["sequence"]), int(it["timestamp"])
            return Message.new_datagram(wire.Datagram.from_fields(int(it["subscribe"]), sequence, timestamp, payload))
        case "AuthError":
            return Message.new_auth_error(wire.AuthError.from_fields(int(it["code"]), text(it["reason"])))


def written(version, it):
    try:
        return {"bytes": wire.write(version, it).read().hex()}
    except wire.EncodeErrorException as error:
        return {"error": [camel(error.error.name)]}


def read(version, kind, data):
    try:
        it = wire.read(version, kind, Bytes.view(data))
    except wire.ReadErrorException as error:
        limit = error.error.get_too_large_max()
        return {"error": [camel(error.error.which().name)] + ([] if limit is None else [str(limit)])}
    it, consumed = it.into_fields()
    # The call that writes it takes it.
    return {"consumed": str(consumed), "message": message(it), "written": written(version, it)}


class Steps:
    """Calls to a cache. A track and a group are found by the number of the call that gave them."""

    def __init__(self, it):
        self.cache = slab.Cache.new(it["slab_size"], it["slabs"], int(it["capacity"]))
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
                return getattr(cache, call)(on, Bytes.view(bytes.fromhex(given)))
            case "close" | "finish" | "contains" | "touch" | "pin" | "unpin":
                return getattr(cache, call)(on)
            case "frame":
                it = cache.frame(on, given)
                return it and [it.first(), it.end(), it.is_finished()]
            case "chunk":
                it = cache.chunk(on, given)
                return None if it is None else it.read().hex()
            case _:
                sys.exit(f"a new call: {call}")


class Calls:
    """Any other call, by its name and the names of its parameters in the Rattle source."""

    def __init__(self):
        self.given = {}
        self.functions = set()

    def argument(self, it, name=""):
        match it:
            case str():
                return text(it)
            case list():
                all = [self.plain(it) for it in it]
                # Nothing in an empty one says what it is of.
                return Vec_Tuple_String_String.new(0) if not all and name in ("metadata", "mounts") else texts(all)
            case None | bool():
                return it
        ((kind, value),) = it.items()
        match kind:
            case "int":
                return int(value)
            case "hex":
                return Bytes.view(bytes.fromhex(value))
            case "enum":
                return next(it for it in named(value[0]) if camel(it.name) == value[1])
            case "record":
                return named(value[0]).from_fields(**{name: self.argument(it, name) for name, it in value[1].items()})
            case "on":
                return self.given[value]
            case _:
                sys.exit(f"a new kind of argument: {kind}")

    def plain(self, it):
        return it if isinstance(it, str) else tuple(it["pair"])

    def answered(self, it):
        kind = type(it).__name__.removesuffix("Ref")
        match it:
            case None | bool():
                return it
            case enum.Enum():
                return camel(it.name)
            case int():
                return {"int": str(it)}
        if kind == "String":
            return it.copy()
        if kind == "Bytes":
            return {"hex": it.read().hex()}
        if kind.startswith("Vec_"):
            return [self.answered(it.get(at)) for at in range(len(it))]
        fields = [it for it in dir(it) if it.startswith("get_")]
        assert fields, f"{kind} says nothing"
        return {name.removeprefix("get_"): self.answered(getattr(it, name)()) for name in fields}

    def call(self, it):
        self.functions.add(it["call"])
        args = {name: self.argument(value) for name, value in it["args"].items()}
        if "self" in args:
            function = getattr(args.pop("self"), it["call"].split(".")[-1])
        else:
            function = named(it["call"])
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
    """`auth.Claims.new` is in the module of its crate."""
    module, *rest = name.split(".")
    found = MODULES[module]
    for it in rest:
        found = getattr(found, it)
    return found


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
