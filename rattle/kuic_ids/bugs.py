#!/usr/bin/env python3
"""Plants bugs in the crates below `kuic_ids`, and checks that Rattle refuses each."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from crate_bugs import run  # noqa: E402

CRATES = ["kio", "rangemap", "kuic_base", "kuic_fields", "kuic_ack", "kuic_frame", "kuic_cids", "kuic_tokens", "kuic_settings"]

# A file, what to replace, by what, and how the goals start that Rattle can't prove then. A crate that is here twice has two bugs
# in one function.
BUGS = [
    ("kuic_cids", [
        # Retires the last ID: there may be none with the next number.
        ("queue.rt", "if self.has(next) { self.go_to(next) } else { None }", "self.go_to(next)", "queue-impl-CidQueue-next_in_order-"),
        # Goes to a slot whose ID the peer wants back.
        ("queue.rt", "'find: while self.ends[place(active)] != active + 1 {", "'find: while self.ends[place(active)] == 0 {",
         "queue-impl-CidQueue-insert-"),
        # Takes the retired ID that is still in a slot for the one that belongs there now.
        ("queue.rt", "self.ends[place(sequence)] == sequence + 1", "self.ends[place(sequence)] != 0", "queue-impl-CidQueue-has-"),
        # Leaves out the last place where the next ID may be.
        ("queue.rt", "let end = self.offset + LEN as u64;", "let end = self.offset + LEN as u64 - 1;", "queue-impl-CidQueue-next-"),
        ("queue.rt", "ends[place(sequence)] = sequence + 1;\n        CidQueue", "ends[place(sequence)] = sequence;\n        CidQueue",
         "queue-impl-CidQueue-with-"),
        # Leaves an ID active that the peer retired.
        ("state.rt", "        self.active.remove(at);\n", "", "state-impl-CidState-on_cid_retirement-"),
        # Gives the last ID's number to the next, so one that was retired comes back.
        ("state.rt", "self.issued = first + count as u64;", "self.issued = first + count as u64 - 1;", "state-impl-CidState-new_cids-"),
        # Forgets the IDs that are on their way, so there are more than the peer allows.
        ("state.rt", "(self.limit as u32).saturating_sub(self.requested)", "(self.limit as u32)", "state-impl-CidState-room-"),
        # Never expires a batch again.
        ("state.rt", "        self.requested += 1;\n        true", "        true", "state-impl-CidState-on_cid_timeout-"),
        ("state.rt", "return at == 0;", "return true;", "state-forget-"),
        ("state.rt", "low <= numbers[at] && numbers[at] <= last", "low <= numbers[at] && numbers[at] < last", "state-any_within-"),
        ("state.rt", "self.active[0] < self.retire_seq", "self.active[0] <= self.retire_seq", "state-impl-CidState-next_timeout-"),
    ]),
    ("kuic_cids", [
        # Keeps one ID too many, in the slot of the one in use.
        ("queue.rt", "sequence - first >= LEN as u64", "sequence - first > LEN as u64", "queue-impl-CidQueue-insert-"),
        # Asks for one more than the peer allows.
        ("state.rt", "self.active.len() as u32 + self.requested < self.limit", "self.active.len() as u32 + self.requested <= self.limit",
         "state-impl-CidState-on_cid_retirement-"),
        # Drops the batch, but not the wait for its replacement.
        ("state.rt", "                self.rotation = Rotation::Idle;\n            }\n        }\n        let first", "            }\n        }\n        let first",
         "state-impl-CidState-new_cids-"),
    ]),
    ("kuic_tokens", [
        # Trusts the length of a token.
        ("token.rt", "let Some(end) = bytes.len().checked_sub(NONCE_LEN) else { return None };", "let end = bytes.len() - NONCE_LEN;",
         "token-impl-Token-decode-"),
        # Trusts the length of a connection ID in it.
        ("part.rt", "        if len as usize > MAX_CID_SIZE {\n            return None;\n        }\n", "", "part-impl-Part-for-ConnectionId-read-"),
        # Trusts the time in it.
        ("token.rt", "        if secs > u64::MAX / 1_000_000_000 {\n            return None;\n        }\n", "", "token-impl-Part-for-Issued-read-"),
        # Two that aren't read as they are written.
        ("token.rt", "                out.push(1);\n                (*ip, *issued)", "                out.push(0);\n                (*ip, *issued)",
         "token-impl-Part-for-Payload-write-"),
        ("part.rt", "                out.push(1);\n", "                out.push(0);\n", "part-impl-Part-for-IpAddr-write-"),
        # Lets a token live for ever if its end is beyond the clock.
        ("token.rt", "None => false,", "None => true,", "token-impl-Issued-lasts-"),
        # Takes the token of another address.
        ("incoming.rt", "SocketAddr::new(ip, port) != remote || ", "", "incoming-impl-IncomingToken-check-"),
        # Names a shard that isn't there, and leaves out the mark.
        ("generator.rt", "let choices = 256 / shard.count as u64;", "let choices = 256 / shard.count as u64 + 1;",
         "generator-impl-RandomConnectionIdGenerator-generate_cid-"),
        ("generator.rt", "bytes.len() > MARKER_BYTE && ", "", "generator-impl-RandomConnectionIdGenerator-validate-"),
        # Trusts the length of an ID.
        ("generator.rt", "        if bytes.len() != NONCE_LEN + TAG_LEN {\n            return false;\n        }\n", "",
         "generator-impl-HashedConnectionIdGenerator-validate-"),
        # Two in SipHash.
        ("siphash.rt", "v1: v1.rotate_left(17) ^ v2", "v1: v1.rotate_left(16) ^ v2", "siphash-round-"),
        ("siphash.rt", "last[7] = (bytes.len() % 256) as u8;", "last[7] = left.len() as u8;", "siphash-siphash24-"),
    ]),
    ("kuic_tokens", [
        # Leaves out what comes after a token.
        ("token.rt", "        if buf.remaining() > 0 {\n            return None;\n        }\n", "", "token-impl-Token-decode-"),
        # Lets a token of a NEW_TOKEN frame live as long as one of a Retry packet.
        ("incoming.rt", "issued.lasts(policy.validation_lifetime, now)", "issued.lasts(policy.retry_lifetime, now)",
         "incoming-impl-IncomingToken-check-"),
    ]),
    ("kuic_settings", [
        ("limits.rt", "window) = self.receive_window && window.get() > ", "window) = self.receive_window && window.get() >= ",
         "limits-impl-Limits-validate-"),
        # Earns more than the rate, and asks again too early.
        ("rate.rt", "self.refilled = Some(Instant::from_nanos(now));", "self.refilled = Some(Instant::from_nanos(since));",
         "rate-impl-Bucket-refill-"),
        ("rate.rt", "(self.missing - spare).div_ceil(self.rate.get() as u128)", "(self.missing - spare) / self.rate.get() as u128",
         "rate-impl-Bucket-ready_at-"),
        # Forgets a debt.
        ("rate.rt", "self.missing.saturating_add(bytes as u128 * PARTS)", "self.missing.saturating_add(bytes as u128 * PARTS).min(self.rate.get() as u128 * PARTS)",
         "rate-impl-Bucket-charge-"),
        # Lets packets go that are larger than the burst, whatever is there.
        ("rate.rt", "self.ready_at(bytes.min(self.burst()))", "if bytes > self.burst() { None } else { self.ready_at(bytes) }",
         "rate-impl-Bucket-delay-"),
        # A larger burst that is full at once.
        ("rate.rt", "self.missing.saturating_add((rate.get() - old) as u128 * PARTS)", "self.missing", "rate-impl-Bucket-set_rate-"),
        # A delay that a peer refuses.
        ("transport.rt", "delay >= MAX_ACK_DELAY_LIMIT", "delay > MAX_ACK_DELAY_LIMIT", "transport-impl-Config-validate-"),
        ("transport.rt", "Some(timeout) => interval < timeout,", "Some(timeout) => interval <= timeout,", "transport-ping_interval-"),
        ("transport.rt", "self.initial_mtu.max(self.min_mtu)", "self.initial_mtu", "transport-impl-Config-first_mtu-"),
    ]),
]

run(CRATES, BUGS)
