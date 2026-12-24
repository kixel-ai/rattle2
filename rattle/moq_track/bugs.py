"""Bugs for `track_parts` and `moq_track`, which `rattle/bugs.py` plants. `engine` are our own scripts, where the interpreter's
answers without the bug are what is expected, and `cache` those that moq-net's cache answered."""

# How many scripts the interpreter takes.
CASES = {"engine": 40, "cache": 40}

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal or
# the proof of ours that fails), and whose recorded inputs show it, if any do.
BUGS = {
    "track_parts": [
        # Writes a chunk, and strands whoever waits for it.
        ("group.rt", "        self.wake(woken);\n        let end = self.end;", "        let end = self.end;",
         "group-impl-Group-write", "invariant_of-self", "engine"),
        # Ends a group, and strands whoever waits for more of it.
        ("group.rt", "        self.wake(woken);\n        self.grows = false;", "        self.grows = false;",
         "group-impl-Group-finish", "invariant_of-self", "engine"),
        # Lands the next group, and strands the readers at the track's end.
        ("tail.rt", "        settle_all(&mut self.waiters, woken);\n        self.next = self.next.max(next);", "        self.next = self.next.max(next);",
         "tail-impl-Tail-land", "invariant_of-self", "engine"),
        # Parks a reader for a group that is already here.
        ("tail.rt", "if !self.grows || key < self.next {", "if !self.grows {", "tail-impl-Tail-park", "invariant_of-self", None),
        # Shows a late group, and leaves its gap with the readers that wait for it.
        ("timeline.rt", "            self.close_gaps(key, key, woken);\n", "", "timeline-impl-Timeline-land", "invariant_of-self", "engine"),
        # Drops bytes that stay on the group's count.
        ("group.rt", "        self.bytes -= bytes;\n        let Chunk { piece, last: _ } = chunk;", "        let Chunk { piece, last: _ } = chunk;",
         "group-impl-Group-pop", "invariant_of-self-2", "cache"),
        # Puts a value where a table that was cut and grew again has another.
        ("table.rt", "                if place.is_none() {", "                if place.is_none() || true {",
         "table-impl-Table-T-insert", "unreachable!abort-allowed", None),
        # Gives a bill back, and not what it held: the budget leaks.
        ("ledger.rt", "        self.used = rest + new.bytes;", "        self.used = self.used.max(rest + new.bytes);",
         "ledger-impl-Ledger-change", "invariant_of-self", "cache"),
    ],
}

# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Evicts what somebody pinned.
    ("moq_track", "policy.rt", "                    || it.pins > 0\n", "", "cache"),
    # Doesn't note when a reader gives up on a group, so that no `advance` wakes it.
    ("moq_track", "read.rt", "                if until != u64::MAX {\n                    let track = it.track;\n                    self.wait_until(track, until);\n                }\n", "", "engine"),
    # Leaves a reader's token where it was when the reader comes back with another waker.
    ("moq_track", "read.rt", "            if is_parked || matches!(parked.place, Place::Gap(_)) {", "            if matches!(parked.place, Place::Gap(_)) {", "engine"),
    # Leaves a new live edge on the account of the groups that eviction can take.
    ("moq_track", "engine.rt", "            cached.is_edge = true;\n        }\n        self.refresh(id);\n", "            cached.is_edge = true;\n        }\n", "engine"),
    # Says that a group is whole though its publisher cut it short.
    ("moq_track", "read.rt", "if is_cut { Step::Cut(key) } else { Step::Finished(key) }", "if is_cut { Step::Finished(key) } else { Step::Finished(key) }", "engine"),
]

# What Rattle says of a linear value that nobody has any more.
LOST = "a value that can't be dropped is lost here"

# One at a time: a crate, a file, what to replace, by what, what Rattle has to say, and whose inputs show it if it can run.
ALONE = [
    # Goes beyond the budget.
    ("track_parts", "ledger.rt", "if new.bytes > self.max - rest {", "if new.bytes > self.max {", "within = (omega (known.if-bytes-max.is", None),
    # Counts an entry for another account than the session's.
    ("track_parts", "ledger.rt", "give(sums, new.tab, new.bytes);", "give(sums, new.class, new.bytes);", "where one has `known.args.new.tab` (expected) and the other has `known.args.new.class`", "cache"),
    # Takes a waiter out of its list, and tells nobody.
    ("track_parts", "tail.rt", "            waiters.swap_remove(at).settle(woken);\n", "            waiters.swap_remove(at);\n", LOST, None),
    # Drops a gap with whoever waits in it.
    ("track_parts", "timeline.rt", "                gap.close(woken);\n                continue;", "                continue;", LOST, None),
    # Lets a reader wait where nobody will wake it.
    ("moq_track", "read.rt", "                let Some(ticket) = track.line.park(key, reader.slot(), waker) else { return Step::End };\n", "                let ticket = Ticket { epoch: 0 };\n", "`Ticket` has no visible field `epoch`", None),
    # Drops a group's front, and bills it as before.
    ("moq_track", "policy.rt", "        unbilled.bill(&mut self.ledger, &cached.content, cached.content_entry());\n", "", LOST, None),
    # Bills it for what it cost before.
    ("moq_track", "sessions.rt", "                unbilled.bill(&mut self.ledger, &cached.content, cached.content_entry());\n", "                let entry = track_parts::ledger::Entry { bytes: 0, ..cached.content_entry() };\n                unbilled.bill(&mut self.ledger, &cached.content, entry);\n", "`sessions-impl-Engine-shed_taken` has goals", None),
    # Drops a track, and leaves its gaps on the bill.
    ("moq_track", "engine.rt", "        self.ledger.close(gaps_bill);\n        self.ledger.close(lost_bill);\n", "        self.ledger.close(lost_bill);\n", LOST, None),
    # Drops a group that left the table, with its readers and its bills.
    ("moq_track", "engine.rt", "        if let Some(cached) = self.groups.take(id) {\n            passed = cached.passed;\n            self.end_group(cached);\n        }\n", "        self.groups.take(id);\n", LOST, None),
]
