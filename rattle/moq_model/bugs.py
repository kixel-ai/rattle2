"""Bugs for the crates below `moq_model`, which `rattle/bugs.py` plants. The recorded scripts don't reach the DEFLATE checks,
don't fill an account up, and don't read a frame that was shed."""

# How many recorded scripts the interpreter takes. It doesn't get through more of them.
CASES = {it: 20 for it in ("hashed", "sorted", "delivered", "skips", "record", "expiry", "pace", "waking")}

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal or
# the proof of ours that fails), and whose recorded inputs show it, if any do.
BUGS = {
    "moq_data": [
        # Links the wrong node back to a new front.
        ("chain.rt", "set_prev(nodes, old.front, Some(node));", "set_prev(nodes, old.back, Some(node));",
         "chain-link_front", "proofs/Chains.antt", "hashed"),
        # Uses a node again that has an entry.
        ("chain.rt", "self.free.push(node);", "self.free.push(0);", "chain-impl-Chain-T-take", "proofs/Chains.antt", "hashed"),
        # Gives every key the same node.
        ("ordered.rt", "self.index.insert(key, node);", "self.index.insert(key, 0);", "ordered-impl-Ordered-place", "proofs/Ordereds.antt", "hashed"),
        # Hands a key out twice.
        ("slots.rt", "self.next += 1;", "self.next += 0;", "slots-impl-Slots-insert", "proofs/Slots.antt", "sorted"),
        # Refuses frames that zlib can make.
        ("flate.rt", "len.saturating_add(len >> 3)", "len.saturating_add(len >> 4)", "flate-bound", "returns-clause-is", "pace"),
        # Takes the word of the codec for how much it wrote.
        ("flate.rt", "        if did.produced > room {\n            return Err(Refused::WrongSize);\n        }\n", "",
         "flate-impl-Output-advance", "invariant_of-self-2", None),
        # Leaves a byte of the flush.
        ("flate.rt", "let len = frame.len() - SYNC_FLUSH_TAIL.len();", "let len = frame.len() - SYNC_FLUSH_TAIL.len() + 1;",
         "flate-strip", "proofs/Flates.antt", None),
    ],
    "moq_record": [
        # Takes more than there is left.
        ("account.rt", "if bytes > self.max - self.used {", "if bytes > self.max {",
         "account-impl-Account-charge", "invariant_of-self", None),
        # Gives back more than was taken.
        ("account.rt", "self.used.saturating_sub(bytes)", "self.used.wrapping_sub(bytes)",
         "account-impl-Account-release", "invariant_of-self", None),
        # Drains nothing from an empty target.
        ("account.rt", "target.max(1) as u128", "target as u128", "account-accrue", "nonzero_div-debt", None),
        # Hands a group out twice.
        ("delivered.rt", "if key == u64::MAX || self.contains(key) {", "if key == u64::MAX {",
         "delivered-impl-Delivered-insert", "returns-clause-once", "delivered"),
        # Never hands out the group at the floor.
        ("delivered.rt", "self.runs.insert(&(0..floor));", "self.runs.insert(&(0..floor.saturating_add(1)));",
         "delivered-impl-Delivered-forget_below", "returns", "delivered"),
    ],
    "moq_pace": [
        # Believes a reader that is ahead of the writer.
        ("pace.rt", "let end = end.min(self.written);\n        if self.read", "if self.read",
         "pace-impl-Pace-W-took", "invariant_of-self", None),
        # Overflows with a frame that is as large as it can say.
        ("pace.rt", "let lead = self.written.saturating_add(partial) - self.read;", "let lead = self.written + partial - self.read;",
         "pace-impl-Pace-W-room", "overflow_add-lead", None),
        # Takes a frame back that was shed.
        ("pace.rt", "self.front = self.front.max(end);", "self.front = end;", "pace-impl-Pace-W-shed", "returns", None),
        # Buffers as much as a transport wants.
        ("pace.rt", "let stream = receive.stream.min(AHEAD);", "let stream = receive.stream;", "pace-window", "returns", "pace"),
    ],
}

# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Puts an entry that moves always at the back.
    ("moq_data", "ordered.rt", "self.chain.move_to(node, front);", "self.chain.move_to(node, false);", "hashed"),
    # Looks at one entry only for each that comes, so closed ones pile up.
    ("moq_data", "weak_cache.rt", "const GC_PROBE: usize = 2;", "const GC_PROBE: usize = 1;", "hashed"),
    # Parks a read again that was woken.
    ("moq_data", "wake.rt", "parked == read && !idle.woken && idle.task == task", "parked == read && idle.task == task", "waking"),
    # Never puts a key in line again.
    ("moq_data", "wake.rt", "        self.queued = false;", "        self.queued = true;", "waking"),
    # Lets another answer take the place of the first.
    ("moq_data", "wake.rt", "if self.answer.is_none() {\n            self.answer = Some(answer);", "if true {\n            self.answer = Some(answer);", "waking"),
    # Keeps the waiters that left.
    ("moq_data", "waiters.rt", "if self.waiting.len() >= self.sweep {", "if self.waiting.len() > usize::MAX / 2 {", "expiry"),
    # Takes a report back under the budget that it was judged by.
    ("moq_record", "record.rt", "\n                        if now > judged {", "\n                        if now >= judged {", "record"),
    # Offers a group again under the same budget.
    ("moq_record", "skipped.rt", "Some(judged) => *judged < budget,", "Some(judged) => *judged <= budget,", "skips"),
    # Keeps the old runs, and not the new ones, once the account is full.
    ("moq_record", "skips.rt", "self.shed(RUN_OVERHEAD, floor, account);", "self.shed(0, floor, account);", "skips"),
    # Bills too little for a run.
    ("moq_record", "skips.rt", "const RUN_OVERHEAD: u64 = 112;", "const RUN_OVERHEAD: u64 = 96;", "skips"),
    # Reports a read of what the group shed.
    ("moq_pace", "pace.rt", "let took = self.reports && end > self.front;", "let took = self.reports;", "pace"),
    # Doesn't wake a read of the last group that came.
    ("moq_pace", "expiry.rt", "first, last, true, &mut woken", "first, last, false, &mut woken", "expiry"),
]
