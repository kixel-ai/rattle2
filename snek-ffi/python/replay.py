"""Makes the calls that Rattle's interpreter recorded of a crate, and compares each answer. `../examples/replay` writes what calls this,
with the crate's calls as Python's values. The arguments are the crate's folder of answers, `positions` or `names`, and the functions
that another test calls."""

import itertools
import keyword
import pathlib
import sys
from dataclasses import dataclass
from typing import Any


@dataclass
class Name:
    """An object that later calls name."""

    name: str


@dataclass
class Shown:
    """An object that the interpreter showed: its class, and what each of these methods tells of it."""

    kind: type
    tells: dict[str, object]


@dataclass
class Ok:
    value: object


@dataclass
class Err:
    exception: Any
    error: object


class Different(Exception):
    pass


CALLED: set[str] = set()


def same(got, expected, named):
    """Compares the classes too, as `True == 1` and an `IntEnum` is equal to its number."""

    def expect(is_right):
        if not is_right:
            raise Different(f"{got!r} and not {expected!r}")

    match expected:
        case Name(name):
            expect(got is not None and not isinstance(got, (int, str, tuple, list, memoryview)))
            named[name] = got
        case Shown(kind, tells):
            expect(type(got) is kind)
            for method, answer in tells.items():
                CALLED.add(f"{kind.__name__}.{method}")
                same(getattr(got, method)(), answer, named)
        case bytes():
            expect(type(got) is memoryview and got == expected and bytes(got) == expected)
        case list() | tuple():
            expect(type(got) is type(expected) and len(got) == len(expected))
            for one, other in zip(got, expected):
                same(one, other, named)
            # But for buffers, whose classes differ, each has to be the very value that Python makes itself.
            if not named and isinstance(expected, tuple):
                expect(got == expected and hash(got) == hash(expected) if hashable(expected) else got == expected)
        case _:
            expect(type(got) is type(expected) and got == expected)


def hashable(value):
    try:
        hash(value)
    except TypeError:
        return False
    return True


def given(value, named):
    match value:
        case Name(name):
            return named[name]
        case list():
            return [given(it, named) for it in value]
        case tuple() if type(value) is tuple:
            return tuple(given(it, named) for it in value)
        case _:
            return value


def attribute(module, path):
    for name in path.split("."):
        module = getattr(module, name)
    return module


def replay(module, calls, cases, everything):
    folder, mode, *elsewhere = pathlib.Path(sys.argv[1]), *sys.argv[2:]
    named: dict[str, object] = {}
    for line, path, *call in calls:
        try:
            if path == "drop":
                named.pop(*call)
                continue
            args, names, expected = call
            CALLED.add(path)
            function, args = attribute(module, path), given(args, named)
            names = [f"{it}_" if keyword.iskeyword(it) else it for it in names]
            before = len(args) - len(names)
            if mode == "names":
                made = lambda: function(*args[:before], **dict(zip(names, args[before:])))
            else:
                made = lambda: function(*args)
            match expected:
                case Ok(value):
                    same(made(), value, named)
                case Err(exception, error):
                    try:
                        got = made()
                    except exception as raised:
                        same(raised.error, error, named)
                    else:
                        raise Different(f"{got!r} and no {exception.__name__}")
            # No name of a value may keep it alive, nor a view that borrows it.
            del args, made
        except Exception as error:
            sys.exit(f"line {line} of {module.__name__}'s calls.txt, by {mode}: {type(error).__name__}: {error}")
    inputs = [bytes.fromhex(it) for it in (folder / "cases.txt").read_text().splitlines()]
    count = 0
    for name in cases:
        CALLED.add(name)
        function = getattr(module, name)
        answers = (folder / f"{name}.txt").read_text().splitlines()
        for at, (case, answer) in enumerate(itertools.zip_longest(inputs, answers)):
            # The same bytes in place, copied from a buffer that may change, and as a part of another.
            for it in (case, bytearray(case), memoryview(b"." + case)[1:]) if at % 16 == 0 else (case,):
                got = function(it)
                if type(got) is not int or got != int(answer):
                    sys.exit(f"line {at + 1} of {module.__name__}'s cases.txt: {name} gives {got} and not {answer}")
            count += 1
    if missing := set(everything) - CALLED - set(elsewhere):
        sys.exit(f"no test calls {', '.join(sorted(missing))} of {module.__name__}")
    print(f"{module.__name__} agrees, by {mode}: {len(calls)} calls and {count} cases")
