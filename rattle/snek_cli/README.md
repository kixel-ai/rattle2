# Native argument parsing

<!-- proven -->
| Claim | How we know |
|---|---|
| The `snek_cli` library is memory safe, cannot panic and makes no system calls. Allocation can abort on exhaustion. | **Proven** by Rattle for 64-bit MIR with the [panic ban](src/lib.rt) and [allocation-only effects](specs/Allows.antt). [Guarantee](proofs/Guarantee.antt) locks the allowance list and the parser’s panic ban. |
| Argument handling, error categories and deterministic help | **Tested** by [native tests](src/test.rt), [generated Rust tests](../../generated/snek_cli/tests/differential.rs) and [recorded interpreter answers](mir/cases.txt). |
<!-- /proven -->

Declare a [Cli](src/spec.rt) with global arguments and commands in help order. The empty path is the root. Use a space between levels of a command path. Options declared on a parent stay active on its children. [parse](src/parse.rt) accepts argv without the executable name and a slice of environment pairs. It returns typed values or an error with the relevant argument and related name. Help and the root version flag return display text for the caller to print. Subcommands can declare their own `--version` argument.

Declare a switch, text, nonempty text, a choice list or a bounded unsigned integer with `Arg::new`. Set `repeat` to accumulate occurrences, `multiple` to accept several words per option and `comma` to split each word. Positionals consume words in declaration order. A `last` positional takes only the words after `--`, even when a variadic positional precedes it.

Explicit values take precedence over environment values. Both participate in rules. Defaults fill in missing results after checking rules. Arguments with the same group are mutually exclusive. Requirements, conflicts and `required_unless` can name arguments or groups.

The [test declaration](src/fixture.rt) exercises the patterns used by the Rust driver. It is compiled only into the test program and native tests. The shipped Rust CLI still uses clap.
