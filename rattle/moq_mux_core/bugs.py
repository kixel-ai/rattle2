"""Bugs for `rattle/bugs.py` to plant in `moq_mux_core`."""

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal), and
# whose recorded inputs show it, if any do.
BUGS = {
    "moq_mux_core": [
        # Gives a payload that ends where it would in the first message.
        ("whole.rt", "all.push(Sei { kind: it.kind(), payload: Range { start: at + span.start(), end: at + span.end() } });",
         "all.push(Sei { kind: it.kind(), payload: Range { start: at + span.start(), end: span.end() } });",
         "whole-sei_messages", "messages-preserved", "annexb"),
        # Each sample has all those before it too.
        ("whole.rt", "payload: Range { start: it.payload().start(), end: it.payload().end() },",
         "payload: Range { start: 0, end: it.payload().end() },", "whole-fragment_frames", "samples-preserved", "fmp4"),
        # Goes on by the size of a box's body, so a box without one is read forever.
        ("fmp4.rt",
         "samples = samples.saturating_add(more);\n        at = atom.body.end();",
         "samples = samples.saturating_add(more);\n        at += atom.body.end() - atom.body.start();",
         "fmp4-count_samples", "boxes-smaller", "fmp4"),
        # Never ends, on a buffer with an empty unit whose length is 0.
        ("annexb.rt",
         "out.extend_from_slice(within(rest, span));\n        rest = rest.split_at(span.end()).1;",
         "out.extend_from_slice(within(rest, span));\n        rest = rest.split_at(span.end() - span.start()).1;",
         "annexb-from_length_prefixed", "units-smaller", "annexb"),
        # Takes a unit that is cut off for a whole one.
        ("av1.rt", "if len > data.len() { Ok(None) } else { Ok(Some(len)) }", "Ok(Some(len))",
         "av1-next_obu", "returns", "av1"),
        # Lets a length run past the end.
        ("annexb.rt", "    if rest.len() < len {\n        return Err(NalError::Truncated);\n    }\n", "",
         "annexb-next_prefixed", "returns", "annexb"),
        # Multiplies in 64 bits, which a time in microseconds overflows.
        ("time.rt",
         "let scaled = self.value as u128 * to.units() as u128;\n        u64::try_from((scaled + from / 2) / from).ok()",
         "let scaled = (self.value * to.units()) as u128;\n        u64::try_from((scaled + from / 2) / from).ok()",
         "time-impl-Timestamp-ticks", "overflow_mul-scaled", "times"),
        # Shifts in 64 bits.
        ("time.rt", "(self.micros as i128 * scale.units() as i128).div_euclid(1_000_000)",
         "(self.micros * scale.units() as i64).div_euclid(1_000_000) as i128",
         "time-impl-Offset-ticks", "overflow_mul-result", "times"),
        # Cuts the end of an edit off instead of rounding it up.
        ("edit.rt", "u64::try_from((value as u128 * to as u128 + from as u128 - 1) / from as u128).ok()",
         "u64::try_from(value as u128 * to as u128 / from as u128).ok()", "edit-rescale_up", "returns", "times"),
        # Lets two samples have the same bytes, so that a small fragment gives a lot of them.
        ("fmp4.rt", "if taken.overlaps(&range) {\n                return Err(FragmentError::DataOffset);\n            }\n", "",
         "fmp4-place", "samples-preserved", "fmp4"),
        # Multiplies a count that the peer chose in 32 bits. No fragment shows it, as one with so many samples is refused before.
        ("fmp4.rt", "reader.rest.len() as u64 + missing * 4 != count as u64 * fields * 4",
         "reader.rest.len() as u64 + missing * 4 != (count * fields as u32 * 4) as u64",
         "fmp4-read_trun", "overflow_mul-count", None),
    ],
}


# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Says that a decoder can start at any sample.
    ("moq_mux_core", "whole.rt", "is_keyframe: it.is_keyframe(),", "is_keyframe: true,", "fmp4"),
    # Takes a sample that only says that it depends on others for a keyframe.
    ("moq_mux_core", "fmp4.rt", "const NOT_SYNC: u32 = 0x0101_0000;", "const NOT_SYNC: u32 = 0x0001_0000;", "fmp4"),
    # Has a picture shown again count as a key frame.
    ("moq_mux_core", "av1.rt", "if *first < 128 && *first / 32 % 4 == 0 {", "if *first / 32 % 4 == 0 {", "av1"),
    # Puts parameter sets ahead of an access unit delimiter.
    ("moq_mux_core", "annexb.rt", "Codec::H264 => 9,", "Codec::H264 => 10,", "annexb"),
    # Plays an edit without a rate of 1 as if it had one.
    ("moq_mux_core", "edit.rt", "if !entry.is_normal_rate {", "if false {", "times"),
]
