# A small checkout for `scripts/quest_paths_test.py`

It has one of each thing that `scripts/quest_paths.py` follows: packages of Cargo with features, crates of Rattle with glue, libraries,
scripts that run scripts, includes, imports, shells of a flake, and what `snek` bundles. Nothing builds or runs any of it. The test copies
it to a temporary folder first, so no file outside of this folder can decide a result.

After an edit here, run `python3 scripts/quest_paths_test.py --write`, which writes the lists of its `quest.toml`.
