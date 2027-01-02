# The runner in Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| `snek_runner` has no undefined behavior | **Proven** by Rattle, about its MIR, given [six native image axioms](snek_runner.verdict.axioms) about its C and the corresponding [hosted assumptions](imports.axioms) |
| The hosted runner links the six imports in [`imports.axioms`](imports.axioms) | **Tested** with [the hosted manifest](snek.toml) and `process.c`. The MIR proof assumes their contracts. |
| On x86-64 Linux [`snek_runner`](#the-runner-in-rattle) decides by default. It agrees with the Rust bootstrap on every crate here and rejects the invalid plans in [the tests](../../snek/src/runner/test.rs). On ARM64 Linux the Rust decides. `mir2llvm`'s build of the runner agrees with it there on `snek status` of each crate without foreign code, and rejects the same plans. It refuses the two with foreign code, whose verdicts take x86-64 Linux | **Tested**, [in detail](#the-runner-in-rattle) |
<!-- /proven -->

On x86-64 Linux [`snek_runner`](.) decides with [the six crates](../snek_ledger/README.md#the-ledger-in-rattle) by default. Run `snek toolchain` once at setup and again when `snek` asks. The Rust bootstrap asks Rattle to prove the bundled runner and links it in a private checkout, even in a repository with no scripts of its own. The executable lives under `~/.cache/snek/runners/`, keyed by the sources, scripts, plan, staged runner protocol and toolchain pins. A missing or damaged runner stops the command. Use `--unsafe-rust-runner` to bootstrap explicitly. On x86-64 Linux this mode marks results unverified, stores receipts separately and refuses `--write` and `--upload`. Use `--runner PATH` to try a local build, whose receipts are separate too. With it, `--write` and `--upload` need the installed runner's digest. No environment variable picks a runner. The runner prints a [hosted](../../docs/proving.md#executable-backends) program, but can't build one. It proves such a program first, and then the Rust drives the build, taking just the proofs that the runner did in that run. For `--hosted --tests` the Rust proves the harness itself, which shows only that it is `tested (mir2llvm)`. It stores what it runs under keys that the runner never looks up.

Installed runners expire after `--cache-days` without use. They sit outside the step cache’s size limit, so `snek cache prune --cache-gb 0` leaves a recently used runner available. A live run pins its runner and setup lock.

**Editing the runner, one of the six crates or `sha256`.** While proofs are open, use `rattle/snek.sh toolchain --unsafe-rust-runner` and `rattle/snek.sh check --unsafe-rust-runner snek_plan --only NAME`. Then run `just toolchain`.

The Rust `snek` still reads each `snek.toml`, plans the steps, keeps the files of the cache and prints. It gives its plan to the runner, which believes none of it. The runner hashes the unpacked standard library in [16 threads](src/library.rt) before the first step whose command isn't a trial's, whatever the plan calls it, and before anything else with `--no-cache`, `--write` or `--upload`. It refuses any that differs from `snek.toml`'s `manifest`. A run with no such step takes the word of the Rust, which compares [the stamp of each file](../../docs/proving.md#how-fast-a-crate-is). It reads and hashes the crates, finds in their bytes which declare foreign code, and checks each input of a step before the step reads it. Proof commands are staged in a fresh directory and execute `stdlib/rattle` directly with a cleared environment. Print, interpreter, test and image commands use the separately hashed Rust worker. The runner hashes what comes out, writes and reads the receipts, and settles each claim. If the plan claims what its steps can't show, both exit with 2. Rust replays the steps and stops on a different key or standing. The runner also decides why steps ran in `prove` and `check`. A later `explain` prints those recorded reasons, even if the files have changed since.

**What is proven** is all that [the plan's check](../snek_plan/README.md#the-plan-in-rattle), [the schedule](../snek_schedule/README.md#the-schedule-in-rattle) and [the standing](../snek_standing/README.md#the-standing-in-rattle) say of their arguments, and that the runner's own code has no undefined behavior. Its verdict is `conditional` on [six axioms](snek_runner.verdict.axioms) about [its C](process.c), which stages, starts, tears down and waits for processes.

**What is only tested** is all that lies between those crates and the machine: that the runner hands them the files as they are and says what they answer, its sandbox, its receipts and that C.

| [`test_runner.sh`](../test_runner.sh) and [`test_runner_regressions.sh`](../test_runner_regressions.sh) | Has |
|---|---|
| [A planner that lies](../../snek/src/runner/test.rs) about crates that Rattle proves | It omits a file, says that only the program has it, swaps a hash, hides an `extern`, passes a trial off as a proof, or plans before an edit. The runner says `Wrong` each time, or that the step failed. An undeclared foreign image script ends the run before any step, and so do the files of a step that the runner never asked about |
| `snek status --json` of every crate here | The same bytes from both |
| [The C](process_test.c) | Each part of the six axioms that one process can try, including the `__step` stdin handoff, read-only staging, descendant teardown and process-group behavior, with AddressSanitizer |
| [A damaged library](../test_library.sh) whose file stamps still match | A trial and a proof with nothing to do pass, as they don't read it. A `check` or `prove` with a step that others may reuse, `--no-cache`, `--write`, `upload`, `toolchain` and `cache verify` each refuse it, and leave no receipt |

`just test-runner` also runs all of [`test.sh`](../test.sh) and [`test_external.sh`](../test_external.sh) with it.

| It trusts | For |
|---|---|
| Whoever asks | Which crates a claim is about, where they are, what each uses, and the `[foreign]` of a program. It takes these from the Rust, which reads them in each `snek.toml` |
| The Rust `snek` | That it prints what the runner said, and [adds the condition of `[c.imports]`](../snek_standing/README.md#the-standing-in-rattle) |
| The host | the pinned compiler and standard library, `git`, and the direct Rust worker for non-proof commands. Staging catches relative leaks and keeps shared files read-only. It does not provide OS mount-namespace or network isolation against deliberate absolute access |
| The cache | That a receipt there is of a step that ran. A hash finds damage, not a lie |

**Checking the compiler.** Every proof reads all 112 MB. Setup saves seven intermediate SHA-256 states at block boundaries. [Eight workers](src/compiler.rt) hash adjacent parts in parallel, starting with the standard initial state. Each must reach the next worker's starting state and the last must reach the pinned digest. The states can be wrong only at the cost of refusing a run. Rattle proves the MIR of the [compression function](../sha256/README.md). Splitting the input, reading the file and checking the chain together are **tested**.

**An unchanged `status`** can reuse the last native answer in this checkout. It uses file stamps for the compiler and cached objects, as it runs no step. It checks the plan, crates, toolchain and runner, looks up every receipt again, including misses, and compares the outputs and earlier records with those of that answer. A change asks the runner again. Rust still replays each key and checks every standing. No proof takes this shortcut.
