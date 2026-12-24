//! Reads JSON text into a block.

use std::fmt;

use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};

use crate::Error;
use crate::block::{ARRAY, Block, FALSE, NULL, OBJECT, Open, Place, STRING, TRUE, UNSIGNED};

/// Reads the text of one value.
pub(crate) fn read(block: &mut Block, place: Place, text: &[u8]) -> Result<(), Error> {
    let mut failure = None;
    let mut text = serde_json::Deserializer::from_slice(text);
    let read = Reader {
        block,
        place,
        failure: &mut failure,
    }
    .deserialize(&mut text);
    match read.and_then(|()| text.end()) {
        Ok(()) => Ok(()),
        Err(error) => Err(failure.unwrap_or_else(|| error.into())),
    }
}

/// Reads one value.
struct Reader<'a> {
    block: &'a mut Block,
    place: Place,
    /// What `serde_json`'s error can't tell.
    failure: &'a mut Option<Error>,
}

impl Reader<'_> {
    #[inline(always)]
    fn leaf<E: de::Error>(self, tag: u64, payload: &[u8]) -> Result<(), E> {
        self.block
            .leaf(self.place, tag, payload)
            .map_err(|error| fail(self.failure, error))
    }
}

#[cold]
fn fail<E: de::Error>(failure: &mut Option<Error>, error: Error) -> E {
    let message = E::custom(&error);
    *failure = Some(error);
    message
}

impl<'de> DeserializeSeed<'de> for Reader<'_> {
    type Value = ();

    fn deserialize<D: de::Deserializer<'de>>(self, text: D) -> Result<(), D::Error> {
        text.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Reader<'_> {
    type Value = ();

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("a value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<(), E> {
        self.leaf(NULL, &[])
    }

    fn visit_bool<E: de::Error>(self, it: bool) -> Result<(), E> {
        self.leaf(if it { TRUE } else { FALSE }, &[])
    }

    fn visit_i64<E: de::Error>(self, it: i64) -> Result<(), E> {
        self.block
            .integer(self.place, it)
            .map_err(|error| fail(self.failure, error))
    }

    fn visit_u64<E: de::Error>(self, it: u64) -> Result<(), E> {
        self.leaf(UNSIGNED, &it.to_le_bytes())
    }

    fn visit_f64<E: de::Error>(self, it: f64) -> Result<(), E> {
        self.block
            .float(self.place, it)
            .map_err(|error| fail(self.failure, error))
    }

    fn visit_str<E: de::Error>(self, it: &str) -> Result<(), E> {
        self.leaf(STRING, it.as_bytes())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut elements: A) -> Result<(), A::Error> {
        let Self {
            block,
            place,
            failure,
        } = self;
        let open = block
            .open(place, ARRAY)
            .map_err(|error| fail(failure, error))?;
        loop {
            let element = Element { block, failure };
            if elements.next_element_seed(element)?.is_none() {
                break;
            }
        }
        block.close(open).map_err(|error| fail(failure, error))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<(), A::Error> {
        let Self {
            block,
            place,
            failure,
        } = self;
        let mut open = block
            .open(place, OBJECT)
            .map_err(|error| fail(failure, error))?;
        while let Some(place) = members.next_key_seed(Key {
            block,
            open: &mut open,
            failure,
        })? {
            members.next_value_seed(Reader {
                block,
                place,
                failure,
            })?;
        }
        block.close(open).map_err(|error| fail(failure, error))
    }
}

/// Reads an element of an array, if there is another.
struct Element<'a> {
    block: &'a mut Block,
    failure: &'a mut Option<Error>,
}

impl<'de> DeserializeSeed<'de> for Element<'_> {
    type Value = ();

    #[inline(always)]
    fn deserialize<D: de::Deserializer<'de>>(self, text: D) -> Result<(), D::Error> {
        let place = self
            .block
            .member(b"")
            .map_err(|error| fail(self.failure, error))?;
        text.deserialize_any(Reader {
            block: self.block,
            place,
            failure: self.failure,
        })
    }
}

/// Reads a key of an object.
struct Key<'a> {
    block: &'a mut Block,
    open: &'a mut Open,
    failure: &'a mut Option<Error>,
}

impl<'de> DeserializeSeed<'de> for Key<'_> {
    type Value = Place;

    #[inline(always)]
    fn deserialize<D: de::Deserializer<'de>>(self, text: D) -> Result<Place, D::Error> {
        text.deserialize_str(self)
    }
}

impl Visitor<'_> for Key<'_> {
    type Value = Place;

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("a key")
    }

    #[inline(always)]
    fn visit_str<E: de::Error>(self, key: &str) -> Result<Place, E> {
        self.block
            .entry(self.open, key.as_bytes())
            .map_err(|error| fail(self.failure, error))
    }
}
