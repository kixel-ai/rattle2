# [S] Capture the next no-child snek prove --check stall trace

## Goal

Resolve the remaining no-child snek prove --check hang in [#780](https://github.com/kixel-ai/snek/issues/780) from one captured trace, after the crash-safe interpreter slots and stalled-step diagnostics in this PR make any recurrence actionable.

## Plan

- The exact 18-futex, one-anon_pipe_read, no-child wait state did not reproduce in bounded taskset -c 0 concurrent snek prove --check runs.
- This PR replaces the FIFO interpreter token pool with kernel-released flock slot files. A killed worker releases its slot immediately, and the shared descriptor is read with offset-independent read_at.
- This PR reports an in-flight step, elapsed time, runner PID, descendant worker PIDs, and Linux wait-channel summaries after a quiet interval. Reporting never cancels or retries a step.
- The next captured stall trace must identify the blocked lifecycle edge before #780 is closed.

## Waiting

- Maintainer: reproduce #780 with the new diagnostics and attach the emitted stall line plus the runner and worker /proc state. Verify that the trace names the step and wait state, then replace this quest with the root-cause fix.
  - Do it now (Recommended) - the remaining issue is an outside captured-run action, and this PR supplies the required evidence.
  - Skip - leaves #780 open without the trace needed to fix it.
  - Drop - loses ownership of the still-open hang.

## Closes

- [snek prove --check can hang with no child left to wait for](https://github.com/kixel-ai/snek/issues/780)

## Related

- [#763](https://github.com/kixel-ai/snek/pull/763) - whole-library checks only before a reusable step, also in snek/src/drive.rs and snek/src/runner.rs

## Hosts

- linux - captures /proc wait-channel diagnostics and tests the portable Unix flock slot handling
