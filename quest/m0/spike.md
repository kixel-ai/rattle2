# [L] Run one proven Rattle function as C, from Python

## Goal

One small function, written and proven in Rattle, is translated from its MIR to C, gives the same answers as Rattle's interpreter, and is called from Python through [rust2](https://github.com/kixel-ai/rust2). The README shows the source, the printed MIR and the C side by side, and says what is proven and what is only tested.

"This is too painful to continue" is a valid result, if the README says why with evidence and the PR deletes m1.

## Plan

- **Toolchain.** Pin [anthropics/rattle](https://github.com/anthropics/rattle) to `3237c1496bb7566637d2bacf51c67d8c984d4e56`. `just toolchain` clones and builds it outside the repository, in a sandbox, and reuses a finished build. Its README says four to six hours on 12 cores with 32 GiB, on x86-64 Linux with AVX2. `just ci` never needs it.
- **Print the MIR first.** `rattle verdict --mir` writes the verified MIR in a packed internal format. Reuse Rattle's own reader (`compiler/mir`, `compiler/encoding`) in a small Rattle program that prints it as text, instead of reimplementing that format. Commit the printed MIR of three functions: a `width()` getter, a `route` that moves its argument on only one branch (so its drop needs a flag), and a byte sum over a slice.
- **Translate.** A Rust program reads that text and writes C. It covers what the byte sum needs: integers, locals, `load` and `store`, field and element places, `cond`, `switch`, `block`, `loop`, `exit`, `return` and direct calls. It refuses anything else by name. While Rattle builds, develop it against the MIR written by hand in `logic/contracts/tests/src/Queue/Mir`.
- **Mind C's own rules.** Rattle's proof says nothing about C's undefined behavior. Do wrapping arithmetic on unsigned types without integer promotion surprises, and load and store through `memcpy`, since MIR has no aliasing rules.
- **Check.** Run the C and Rattle's interpreter on the same seeded random and edge-case inputs, with the C also under ASan and UBSan. Commit the interpreter's answers so `just ci` reruns the comparison without the toolchain.
- **Python.** A Rust crate links the C behind a safe function that upholds the proven function's preconditions, and rust2 generates the Python binding.
- Out of scope: heap allocation, generics, threads, system calls and foreign calls.
