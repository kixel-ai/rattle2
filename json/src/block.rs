//! Writes one value as the block that the core takes: each member of an array or an object has a header of 8 bytes, its key and
//! its payload, and an object's members ascend by key.
//!
//! The core checks each block, so a mistake here could at most give another value.

use std::ops::Range;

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
    /// Room for members in order.
    sorted: Vec<u8>,
    spots: Vec<Spot>,
    /// How many bytes were moved to put objects in order.
    moved: usize,
    /// An object isn't in order yet.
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
    /// A key is before the last one.
    unsorted: bool,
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
        self.moved = 0;
        self.limit = limit;
        self.depth = 0;
        let place = self.member(b"")?;
        write(self, place)?;
        if !self.unsorted {
            return Ok(&self.bytes);
        }
        self.sorted.clear();
        self.spots.clear();
        let all = 0..self.bytes.len();
        sort(&self.bytes, all, ARRAY, &mut self.sorted, &mut self.spots)?;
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
            unsorted: false,
        })
    }

    /// Starts a member of an object.
    #[inline(always)]
    pub(crate) fn entry(&mut self, open: &mut Open, key: &[u8]) -> Result<Place, Error> {
        if let Some((from, to)) = open.last {
            // A key that is there twice stays, for the core to refuse it.
            open.unsorted |= self.bytes.get(from..to).is_some_and(|last| last > key);
        }
        let place = self.member(key)?;
        let to = self.bytes.len();
        open.last = Some((to.saturating_sub(key.len()), to));
        Ok(place)
    }

    pub(crate) fn close(&mut self, open: Open) -> Result<(), Error> {
        self.depth = self.depth.saturating_sub(1);
        let size = self.bytes.len().saturating_sub(open.start);
        self.seal(open.place, open.key_len, open.tag, size)?;
        if !open.unsorted {
            return Ok(());
        }
        // Objects inside each other would have the same bytes moved up to 127 times, and a stranger picks how they nest. So past
        // some, a last pass moves each byte once.
        self.moved = self.moved.saturating_add(size);
        if self.moved > self.bytes.len().saturating_mul(4) {
            self.unsorted = true;
            return Ok(());
        }
        let Self {
            bytes,
            sorted,
            spots,
            ..
        } = self;
        spots.clear();
        find(bytes, open.start..bytes.len(), OBJECT, spots)?;
        sorted.clear();
        for spot in spots.iter() {
            sorted.extend_from_slice(bytes.get(spot.start..spot.end).ok_or_else(broken)?);
        }
        bytes.truncate(open.start);
        bytes.extend_from_slice(sorted);
        Ok(())
    }
}

/// Where a member is in a block that was just written.
#[derive(Clone, Copy)]
struct Spot {
    tag: u64,
    start: usize,
    /// Where its payload starts, after its key.
    payload: usize,
    end: usize,
    /// The first bytes of its key, which mostly tell it from others.
    prefix: u64,
}

fn broken() -> Error {
    moq_json::Error::Refused(moq_json::Refusal::Malformed).into()
}

fn spot(bytes: &[u8], start: usize) -> Option<Spot> {
    let word = u64::from_le_bytes(*bytes.get(start..)?.first_chunk()?);
    let key = start.checked_add(HEADER)?;
    let payload = key.checked_add(usize::try_from(word & 0xfff_ffff).ok()?)?;
    let end = payload.checked_add(usize::try_from(word >> 32).ok()?)?;
    let key = bytes.get(key..payload)?;
    let prefix = key.first_chunk().copied().unwrap_or_else(|| {
        let mut short = [0; 8];
        short.iter_mut().zip(key).for_each(|(to, from)| *to = *from);
        short
    });
    Some(Spot {
        tag: word >> 28 & 15,
        start,
        payload,
        end,
        prefix: u64::from_be_bytes(prefix),
    })
}

/// Adds the members of an array or an object to `spots`, those of an object in order.
fn find(bytes: &[u8], members: Range<usize>, tag: u64, spots: &mut Vec<Spot>) -> Result<(), Error> {
    let base = spots.len();
    let mut at = members.start;
    while at < members.end {
        let spot = spot(bytes, at).ok_or_else(broken)?;
        at = spot.end;
        spots.push(spot);
    }
    if tag == OBJECT {
        let key = |it: &Spot| bytes.get(it.start.saturating_add(HEADER)..it.payload);
        let order = |a: &Spot, b: &Spot| a.prefix.cmp(&b.prefix).then_with(|| key(a).cmp(&key(b)));
        spots.get_mut(base..).ok_or_else(broken)?.sort_by(order);
    }
    Ok(())
}

/// Appends the members to `out` with those of each object in order.
fn sort(
    bytes: &[u8],
    members: Range<usize>,
    tag: u64,
    out: &mut Vec<u8>,
    spots: &mut Vec<Spot>,
) -> Result<(), Error> {
    let base = spots.len();
    find(bytes, members, tag, spots)?;
    for index in base..spots.len() {
        let spot = *spots.get(index).ok_or_else(broken)?;
        out.extend_from_slice(bytes.get(spot.start..spot.payload).ok_or_else(broken)?);
        if spot.tag == ARRAY || spot.tag == OBJECT {
            sort(bytes, spot.payload..spot.end, spot.tag, out, spots)?;
        } else {
            out.extend_from_slice(bytes.get(spot.payload..spot.end).ok_or_else(broken)?);
        }
    }
    spots.truncate(base);
    Ok(())
}
