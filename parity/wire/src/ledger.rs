//! moq-net's own ledger, with the port's way to ask it.

#![allow(
    dead_code,
    reason = "it is a file of another crate, which uses more of it"
)]

include!(concat!(env!("OUT_DIR"), "/ledger.rs"));

#[derive(Clone, Copy)]
pub struct Keys {
    pub start: u64,
    pub end: u64,
}

impl From<Keys> for Range<u64> {
    fn from(keys: Keys) -> Self {
        keys.start..keys.end
    }
}

impl From<Range<u64>> for Keys {
    fn from(keys: Range<u64>) -> Self {
        Keys {
            start: keys.start,
            end: keys.end,
        }
    }
}

pub struct Gap {
    pub keys: Keys,
    pub since: Option<Instant>,
}

pub struct Change {
    pub revision: u64,
    pub keys: Keys,
}

/// Asked by the names that the port has.
pub(crate) struct Asked(Ledger);

impl std::ops::Deref for Asked {
    type Target = Ledger;

    fn deref(&self) -> &Ledger {
        &self.0
    }
}

impl std::ops::DerefMut for Asked {
    fn deref_mut(&mut self) -> &mut Ledger {
        &mut self.0
    }
}

impl Asked {
    pub fn new(grace: Duration) -> Self {
        Self(Ledger::new(grace))
    }

    pub fn proven() -> Self {
        Self(Ledger::proven())
    }

    pub fn account(&mut self, groups: Keys, now: Instant) {
        self.0.account(groups.into(), now);
    }

    pub fn account_under(&mut self, groups: Keys, began: u64, now: Instant) {
        self.0.account_under(groups.into(), began, now);
    }

    pub fn demand(&mut self, groups: Keys, now: Instant) {
        self.0.demand(groups.into(), now);
    }

    pub fn fold_oldest(&mut self) -> Option<Keys> {
        self.0.fold_oldest().map(Keys::from)
    }

    pub fn covers(&self, groups: Keys) -> bool {
        self.0.covers(groups.into())
    }

    pub fn revision(&self) -> u64 {
        self.0.changes.revision()
    }

    /// The port gives nothing for no keys, where moq-net's iterator may give a range without any.
    pub fn next_accounted(&self, groups: Keys, from: u64) -> Option<Keys> {
        let found = self
            .0
            .accounted(groups.into())
            .find(|it| !it.is_empty() && it.end > from);
        found.map(Keys::from)
    }

    pub fn next_gap(&self, groups: Keys, from: u64) -> Option<Gap> {
        let (keys, since) = self.0.gaps(groups.into()).find(|it| it.0.end > from)?;
        Some(Gap {
            keys: keys.into(),
            since,
        })
    }

    pub fn next_change(&self, revision: u64) -> Option<Change> {
        let keys = self.0.changes.since(revision).next()?;
        let (revision, _) = self.0.changes.changed.range(revision + 1..).next()?;
        Some(Change {
            revision: *revision,
            keys: keys.into(),
        })
    }
}
