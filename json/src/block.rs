//! Writes one value as the block that the core takes: each member of an array or an object has a header of 8 bytes, its key and
//! its payload, and an object's members ascend by key.
//!
//! The core checks each block, so a mistake here could at most give another value.

use moq_json::header;

use crate::Error;

pub(crate) const NULL: u64 = 0;
pub(crate) const FALSE: u64 = 1;
pub(crate) const TRUE: u64 = 2;
pub(crate) const UNSIGNED: u64 = 3;
pub(crate) const NEGATIVE: u64 = 4;
pub(crate) const FLOAT: u64 = 5;
pub(crate) const STRING: u64 = 6;
pub(crate) const ARRAY: u64 = 7;
pub(crate) const OBJECT: u64 = 8;

/// The size of a header.
const HEADER: usize = 8;

/// The most arrays and objects inside each other, as for the core. Writing ends there too, so that no value can overflow the
/// stack.
const MAX_DEPTH: u32 = 127;

/// The bytes of a block that is being written.
#[derive(Default)]
pub(crate) struct Block {
    bytes: Vec<u8>,
    /// Another block, for the members in order.
    sorted: Vec<u8>,
    /// An object has a key that is before the last one.
    unsorted: bool,
    limit: usize,
    depth: u32,
}

/// Where a member starts. The bytes after its header are its key, until its payload is written.
#[derive(Clone, Copy)]
pub(crate) struct Place(usize);

/// An array or an object that is being written.
pub(crate) struct Open {
    place: Place,
    tag: u64,
    key_len: usize,
    /// Where its members start.
    start: usize,
    /// Where the last key is.
    last: Option<(usize, usize)>,
}

impl Block {
    /// Has `write` write a value to an empty block, and gives that with its members in order. It has at most `limit` bytes.
    pub(crate) fn value(
        &mut self,
        limit: usize,
        write: impl FnOnce(&mut Self, Place) -> Result<(), Error>,
    ) -> Result<&[u8], Error> {
        self.bytes.clear();
        self.unsorted = false;
        self.limit = limit;
        self.depth = 0;
        let place = self.member(b"")?;
        write(self, place)?;
        if !self.unsorted {
            return Ok(&self.bytes);
        }
        self.sorted.clear();
        sort(&self.bytes, ARRAY, &mut self.sorted, &mut Vec::new())?;
        Ok(&self.sorted)
    }

    #[inline(always)]
    fn push(&mut self, bytes: &[u8]) -> Result<(), Error> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(Error::TooLarge);
        }
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }

    /// Starts a member.
    #[inline(always)]
    pub(crate) fn member(&mut self, key: &[u8]) -> Result<Place, Error> {
        let place = Place(self.bytes.len());
        self.push(&[0; HEADER])?;
        self.push(key)?;
        Ok(place)
    }

    /// Writes the header of a member whose key and payload are there.
    #[inline(always)]
    fn seal(&mut self, place: Place, key_len: usize, tag: u64, size: usize) -> Result<(), Error> {
        let word = header(key_len, tag, size).ok_or(Error::TooLarge)?;
        let header = self
            .bytes
            .get_mut(place.0..)
            .and_then(|it| it.first_chunk_mut());
        *header.ok_or(Error::TooLarge)? = word.to_le_bytes();
        Ok(())
    }

    /// How long the key of a member is that has no payload yet.
    #[inline(always)]
    fn key_len(&self, place: Place) -> usize {
        self.bytes
            .len()
            .saturating_sub(place.0)
            .saturating_sub(HEADER)
    }

    /// Ends a member that has no others inside.
    #[inline(always)]
    pub(crate) fn leaf(&mut self, place: Place, tag: u64, payload: &[u8]) -> Result<(), Error> {
        self.seal(place, self.key_len(place), tag, payload.len())?;
        self.push(payload)
    }

    #[inline(always)]
    pub(crate) fn integer(&mut self, place: Place, it: i64) -> Result<(), Error> {
        let tag = if it < 0 { NEGATIVE } else { UNSIGNED };
        self.leaf(place, tag, &it.to_le_bytes())
    }

    #[inline(always)]
    pub(crate) fn float(&mut self, place: Place, it: f64) -> Result<(), Error> {
        if !it.is_finite() {
            return self.leaf(place, NULL, &[]);
        }
        self.leaf(place, FLOAT, &it.to_bits().to_le_bytes())
    }

    /// Starts an array or an object.
    pub(crate) fn open(&mut self, place: Place, tag: u64) -> Result<Open, Error> {
        if self.depth >= MAX_DEPTH {
            return Err(Error::TooDeep);
        }
        self.depth = self.depth.saturating_add(1);
        let start = self.bytes.len();
        Ok(Open {
            place,
            tag,
            key_len: self.key_len(place),
            start,
            last: None,
        })
    }

    /// Starts a member of an object.
    #[inline(always)]
    pub(crate) fn entry(&mut self, open: &mut Open, key: &[u8]) -> Result<Place, Error> {
        if let Some((from, to)) = open.last {
            // A key that is there twice stays, for the core to refuse it.
            self.unsorted |= self.bytes.get(from..to).is_some_and(|last| last > key);
        }
        let place = self.member(key)?;
        let to = self.bytes.len();
        open.last = Some((to.saturating_sub(key.len()), to));
        Ok(place)
    }

    pub(crate) fn close(&mut self, open: Open) -> Result<(), Error> {
        self.depth = self.depth.saturating_sub(1);
        self.seal(
            open.place,
            open.key_len,
            open.tag,
            self.bytes.len().saturating_sub(open.start),
        )
    }
}

/// A member of a block that was just written.
#[derive(Clone, Copy)]
struct Member<'a> {
    tag: u64,
    /// Its header and its key.
    head: &'a [u8],
    key: &'a [u8],
    payload: &'a [u8],
}

/// The first member, and those after it.
#[inline(always)]
fn first(members: &[u8]) -> Option<(Member<'_>, &[u8])> {
    let word = u64::from_le_bytes(*members.first_chunk()?);
    let key_len = usize::try_from(word & 0xfff_ffff).ok()?;
    let (head, after) = members.split_at_checked(HEADER.checked_add(key_len)?)?;
    let (payload, rest) = after.split_at_checked(usize::try_from(word >> 32).ok()?)?;
    let member = Member {
        tag: word >> 28 & 15,
        head,
        key: head.get(HEADER..)?,
        payload,
    };
    Some((member, rest))
}

/// Appends the members to `out` with those of each object in order. It copies each byte once, so that nesting, which a stranger
/// picks, doesn't add to the cost.
fn sort<'a>(
    members: &'a [u8],
    tag: u64,
    out: &mut Vec<u8>,
    found: &mut Vec<Member<'a>>,
) -> Result<(), Error> {
    let broken = || Error::from(moq_json::Error::Refused(moq_json::Refusal::Malformed));
    let base = found.len();
    let mut rest = members;
    while !rest.is_empty() {
        let (member, after) = first(rest).ok_or_else(broken)?;
        found.push(member);
        rest = after;
    }
    if tag == OBJECT {
        found
            .get_mut(base..)
            .ok_or_else(broken)?
            .sort_by(|a, b| a.key.cmp(b.key));
    }
    for index in base..found.len() {
        let member = *found.get(index).ok_or_else(broken)?;
        out.extend_from_slice(member.head);
        if member.tag == ARRAY || member.tag == OBJECT {
            sort(member.payload, member.tag, out, found)?;
        } else {
            out.extend_from_slice(member.payload);
        }
    }
    found.truncate(base);
    Ok(())
}
