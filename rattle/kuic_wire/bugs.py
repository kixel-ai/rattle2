#!/usr/bin/env python3
"""Plants bugs in copies of the crates below `kuic_wire`, and checks that Rattle refuses each for its own reason, and nothing
else.

The bugs of a crate are each in a function of its own, so one proof shows all of them: a caller only sees contracts."""

import re
import sys
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RATTLE))

from mutants import check_all, prove  # noqa: E402

CRATES = ["rangemap", "kuic_base", "kuic_fields", "kuic_ack", "kuic_frame", "kuic_packet", "kuic_params"]

# By crate: a file, what to replace, by what, and how the goals start that Rattle can't prove then.
BUGS = {
    "kuic_fields": [
        # Trusts a length that a peer sent.
        ("field.rt", "let Some((bytes, rest)) = rest.split_at_checked(len) else { return Err(Error::UnexpectedEnd) };",
         "let (bytes, rest) = rest.split_at(len);", "field-take-"),
        # A connection ID that is too long for its place.
        ("id.rt", "if len as usize > MAX_CID_SIZE {", "if len as usize > MAX_CID_SIZE + 1 {",
         "id-impl-Field-a-for-ConnectionId-read-"),
        # The first path that there can't be.
        ("id.rt", "        match u32::try_from(number.into_inner()) {\n            Ok(number) =>",
         "        match u32::try_from(number.into_inner() / 2) {\n            Ok(number) =>", "id-impl-PathId-from_varint-"),
    ],
    "kuic_ack": [
        # The gap between two ranges is one more than what is on the wire, and the end of the next is one more again.
        ("blocks.rt", "smallest.checked_sub(gap + 2)", "smallest.checked_sub(gap + 1)", "blocks-impl-Blocks-a-read-"),
        ("blocks.rt", "self.largest = start - gap - 2;", "self.largest = start - gap - 1;", "blocks-impl-AckIter-a-next-"),
        ("blocks.rt", "write_var(out, low - range.end - 1);", "write_var(out, low - range.end);", "blocks-write-"),
        # A range that has more packets than there are numbers.
        ("timestamps.rt", "if count > packet.saturating_add(1) {", "if count > packet.saturating_add(2) {",
         "timestamps-impl-Timestamps-a-read-"),
        # There is none before packet 0.
        ("timestamps.rt", "self.packet = packet.wrapping_sub(1);", "self.packet = packet - 1;",
         "timestamps-impl-ReceiveTimestamps-a-next-"),
        # As `kuic` adds them, which overflows if there is no limit to the space.
        ("timestamps.rt", "if used > space || cost > space - used {", "if used + cost > space {", "timestamps-write-"),
    ],
    "kuic_frame": [
        # Leaves the type out of what a close takes, and makes a connection ID that retires itself.
        ("close.rt", "let header = 1 + size(self.code.into_inner())", "let header = size(self.code.into_inner())",
         "close-impl-ApplicationClose-a-write-"),
        ("control.rt", "if id.is_empty() || retire_prior_to.into_inner() > sequence.into_inner() {", "if id.is_empty() {",
         "control-impl-NewConnectionId-new-"),
        # Says that a limit holds the peer back, instead of raising it.
        ("control.rt", "put(out, kind::MAX_DATA, &max);", "put(out, kind::DATA_BLOCKED, &max);",
         "control-write_max_data-"),
        # Forgets which frame made the peer close.
        ("close.rt", "if ty.into_inner() == 0 { None }", "if ty.into_inner() <= 1 { None }", "close-named-"),
        # A reason that is only the ends of characters.
        ("close.rt", "'back: while at > 0 && text[at]", "'back: while text[at]", "close-cut-"),
        # The fields the wrong way around.
        ("ack.rt", "        let delay = VarInt::read(buf)?;\n        let more = get_var(buf)?;",
         "        let more = get_var(buf)?;\n        let delay = VarInt::read(buf)?;", "ack-impl-Ack-a-read-"),
        # A type with an offset, for one without.
        ("data.rt", "if ty >= 0x0c {", "if ty > 0x0c {", "data-impl-Stream-a-read-"),
        ("data.rt", "        if offset != 0 {\n            ty += 4;", "        if offset > 1 {\n            ty += 4;",
         "data-impl-StreamMeta-write-"),
        # No CRYPTO frame.
        ("frame.rt", "kind::CRYPTO => Ok(Frame::Crypto(Crypto::read(buf)?)),",
         "kind::CRYPTO => Err(Error::InvalidFrameId),", "frame-impl-Frame-a-read-"),
        # Goes on after a frame that is invalid.
        ("frame.rt", "                self.rest = &[];\n", "", "frame-impl-Frames-a-next-"),
    ],
    "kuic_packet": [
        # Compares a packet's length with the bytes of its header too.
        ("decode.rt", "if len > (packet.len() - read) as u64 {", "if len > packet.len() as u64 {",
         "decode-impl-PartialDecode-new-"),
        # Forgets that the sample is after the longest number.
        ("decode.rt", "if packet.len() - at < 4 + key.sample_size() {", "if packet.len() - at < key.sample_size() {",
         "decode-show-"),
        # A token that is one byte further on.
        ("decode.rt", "let len = get_var(buf)?;\n            let at = size - buf.remaining();",
         "let len = get_var(buf)?;\n            let at = size - buf.remaining() + 1;", "decode-read_kind-"),
        # Takes a connection ID that no version 1 has room for.
        ("decode.rt", "if len as usize > MAX_CID_SIZE {", "if len as usize > MAX_CID_SIZE + 1 {", "decode-find_cid-"),
        # Leaves two bytes for a length that needs four.
        ("encode.rt", "} else if max_len < 1 << 14 {", "} else if max_len <= 1 << 14 {", "encode-impl-Header-write-"),
        # The peer would take the number for another.
        ("number.rt", "Some(if distance < 1 << 7 {", "Some(if distance <= 1 << 7 {", "number-impl-PacketNumber-new-"),
        ("number.rt", "if candidate + window / 2 <= expected", "if candidate + window / 2 < expected",
         "number-impl-PacketNumber-expand-"),
    ],
    "kuic_params": [
        # Takes the place of a reserved parameter for a parameter.
        ("slot.rt", "if IDS[index] == id && index != 11 {", "if IDS[index] == id {", "slot-impl-Slot-from_id-"),
        ("order.rt", "if slot >= COUNT || seen[slot] {", "if slot > COUNT || seen[slot] {", "order-impl-Order-new-"),
        ("value.rt", "if bytes.len() > MAX_CID_SIZE {", "if bytes.len() > MAX_CID_SIZE + 1 {", "value-impl-Value-read-"),
        # Lets a parameter come twice.
        ("params.rt", "        self.seen[index] = true;\n", "", "params-impl-Found-add-"),
        ("params.rt", "&& max_ack_delay < 1 << 14", "&& max_ack_delay <= 1 << 14",
         "params-impl-TransportParameters-timing_legal-"),
        # Writes a parameter that has no place.
        ("params.rt", "if *slot == 11 {", "if *slot == 12 {", "params-impl-TransportParameters-write-"),
        # Keeps an optional parameter that is taken back. The third `impl` of the file has those.
        ("access.rt", "None => self.clear(Slot::$SLOT),", "None => {}", "access-impl-TransportParameters-3-"),
        # Mixes up two parameters.
        ("access.rt", "set_max_ack_delay MAX_ACK_DELAY 9;", "set_max_ack_delay ACK_DELAY_EXPONENT 9;",
         "access-impl-TransportParameters-"),
    ],
}


def declaration(folder, path, line):
    """The proof that is at this line."""
    for text in reversed((folder / path).read_text().splitlines()[:line]):
        if found := re.match(r"pub (\S+) ", text):
            return found[1]
    return f"{path}:{line}"


def refused(root, crate, bugs):
    """Which goals Rattle can't prove of a crate with these bugs, and what it prints."""
    # The folder gives the crate its name.
    copy = root / crate
    for part in ["src", "specs", "lemmas", "proofs"]:
        if (RATTLE / crate / part).exists():
            copytree(RATTLE / crate / part, copy / part)
    for file, old, new, _ in bugs:
        source = copy / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} of {crate} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    below = [RATTLE / it for it in CRATES[: CRATES.index(crate)]]
    is_proved, printed = prove(root, *below, copy)
    goals = []
    for part in re.split(r"^error: ", printed, flags=re.M)[1:]:
        if name := re.match(r"`(\S+)` has goals", part):
            goals += [f"{name[1]}-{goal}" for goal in re.findall(r"^ +goal (\S+?),", part, re.M)]
        elif place := re.search(rf"--> /crates/{crate}/(proofs/\w+\.antt):(\d+)", part):
            goals.append(declaration(RATTLE / crate, place[1], int(place[2])))
    if is_proved == bool(goals):
        sys.exit(f"Rattle stopped for another reason:\n{printed}")
    return goals, printed


def check(folder, say, crate, bugs):
    """What is wrong with the bugs of a crate, if anything."""
    failures = []
    goals, printed = refused(folder, crate, bugs)
    for file, old, new, expected in bugs:
        found = [goal for goal in goals if goal.startswith(expected)]
        if found:
            what = new.strip().partition("\n")[0] or f"nothing for {old.strip()!r}"
            say(f"{crate}/{file}: {what}\n    refused, for {', '.join(found)}")
        else:
            failures.append(f"{file} of {crate} was proved with {new}\n{printed}")
        goals = [goal for goal in goals if goal not in found]
    if goals:
        failures.append(f"these of {crate} have no bug, but were refused: {goals}\n{printed}")
    return failures


# The last crate is below none of the others.
check_all(check, list(BUGS.items()), [RATTLE / it for it in CRATES[:-1]])
