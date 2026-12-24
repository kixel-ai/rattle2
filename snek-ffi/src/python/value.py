"""What the records and enums of each package that `snek ffi` writes are made of. Do not edit."""

from collections import namedtuple as _namedtuple


def _fields(name, fields):
    """The base class of a tuple with these fields. The names of a tuple's own, such as `_0`, are what `rename` gives them."""
    return _namedtuple(name, fields, rename=True)


class _Value(tuple):
    """An immutable value of Rust's. It is equal to one of the same class with equal fields, and not to a plain tuple."""

    __slots__ = ()

    def __eq__(self, other):
        return type(self) is type(other) and tuple.__eq__(self, other)

    def __ne__(self, other):
        return not self == other

    __hash__ = tuple.__hash__

    def _unordered(self, other):
        return NotImplemented

    __lt__ = __le__ = __gt__ = __ge__ = _unordered

    def __repr__(self):
        shown = (bytes(it) if type(it) is memoryview else it for it in self)
        names = getattr(self, "_fields", ())
        return f"{type(self).__qualname__}({', '.join(f'{name}={it!r}' for name, it in zip(names, shown))})"


def _variants(enum, **variants):
    """Give an enum's class one class for each of its variants, by name."""
    for name, fields in variants.items():
        inside = {"__slots__": (), "__module__": enum.__module__, "__qualname__": f"{enum.__name__}.{name}"}
        setattr(enum, name, type(name, (enum, _fields(name, fields)), inside))


class RustError(Exception):
    """A call returned `Err(error)`. Each type of error has a class of its own below this one."""

    def __init__(self, error):
        super().__init__(error)
        self.error = error

    def __str__(self):
        return repr(self.error)
