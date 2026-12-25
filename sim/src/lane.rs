/// One direction of a byte stream over a connection, which gives its bytes in order, holds few of them, and ends once: with all
/// of its bytes, or with a reset. `N` is what its receiver calls it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Lane<N> {
    /// What the receiver calls it, once it knows of it.
    pub receiver: Option<N>,
    /// Its place among those that the sender opened.
    pub order: usize,
    /// Whether it is one of two directions.
    pub is_bidi: bool,
    /// What is on its way.
    pub bytes: Vec<u8>,
    /// The sender has more.
    pub is_full: bool,
    /// The receiver takes nothing now.
    pub is_held: bool,
    /// The sender has no more.
    pub fin: bool,
    /// The sender gave it up, with this code.
    pub reset: Option<u32>,
    /// The receiver wants no more, with this code, and the sender didn't hear of it.
    pub stop: Option<u32>,
    /// Its opener wants no answer, and the peer hasn't heard of the stream.
    pub answer: Option<u32>,
    /// The receiver knows its end, or wants no more.
    pub is_over: bool,
}

impl<N> Lane<N> {
    /// An open one with nothing on its way.
    pub fn new(receiver: Option<N>, is_bidi: bool, order: usize) -> Lane<N> {
        Lane {
            receiver,
            order,
            is_bidi,
            bytes: Vec::new(),
            is_full: false,
            is_held: false,
            fin: false,
            reset: None,
            stop: None,
            answer: None,
            is_over: false,
        }
    }

    /// Takes the front of what the sender has, so that at most `room` bytes are on their way. Says how much.
    pub fn offer(&mut self, bytes: &[u8], room: usize) -> usize {
        let count = bytes.len().min(room.saturating_sub(self.bytes.len()));
        self.is_full = count < bytes.len();
        self.bytes.extend(&bytes[..count]);
        count
    }

    /// Whether bytes or the end can arrive.
    pub fn can_deliver(&self) -> bool {
        let has_more = !self.bytes.is_empty() || self.fin && !self.is_full;
        has_more && !self.is_over && !self.is_held
    }

    /// Whether a reset can arrive, which may overtake bytes.
    pub fn can_cut(&self) -> bool {
        self.reset.is_some() && !self.is_over
    }

    /// Whether the sender that waits can go on, with this much room.
    pub fn can_write(&self, room: usize) -> bool {
        self.is_full && self.bytes.len() < room && !self.is_over && self.reset.is_none()
    }

    /// Whether the end arrives with what arrived last.
    pub fn ends_now(&self) -> bool {
        self.fin && !self.is_over && !self.is_full && self.bytes.is_empty()
    }

    /// The receiver wants no more. Says whether that is news.
    pub fn refuse(&mut self, code: u32) -> bool {
        let is_news = !self.is_over;
        if is_news {
            self.is_over = true;
            self.stop = Some(code);
            self.bytes.clear();
        }
        is_news
    }
}

#[cfg(test)]
mod test;
