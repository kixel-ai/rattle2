# [M] Show a debugger the lines of what mir2llvm builds

## Goal

A debugger and a crash report show the functions, the lines of the `.rt` source and the names of parameters in what `mir2llvm` writes, on each platform that moq ships to.

[The libraries for each platform, and their runs](/README.md#every-platform), are there already.

## Plan

- **Lines:** Rattle keeps none in MIR, so take them from [the marks](/rattle/lines) that `just rs-inspect` uses. Write LLVM's `!DISubprogram`, `!DILocation` and `!DILocalVariable`, for DWARF, and CodeView on Windows.
- **What it costs:** say what an unoptimized build pays. `rustc` spends 40% of its instructions there on `moq_wire`.
- **Where a library loses it:** `Library::build` keeps one module, so check that `llvm-link` and `internalize,globaldce` keep the marks. Then `ld64.lld` leaves DWARF in the object, from which `dsymutil` makes a `.dSYM`, and `lld-link` writes a `.pdb` only with `/debug`. A `.pdb` and a path in DWARF may differ between two hosts, and today the same input gives the same library on each.
- **Unwinding:** no function has `uwtable`, so no backtrace goes through ours where the platform needs a table for that: x86-64 Linux, Android, and Windows, whose own exceptions need it too. Say what the tables add to a library.
- **Thread-locals** work on Linux and Apple. On Windows (`_tls_index`) and Android before 10 (`__emutls_get_address`) they need what the platform's own compiler brings, and the library is refused by that name.
- **Checks:** have `lldb` or `llvm-symbolizer` give the line of an address in a function of `spike`, on Linux, macOS, Android and Windows, and see a planted wrong line fail. [`just platforms`](/README.md#every-platform) sends programs to each.

## Hosts

- macos - `mini`, for macOS, iOS and Android. Windows over SSH on `windows`, and Linux on `desktop` and `azure-arm`
