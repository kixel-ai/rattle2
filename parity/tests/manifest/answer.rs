//! What the programs in Rattle write.

pub struct Answer(pub std::vec::IntoIter<u8>);

impl Answer {
    pub fn byte(&mut self) -> u8 {
        self.0.next().expect("another byte")
    }

    pub fn number(&mut self) -> u64 {
        u64::from_le_bytes(core::array::from_fn(|_| self.byte()))
    }

    pub fn count(&mut self) -> usize {
        usize::try_from(self.number()).expect("64 bits")
    }

    pub fn bytes(&mut self) -> Vec<u8> {
        let length = self.count();
        self.0.by_ref().take(length).collect()
    }

    pub fn text(&mut self) -> String {
        String::from_utf8(self.bytes()).expect("a text of a text")
    }

    pub fn list<T>(&mut self, one: fn(&mut Self) -> T) -> Vec<T> {
        (0..self.count()).map(|_| one(self)).collect()
    }
}
