//! Writes what `serde` serializes as a block, with the same value that `serde_json` would write.

use std::fmt::Write;

use serde::ser::{self, Serialize};

use crate::Error;
use crate::block::{ARRAY, Block, FALSE, NULL, OBJECT, Open, Place, STRING, TRUE, UNSIGNED};
use crate::text;

/// Writes one value.
pub(crate) struct Writer<'a> {
    block: &'a mut Block,
    place: Place,
    keys: &'a mut String,
}

/// Writes a value as the block's own. `keys` is a buffer.
pub(crate) fn value<T: Serialize + ?Sized>(
    block: &mut Block,
    place: Place,
    keys: &mut String,
    it: &T,
) -> Result<(), Error> {
    it.serialize(Writer { block, place, keys })
}

/// Structs of `serde_json` with these names have JSON text inside: a `RawValue`, and a `Number` with arbitrary precision.
const TEXT: [&str; 2] = [
    "$serde_json::private::RawValue",
    "$serde_json::private::Number",
];

/// Writes the members of an array or an object.
pub(crate) struct Members<'a> {
    block: &'a mut Block,
    keys: &'a mut String,
    open: Open,
    /// Another object around it, which names the variant of an enum.
    around: Option<Open>,
    /// The place for the value of the last key.
    next: Option<Place>,
}

impl<'a> Writer<'a> {
    fn open(self, tag: u64) -> Result<Members<'a>, Error> {
        let open = self.block.open(self.place, tag)?;
        Ok(Members {
            block: self.block,
            keys: self.keys,
            open,
            around: None,
            next: None,
        })
    }

    fn variant(self, name: &str, tag: u64) -> Result<Members<'a>, Error> {
        let mut around = self.block.open(self.place, OBJECT)?;
        let place = self.block.entry(&mut around, name.as_bytes())?;
        let open = self.block.open(place, tag)?;
        Ok(Members {
            block: self.block,
            keys: self.keys,
            open,
            around: Some(around),
            next: None,
        })
    }
}

impl Members<'_> {
    #[inline(always)]
    fn element<T: Serialize + ?Sized>(&mut self, it: &T) -> Result<(), Error> {
        let place = self.block.member(b"")?;
        value(self.block, place, self.keys, it)
    }

    #[inline(always)]
    fn entry<T: Serialize + ?Sized>(&mut self, key: &str, it: &T) -> Result<(), Error> {
        let place = self.block.entry(&mut self.open, key.as_bytes())?;
        value(self.block, place, self.keys, it)
    }

    fn close(self) -> Result<(), Error> {
        self.block.close(self.open)?;
        match self.around {
            Some(around) => self.block.close(around),
            None => Ok(()),
        }
    }
}

impl<'a> ser::Serializer for Writer<'a> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Members<'a>;
    type SerializeTuple = Members<'a>;
    type SerializeTupleStruct = Members<'a>;
    type SerializeTupleVariant = Members<'a>;
    type SerializeMap = Members<'a>;
    type SerializeStruct = Struct<'a>;
    type SerializeStructVariant = Members<'a>;

    fn serialize_bool(self, it: bool) -> Result<(), Error> {
        self.block
            .leaf(self.place, if it { TRUE } else { FALSE }, &[])
    }

    fn serialize_i8(self, it: i8) -> Result<(), Error> {
        self.serialize_i64(it.into())
    }

    fn serialize_i16(self, it: i16) -> Result<(), Error> {
        self.serialize_i64(it.into())
    }

    fn serialize_i32(self, it: i32) -> Result<(), Error> {
        self.serialize_i64(it.into())
    }

    fn serialize_i64(self, it: i64) -> Result<(), Error> {
        self.block.integer(self.place, it)
    }

    fn serialize_i128(self, it: i128) -> Result<(), Error> {
        match i64::try_from(it) {
            Ok(it) => self.serialize_i64(it),
            Err(_) if it > 0 => self.serialize_u128(it.unsigned_abs()),
            Err(_) => self.serialize_f64(it as f64),
        }
    }

    fn serialize_u8(self, it: u8) -> Result<(), Error> {
        self.serialize_u64(it.into())
    }

    fn serialize_u16(self, it: u16) -> Result<(), Error> {
        self.serialize_u64(it.into())
    }

    fn serialize_u32(self, it: u32) -> Result<(), Error> {
        self.serialize_u64(it.into())
    }

    fn serialize_u64(self, it: u64) -> Result<(), Error> {
        self.block.leaf(self.place, UNSIGNED, &it.to_le_bytes())
    }

    fn serialize_u128(self, it: u128) -> Result<(), Error> {
        match u64::try_from(it) {
            Ok(it) => self.serialize_u64(it),
            // The nearest one, which is what its text is read as.
            Err(_) => self.serialize_f64(it as f64),
        }
    }

    fn serialize_f32(self, it: f32) -> Result<(), Error> {
        if !it.is_finite() {
            return self.serialize_unit();
        }
        // Its shortest text is that of another `f64` than its own.
        self.keys.clear();
        write!(self.keys, "{it:e}").map_err(<Error as ser::Error>::custom)?;
        let it = self.keys.parse().map_err(<Error as ser::Error>::custom)?;
        self.block.float(self.place, it)
    }

    fn serialize_f64(self, it: f64) -> Result<(), Error> {
        self.block.float(self.place, it)
    }

    fn serialize_char(self, it: char) -> Result<(), Error> {
        self.serialize_str(it.encode_utf8(&mut [0; 4]))
    }

    fn serialize_str(self, it: &str) -> Result<(), Error> {
        self.block.leaf(self.place, STRING, it.as_bytes())
    }

    fn serialize_bytes(self, it: &[u8]) -> Result<(), Error> {
        it.serialize(self)
    }

    fn serialize_none(self) -> Result<(), Error> {
        self.serialize_unit()
    }

    fn serialize_some<T: Serialize + ?Sized>(self, it: &T) -> Result<(), Error> {
        it.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Error> {
        self.block.leaf(self.place, NULL, &[])
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        self.serialize_unit()
    }

    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
    ) -> Result<(), Error> {
        self.serialize_str(name)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        it: &T,
    ) -> Result<(), Error> {
        it.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        it: &T,
    ) -> Result<(), Error> {
        let mut members = self.open(OBJECT)?;
        members.entry(name, it)?;
        members.close()
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Members<'a>, Error> {
        self.open(ARRAY)
    }

    fn serialize_tuple(self, _: usize) -> Result<Members<'a>, Error> {
        self.open(ARRAY)
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Members<'a>, Error> {
        self.open(ARRAY)
    }

    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        _: usize,
    ) -> Result<Members<'a>, Error> {
        self.variant(name, ARRAY)
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Members<'a>, Error> {
        self.open(OBJECT)
    }

    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Struct<'a>, Error> {
        if TEXT.contains(&name) {
            return Ok(Struct::Text(self));
        }
        self.open(OBJECT).map(Struct::Members)
    }

    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        _: usize,
    ) -> Result<Members<'a>, Error> {
        self.variant(name, OBJECT)
    }
}

impl ser::SerializeSeq for Members<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, it: &T) -> Result<(), Error> {
        self.element(it)
    }

    fn end(self) -> Result<(), Error> {
        self.close()
    }
}

impl ser::SerializeTuple for Members<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, it: &T) -> Result<(), Error> {
        self.element(it)
    }

    fn end(self) -> Result<(), Error> {
        self.close()
    }
}

impl ser::SerializeTupleStruct for Members<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, it: &T) -> Result<(), Error> {
        self.element(it)
    }

    fn end(self) -> Result<(), Error> {
        self.close()
    }
}

impl ser::SerializeTupleVariant for Members<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, it: &T) -> Result<(), Error> {
        self.element(it)
    }

    fn end(self) -> Result<(), Error> {
        self.close()
    }
}

impl ser::SerializeMap for Members<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        self.keys.clear();
        key.serialize(Key(self.keys))?;
        self.next = Some(self.block.entry(&mut self.open, self.keys.as_bytes())?);
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, it: &T) -> Result<(), Error> {
        let place = self
            .next
            .take()
            .ok_or_else(|| Error::Json("a value has no key".to_owned()))?;
        value(self.block, place, self.keys, it)
    }

    fn end(self) -> Result<(), Error> {
        self.close()
    }
}

impl ser::SerializeStructVariant for Members<'_> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        it: &T,
    ) -> Result<(), Error> {
        self.entry(key, it)
    }

    fn end(self) -> Result<(), Error> {
        self.close()
    }
}

/// Writes a struct, or the JSON text that one of `serde_json` has.
pub(crate) enum Struct<'a> {
    Members(Members<'a>),
    Text(Writer<'a>),
}

impl ser::SerializeStruct for Struct<'_> {
    type Ok = ();
    type Error = Error;

    #[inline(always)]
    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        it: &T,
    ) -> Result<(), Error> {
        match self {
            Self::Members(members) => members.entry(key, it),
            Self::Text(writer) => {
                writer.keys.clear();
                it.serialize(Key(writer.keys))?;
                text::read(writer.block, writer.place, writer.keys.as_bytes())
            }
        }
    }

    fn end(self) -> Result<(), Error> {
        match self {
            Self::Members(members) => members.close(),
            Self::Text(_) => Ok(()),
        }
    }
}

/// Writes a key, which is a string or something with a short text.
struct Key<'a>(&'a mut String);

impl Key<'_> {
    fn text(self, it: impl std::fmt::Display) -> Result<(), Error> {
        write!(self.0, "{it}").map_err(ser::Error::custom)
    }
}

fn no_key<T>() -> Result<T, Error> {
    Err(Error::Json("a key has to be a string".to_owned()))
}

impl ser::Serializer for Key<'_> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = ser::Impossible<(), Error>;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = ser::Impossible<(), Error>;
    type SerializeStruct = ser::Impossible<(), Error>;
    type SerializeStructVariant = ser::Impossible<(), Error>;

    fn serialize_bool(self, it: bool) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_i8(self, it: i8) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_i16(self, it: i16) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_i32(self, it: i32) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_i64(self, it: i64) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_i128(self, it: i128) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_u8(self, it: u8) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_u16(self, it: u16) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_u32(self, it: u32) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_u64(self, it: u64) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_u128(self, it: u128) -> Result<(), Error> {
        self.text(it)
    }

    fn serialize_f32(self, it: f32) -> Result<(), Error> {
        self.0.push_str(&serde_json::to_string(&it)?);
        if it.is_finite() { Ok(()) } else { no_key() }
    }

    fn serialize_f64(self, it: f64) -> Result<(), Error> {
        self.0.push_str(&serde_json::to_string(&it)?);
        if it.is_finite() { Ok(()) } else { no_key() }
    }

    fn serialize_char(self, it: char) -> Result<(), Error> {
        self.0.push(it);
        Ok(())
    }

    fn serialize_str(self, it: &str) -> Result<(), Error> {
        self.0.push_str(it);
        Ok(())
    }

    fn serialize_bytes(self, _: &[u8]) -> Result<(), Error> {
        no_key()
    }

    fn serialize_none(self) -> Result<(), Error> {
        no_key()
    }

    fn serialize_some<T: Serialize + ?Sized>(self, it: &T) -> Result<(), Error> {
        it.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Error> {
        no_key()
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
        no_key()
    }

    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
    ) -> Result<(), Error> {
        self.serialize_str(name)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        it: &T,
    ) -> Result<(), Error> {
        it.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), Error> {
        no_key()
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Error> {
        no_key()
    }

    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, Error> {
        no_key()
    }

    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> {
        no_key()
    }

    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> {
        no_key()
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Error> {
        no_key()
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeStruct, Error> {
        no_key()
    }

    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, Error> {
        no_key()
    }
}
