# [M] Prove the route layer's other prefix lookups, and each step of its router

## Goal

[The route layer](/README.md#routes) is ported and compared with `kixel-net`. Two things that are only tested become proven in Rattle:

- `within_set`, `within_any`, `below_except` and `reshaped` of [`prefix.rt`](/rattle/kixel_route/src/prefix.rt) find what a scan of the whole map does, as `below`, `below_set` and `has_below` do.
- Each step of [`kixel_relay`](/rattle/kixel_relay)'s router is the rule's: `usable` is `arrive`, `reselect` takes the least of those by `order`, and `offer_for` is `own` or `onward`. No route that it heard, uses or sent leads through itself or crosses more than 32 nodes.

These stay tested, as in moq: that the router's 15 or so indexes agree with each other, and that restating claims ends before its limit of turns (`Router::is_settled`).

## Plan

- `within_set` follows from `below_set`, and needs nothing below.
- `Path` says nothing of its text, since `floor` (`a/`) and `ceiling` (`a0`) are no valid paths. But `heads` skips an escaped `/`, and `specs.within` doesn't, so they agree only on valid paths. Have `floor` and `ceiling` return a `String`, which a map can be asked by, and make `IsPath` an invariant of `Path`. Then say what `heads` and `ceiling` return.
- `below_except` must also be shown to reach the end of its range within `map.len() + 1` turns.
- `Router::hear` already asks for a route that doesn't cross this relay. Extend that to an invariant of the router.
- Move the bugs of [`moq_route/bugs.py`](/rattle/moq_route/bugs.py) that a new contract refuses from `UNSEEN` to `BUGS`, and plant one for each new contract.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
