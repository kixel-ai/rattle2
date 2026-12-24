"""Bugs for the crates below `kuic_recovery`, which `rattle/bugs.py` plants. Every answer is one that moq's own `kuic` gave."""

SCRIPTS = "number sent lost queue key clock frequency mtu path bandwidth map"

# The scripts of each column of `moq.txt`.
COLUMNS = [f"script::{name}" for name in SCRIPTS.split()] + ["own::own"]

BUGS = {
    "kuic_numbers": [
        # The window is off by one, so its oldest number counts as one that came.
        ("dedup.rt", "if back == 0 || back > WINDOW {", "if back == 0 || back >= WINDOW {", "dedup-impl-Dedup-insert", "returns", "own::own"),
        ("dedup.rt", "if smallest < upper {", "if smallest <= upper {", "dedup-impl-Dedup-smallest_missing", "returns", "own::own"),
        # Gives a number twice.
        ("filter.rt", "        self.next += 1;\n        Some(number)", "        Some(number)", "filter-impl-SentNumbers-take", "returns-clause-takes", "script::number"),
        ("filter.rt", "if number == self.next { number + 1 } else { number }", "number", "filter-impl-PacketNumberFilter-peek", "returns", "script::number"),
        ("filter.rt", "first <= it && it <= last", "first <= it && it < last", "filter-impl-PacketNumberFilter-is_skipped", "returns", "script::number"),
        # Keeps a range too many for the smallest packet.
        ("acks.rt", "while self.ranges.len() > MAX_BLOCKS {", "while self.ranges.len() > MAX_BLOCKS + 1 {", "acks-impl-PendingAcks-insert", "invariant_of-self", None),
        ("acks.rt", "self.ranges.remove(0..max + 1);", "self.ranges.remove(0..max);", "acks-impl-PendingAcks-subtract_below", "returns", "script::number"),
        # Follows a clock that goes back.
        ("arrivals.rt", "let at = if at.to_nanos() < self.latest.to_nanos() { self.latest } else { at };\n", "", "arrivals-impl-Arrivals-received", "trim-init", None),
    ],
    "kuic_sent": [
        # Counts what is lost or acknowledged twice.
        ("flight.rt", "            self.bytes -= packet.size as u128;\n", "            self.bytes -= packet.size as u128;\n            self.bytes -= packet.size as u128;\n",
         "flight-impl-Flight-remove", "returns", "script::path"),
        # Leaves it on the count of the address before.
        ("flight.rt", "        previous.remove(packet);\n", "", "flight-uncount", "returns-clause-before", "script::path"),
        # Counts a packet twice that is sent.
        ("flight.rt", "        self.current.bytes += packet.size as u128;\n", "        self.current.bytes += 2 * packet.size as u128;\n",
         "flight-impl-Outstanding-sent", "invariant_of-self", "script::path"),
        # Drops the packets of a space whose bytes stay in flight.
        ("flight.rt", "        self.discard(SpaceId::Handshake);\n", "", "flight-impl-Outstanding-end_handshake", "invariant_of-self", None),
        # Counts packets to the address before at the new one.
        ("flight.rt", "self.latest.checked_add(1)?", "self.latest.checked_add(0)?", "flight-impl-Outstanding-migrate", "invariant_of-self", "script::path"),
        # Says that packets are in flight for ever.
        ("sent.rt", "            self.in_flight -= 1;\n", "", "sent-impl-SentPackets-remove", "invariant_of-self-2", "script::sent"),
        ("sent.rt", "        if number >= high {", "        if number > high {", "sent-impl-SentPackets-pop", "returns", "script::sent"),
        # Forgets no packet that only acknowledges, so a silent peer makes them grow without end.
        ("sent.rt", "if self.ack_only.len() >= MAX_ACK_ONLY {", "if self.ack_only.len() > MAX_ACK_ONLY {", "sent-impl-SentPackets-note_ack_only", "invariant_of-self", "own::own"),
        # Fills a slot of which the mask doesn't know.
        ("chunk.rt", "        self.mask |= 1 << at;\n", "", "chunk-impl-Chunk-push", "invariant_of-self", "script::sent"),
        # Empties one that the mask still has.
        ("chunk.rt", "        self.mask &= !(1 << at);\n", "", "chunk-impl-Chunk-take", "invariant_of-self", "script::sent"),
        ("chunk.rt", "if at >= self.slots.capacity() {", "if at > self.slots.capacity() {", "chunk-impl-Chunk-reserve", "returns-clause-room", "script::sent"),
        # Leaks the values that are left, which AddressSanitizer sees in the Rust, and no answer shows.
        ("chunks.rt", "'values: while self.pop().is_some() {}", "'values: while self.pop().is_some() { break; }", "chunks-impl-Chunks-clear", "returns", None),
    ],
    "kuic_timing": [
        # Sets no timer again that was set once.
        ("timer.rt", "        self.deadlines[index] = to;\n", "        if self.deadlines[index].is_none() {\n            self.deadlines[index] = to;\n        }\n",
         "timer-impl-Table-N-put", "returns", "script::clock"),
        ("timer.rt", "if b.to_nanos() < a.to_nanos() { b } else { a }", "if a.to_nanos() < b.to_nanos() { b } else { a }", "timer-earlier", "returns", "script::clock"),
        # Trusts a delay that is longer than the round trip.
        ("rtt.rt", "if delay <= latest - min { latest - delay } else { latest }", "latest - delay", "rtt-impl-RttEstimator-update", "overflow_sub-adjusted", "script::clock"),
        # The probe timeout forgets a request that the peer may have.
        ("ack_frequency.rt", "            longest = longer(longest, lost.max_ack_delay);\n", "", "ack_frequency-impl-AckFrequencyState-max_ack_delay_for_pto", "frames-init", "script::frequency"),
        # Is stale after one lost packet.
        ("keep_alive.rt", "    interval.saturating_mul(2)\n", "    interval\n", "keep_alive-stale_after", "returns", "script::clock"),
        # Ends twice.
        ("state.rt", "let first = !self.is_drained();", "let first = true;", "state-impl-State-R-drain", "returns", "script::clock"),
    ],
    "kuic_probe": [
        # Takes a probe for confirmed that is only sent.
        ("mtu.rt", "*self = MtuDiscovery { current: search.last,", "*self = MtuDiscovery { current: search.high,", "mtu-impl-MtuDiscovery-probe_acked", "invariant_of-self", "script::mtu"),
        ("mtu.rt", "{ (self.low, self.last - 1) };\n        if high", "{ (self.low, self.last) };\n        if high", "mtu-impl-Search-next", "returns", "script::mtu"),
        # Sends more than the peer takes.
        ("mtu.rt", "*self = MtuDiscovery { current: self.current.min(peer_max), peer_max,", "*self = MtuDiscovery { current: self.current, peer_max,", "mtu-impl-MtuDiscovery-on_peer_max", "invariant_of-self", "script::mtu"),
        # Writes past the bursts.
        ("black_hole.rt", "        if self.count <= THRESHOLD {\n            self.suspicious[self.count]", "        if self.count <= THRESHOLD + 1 {\n            self.suspicious[self.count]", "black_hole-impl-Detector-end_burst", "in_bounds-self-suspicious", None),
        # Probes while it's off.
        ("bandwidth.rt", "if self.target == 0 || !path.usable", "if !path.usable", "bandwidth-impl-BandwidthProbe-ready", "returns-clause-off", None),
    ],
    "kuic_spaces": [
        # Counts a loss twice.
        ("lost.rt", "            if packet.number <= last.number {", "            if packet.number < last.number {", "lost-impl-Records-push", "returns", None),
        ("lost.rt", "        let packet = self.packets.pop_front()?;\n        self.bytes -= packet.size as u128;\n", "        let packet = self.packets.pop_front()?;\n", "lost-impl-Records-pop_first", "invariant_of-self-2", "script::lost"),
        # Leaves the time to find losses of a space without keys.
        ("numbers.rt", "        self.loss_time = None;\n", "", "numbers-impl-NumberSpace-discard", "returns", None),
        # Opens an old packet with the next keys.
        ("keys.rt", "return if number < end.number {", "return if number <= end.number {", "keys-other_phase", "returns-then-path-path", "script::key"),
        ("marks.rt", "        self.feedback = counts;\n", "", "marks-impl-Marks-detect", "returns", "script::lost"),
    ],
    "kuic_paths": [
        # Sends four times what came to an address that isn't validated.
        ("address.rt", "self.total_recvd.saturating_mul(3)", "self.total_recvd.saturating_mul(4)", "address-impl-PathData-C-anti_amplification_budget", "returns", "script::path"),
        ("map.rt", "        if paths[at].0 > id.0 {", "        if paths[at].0 >= id.0 {", "map-count_to", "returns", "script::map"),
        # Takes one packet out for another that is lost, and so counts a loss twice.
        ("path.rt", "    {\n        self.tracked.remove(space, number)\n    }", "    {\n        let _ = self.tracked.remove(space, number);\n        self.tracked.remove(space, number)\n    }", "path-impl-Path-C-on_lost", "returns-clause-some", "script::path"),
        # Keeps the packets of a space without keys in flight.
        ("path.rt", "        self.tracked.discard(space);\n", "", "path-impl-Path-C-discard", "returns", "script::path"),
        ("responses.rt", "if self.pending.len() < MOST {", "if self.pending.len() <= MOST {", "responses-impl-PathResponses-push", "invariant_of-self-2", "own::own"),
    ],
}

UNSEEN = [
    # Sets the time for an ACK once, and never again.
    ("kuic_numbers", "acks.rt", "        self.others = 0;\n        self.since = None;\n", "        self.others = 0;\n", "script::number"),
    # Leaves the probe that waited for the peer to whenever it's due.
    ("kuic_paths", "path.rt", "            self.timers.set(PathTimer::LossDetection, now);\n", "", "script::path"),
    # Follows the same request of the peer twice.
    ("kuic_timing", "ack_frequency.rt", "            if sequence <= last {", "            if sequence < last {", "script::frequency"),
    # Never looks for a larger MTU again.
    ("kuic_probe", "mtu.rt", "Phase::Complete(now.saturating_add(self.settings.interval))", "Phase::Complete(Instant::from_nanos(u64::MAX))", "script::mtu"),
    # Misses a late packet that starts a range.
    ("kuic_spaces", "lost.rt", "if self.packets[middle].number < start {", "if self.packets[middle].number <= start {", "script::lost"),
    # Never acknowledges the last packet of a range.
    ("kuic_spaces", "numbers.rt", "        if number > end {", "        if number >= end {", "own::own"),
    # Believes an ACK of a number that was never sent.
    ("kuic_spaces", "numbers.rt", "if space == SpaceId::Data && filter.is_skipped(start, end) {", "if space != SpaceId::Data && filter.is_skipped(start, end) {", "own::own"),
    # Sends an older status of a path in place of the newest.
    ("kuic_resend", "path_frames.rt", "queued.1 = queued.1.max(sequence);", "queued.1 = queued.1.min(sequence);", "script::queue"),
]

ALONE = [
    # Forgets the highest number once a higher one comes, and takes it twice.
    ("kuic_numbers", "dedup.rt", "let window = (self.window << 1) | 1;", "let window = self.window << 1;", "proofs/Dedup.antt", "script::number"),
    # Looks one number past the window.
    ("kuic_numbers", "dedup.rt", "back > WINDOW {", "back > WINDOW + 1 {", "`dedup-impl-Dedup-insert` has goals", "own::own"),
]
