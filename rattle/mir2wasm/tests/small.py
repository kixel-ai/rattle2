"""small.py

Runs programs that are too odd for `PROGRAMS` to have, each a function `f` of two `u64` that gives one, in both engines."""

import sys

from compiler import compile_all
from engines import ENGINES

# The MIR, and what `f(3, 5)` gives.
SMALL = {
    # Nothing in the frame has a byte, but no reference is null.
    "a reference to an empty value": (
        """type empty {
    variant()
}

type option<t0> {
    variant()
    variant(t0)
}

fn g(_0: u64) -> t1 {
    term t0 = empty
    term t1 = option<non_null>
    let _1: non_null
    let _2: t1
    with_storage _1: t0 {
        _2 = construct t1.1(_1)
        return _2
    }
}

fn f(_0: u64, _1: u64) -> u64 {
    term t0 = option<non_null>
    let _2: t0
    let _3: u32
    let _4: u64
    _2 = call g(_0)
    _3 = variant_of _2
    _4 = cast u32 -> u64 _3
    return _4
}
""",
        1,
    ),
    # `g` sets its variable only in the first turn.
    "a function that is inlined in a loop": (
        """fn g(_0: u64) -> u64 {
    hint inline
    let _1: u64
    let _2: bool
    _2 = eq u64 _0, 0:u64
    cond _2 {
        _1 = 7:u64
    }
    return _1
}

fn f(_0: u64, _1: u64) -> u64 {
    let _2: u64
    let _3: u64
    let _4: u64
    let _5: bool
    _2 = 0:u64
    _3 = 0:u64
    block {
        loop {
            _5 = eq u64 _2, _0
            cond _5 {
                exit 1
            }
            _4 = call g(_2)
            _3 = add.strict u64 _3, _4
            _2 = add.strict u64 _2, 1:u64
        }
    }
    return _3
}
""",
        7,
    ),
}


def main():
    failures = []
    for (name, (_, right)), it in zip(SMALL.items(), compile_all([(["f"], mir.encode()) for mir, _ in SMALL.values()])):
        if it.module is None:
            failures.append(f"{name}: {it.message}")
            continue
        for engine in ENGINES:
            [found] = engine(it.module).answers(lambda engine, _: engine.call("f", 3, 5), [None])
            if found != right:
                failures.append(f"{name} in {engine.__name__}: {found} and not {right}")
    if failures:
        sys.exit("\n".join(failures))
    print(f"{len(SMALL)} small programs give what they should")


if __name__ == "__main__":
    main()
