# The ledger in Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| [`snek_ledger`](#the-ledger-in-rattle) calls a crate `proven` only if a process finished on exactly the inputs of each step that this needs, and none was a trial. Or two texts that it names have the same SHA-256 | **Proven** by Rattle, about its MIR, for any history of runs, [in detail](#the-ledger-in-rattle) |
<!-- /proven -->

[`snek_ledger`](.) is the part of `snek` that says `proven`, in Rattle, and [`snek_key`](../snek_key) makes the keys under which results are kept. **The Rust `snek` still decides everything.** The native one [takes over](../../quest/m12/snek-native-rattle.md) what a verdict rests on.

**Six crates are all of that kernel:** `snek_key`, `snek_ledger`, [`snek_plan`](../snek_plan/README.md#the-plan-in-rattle), [`snek_schedule`](../snek_schedule/README.md#the-schedule-in-rattle), [`snek_builds`](../snek_builds), which has the commands of the steps that prove nothing, and [`snek_standing`](../snek_standing/README.md#the-standing-in-rattle), which uses the other five. What reads each `snek.toml`, makes the plan and shows open goals stays in Rust, and needn't be trusted for `proven` or `conditional`: a wrong plan shows nothing. So a new key in `snek.toml` changes no proof.

**What is proven** is [`a_verdict_finished`](lemmas/Verdicts.antt). If the ledger answers `proven`, then for each step that the crate needs, some process finished with status 0 that had this step's compiler, standard library, sandbox, command and files. Its command was one of Rattle's that prove, without `--trial`. What it read was ours, or written by another such process, [and so on](specs/Runs.antt) down to our own files. If a run had other inputs, then its text and the step's have the same SHA-256, and the theorem names both.

| It trusts | For |
|---|---|
| Whoever reports a run, and the cache | That a process with these inputs did finish with status 0, and wrote these files |
| Whoever hashes the files | The theorem is about their hashes |
| [The plan](../../snek/src/plan.rs) | Which steps a crate needs, and which files each reads. [`snek_plan`](../snek_plan/README.md#the-plan-in-rattle) checks that |
| Rattle | What its own verdict is worth |

**What is only tested** is that it says `proven` when it should: one that always said `unknown` would pass the proof. [One test](../../parity/tests/ledger/main.rs) gives the same random histories to the Rust and to [what `snek rs` makes of the Rattle](../../generated/snek_ledger), with steps that fail, finish out of turn, or were spoiled, such as by `--trial`. Every answer has to be the same. This found that the Rust said `conditional` of a foreign step that starts from a folder in no key, which it now refuses.
