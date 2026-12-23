use crate::Error;

/// Numbers by keys that a peer picks, in the order in which they came.
///
/// It hashes with SipHash and random keys, so that a peer can't pick keys that collide.
pub struct PeerMap(moq_model::PeerMap);

impl PeerMap {
    /// Takes new random keys from the system.
    pub fn new() -> Result<Self, Error> {
        let random = || getrandom::u64().map_err(|_| Error::NoRandom);
        Ok(Self(moq_model::PeerMap::new(random()?, random()?)))
    }

    /// How many keys it has.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether it has no keys.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Makes the key the newest, and returns what it had.
    pub fn insert(&mut self, key: &[u8], value: u64) -> Option<u64> {
        self.0.insert(key, value)
    }

    /// What the key has.
    pub fn get(&self, key: &[u8]) -> Option<u64> {
        self.0.get(key)
    }

    /// Takes the key out, and returns what it had.
    pub fn remove(&mut self, key: &[u8]) -> Option<u64> {
        self.0.remove(key)
    }

    /// Takes the oldest key out.
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        self.0.pop()
    }
}
