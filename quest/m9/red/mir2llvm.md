# [S] Make the release-gating suite mir2llvm pass on main

## Goal

The release-gating `quest.toml` test `mir2llvm` passes again in `main`'s scheduled runs. Fix its cause and delete
this quest, or delete it to accept the failure with the decision recorded in that pull request. quest-land
filed it from a red scheduled run and adds each new failing unit or test here; a later green run deletes nothing.

## Plan

Failing units and tests:

- `mir2llvm`

Failed scheduled runs:

- [x86-64 nightly run 53278454581 attempt 1](https://github.com/kixel-ai/snek/actions/runs/53278454581) at `244fd7f7ee60971344239fd4deb2c5d27253f028`: [x86-64](https://github.com/kixel-ai/snek/actions/runs/53278454581/job/164995396837)
