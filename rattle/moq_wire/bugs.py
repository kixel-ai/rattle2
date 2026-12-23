#!/usr/bin/env python3
"""Plants bugs in copies of the crates below `moq_wire`, as `planted.py` says. The interpreter doesn't see a length that only
pointers of 32 bits cut off, nor a message over the limit, since none is recorded."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from planted import Program  # noqa: E402

CRATES = ["kio", "paths", "kixel_net", "moq_coding", "moq_ietf", "moq_lite", "moq_wire"]

BUGS = {
    "kixel_net": [
        # Never ends, on a path with a `\`.
        ("path.rt",
         "            escaping = byte == b'\\\\' && !escaping;\n            at += 1;\n        }\n        // The last",
         "            if byte == b'\\\\' {\n                escaping = true;\n                continue;\n            }\n"
         "            escaping = false;\n            at += 1;\n        }\n        // The last",
         "path-impl-Path-cut", "loop-at-smaller", "paths"),
    ],
    "moq_coding": [
        # Reads past the end of the message.
        ("coding/decode.rt",
         "match self.buf.split_at_checked(len) {\n            Some((head, rest)) => {\n                self.buf = rest;\n"
         "                Ok(head)\n            }\n            None => Err(self.short(len)),\n        }",
         "let (head, rest) = self.buf.split_at(len);\n        self.buf = rest;\n        Ok(head)",
         "coding-decode-impl-Decoder-a-slice", "split_at-head-requires", "ietf"),
        # Cuts off a length that needs 64 bits, where a pointer has 32.
        ("coding/decode.rt",
         "let Ok(len) = usize::try_from(len) else { return Err(DecodeError::BoundsExceeded) };",
         "let len = len as usize;", "coding-decode-impl-Decoder-a-bytes", "cast-len", None),
        # Subtracts the tag of another width.
        ("coding/varint.rt", "Some((number!(a - 0x40, b), rest))", "Some((number!(a - 0x80, b), rest))",
         "coding-varint-read_quic", "number!overflow_sub-result", "lite"),
        # Has two bytes in the wrong order.
        ("coding/varint.rt", "Some((number!(a - 0xc0, b, c), rest))", "Some((number!(a - 0xc0, c, b), rest))",
         "coding-varint-read_leading_ones", "returns-clause-inverse", "ietf"),
    ],
    "moq_ietf": [
        # Reads the same property forever.
        ("object.rt",
         "let property = next(&mut r, previous, &mut known)?;\n        if property.id == IMMUTABLE",
         "let property = next(&mut r.clone(), previous, &mut known)?;\n        if property.id == IMMUTABLE",
         "object-sealed_list", "loop-r-smaller", "objects"),
        # Overflows if a peer sends large deltas.
        ("parameters.rt",
         "let Some(next) = id.checked_add(r.varint()?) else { return Err(DecodeError::BoundsExceeded) };\n"
         "            id = next;\n            // Unknown SETUP",
         "id += r.varint()?;\n            // Unknown SETUP", "parameters-impl-Parameters-decode", "overflow_add-id", "ietf"),
        # Takes a length of two bytes for a varint, and the other way around.
        ("message.rt", "    if !version.varint_length() {\n        return Ok(r.u16()?",
         "    if version.varint_length() {\n        return Ok(r.u16()?",
         "message-decode_length", "returns-then-varint_length-clause-inverse", "ietf"),
    ],
    "moq_lite": [
        # Swaps two fields of the same type.
        ("group.rt",
         "let subscribe = r.varint()?;\n        let key = r.varint()?;\n        Ok(Group {",
         "let key = r.varint()?;\n        let subscribe = r.varint()?;\n        Ok(Group {",
         "group-impl-Message-a-for-Group-decode_msg", "returns", "lite"),
        # Has a time that is one too far back.
        ("group.rt", "let behind = self.prev - timestamp - 1;", "let behind = self.prev - timestamp;",
         "group-impl-Clock-encode_delta", "returns-clause-delta", "objects"),
        # Swaps how far a live join may lag with when its groups expire.
        ("ranges.rt", "first: Some(wire_millis(min)), second: Some(wire_millis(max))",
         "first: Some(wire_millis(max)), second: Some(wire_millis(min))", "ranges-wire_anchor", "returns-clause-wrote", "lite"),
        # Lets the peer choose how large a message is.
        ("message.rt",
         "Ok(size) if size <= max => Ok(size),\n        Ok(size) => Err(DecodeError::MessageTooLarge { size, max }),",
         "Ok(size) => Ok(size),", "message-decode_size", "returns-clause-bounded", None),
    ],
}

# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Reads a message without the parameter as one that asks for no objects.
    ("moq_ietf", "subscribe.rt", "forward: Version::forward_state(forward, paused).unwrap_or(true),\n            // A zero cap",
     "forward: Version::forward_state(forward, paused).unwrap_or(false),\n            // A zero cap", "ietf"),
    # Forgets one group too many.
    ("moq_coding", "ledger.rt", "self.forgotten.is_some_and(|below| group < below)",
     "self.forgotten.is_some_and(|below| group <= below)", "ledger"),
    # Keeps what a route cost before, in an update of a relay's announcement.
    ("moq_ietf", "publish_namespace.rt", "cost: self.cost.unwrap_or(held.cost),", "cost: held.cost,", "adverts"),
    # Accepts a relay's announcement without the path that it took.
    ("moq_ietf", "publish_namespace.rt", "(false, None) if cost.is_none() => Ok(None),",
     "(_, None) if cost.is_none() => Ok(None),", "adverts"),
    # Shows the credential in the query of a path.
    ("moq_lite", "setup.rt", "if bytes[at] == b'?' {", "if bytes[at] == b'#' {", "sessions"),
]

Program(CRATES, BUGS, UNSEEN).check()
