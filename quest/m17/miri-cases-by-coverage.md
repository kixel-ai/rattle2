# [S] Give Miri the fewest recorded cases that reach the same code

## Goal

The slow Miri tests with one thread run a set of recorded cases that a script chose by the code they reach. Miri sees every region that it sees today, in less CPU time.

Not in scope: tests with threads or random schedules, where the same code in another order can be another bug.

## Plan

- Most tests take every n-th or each short case under `cfg!(miri)`. Write a script that runs each case natively with `-Cinstrument-coverage`, once with vector registers and once without, and picks a set greedily: the case that adds the most regions for its length comes next, until no case adds one.
- The chosen cases are a file in Git, by hash or index of the case, which the test reads under Miri. A recorded file that changed makes that list stale, and then the test fails and names the script.
- Start with the slowest that have one thread, by a new run of Miri: at last count `real_crates_agree`, `kongest_cases` and `the_largest_coefficients_match_kodecs`. Stop where a test's own start costs more than its cases.
- **Check** that no region is lost against today's choice, and that Miri still fails on a bad read that is planted in a region which only one case reaches.
- Report CPU seconds and regions for each test, before and after. For two tests this took [325 s to 9 s and 251 s to 42 s](https://github.com/kixel-ai/rattle2/issues/159), and lost none.

## Required

- [snek test](/quest/m7/snek-test.md) - replaces the runner of these tests

## Closes

- [Choose Miri's cases by the code they reach](https://github.com/kixel-ai/rattle2/issues/159)

## Hosts

- linux - Miri runs these tests as x86-64 Linux
- x86_64
