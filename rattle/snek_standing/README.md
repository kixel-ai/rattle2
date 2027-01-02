# The standing in Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| [`snek_standing`](#the-standing-in-rattle) calls a crate `conditional` only if the plan is also a whole proof of the crates that it is given, with the foreign code that was asked for, and names what that takes as given. No record of an earlier run makes a crate `proven` or `conditional` | **Proven** by Rattle, about its MIR, for any plan and any record, [in detail](#the-standing-in-rattle) |
| Whether a crate declares functions without a body, and which files only its program has, it reads from their bytes. It misses no `extern`, not even one for Rattle's own functions, and marks no file that is outside of `src/` or that the library names | **Proven** by Rattle, about its MIR, for any bytes, [in detail](#the-standing-in-rattle) |
<!-- /proven -->

[`snek_standing`](.) says what is known of a crate: what a run shows, what of it may be `conditional` and on which axioms, and what the record of an earlier run adds. The Rust bootstrap uses [`ledger`](../../snek/src/ledger.rs) and [`explain`](../../snek/src/explain.rs).

**`conditional`** needs a plan that is a whole proof, as [`proven` does](../snek_plan/README.md#the-plan-in-rattle), of the crates and in the role that were asked for: a library, a program with foreign code of its own, a hosted program, or one added to an image. A hosted claim requires the library proofs, program interface, bodies, theorem and a MIR verdict. The verdict may take only contracts from crates that declare foreign functions. The claim names the list beside that verdict. When the last declaration is removed, the verdict writes only MIR and the claim stays conditional because the requested image remains unchecked. The list and image theorems below concern linked images. A plan that isn't is `Wrong`, which is never `unknown` or `stale`. For any plan and any history of runs:

| Theorem | If it says `conditional`, then |
|---|---|
| [`nothing_is_stale`](lemmas/Current.antt) | A process that finished read each file visible to its role in the crates' proofs as it is now, except `ForTests` proofs, and its command was that of a step of the proof. |
| `the_list_is_its` | The list of axioms that the claim names was written by the verdict of this program, which may take those of its foreign crates, or those that were asked for, and no others |
| `the_image_is_current` | The program's own image was linked by the script that was asked for, from each source as it is now |

Each has the ledger's one exception, two texts with the same SHA-256.

**Names of axioms** come from that list, once its hash is the one that the verdict wrote. [`every_axiom`](lemmas/Axioms.antt) says that the name on each line of the form that Rattle prints is among them. That Rattle prints this form is what we read in its lists, and nothing proves it.

**What a crate is** comes from the bytes of its files, and never from who planned it:

| Theorem | It says |
|---|---|
| [`none_declared`](lemmas/Foreign.antt) | A source declares no function without a body exactly if each `extern` in it, also one in a comment, only starts a longer word |
| [`root_kept`, `named_kept`](lemmas/Named.antt) | In a crate that is a library too, neither the library's root nor a source that a file of the library names, by `mod` or by the file's name, is ever marked as only the program's |
| `outside_kept` | Nor is a file outside of `src/` |
| `string_hides_nothing`, `line_is_cut` | A string without a `\` in it, such as `"https://.."`, starts no comment, and a `//` hides just the rest of its line |

**An `extern "Rattle"` counts too.** A library's proof takes the contract of each such function as given, and no body may be able to keep it. So `c_abi_raw`, which only declares some, is `conditional`, and so is each library above it. A program that has a body for each is `proven`: its verdict takes no axiom, and fails if a body is missing.

**With `[c.imports]`, such a program is `conditional` too**, as `c_abi_models` is: [the library that C gets](../c_abi/README.md#a-library-that-c-calls) calls C in the place of those bodies. Rattle's verdict on the MIR with them takes no axiom, and neither `snek_ledger` nor `snek_standing` knows of `[c]`. The Rust `snek` adds the condition, with the names of the functions, and `just mir` compares `imports.axioms` with their contracts.

A source is named if [the text says so outside of comments](lemmas/Named.antt), where [what a comment is](specs/Comments.antt) follows Rattle's own lexer: strings, raw strings and characters hide a `//`, and `/* */` nest. Both are definitions to read, and no theorem about that lexer or how Rattle finds modules. They take a clause for code too, so an odd `"` in an AnTT comment there can hide where a string starts. Too few marks are safe, as a file without one has to be in the proof, and with one too many the library doesn't compile.

**A record of an earlier run** is only words:

| Theorem | It says |
|---|---|
| [`never_makes_proven`, `never_makes_conditional`](lemmas/Records.antt) | If a crate is shown as either, then the plan of this run says so by itself, whatever the record has |
| `nothing_changed` | If no change is named, then the compiler, the command and every file are those of then, and none is gone |
| `none_is_left_out`, `each_is_one` | A new record has each step that the claim needs and whose inputs were there, and no other |

| It trusts | For |
|---|---|
| Whoever asks | The crates, their role and their foreign code, which it takes from what was asked for and never from the plan. That it hands over each file with its text, and passes on what `snek_standing` says of them |
| Whoever hashes the list of axioms | That the hash is that of this text |
| All that the plan's check trusts | The same |

**What is only tested** is that it says `conditional`, `stale` and each reason when it should. [A test](../../parity/tests/standing/main.rs) gives the same to both: every crate here in every mode that proves, random crates with foreign code whose plans, roles, claims and files are spoiled, several runs after another with damaged records, and damaged lists of axioms. It also compares what both say of the sources of every crate here, of 10,000 made-up crates, of `extern` before each byte, and of each start of up to five of the bytes that quotes and comments are made of. [Another](../../parity/tests/standing/liars.rs) has a planner that lies: it omits a file, says that only the program has it, swaps a hash, hides an `extern` from a library's claim, or puts a trial in place of a proof. Every step then passes, and the Rattle refuses each such plan. The first found that the Rust ended a line of such a list at `\r\n` too, which it no longer does. We planted 20 mistakes: 11 in the Rattle, 5 in it and its specification alike, and 4 in the Rust. The proof refused 12 of them, and the comparison saw the other 8. How a record is written to a file, and what `snek` prints of one, is still only in Rust.
