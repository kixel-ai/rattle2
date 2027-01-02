//! MIR as a package has it, with every word that `mirtext` writes. [`super::decode`] says which of them we can translate.

use serde::de::{Deserialize, Deserializer, Error, SeqAccess, Visitor};
use serde::{Deserialize as Derive, de};
use std::fmt;

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Item<'a> {
    Function(Function<'a>),
    Type(Definition<'a>),
    Impl(Impl<'a>),
    Static(Static<'a>),
    ThreadLocal(ThreadLocal<'a>),
    /// A function without MIR.
    Missing(&'a str),
}

impl<'a> Item<'a> {
    pub(super) fn key(&self) -> (std::mem::Discriminant<Self>, &'a str) {
        let name = match self {
            // A missing function occupies the same name as a definition.
            Self::Function(it) => {
                return (std::mem::discriminant(&Self::Missing(it.name)), it.name);
            }
            Self::Type(it) => it.name,
            Self::Impl(it) => it.name,
            Self::Static(it) => it.name,
            Self::ThreadLocal(it) => it.name,
            Self::Missing(it) => it,
        };
        (std::mem::discriminant(self), name)
    }
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Function<'a> {
    pub body: Vec<Statement<'a>>,
    /// Where a coroutine goes on: its state, a local and how many labels it has.
    #[serde(deserialize_with = "Option::deserialize")]
    pub entry: Option<(Place<'a>, usize, u64)>,
    pub generics: Generics<'a>,
    pub hint: Vec<&'a str>,
    pub name: &'a str,
    pub parameters: Vec<&'a str>,
    pub result: &'a str,
    pub variables: Vec<&'a str>,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Generics<'a> {
    pub parameters: usize,
    pub terms: Vec<Term<'a>>,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Term<'a> {
    Type(&'a str),
    FixedArray(&'a str, u64),
    FixedSimd(&'a str, u64),
    Simd(usize, usize),
    MaybeUninit(&'a str),
    Named(&'a str, Vec<usize>),
    Impl(&'a str, Vec<usize>),
    Apply(usize, Vec<usize>),
    Const(u64),
    Array(usize, usize),
    Part(usize, usize),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Definition<'a> {
    pub align: u64,
    pub discriminants: Vec<i64>,
    pub generics: Generics<'a>,
    pub hides_niche: bool,
    pub name: &'a str,
    pub orders: Vec<Vec<usize>>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub tag: Option<&'a str>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub valid: Option<(u64, u64)>,
    pub variants: Vec<Vec<&'a str>>,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Impl<'a> {
    pub constants: Vec<ImplConstant<'a>>,
    pub generics: Generics<'a>,
    pub methods: Vec<(&'a str, Vec<usize>)>,
    pub name: &'a str,
    pub parts: Vec<usize>,
    #[serde(rename = "trait")]
    pub trait_name: &'a str,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum ImplConstant<'a> {
    Static(&'a str),
    Forwarded(usize, &'a str, usize),
    Parameter(usize),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Static<'a> {
    pub initial: Constant<'a>,
    pub name: &'a str,
    pub terms: Vec<Term<'a>>,
    #[serde(rename = "type")]
    pub ty: &'a str,
    pub writable: bool,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct ThreadLocal<'a> {
    pub name: &'a str,
    pub terms: Vec<Term<'a>>,
    #[serde(rename = "type")]
    pub ty: &'a str,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Constant<'a> {
    Scalar(&'a str, Bits),
    Construct(&'a str, usize, Vec<Constant<'a>>),
    /// In hexadecimal digits.
    Bytes(&'a str, usize, &'a str),
    Function(&'a str, Vec<usize>),
    Table(usize),
    Static(&'a str, u64),
    Repeat(&'a str, u64, Box<Constant<'a>>),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Statement<'a> {
    Assign(usize, Rvalue<'a>),
    Store(Place<'a>, Operand<'a>),
    Call(usize, Callee<'a>, Vec<Operand<'a>>),
    WithStorage(usize, &'a str, Vec<Statement<'a>>),
    Cond(Operand<'a>, Vec<Statement<'a>>, Vec<Statement<'a>>),
    Switch(
        Operand<'a>,
        Vec<(Vec<Bits>, Vec<Statement<'a>>)>,
        Vec<Statement<'a>>,
    ),
    Block(Vec<Statement<'a>>),
    Loop(Vec<Statement<'a>>),
    Exit(usize),
    Return(Operand<'a>),
    Bulk(usize, &'a str, Vec<Operand<'a>>),
    ReadConstant(usize, Generic<'a>, &'a str, usize),
    WithWitness(Box<Opened<'a>>),
    Label(u64),
    Abort(&'a str),
    Unreachable,
    Vector(usize, Vector<'a>),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Opened<'a> {
    pub body: Vec<Statement<'a>>,
    /// The number of the first of the variables.
    pub first: usize,
    pub table: Operand<'a>,
    pub terms: Vec<Term<'a>>,
    #[serde(rename = "trait")]
    pub trait_name: &'a str,
    pub variables: Vec<&'a str>,
    pub witness: usize,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Vector<'a> {
    EachLane(Rvalue<'a>),
    AllOnesIf(Rvalue<'a>),
    FromArray(Operand<'a>),
    ToArray(Operand<'a>),
    ToBitmask(Operand<'a>),
    Select(&'a str, Operand<'a>, Operand<'a>, Operand<'a>),
    Fold(&'a str, Operand<'a>, Operand<'a>),
    Shuffle(Operand<'a>, Operand<'a>, Vec<usize>),
    Swizzle(Operand<'a>, Operand<'a>),
    Sha256Rounds(Operand<'a>, Operand<'a>),
    Sha256Schedule(Operand<'a>),
    /// One that no translator has a rule for.
    Other(&'a str),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Callee<'a> {
    Function(&'a str, Vec<Generic<'a>>),
    Method(Generic<'a>, &'a str, usize, Vec<Generic<'a>>),
    Indirect(Operand<'a>),
    IndirectC(Operand<'a>),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Rvalue<'a> {
    Operand(Operand<'a>),
    Unary(&'a str, &'a str, Operand<'a>),
    Binary(&'a str, &'a str, Operand<'a>, Operand<'a>),
    Cast(&'a str, &'a str, &'a str, Operand<'a>),
    Construct(&'a str, usize, Vec<Operand<'a>>),
    Extract(Operand<'a>, usize, usize),
    VariantOf(Operand<'a>),
    Load(Place<'a>),
    AddressOf(Place<'a>),
    VariantAt(Place<'a>),
    SizeOf(&'a str),
    AlignOf(&'a str),
    FunctionPointer(Callee<'a>),
    StaticPointer(&'a str),
    ThreadLocalPointer(&'a str),
    CFunctionPointer(&'a str),
    TablePointer(usize),
    ConstValue(usize),
    SizeFrom(Generic<'a>),
    AlignFrom(Generic<'a>),
    IsSame(Generic<'a>, Generic<'a>),
    MulAdd(&'a str, &'a str, Operand<'a>, Operand<'a>, Operand<'a>),
    ChooseBits(&'a str, Operand<'a>),
    Intrinsic(&'a str, Vec<&'a str>, Vec<Operand<'a>>),
}

#[derive(Debug, PartialEq, Derive)]
#[serde(deny_unknown_fields, bound(deserialize = "'de: 'a"))]
pub struct Place<'a> {
    pub pointer: Operand<'a>,
    pub projections: Vec<Projection<'a>>,
    #[serde(rename = "type")]
    pub ty: &'a str,
}

#[derive(Debug, PartialEq, Derive)]
#[serde(rename_all = "snake_case", bound(deserialize = "'de: 'a"))]
pub enum Projection<'a> {
    Field(usize, usize),
    Element(Operand<'a>),
    Further(Operand<'a>),
    Unaligned,
}

/// A number in a string.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bits(pub u128);

impl<'de> Deserialize<'de> for Bits {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Bits, D::Error> {
        let text = <&str>::deserialize(from)?;
        let bits = text.parse().map(Bits);
        bits.map_err(|_| D::Error::custom(format!("`{text}` isn't the bits of a constant")))
    }
}

/// The number of a local, or a type and the bits of a constant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operand<'a> {
    Copy(usize),
    Constant(&'a str, Bits),
}

impl<'de: 'a, 'a> Deserialize<'de> for Operand<'a> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Operand<'a>, D::Error> {
        struct Own;
        impl<'de> Visitor<'de> for Own {
            type Value = Operand<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("the number of a local, or a constant")
            }

            fn visit_u64<E: de::Error>(self, it: u64) -> Result<Self::Value, E> {
                Ok(Operand::Copy(usize::try_from(it).map_err(E::custom)?))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<Self::Value, A::Error> {
                Ok(Operand::Constant(
                    next(&mut all, &self)?,
                    next(&mut all, &self)?,
                ))
            }
        }
        from.deserialize_any(Own)
    }
}

/// The number of a term, or a table's address and maybe the number of its part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Generic<'a> {
    Known(usize),
    Table(Operand<'a>, Option<usize>),
}

impl<'de: 'a, 'a> Deserialize<'de> for Generic<'a> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Generic<'a>, D::Error> {
        struct Own;
        impl<'de> Visitor<'de> for Own {
            type Value = Generic<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("the number of a term, or a table")
            }

            fn visit_u64<E: de::Error>(self, it: u64) -> Result<Self::Value, E> {
                Ok(Generic::Known(usize::try_from(it).map_err(E::custom)?))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<Self::Value, A::Error> {
                Ok(Generic::Table(
                    next(&mut all, &self)?,
                    next(&mut all, &self)?,
                ))
            }
        }
        from.deserialize_any(Own)
    }
}

/// `serde_json` refuses what is left over.
fn next<'de, T: Deserialize<'de>, A: SeqAccess<'de>>(
    all: &mut A,
    expected: &dyn de::Expected,
) -> Result<T, A::Error> {
    all.next_element()?
        .ok_or_else(|| A::Error::invalid_length(1, expected))
}
