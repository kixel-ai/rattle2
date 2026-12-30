"""What each program that `../examples/replay` writes needs of Python. Its arguments are the crate's folder of answers, and the
functions that another test calls."""

import pathlib
import struct
import sys
import traceback
from types import ModuleType
from typing import Any, Callable, TypeVar

T = TypeVar("T")
E = TypeVar("E", bound=Exception)

FORMATS: Any = dict(u8="B", u16="H", u32="I", u64="Q", usize="Q", i8="b", i16="h", i32="i", i64="q", isize="q", f32="f", f64="d")


def some(it: T | None) -> T:
    assert it is not None
    return it


def raises(kind: type[E], call: Callable[[], object]) -> E:
    try:
        got = call()
    except kind as error:
        assert type(error) is kind
        return error
    raise AssertionError(f"{got!r} and no {kind.__name__}")


def refused(kind: type[Exception], why: str, call: Callable[[], object]) -> None:
    error = raises(kind, call)
    assert why in str(error), error


def is_number(it: int, number: int) -> bool:
    """`True` is equal to 1, and an `IntEnum` to its number."""
    return type(it) is int and it == number


def float32_of(bits: int) -> float:
    return float(struct.unpack("f", struct.pack("I", bits))[0])


def float64_of(bits: int) -> float:
    return float(struct.unpack("d", struct.pack("Q", bits))[0])


def bits_of_float32(it: float) -> int:
    assert type(it) is float
    return int(struct.unpack("I", struct.pack("f", it))[0])


def bits_of_float64(it: float) -> int:
    assert type(it) is float
    return int(struct.unpack("Q", struct.pack("d", it))[0])


def numbers(ty: str, items: list[Any]) -> memoryview:
    """Memory of Python's that never changes. None of it has no format."""
    form = FORMATS[ty]
    return memoryview(struct.pack(f"{len(items)}{form}", *items)).cast(form) if items else memoryview(b"")


def number(it: Any, at: int) -> Any:
    with it.read() as view:
        return view[at]


def is_bytes(it: Any, want: bytes) -> bool:
    if type(it).__name__.endswith("Mut"):
        with it.write() as view:
            return not view.readonly and bytes(view) == want
    with it.read() as view:
        got = it.copy()
        return view.readonly and view == want and type(got) is bytes and got == want


def replay(
    module: ModuleType,
    steps: list[tuple[str, Callable[[], None]]],
    cases: list[tuple[str, Callable[[Any], int]]],
    uncalled: list[str],
) -> None:
    folder, elsewhere = pathlib.Path(sys.argv[1]), sys.argv[2:]
    for at, step in steps:
        try:
            step()
        except Exception as error:
            line = traceback.extract_tb(error.__traceback__)[1].line
            sys.exit(f"{at}: this isn't so: {line}: {type(error).__name__}: {error}")
    rows = [it.split(" ") for it in (folder / "cases.txt").read_text().splitlines()] if cases else []
    count = 0
    for name, function in cases:
        own = [it for it in rows if it[0] == name]
        if not own:
            sys.exit(f"{module.__name__}'s cases.txt has none of {name}")
        count += len(own)
        for _, text, answer, *_ in own:
            case = bytes.fromhex(text)
            # The same bytes where they lie, and as a part of others.
            for it in (case, memoryview(b"." + case)[1:]):
                got = function(it)
                if type(got) is not int or got != int(answer):
                    sys.exit(f"{name} of {module.__name__} gives {got} and not {answer} for {text}")
    if set(uncalled) != set(elsewhere):
        sys.exit(f"no recorded call has {uncalled} of {module.__name__}, and not {elsewhere}")
    print(f"{module.__name__} agrees: {len(steps)} steps and {count} cases")
