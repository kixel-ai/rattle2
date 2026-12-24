//! A value that the core holds, for `serde` to write or to make a type of.

use std::fmt;

use moq_json::{Elements, Members, next_element, next_member};
use serde::de::value::StrDeserializer;
use serde::de::{self, Deserialize, DeserializeSeed, IntoDeserializer, Unexpected, Visitor};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

use crate::Error;

/// A value that a [`Decoder`](crate::Decoder) or an [`Encoder`](crate::Encoder) has.
///
/// It serializes with the members of each object in order.
#[derive(Clone, Copy)]
pub struct Value<'a>(pub(crate) moq_json::Value<'a>);

impl<'a> Value<'a> {
    /// Makes a `T` of it, which may borrow its strings.
    pub fn decode<T: Deserialize<'a>>(self) -> Result<T, Error> {
        T::deserialize(self)
    }
}

impl fmt::Debug for Value<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&serde_json::to_string(self).map_err(|_| fmt::Error)?)
    }
}

impl Serialize for Value<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            moq_json::Value::Null => to.serialize_unit(),
            moq_json::Value::Boolean(it) => to.serialize_bool(it),
            moq_json::Value::Unsigned(it) => to.serialize_u64(it),
            moq_json::Value::Negative(it) => to.serialize_i64(it.cast_signed()),
            moq_json::Value::Float(it) => to.serialize_f64(f64::from_bits(it)),
            moq_json::Value::String(it) => to.serialize_str(it),
            moq_json::Value::Array(mut elements) => {
                let mut to = to.serialize_seq(None)?;
                while let Some((it, rest)) = next_element(elements) {
                    to.serialize_element(&Value(it))?;
                    elements = rest;
                }
                to.end()
            }
            moq_json::Value::Object(mut members) => {
                let mut to = to.serialize_map(None)?;
                while let Some((key, it, rest)) = next_member(members) {
                    to.serialize_entry(key, &Value(it))?;
                    members = rest;
                }
                to.end()
            }
        }
    }
}

impl<'a> Value<'a> {
    fn unexpected(self) -> Unexpected<'a> {
        match self.0 {
            moq_json::Value::Null => Unexpected::Unit,
            moq_json::Value::Boolean(it) => Unexpected::Bool(it),
            moq_json::Value::Unsigned(it) => Unexpected::Unsigned(it),
            moq_json::Value::Negative(it) => Unexpected::Signed(it.cast_signed()),
            moq_json::Value::Float(it) => Unexpected::Float(f64::from_bits(it)),
            moq_json::Value::String(it) => Unexpected::Str(it),
            moq_json::Value::Array(_) => Unexpected::Seq,
            moq_json::Value::Object(_) => Unexpected::Map,
        }
    }
}

/// The values of an array that are still to be read.
struct Seq<'a>(Elements<'a>);

impl<'a> de::SeqAccess<'a> for Seq<'a> {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'a>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        let Some((it, rest)) = next_element(self.0) else {
            return Ok(None);
        };
        self.0 = rest;
        seed.deserialize(Value(it)).map(Some)
    }
}

/// The members of an object that are still to be read, and the value of the last key.
struct Map<'a> {
    members: Members<'a>,
    value: Option<Value<'a>>,
}

impl<'a> de::MapAccess<'a> for Map<'a> {
    type Error = Error;

    fn next_key_seed<T: DeserializeSeed<'a>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Error> {
        let Some((key, it, rest)) = next_member(self.members) else {
            return Ok(None);
        };
        self.members = rest;
        self.value = Some(Value(it));
        seed.deserialize(Key(key)).map(Some)
    }

    fn next_value_seed<T: DeserializeSeed<'a>>(&mut self, seed: T) -> Result<T::Value, Error> {
        let it = self
            .value
            .take()
            .ok_or_else(|| Error::Json("a value has no key".to_owned()))?;
        seed.deserialize(it)
    }
}

/// The value of an enum, whose variant is a string or the only key of an object.
struct Enum<'a> {
    name: &'a str,
    value: Option<Value<'a>>,
}

impl<'a> de::EnumAccess<'a> for Enum<'a> {
    type Error = Error;
    type Variant = Self;

    fn variant_seed<T: DeserializeSeed<'a>>(self, seed: T) -> Result<(T::Value, Self), Error> {
        let name: StrDeserializer<'_, Error> = self.name.into_deserializer();
        Ok((seed.deserialize(name)?, self))
    }
}

impl<'a> Enum<'a> {
    fn value(&self, expected: &str) -> Result<Value<'a>, Error> {
        self.value
            .ok_or_else(|| de::Error::invalid_type(Unexpected::UnitVariant, &expected))
    }
}

impl<'a> de::VariantAccess<'a> for Enum<'a> {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        self.value.map_or(Ok(()), Value::decode)
    }

    fn newtype_variant_seed<T: DeserializeSeed<'a>>(self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(self.value("newtype variant")?)
    }

    fn tuple_variant<V: Visitor<'a>>(self, _: usize, visitor: V) -> Result<V::Value, Error> {
        match self.value("tuple variant")? {
            Value(moq_json::Value::Array(it)) => array(it, visitor),
            it => Err(de::Error::invalid_type(it.unexpected(), &"tuple variant")),
        }
    }

    fn struct_variant<V: Visitor<'a>>(
        self,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self.value("struct variant")? {
            Value(moq_json::Value::Object(it)) => object(it, visitor),
            it => Err(de::Error::invalid_type(it.unexpected(), &"struct variant")),
        }
    }
}

fn array<'a, V: Visitor<'a>>(it: Elements<'a>, visitor: V) -> Result<V::Value, Error> {
    let mut seq = Seq(it);
    let value = visitor.visit_seq(&mut seq)?;
    if next_element(seq.0).is_some() {
        return Err(Error::Json(
            "the array has more elements than expected".to_owned(),
        ));
    }
    Ok(value)
}

fn object<'a, V: Visitor<'a>>(members: Members<'a>, visitor: V) -> Result<V::Value, Error> {
    let mut map = Map {
        members,
        value: None,
    };
    let value = visitor.visit_map(&mut map)?;
    if next_member(map.members).is_some() {
        return Err(Error::Json(
            "the object has more members than expected".to_owned(),
        ));
    }
    Ok(value)
}

impl<'a> de::Deserializer<'a> for Value<'a> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'a>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.0 {
            moq_json::Value::Null => visitor.visit_unit(),
            moq_json::Value::Boolean(it) => visitor.visit_bool(it),
            moq_json::Value::Unsigned(it) => visitor.visit_u64(it),
            moq_json::Value::Negative(it) => visitor.visit_i64(it.cast_signed()),
            moq_json::Value::Float(it) => visitor.visit_f64(f64::from_bits(it)),
            moq_json::Value::String(it) => visitor.visit_borrowed_str(it),
            moq_json::Value::Array(it) => array(it, visitor),
            moq_json::Value::Object(it) => object(it, visitor),
        }
    }

    fn deserialize_option<V: Visitor<'a>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.0 {
            moq_json::Value::Null => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'a>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'a>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self.0 {
            moq_json::Value::String(name) => visitor.visit_enum(Enum { name, value: None }),
            moq_json::Value::Object(members) => match next_member(members) {
                Some((name, it, rest)) if next_member(rest).is_none() => visitor.visit_enum(Enum {
                    name,
                    value: Some(Value(it)),
                }),
                _ => Err(de::Error::invalid_value(
                    Unexpected::Map,
                    &"map with a single key",
                )),
            },
            _ => Err(de::Error::invalid_type(self.unexpected(), &"string or map")),
        }
    }

    serde::forward_to_deserialize_any! {
        <V: Visitor<'a>>
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit unit_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}

/// A key, which is the text of a number or a boolean if the type wants one.
struct Key<'a>(&'a str);

impl Key<'_> {
    /// Whether it could be a number, without the space around it that a text may have.
    fn is_number(&self) -> bool {
        let key = self.0.as_bytes();
        key.first()
            .is_some_and(|it| it.is_ascii_digit() || *it == b'-')
            && key.last().is_some_and(u8::is_ascii_digit)
    }
}

macro_rules! numbers {
    ($($name:ident)*) => {$(
        fn $name<V: Visitor<'a>>(self, visitor: V) -> Result<V::Value, Error> {
            if !self.is_number() {
                return Err(de::Error::invalid_type(Unexpected::Str(self.0), &visitor));
            }
            let mut text = serde_json::Deserializer::from_str(self.0);
            let it = de::Deserializer::$name(&mut text, visitor)?;
            text.end()?;
            Ok(it)
        }
    )*};
}

impl<'a> de::Deserializer<'a> for Key<'a> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'a>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_borrowed_str(self.0)
    }

    numbers! {
        deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64 deserialize_i128 deserialize_u8 deserialize_u16
        deserialize_u32 deserialize_u64 deserialize_u128 deserialize_f32 deserialize_f64
    }

    fn deserialize_bool<V: Visitor<'a>>(self, visitor: V) -> Result<V::Value, Error> {
        match self.0 {
            "true" => visitor.visit_bool(true),
            "false" => visitor.visit_bool(false),
            _ => Err(de::Error::invalid_type(Unexpected::Str(self.0), &visitor)),
        }
    }

    fn deserialize_option<V: Visitor<'a>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'a>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'a>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_enum(Enum {
            name: self.0,
            value: None,
        })
    }

    serde::forward_to_deserialize_any! {
        <V: Visitor<'a>>
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}
