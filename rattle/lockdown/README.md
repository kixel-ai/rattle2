# Locked down

<!-- proven: native_relay -->
| Claim | How we know |
|---|---|
| A worker of `native_relay` must complete all four [`lockdown`](#locked-down) calls in order before it reads peer data | **Proven** by Rattle about the MIR under its Linux and x86-64 models |
| Linux refuses files, TCP connections and ports to a thread that [`lockdown`](#locked-down) locked down, but not UDP | **Tested** on Linux 6.18, [in detail](#locked-down) |
<!-- /proven -->

[`lockdown`](.) is one function without foreign code, `lock_down`, for any thread that has all it needs open. It takes four system calls: no new privileges, no capabilities, and a Landlock domain that has every right of Linux 6.12 and no rule, so that all of those are denied.

| Claim | How we know |
|---|---|
| A worker of `native_relay` makes these four calls first, with exactly these arguments, each only after the one before it worked. Unless all four did, `relay::run` makes no other call, and `main` then says why and ends the program. So it reads no byte of a peer before that | **Proven** by Rattle, in the theorems of `lockdown` and of `native_relay`'s crate, given Rattle's models of Linux and x86-64 |
| The proof notices a mistake | **Tested** by hand, which no recipe repeats. Rattle refused the relay with the call after its loop, with it after one read, with its answer ignored, and with one more kind of call. It refused `lock_down` with an answer ignored, twice, and with one right left out |
| Linux does what these calls ask | **Assumed.** Rattle's model says what is called and returned, and not what Landlock then refuses |
| Afterwards the thread, and one that it starts, can't open a file, or connect or bind a TCP socket. What was open still works, and all capabilities are gone | **Tested** by `just lockdown` on Linux 6.18, with a file and ports that worked just before |
| All threads of the relay have `no_new_privs` and no capability | **Tested** by `just native-relay` |

- **It leaves some rights.** A thread that is taken over can still send UDP anywhere, which the test shows too. By Linux's documentation it can also connect to a Unix socket by its path, and change a file's mode, owner and times, as far as its user may. Only its list of calls, which Rattle proves for the code as it is, says that it does none of that.
- **It wants Linux 6.12.** An older one refuses these rules. Then `lock_down` returns false and the relay ends, instead of going on with some of its rights.
- **It is for one thread,** and leaves one descriptor open in each. The main one locks itself down before it starts the workers, which no contract says. Each worker does it again, so that its own proof depends on nobody else.
- **The test can't show that `no_new_privs` changes,** as our sandbox had already set it.
- **It costs nothing for each frame** that we could measure: 4.23 µs of CPU time, 4.10 to 4.50, against 4.57, 4.26 to 5.27, before it with 1 worker, and 4.67, 4.48 to 5.16, against 4.61, 4.40 to 5.69, with 4. That is six runs of each on a shared cloud machine, which has no counter for instructions.
