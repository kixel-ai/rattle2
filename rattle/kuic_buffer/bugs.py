"""The bugs that `just kuic-buffer-bugs` plants in `kuic_buffer`."""

# A file, what to replace, by what, and the goals that Rattle can't prove then.
ROUNDS = [
    [],
    [
        # Overlap: a frame that goes over the front of a later piece isn't cut there.
        ("assembler.rt", "room = (start - at).min(room as u64) as usize;", "room = (end - at).min(room as u64) as usize;",
         ["assembler-place-"]),
        # Cursor: moves one too far.
        ("assembler.rt", "        self.read += count as u64;", "        self.read += count as u64 + 1;",
         ["assembler-impl-Assembler-advance-"]),
        # Accounting: counts all bytes of a frame, also those that came before.
        ("assembler.rt", "                cells[at] = Some(*byte);\n                *buffered += 1;\n            }",
         "                cells[at] = Some(*byte);\n            }\n            *buffered += 1;", ["assembler-write-"]),
        # Accounting: forgets how many bytes were cut off.
        ("assembler.rt", "self.buffered -= self.pieces.cut(end);", "self.pieces.cut(end);",
         ["assembler-impl-Assembler-truncate-"]),
        # Accepts one byte after the window.
        ("assembler.rt", "if end - self.read > self.window {", "if end - self.read > self.window + 1 {",
         ["assembler-impl-Assembler-insert-"]),
        # Says that there is no gap when the next piece starts one after the cursor.
        ("assembler.rt", "if start > cursor {", "if start > cursor + 1 {", ["assembler-impl-Assembler-is_contiguous_to-"]),
        # The window's gaps are one short.
        ("assembler.rt", "pad(&mut cells, start - read);", "pad(&mut cells, (start - read).saturating_sub(1));",
         ["assembler-spread-"]),
        # Never ends.
        ("pieces.rt", "low = middle + 1;", "low = middle;", ["pieces-impl-Pieces-find-"]),
        # Joins a piece that doesn't meet the one before it.
        ("pieces.rt", "if end == offset {", "if end <= offset {", ["pieces-impl-Pieces-put-"]),
        # Keeps the first byte that was read.
        ("pieces.rt", "(to - first.offset) as u32);", "(to - first.offset - 1) as u32);", ["pieces-impl-Pieces-skip-"]),
        # Counts one byte less than it cuts off.
        ("pieces.rt", "count += last.end() - end;", "count += last.end() - end - 1;", ["pieces-impl-Pieces-cut-"]),
        # Moves the front over an acknowledged range, but not over the one behind it that joins it.
        ("send_buffer.rt", "self.acked = front.end;", "self.acked = end;", ["send_buffer-impl-SendBuffer-ack-"]),
        # Sends again what the peer has.
        ("send_buffer.rt", "            self.retransmits.remove(acked);\n", "", ["send_buffer-impl-SendBuffer-retransmit-"]),
        # Loses the part of a lost range that has no room.
        ("send_buffer.rt", "            self.retransmits.insert(frame.end..range.end);\n", "",
         ["send_buffer-impl-SendBuffer-poll_transmit-"]),
        # A frame that is as long as the packet, and has its length too.
        ("send_buffer.rt", "let encode_length = len < room;", "let encode_length = len <= room;", ["send_buffer-fit-"]),
        # A stream that has 2^62 bytes.
        ("send_buffer.rt", "if rest.len() as u64 >= MOST - self.offset {", "if rest.len() as u64 > MOST - self.offset {",
         ["send_buffer-impl-SendBuffer-write-"]),
        # Acknowledged ranges that are after the end stay.
        ("send_buffer.rt", "        self.acks.remove(end..u64::MAX);\n", "", ["send_buffer-impl-SendBuffer-truncate-"]),
        # Reads one byte too early.
        ("send_buffer.rt", "split_at((start - first) as usize).1;", "split_at((start - first).saturating_sub(1) as usize).1;", ["send_buffer-impl-SendBuffer-get-"]),
    ],
    [
        # Overlap: takes one byte too few off the front of what came before.
        ("assembler.rt", "rest = rest.split_at(known).1;", "rest = rest.split_at(known.saturating_sub(1)).1;", ["assembler-place-"]),
        # Cursor: keeps the last byte of a frame that was read.
        ("assembler.rt", "bytes.split_at((self.read - offset) as usize).1;",
         "bytes.split_at(((self.read - offset) as usize).saturating_sub(1)).1;", ["assembler-impl-Assembler-insert-"]),
        # Accounting: reads a byte that still counts.
        ("assembler.rt", "self.buffered -= count as u64;", "self.buffered -= count.saturating_sub(1) as u64;", ["assembler-impl-Assembler-advance-"]),
        # The same from the window.
        ("assembler.rt", "self.buffered -= out.len() as u64;", "self.buffered -= out.len().saturating_sub(1) as u64;", ["assembler-impl-Assembler-read_cells-"]),
        # The last byte that came for an offset wins, and counts twice.
        ("assembler.rt", "if cells[at].is_none() {", "if cells[at].is_some() {", ["assembler-write-"]),
        # Gives more than it was asked for.
        ("assembler.rt", "while out.len() < most {", "while out.len() <= most {", ["assembler-take-"]),
        # Leaves the last byte of a reader's buffer alone, though it is there.
        ("assembler.rt", "'fill: while done < out.len() {", "'fill: while done + 1 < out.len() {", ["assembler-impl-Assembler-read_into-"]),
        # Writes the second piece over the first.
        ("assembler.rt", "copy(out, at, bytes.split_at(count).0);", "copy(out, 0, bytes.split_at(count).0);",
         ["assembler-impl-Assembler-read_piece-"]),
        # Writes one byte too early.
        ("assembler.rt", "out.split_at_mut(at).1", "out.split_at_mut(at.saturating_sub(1)).1", ["assembler-copy-"]),
        # Counts cells that have no byte.
        ("assembler.rt", "if let Some(Some(_)) = cells.pop_back() {", "if let Some(_) = cells.pop_back() {",
         ["assembler-keep-"]),
        # A piece that has the byte before `offset`, and not this one.
        ("pieces.rt", "if self.chunks[middle].end() <= offset {", "if self.chunks[middle].end() < offset {",
         ["pieces-impl-Pieces-find-"]),
        # Says that more was kept than there was room for.
        ("pieces.rt", "let count = piece.len() as usize;", "let count = bytes.len();", ["pieces-impl-Pieces-insert-"]),
        # The peer gets bytes that weren't sent yet.
        ("send_buffer.rt", "let end = range.end.min(self.unsent);\n        if end <= start {\n            return;\n        }\n        self.retransmits.remove",
         "let end = range.end.min(self.offset);\n        if end <= start {\n            return;\n        }\n        self.retransmits.remove",
         ["send_buffer-impl-SendBuffer-ack-"]),
        # New bytes that count as sent though they had no room.
        ("send_buffer.rt", "self.unsent = frame.end;", "self.unsent = self.offset;",
         ["send_buffer-impl-SendBuffer-poll_transmit-"]),
        # Forgets that an offset takes room.
        ("send_buffer.rt", "space.saturating_sub(size(start))", "space", ["send_buffer-fit-"]),
        # What was cut off still counts as sent.
        ("send_buffer.rt", "        self.unsent = self.unsent.min(end);\n", "", ["send_buffer-impl-SendBuffer-truncate-"]),
    ],
]
