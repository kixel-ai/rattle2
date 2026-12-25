//! A recording's cursor over the real window, and what a reader of parts shares. A child of moq-hls's `export/segments.rs`, whose cursor is private.

use super::super::rendition::Cut;
use super::{Cursor, Duration, Next, Parts, Producer, Row};

/// The cursor of a recording over the rows of one identity.
#[derive(Clone)]
pub(crate) struct Reader(Cursor);

/// What it finds.
pub(crate) enum Found {
    Row(Row),
    Pending,
    /// The identity lists no more, as it failed or not.
    Done {
        is_failed: bool,
    },
    Lost,
}

impl Reader {
    pub(crate) fn open(producer: &Producer) -> Self {
        Self(Cursor::open(&producer.state.read()))
    }

    pub(crate) fn next(&mut self, producer: &Producer) -> Found {
        let state = producer.state.read();
        match self.0.row(&state) {
            Err(_) => Found::Lost,
            Ok(Next::Pending) => Found::Pending,
            Ok(Next::Done) => Found::Done {
                is_failed: state.failure().is_some(),
            },
            Ok(Next::Ready(row)) => Found::Row(row),
        }
    }

    /// Whether it has media still to read.
    pub(crate) fn wants_media(&self, producer: &Producer) -> bool {
        let mut it = self.clone();
        loop {
            match it.next(producer) {
                Found::Row(row) if row.stop => it.emit(),
                Found::Row(_) | Found::Lost => return true,
                Found::Pending | Found::Done { .. } => return false,
            }
        }
    }

    /// No row may be skipped anymore.
    pub(crate) fn read(&mut self) {
        self.0.read();
    }

    pub(crate) fn emit(&mut self) {
        self.0.emit();
    }

    pub(crate) fn skip(&mut self, row: &Row) -> bool {
        self.0.skip(row.segment).is_ok()
    }
}

/// How many rows with media it has, and how long that lasts.
pub(crate) fn media(producer: &Producer) -> (usize, Duration) {
    let state = producer.state.read();
    (state.media_count, state.media_duration)
}

pub(crate) fn cut(parts: &Parts) -> &Cut {
    parts.cut()
}
