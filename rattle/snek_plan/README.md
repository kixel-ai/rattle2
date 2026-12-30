# The plan in Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| [`snek_plan`](#the-plan-in-rattle) calls it `proven` only if the plan is also a whole proof of the crates that it is given. So such a process read each of their files under `src/`, `specs/`, `lemmas/` and `proofs/` with the hash that the file has there, except `ForTests` proofs and files that only a library's own program has. Or two texts that it names have the same SHA-256 | **Proven** by Rattle, about its MIR, for any plan, [in detail](#the-plan-in-rattle) |
| It says that the interpreter answered only if the package was printed from the MIR of such a proof of the program, with the same hash. It calls a crate `tested` only if the report is of a run of an executable that a verdict of the claim made, above libraries with whole proofs | **Proven** by Rattle, about its MIR, for any plan ([`CoversAnswers` and `CoversTested`](specs/Plans.antt)). That the test harness's own steps are those of the fixed plan is only **tested** |
<!-- /proven -->

[`snek_plan`](.) checks a plan, and makes none. Given the crates of a claim, it builds [the steps of their proof](src/steps.rt) again, and says `proven` only if the ledger does and the plan has just those: the same commands, inputs, producers and outputs, with no checkout of Rattle's to see and no path twice. The executable of a program may be made at `-O3`, and with `--notes`, `--no-fallback` or both after that, in this order. Those only say or refuse what the compiler didn't optimize, and what is proven is about the MIR of another step. A library's claim also takes no crate that declares functions without a body, whose contracts nothing proves. A program's can, since its verdict refuses every axiom that it isn't told to take. Whoever made the plan needn't be trusted, so a mistake in what makes plans can't make it say `proven`. The Rust bootstrap alone lacks this check.

**What is proven** is [`nothing_is_stale`](lemmas/Current.antt). If it says `proven`, then for each file under `src/`, `specs/`, `lemmas/` and `proofs/` of the crates, except `ForTests` proofs and files that only a library's own program has, some process finished with status 0 that had that file with this hash, but for the ledger's one exception, two texts with the same SHA-256. Its command was that of the theorem or of the contracts, so an edited file, one that is missing from a step, or a trial never counts. A second theorem there, `nothing_else_is_read`, says that these steps read no other file of ours. Both rest on [what the steps of a proof are](specs/Plans.antt), which is a definition to read, and no theorem about Rattle.

| It trusts | For |
|---|---|
| Whoever reads the crates | Their files and hashes, what each uses, which files only its program has, and whether it declares a function without a body. [`snek_standing`](../snek_standing/README.md#the-standing-in-rattle) finds the last two in the files |
| Whoever names the logic | The names of the libraries that a proof may import, in their order |
| All that the ledger trusts, but for the plan | The same |

**What is only tested** is that `snek prove --tests` gives the library under test its `ForTests` proofs, and that those steps are the ones that `snek` runs. [Another test](../../parity/tests/plan/main.rs) spoils plans, crates and claims, and has `snek` make the plan again for the crates as they are then. The Rattle has to say what `snek` says, but `proven` only if the two plans are the same. An answer that isn't `proven` rests on the ledger alone, but for `conditional`, whose plan [`snek_standing`](../snek_standing/README.md#the-standing-in-rattle) checks. This found that the Rust called `specs/specs/It.antt` just `It.antt`, which no crate here has.
