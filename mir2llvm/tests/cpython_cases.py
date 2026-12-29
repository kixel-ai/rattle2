"""cpython_cases.py EXTENSION

Loads the extension that `mir2llvm` made of `cpython_cases` into this CPython and uses all of it: what `snek ffi` writes for a crate
has the same form. On each CPython the answers are the same."""

import gc
import importlib.machinery
import importlib.util
import sys
import threading

path = sys.argv[1]
name = "cpython_cases"
loader = importlib.machinery.ExtensionFileLoader(name, path)
spec = importlib.util.spec_from_file_location(name, path, loader=loader)


def load():
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


# Imports that run at once agree on the classes.
modules, start = [], threading.Barrier(8)


def loads():
    start.wait()
    modules.append(load())


threads = [threading.Thread(target=loads) for _ in range(8)]
[it.start() for it in threads]
[it.join() for it in threads]
assert len(modules) == 8 and len({it.Numbers for it in modules}) == 1
cases = modules[0]
Numbers, NumbersRef, BorrowError = cases.Numbers, cases.NumbersRef, cases.BorrowError


def raises(kind, message, call, *given, **named):
    try:
        call(*given, **named)
    except kind as error:
        assert str(error) == message, f"{error}, and not {message}"
        return
    raise AssertionError(f"{call} raised nothing")


assert Numbers.__name__ == "Numbers" and Numbers.__module__ == name and issubclass(Numbers, NumbersRef)
assert Numbers.push.__text_signature__ == "($self, /, number)"
assert issubclass(BorrowError, RuntimeError)
raises(TypeError, f"cannot create '{name}.Numbers' instances", Numbers)

kept = Numbers.retired()
assert kept.free() is None and kept.free() is None

it = Numbers.new()
assert len(it) == 0 and it.largest() is None and repr(it) == "[]"
for number in (3, 0, 2**32 - 1, 7):
    assert it.push(number) is None
it.push(number=9)


class Index:
    def __index__(self):
        return 5


it.push(Index())
assert repr(it) == f"[3, 0, {2**32 - 1}, 7, 9, 5]" and len(it) == 6 and it.largest() == 2**32 - 1
at = "Numbers.push() argument 'number'"
raises(OverflowError, f"{at} doesn't fit u32", it.push, 2**32)
raises(OverflowError, f"{at} doesn't fit u32", it.push, -1)
raises(OverflowError, f"{at} doesn't fit u32", it.push, 2**100)
raises(TypeError, f"{at} must be int, not str", it.push, "1")
raises(TypeError, "Numbers.push() takes 1 arguments, not 2", it.push, 1, 2)
raises(TypeError, "Numbers.push() has no argument 'other'", it.push, other=1)
raises(TypeError, "Numbers.push() lacks the argument 'number'", it.push)
raises(TypeError, "Numbers.push() got the argument 'number' twice", it.push, 1, number=1)

# A borrow lasts until the value changes, and keeps the value otherwise.
rest = it.rest()
assert type(rest) is NumbersRef and len(rest) == 5 and rest.rest().largest() == 2**32 - 1
again = Numbers.new()
again.push(3)
assert again != it and again == again and again != 3 and rest == it.rest()
it.push(1)
ended = "a borrow is invalid, as what lent it was borrowed exclusively, moved out, or freed since: get it again"
raises(BorrowError, f"Numbers.rest(): {ended}", rest.rest)
raises(BorrowError, f"Numbers.__len__(): {ended}", len, rest)
rest = it.rest()
del it
gc.collect()
assert len(rest) == 6

# A memoryview holds the value where it is.
view = again.read()
assert view.format == "I" and view.tolist() == [3] and view.readonly and view.c_contiguous
held = "a handle is already borrowed by a call of another thread, by what another call returned, or by a memoryview: free() or release() that first"
raises(BorrowError, f"Numbers.push(): {held}", again.push, 1)
part = view[:1]
view.release()
raises(BorrowError, f"Numbers.free(): {held}", again.free)
part.release()
again.push(1)

# Python's own memory, if that never changes.
own = Numbers.view(memoryview(bytes(range(8))).cast("I"))
assert repr(own) == str([0x03020100, 0x07060504]) and len(own.rest()) == 1
assert repr(Numbers.view(again.read())) == "[3, 1]" and len(Numbers.view(b"")) == 0
where = "view() argument"
wrong = f"{where} may change, has gaps, or isn't of the format I: copy it with bytes()"
raises(TypeError, wrong, Numbers.view, memoryview(bytearray(8)).cast("I"))
raises(TypeError, wrong, Numbers.view, b"abcd")
raises(TypeError, wrong, Numbers.view, memoryview(bytes(16)).cast("I")[::2])
raises(TypeError, f"{where} must be bytes or memoryview, not list", Numbers.view, [])

again.free()
again.free()
moved = "a handle's value was moved out"
raises(BorrowError, f"Numbers.push(): {moved}", again.push, 1)

# Any thread may use one.
shared = Numbers.new()
[shared.push(n) for n in range(1000)]
problems = []


def uses():
    try:
        for _ in range(300):
            assert shared.largest() == 999 and len(shared.rest()) == 999
    except BaseException as error:
        problems.append(error)


threads = [threading.Thread(target=uses) for _ in range(8)]
[it.start() for it in threads]
[it.join() for it in threads]
assert not problems, problems
shared.push(1)


# Nothing leaks, on success or on failure.
def everything():
    it = Numbers.new()
    it.push(1), it.push(2), it.rest(), it.read().tolist(), it == it.rest(), repr(it), Numbers.view(b"abcd" * 0)
    for call in (lambda: it.push("a"), lambda: it.push(n=1), lambda: Numbers.view(1), lambda: it.push(-1)):
        try:
            call()
        except (TypeError, OverflowError):
            pass
    it.free()


for _ in range(50):
    everything()
gc.collect()
blocks = sys.getallocatedblocks()
for _ in range(2000):
    everything()
gc.collect()
assert sys.getallocatedblocks() - blocks < 200, sys.getallocatedblocks() - blocks
print(sys.version.split()[0], "GIL" if getattr(sys, "_is_gil_enabled", lambda: True)() else "no GIL")
