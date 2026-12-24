//! A recording's cursor over the real window, and what a reader of parts shares. A child of moq-hls's `export/segments.rs`, whose cursor is private.

use super::super::{nanos, span};
use super::super::rendition::Cut;
use super::{Cursor, Next, Parts, Producer};
use crate::open::put;

pub(crate) struct Reader(Cursor);

impl Reader {
    pub(crate) fn open(producer: &Producer) -> Self {
        Self(Cursor::open(&producer.state.read()))
    }

    pub(crate) fn read(&mut self, producer: &Producer, is_served: bool, out: &mut Vec<u8>) {
        match self.0.row(&producer.state.read()) {
            Err(_) => out.push(1),
            Ok(Next::Pending) => out.push(2),
            Ok(Next::Done) => out.push(3),
            Ok(Next::Ready(row)) => {
                put(row.segment.into(), out);
                put(span(row.pts).as_nanos(), out);
                put(row.end.as_nanos(), out);
                put(nanos(row.media), out);
                if is_served || row.stop {
                    self.0.emit();
                    out.push(4);
                } else {
                    out.push(5 + u8::from(self.0.skip(row.segment).is_ok()));
                }
            }
        }
    }
}

pub(crate) fn cut(parts: &Parts) -> &Cut {
    parts.cut()
}
