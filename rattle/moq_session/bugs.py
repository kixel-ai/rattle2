"""Bugs for `session_parts`, `session_tracks` and `moq_session`, which `rattle/bugs.py` plants. `pair` are two endpoints that a script drives, and
`peer` is one with a peer that says what it wants. The interpreter's answers without the bug are what is expected."""

# What the interpreter takes is little, so it runs all scripts.
CASES = {}

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal or
# the proof of ours that fails), and whose recorded inputs show it, if any do.
BUGS = {
    "session_parts": [
        # Buffers whatever a session writes.
        ("pipe.rt", "        if bytes.len() > OUT_MAX - self.out.len() {", "        if bytes.len() > OUT_MAX {",
         "pipe-impl-Pipe-put", "invariant_of-self", None),
        # Ends a stream whose last bytes weren't written.
        ("pipe.rt", "!(self.ends && self.out.is_empty())", "!self.ends", "pipe-impl-Pipe-tell", "returns-clause-whole", None),
        # Buffers whatever a peer sends.
        ("inbox.rt", "bytes.len().min(IN_MAX - self.bytes.len())", "bytes.len().min(IN_MAX)",
         "inbox-impl-Inbox-take", "invariant_of-self", None),
        # Tells any number of gaps apart.
        ("cover.rt", "        if keys.len() <= RUNS_MAX {\n            self.keys = keys;\n        }", "        self.keys = keys;",
         "cover-impl-Cover-insert", "invariant_of-self", None),
    ],
    "session_tracks": [
        # Names a lost group before the first START.
        ("publish.rt", "if !self.answers.is_started() || !self.answers.pipe().is_open()", "if !self.answers.pipe().is_open()",
         "publish-impl-Publication-name_lost", "give_up-requires", None),
        # Answers a range twice.
        ("publish.rt", "if !self.answers.owes(self.range) || !self.answers.pipe().is_open()", "if !self.answers.pipe().is_open()",
         "publish-impl-Publication-resolve", "start-requires", None),
        # Ends a track twice.
        ("publish.rt", "if !self.answers.is_ended() && self.answers", "if self.answers", "publish-impl-Publication-end", "end-requires-clause-unnamed-1", None),
        # Finishes while the subscriber may still ask for more.
        ("publish.rt", "self.live == 0 && self.answers.is_heard()", "self.live == 0",
         "publish-impl-Publication-pump_or_fail", "finish-requires", None),
        # Remembers a lost group, and still counts its stream.
        ("publish.rt", "        self.live -= 1;\n        if let Some(lost) = lost {", "        if let Some(lost) = lost {",
         "publish-impl-Publication-end_group", "invariant_of-self", None),
        # Starts a frame within another.
        ("group_out.rt", "fn start(&mut self, len: u64) {\n        let is_ready = self.frames.is_named() && !self.frames.is_ended() && self.frames.left() == 0 &&",
         "fn start(&mut self, len: u64) {\n        let is_ready = self.frames.is_named() && !self.frames.is_ended() &&", "group_out-impl-GroupOut-start", "frame-requires", None),
        # Says twice that a group is whole.
        ("group_out.rt", "fn finish(&mut self, is_whole: bool) {\n        let is_ready = self.frames.is_named() && !self.frames.is_ended() &&",
         "fn finish(&mut self, is_whole: bool) {\n        let is_ready = self.frames.is_named() &&", "group_out-impl-GroupOut-finish", "end-requires", None),
        # Updates a subscription that ended its side.
        ("subscribe.rt", "!self.asks.is_asked() || !self.asks.pipe().is_open()", "!self.asks.is_asked()",
         "subscribe-impl-Subscription-update", "update-requires", None),
    ],
    "moq_session": [
        # Offers any number of tracks.
        ("session.rt", "        if self.offers.len() >= OFFERS_MAX {\n            return false;\n        }\n", "",
         "session-impl-Session-publish", "invariant_of-self", None),
        # Reads one message for ever.
        ("hear.rt", "        'messages: while left > 0 {\n            left -= 1;\n", "        'messages: while left > 0 {\n",
         "hear-impl-Session-recv_message", "messages-smaller", None),
        # Lets the peer open any number of streams.
        ("session.rt", "            streams: Table::bounded(STREAMS_MAX),", "            streams: Table::new(),",
         "session-impl-Session-new", "invariant_of-session", None),
    ],
}

# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Starts a range, and says nothing.
    ("session_tracks", "publish.rt", "        if !self.answers.start(self.range, start, largest, VERSION) {\n            return Err(StreamError::Internal);\n        }\n", "", "pair"),
    # Takes a GROUP that comes in pieces for a message that nobody may send.
    ("moq_session", "hear.rt", "            Role::Fresh(_) | Role::Group => rest.len(),\n", "", "peer"),
    # Leaves its half open after the peer asked it to stop.
    ("moq_session", "hear.rt", "            if let Some(pipe) = stream.pipe_mut() {\n                pipe.reset(code);\n            }\n        }\n        self.touch(id);", "        }\n        self.touch(id);", "peer"),
    # Is done with a subscription that still lacks groups.
    ("session_tracks", "subscribe.rt", "bound != u64::MAX && self.cover.has_all(from, bound)", "bound != u64::MAX", "peer"),
    # Takes a group that was cut short for a whole one.
    ("session_tracks", "group_in.rt", "if self.at == At::Over { engine.finish(group) }", "if self.has_frames || !self.has_frames { engine.finish(group) }", "peer"),
    # Says GROUP_END without a length first, which a subscriber takes for a frame.
    ("session_parts", "talk.rt", "self.pipe.varint(0, version) && self.pipe.varint(1, version)", "self.pipe.varint(1, version)", "pair"),
    # Shows a later group before the first one came.
    ("moq_session", "hear.rt", "                    engine.expect(it.track, start);\n", "", "peer"),
    # Takes a group past the track's end.
    ("session_tracks", "subscribe.rt", "Some(end) => key < end,", "Some(_) => true,", "peer"),
    # Forgets a group without frames whose stream ended before it could be read.
    ("moq_session", "hear.rt", "        let track = it.track;\n        if !self.begin(engine, id, track) {\n            return;\n        }\n", "", "pair"),
    # Ends one that can't be read yet, as one before it may still come.
    ("moq_session", "hear.rt", "        if !it.is_ready() {\n            return;\n        }\n        let track", "        let track", "peer"),
    # Gives a stream to whoever asks, and not to who waited for longer.
    ("moq_session", "hear.rt", "let has_turn = self.has_turn(id);", "let has_turn = true;", "pair"),
]

# What Rattle says of a linear value that nobody has any more.
LOST = "a value that can't be dropped is lost here"

# One at a time: a crate, a file, what to replace, by what, what Rattle has to say, and whose inputs show it if it can run.
ALONE = [
    # Has no stream for a group, and leaves the subscriber without the answer that it reads those with a stream after. None of
    # them ends, so none ever has one.
    ("session_tracks", "publish.rt", "        if self.is_resolved && (is_full || !has_room) {", "        if is_full || !has_room {", "goal returns-then-not-has_room", None),
    # Refuses a stream, and never ends its half.
    ("moq_session", "hear.rt", "                    Role::Over(Some(pipe))\n                }\n            },\n            Role::Fresh(None)", "                    Role::Over(None)\n                }\n            },\n            Role::Fresh(None)", LOST, None),
    # Forgets a stream with its half, or what the engine has for it.
    ("moq_session", "hear.rt", "        if stream.close(engine, 0).is_some() {\n            // The driver never heard how its half ended, so the peer would wait for it.\n            self.fail(SessionError::Internal);\n        }\n", "", LOST, None),
    # Ends a half that ended already.
    ("session_parts", "pipe.rt", "            Life::Over(ending) => ending,\n            Life::Told => return,", "            Life::Over(ending) => Half::open().reset(code),\n            Life::Told => return,", LOST, None),
]
