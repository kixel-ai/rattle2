"""Bugs for `rattle/bugs.py` to plant in the crates below `qmux`: credit that goes over a limit or is lost, frames that are cut
short, and connections that go on after their end."""

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal), and
# whose recorded inputs show it, if any do.
BUGS = {
    "qmux_wire": [
        # Says that the parameters are one byte longer than they are.
        ("frame.rt", "write_var(out, params.len() as u64);", "write_var(out, params.len() as u64 + 1);",
         "frame-write_parameters", "returns", None),
        # Reads a ping over and over.
        ("frame.rt", "        *rest = buf.rest();\n        return Ok(Some(Frame::PingRequest(number)));",
         "        return Ok(Some(Frame::PingRequest(number)));", "frame-next_frame", "returns-then-ty-eq3786514991263827901-clause-moves", None),
    ],
    "qmux_half": [
        # Sends more than the peer lets a stream have.
        ("outgoing.rt", "credit.min(self.max_data - self.written)", "credit.min(self.max_data)",
         "outgoing-impl-Outgoing-write", "invariant_of-self", None),
        # Leaves the last byte of a frame out, which has its length.
        ("outgoing.rt", "            out.extend_from_slice(bytes);", "            if at + 1 < end { out.extend_from_slice(bytes); }",
         "outgoing-impl-Outgoing-copy", "copy-preserved", None),
        # Sends more than the peer lets all streams have.
        ("outbox.rt", "limit.min(self.max_data - self.sent)", "limit.min(self.max_data)",
         "outbox-impl-Outbox-write", "invariant_of-self-2", None),
        # Says how long the bytes are, and leaves them out.
        ("outbox.rt", "        slot.out.copy(start, end, out);\n", "", "outbox-impl-Outbox-send", "returns-clause-whole", None),
        # Forgets what a stream sent once it closes.
        ("outbox.rt", "        self.retired += slot.out.written();\n", "", "outbox-impl-Outbox-remove", "invariant_of-self-2", None),
        # Takes more than all streams may have.
        ("incoming.rt", "if end > self.limit || new > room {", "if end > self.limit {",
         "incoming-impl-Incoming-spend", "returns", None),
        # Forgets that the bytes have to be given back.
        ("incoming.rt", "        self.owed += new;\n        self.data_end", "        self.data_end",
         "incoming-impl-Incoming-arrive", "returns", None),
        # Gives back more than a stream took.
        ("incoming.rt", "let bytes = bytes.min(self.owed);", "", "incoming-impl-Incoming-give_back", "overflow_sub-owed", None),
        # Gives the credit back, though a window that shrank still has to be paid for.
        ("inbox.rt", "        let paid = bytes.min(self.debt);\n        self.debt -= paid;\n        self.max = self.max.saturating_add(bytes - paid);\n        bytes",
         "        self.max = self.max.saturating_add(bytes);\n        self.debt = 0;\n        bytes", "inbox-impl-Inbox-give_back", "invariant_of-self-2", None),
        # Loses what a stream that closes still holds.
        ("inbox.rt", "        let bytes = cell.incoming.owed();\n        self.retired", "        let bytes = 0;\n        self.retired",
         "inbox-impl-Inbox-remove", "invariant_of-self-2", None),
    ],
    "qmux_connection": [
        # The last cause wins.
        ("connection.rt", "        if self.cause.is_some() {\n            return;\n        }\n", "",
         "connection-impl-Connection-terminate", "returns-clause-first", None),
        # Goes on with its timers.
        ("connection.rt", "        if self.is_closed() {\n            return;\n        }\n        let due", "        let due",
         "connection-impl-Connection-handle_timeout", "returns", None),
        # Opens a stream after the end.
        ("calls.rt", "        if self.is_closed() {\n            return Err(Lost);\n        }\n        Ok(self.streams.open", "        Ok(self.streams.open",
         "calls-impl-Connection-open", "returns-clause-refused", None),
        # Writes until the peer was told.
        ("calls.rt", "        if self.is_closed() {\n            // That the peer", "        if self.is_drained() {\n            // That the peer",
         "calls-impl-Connection-write", "returns-clause-refused", None),
        ("calls.rt", "        if self.is_closed() {\n            return Err(SendFail::ConnectionLost);\n        }\n", "",
         "calls-impl-Connection-send_datagram", "returns-clause-refused", None),
        # Takes what comes after the end.
        ("receive.rt", "        if self.is_closed() {\n            return;\n        }\n        if self.timer.on_recv", "        if self.timer.on_recv",
         "receive-impl-Connection-handle_record", "returns", None),
        # Says why it ended again and again.
        ("transmit.rt", "        if self.done {\n            return None;\n        }\n", "", "transmit-impl-Connection-fill", "returns-clause-silent", None),
    ],
}

# These are proved, as no contract speaks of what they break.
UNSEEN = []
