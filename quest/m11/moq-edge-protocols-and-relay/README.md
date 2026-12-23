# Protocols at the edge, the relay, and codec parsers

## Goal

What is left of MoQ's logic that reads what strangers send, or that decides when a relay hands over and stops, is proven too.

## Plan

- Each part is its own quest, since they share no code and none waits for another.
- Libraries that others wrote, such as `str0m` and `serde_json`, stay as they are.
