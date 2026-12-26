"""cpython.py LIBRARY CALLS

Loads the library that `mir2llvm` made of `cpython_bytes` into this CPython, makes each call there that Rattle's interpreter recorded with
its models, and compares the answers. Then it counts references and objects, which no recorded call has."""

import ctypes
import importlib.machinery
import importlib.util
import json
import sys

library = ctypes.PyDLL(sys.argv[1])
# `PyDLL` keeps the GIL during a call, and raises an exception that is set after it. A null `py_object` has to come with one.
functions = {
    "length_or": (ctypes.c_size_t, [ctypes.py_object, ctypes.c_size_t]),
    "measured": (ctypes.py_object, [ctypes.py_object]),
    "is_kept": (ctypes.c_bool, [ctypes.c_char_p, ctypes.c_size_t]),
}
for name, (result, parameters) in functions.items():
    function = getattr(library, f"cpython_bytes_{name}")
    function.restype, function.argtypes = result, parameters
    functions[name] = function


def call(name, *arguments):
    """The answer as a recorded line has it."""
    try:
        result = functions[name](*arguments)
    except TypeError as error:
        # CPython's own, from `PyBytes_Size`.
        assert str(error) == f"expected bytes, {type(arguments[0]).__name__} found", error
        return {"error": "raised"}
    if isinstance(result, bytes):
        return result.hex()
    return str(result) if type(result) is int else result


count = 0
with open(sys.argv[2], encoding="utf-8") as lines:
    for line in lines:
        it = json.loads(line)
        if it["call"] == "init":
            # macOS produces a .dylib, whose suffix doesn't select the CPython extension loader.
            loader = importlib.machinery.ExtensionFileLoader("cpython_bytes", sys.argv[1])
            spec = importlib.util.spec_from_loader(loader.name, loader)
            extension = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(extension)
            assert (extension is not None) == it["result"]
            count += 1
            continue
        first, *rest = it["args"]
        rest = [int(it) for it in rest]
        if it["call"] == "is_kept":
            # A slice, which C has as an address and a length. With no bytes the address may be null.
            bytes_ = bytes.fromhex(first)
            choices = [(bytes_, len(bytes_))] + ([] if bytes_ else [(None, 0)])
        elif first is None:
            choices = [(other, *rest) for other in ("text", 1, None, bytearray(b"a"), [])]
        else:
            choices = [(bytes.fromhex(first), *rest), (type("Own", (bytes,), {})(bytes.fromhex(first)), *rest)]
        for arguments in choices:
            answer = call(it["call"], *arguments)
            assert answer == it["result"], f"{it['call']}{arguments} gave {answer}, and not {it['result']}"
            if it["call"] == "measured":
                try:
                    measured = extension.measured(*arguments).hex()
                except TypeError as error:
                    assert str(error) == f"expected bytes, {type(arguments[0]).__name__} found", error
                    measured = {"error": "raised"}
                assert measured == it["result"]
            count += 1
assert count > 0

# Each reference that we get stays the caller's, and each that we make is given back or passed on.
for name, *arguments in [("length_or", b"own bytes", 7), ("length_or", "own text", 7), ("measured", b"own bytes"), ("measured", ["own"]), ("is_kept", b"own bytes", 9)]:
    call(name, *arguments)
    references, blocks = sys.getrefcount(arguments[0]), sys.getallocatedblocks()
    for _ in range(1000):
        call(name, *arguments)
    assert sys.getrefcount(arguments[0]) == references, f"{name}{arguments} keeps or drops a reference"
    assert sys.getallocatedblocks() - blocks < 100, f"{name}{arguments} leaks"
print(f"{count} calls")
