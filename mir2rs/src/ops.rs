//! Operators on scalars as Rust. `logic/semantics/language/src/Operators.antt` in Rattle says what each computes.
//!
//! An operand's text is a name or a literal, so it needs no parentheses.

use crate::syntax::{Binary, Cast, Format, Int, Mode, Rounding, Unary};
use crate::types::{Result, Type};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scalar {
    Bool,
    Number(Number),
    Float(Format),
    Pointer,
}

/// An integer type. It has no `Int` if it is as wide as a pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    int: Option<Int>,
    pub is_signed: bool,
}

impl Number {
    pub fn rust(self) -> &'static str {
        match (self.int, self.is_signed) {
            (Some(int), _) => int.rust(),
            (None, false) => "usize",
            (None, true) => "isize",
        }
    }

    pub fn unsigned(self) -> &'static str {
        match self.int {
            Some(int) => match int.bits() {
                8 => "u8",
                16 => "u16",
                32 => "u32",
                64 => "u64",
                _ => "u128",
            },
            None => "usize",
        }
    }

    /// An integer type with twice the bits.
    fn double(self) -> Option<&'static str> {
        let bits = self.int.map_or(64, Int::bits);
        Some(match (bits, self.is_signed) {
            (8, false) => "u16",
            (16, false) => "u32",
            (32, false) => "u64",
            (64, false) => "u128",
            (8, true) => "i16",
            (16, true) => "i32",
            (32, true) => "i64",
            (64, true) => "i128",
            _ => return None,
        })
    }

    pub fn is_word(self) -> bool {
        self.int.is_none()
    }

    /// Whether a lane of a vector register can hold it.
    pub fn fits_register(self) -> bool {
        self.int.is_none_or(|it| it.bits() <= 64)
    }

    /// How many bits it has, if that is the same on each target.
    pub fn bits(self) -> Option<u32> {
        self.int.map(Int::bits)
    }

    fn holds_bits_of(self, format: Format) -> bool {
        matches!(
            (self.int, format),
            (Some(Int::U32), Format::F32) | (Some(Int::U64), Format::F64)
        )
    }

    /// Whether every number of this type is one of the other, on each target.
    pub fn always_fits(self, other: Number) -> bool {
        let from = self.int.map_or(64, Int::bits);
        let to = other.int.map_or(32, Int::bits);
        match (self.is_signed, other.is_signed) {
            _ if self == other => true,
            (true, false) => false,
            (false, true) => from < to,
            _ => from <= to,
        }
    }
}

impl Scalar {
    pub fn of(ty: &Type) -> Option<Scalar> {
        let number = |int, is_signed| Scalar::Number(Number { int, is_signed });
        Some(match ty {
            Type::Bool => Scalar::Bool,
            Type::Usize => number(None, false),
            Type::Isize => number(None, true),
            Type::Int(int) => number(Some(*int), int.is_signed()),
            Type::Float(format) | Type::MaybeNan(format) => Scalar::Float(*format),
            Type::RawPointer | Type::NonNull => Scalar::Pointer,
            _ => return None,
        })
    }

    fn rust(self) -> &'static str {
        match self {
            Scalar::Bool => "bool",
            Scalar::Number(number) => number.rust(),
            Scalar::Float(Format::F32) => "f32",
            Scalar::Float(Format::F64) => "f64",
            Scalar::Pointer => "*mut u8",
        }
    }
}

fn no_rule<T>(what: &str, op: impl std::fmt::Debug, scalar: Scalar) -> Result<T> {
    let ty = scalar.rust();
    Err(format!("no translation for {what} `{op:?}` on `{ty}`"))
}

pub fn unary(op: Unary, scalar: Scalar, a: &str) -> Result<String> {
    Ok(match (scalar, op) {
        (Scalar::Bool | Scalar::Number(_), Unary::Not) => format!("!{a}"),
        (Scalar::Number(it), Unary::Neg) if it.is_signed => format!("rt::Int::neg({a})"),
        (Scalar::Number(it), Unary::Abs(mode)) if it.is_signed => match mode {
            Mode::Strict => {
                let ty = it.rust();
                format!("{{ rt::must({a} != {ty}::MIN); {a}.wrapping_abs() }}")
            }
            Mode::Wrapping => format!("{a}.wrapping_abs()"),
            Mode::Saturating => format!("{a}.saturating_abs()"),
            Mode::AnyNan => return no_rule("the operator", op, scalar),
        },
        // These give the operand's own type.
        (Scalar::Number(it), Unary::LeadingZeros) => {
            format!("{a}.leading_zeros() as {}", it.rust())
        }
        (Scalar::Number(it), Unary::TrailingZeros) => {
            format!("{a}.trailing_zeros() as {}", it.rust())
        }
        (Scalar::Number(it), Unary::CountOnes) => format!("{a}.count_ones() as {}", it.rust()),
        (Scalar::Number(_), Unary::SwapBytes) => format!("{a}.swap_bytes()"),
        (Scalar::Number(_), Unary::ReverseBits) => format!("{a}.reverse_bits()"),
        (Scalar::Float(_), Unary::Neg) => format!("-{a}"),
        (Scalar::Float(_), Unary::Abs(Mode::Strict)) => format!("{a}.abs()"),
        (Scalar::Float(_), Unary::IsNan) => format!("{a}.is_nan()"),
        (Scalar::Float(format), Unary::Canonical) => format!("{}::canonical({a})", module(format)),
        (Scalar::Float(_), Unary::Sqrt) => format!("{a}.sqrt()"),
        (Scalar::Float(_), Unary::ToWhole(way)) => {
            let method = match way {
                Rounding::TowardZero => "trunc",
                Rounding::TowardNegative => "floor",
                Rounding::TowardPositive => "ceil",
                Rounding::TiesAway => "round",
                Rounding::TiesEven => "round_ties_even",
            };
            format!("{a}.{method}()")
        }
        _ => return no_rule("the operator", op, scalar),
    })
}

fn module(format: Format) -> &'static str {
    match format {
        Format::F32 => "rt::float32",
        Format::F64 => "rt::float64",
    }
}

pub fn binary(op: Binary, left: Scalar, right: Scalar, a: &str, b: &str) -> Result<String> {
    let is_shift = matches!(
        op,
        Binary::Shl(_) | Binary::Shr(_) | Binary::RotateLeft | Binary::RotateRight
    );
    if left != right && !(is_shift && matches!(right, Scalar::Number(_))) {
        return no_rule("an operand of", op, right);
    }
    let comparison = match op {
        Binary::Eq => Some("=="),
        Binary::Ne => Some("!="),
        Binary::Lt => Some("<"),
        Binary::Le => Some("<="),
        Binary::Gt => Some(">"),
        Binary::Ge => Some(">="),
        _ => None,
    };
    // Raw pointers compare by address, and no NaN equals itself, in both languages.
    if let Some(comparison) = comparison {
        return Ok(format!("{a} {comparison} {b}"));
    }
    match left {
        Scalar::Number(it) => number_binary(op, it, right, a, b),
        Scalar::Float(format) => float_binary(op, format, a, b),
        Scalar::Bool => Ok(match op {
            Binary::BitAnd => format!("{a} & {b}"),
            Binary::BitOr => format!("{a} | {b}"),
            Binary::BitXor => format!("{a} ^ {b}"),
            Binary::BitNand => format!("!({a} & {b})"),
            _ => return no_rule("the operator", op, left),
        }),
        Scalar::Pointer if op == Binary::ThreeWay => Ok(format!("rt::three_way({a}, {b})")),
        Scalar::Pointer => no_rule("the operator", op, left),
    }
}

/// How far a strict shift moves, as a `u64`. Each number that a `u64` can't hold is one that no type has the bits for, so a
/// negative one becomes a large one, and what is larger than all becomes the largest.
fn amount(ty: Scalar, text: &str) -> String {
    match ty {
        Scalar::Number(it) if it.bits() == Some(128) => {
            format!("u64::try_from({text}).unwrap_or(u64::MAX)")
        }
        _ => format!("{text} as u64"),
    }
}

fn number_binary(op: Binary, it: Number, right: Scalar, a: &str, b: &str) -> Result<String> {
    let by_mode = |name: &str, mode: Mode| -> Result<String> {
        match mode {
            Mode::Strict => Ok(format!("rt::Int::{name}({a}, {b})")),
            Mode::Wrapping => Ok(format!("{a}.wrapping_{name}({b})")),
            // rustc's LLVM aborts without optimizations on `i128::saturating_add` and `saturating_sub` in code that a branch on
            // `x <= x` leaves out. A sum or difference that doesn't fit is on the side of `a`.
            Mode::Saturating if it.rust() == "i128" && matches!(name, "add" | "sub") => {
                Ok(format!(
                    "{a}.checked_{name}({b}).unwrap_or(if {a} < 0 {{ i128::MIN }} else {{ i128::MAX }})"
                ))
            }
            Mode::Saturating => Ok(format!("{a}.saturating_{name}({b})")),
            Mode::AnyNan => no_rule("the operator", op, Scalar::Number(it)),
        }
    };
    // Every mode divides only by what isn't zero.
    let divided = |name: &str, mode: Mode| -> Result<String> {
        let text = by_mode(name, mode)?;
        Ok(match mode {
            Mode::Strict => text,
            _ => format!("{{ rt::must({b} != 0); {text} }}"),
        })
    };
    Ok(match op {
        Binary::Add(mode) => by_mode("add", mode)?,
        Binary::Sub(mode) => by_mode("sub", mode)?,
        Binary::Mul(mode) => by_mode("mul", mode)?,
        Binary::Div(mode) => divided("div", mode)?,
        // The quotient may saturate, and the remainder is then 0 either way.
        Binary::Rem(Mode::Saturating) => divided("rem", Mode::Wrapping)?,
        Binary::Rem(mode) => divided("rem", mode)?,
        Binary::Min => format!("Ord::min({a}, {b})"),
        Binary::Max => format!("Ord::max({a}, {b})"),
        Binary::BitAnd => format!("{a} & {b}"),
        Binary::BitOr => format!("{a} | {b}"),
        Binary::BitXor => format!("{a} ^ {b}"),
        Binary::BitNand => format!("!({a} & {b})"),
        Binary::Shl(Mode::Strict) => format!("rt::Int::shl({a}, {})", amount(right, b)),
        Binary::Shr(Mode::Strict) => format!("rt::Int::shr({a}, {})", amount(right, b)),
        // Rust takes the amount modulo the width too, which divides 2^32.
        Binary::Shl(Mode::Wrapping) => format!("{a}.wrapping_shl({b} as u32)"),
        Binary::Shr(Mode::Wrapping) => format!("{a}.wrapping_shr({b} as u32)"),
        Binary::RotateLeft => format!("{a}.rotate_left({b} as u32 % {}::BITS)", it.rust()),
        Binary::RotateRight => format!("{a}.rotate_right({b} as u32 % {}::BITS)", it.rust()),
        Binary::BitDeposit => bitwise_helper("move_bits::<true>", it, a, b),
        Binary::BitExtract => bitwise_helper("move_bits::<false>", it, a, b),
        Binary::CarrylessMul => format!("{}.0 as {}", carryless(it, a, b), it.rust()),
        Binary::ThreeWay => format!("rt::three_way({a}, {b})"),
        _ => return no_rule("the operator", op, Scalar::Number(it)),
    })
}

fn bitwise_helper(name: &str, it: Number, a: &str, b: &str) -> String {
    let unsigned = it.unsigned();
    format!(
        "rt::{name}({a} as {unsigned} as u128, {b} as {unsigned} as u128) as {}",
        it.rust()
    )
}

fn carryless(it: Number, a: &str, b: &str) -> String {
    let unsigned = it.unsigned();
    format!(
        "rt::carryless::<{{ {unsigned}::BITS }}>({a} as {unsigned} as u128, {b} as {unsigned} as u128)"
    )
}

fn float_binary(op: Binary, format: Format, a: &str, b: &str) -> Result<String> {
    let has_rule = |mode| matches!(mode, Mode::Strict | Mode::AnyNan);
    let module = module(format);
    Ok(match op {
        Binary::Add(mode) if has_rule(mode) => format!("{a} + {b}"),
        Binary::Sub(mode) if has_rule(mode) => {
            format!("{a} - {b}")
        }
        Binary::Mul(mode) if has_rule(mode) => format!("{a} * {b}"),
        Binary::Div(mode) if has_rule(mode) => format!("{a} / {b}"),
        Binary::Rem(mode) if has_rule(mode) => format!("{a} % {b}"),
        Binary::Min => format!("{module}::min({a}, {b})"),
        Binary::Max => format!("{module}::max({a}, {b})"),
        Binary::Minimum => format!("{module}::minimum({a}, {b})"),
        Binary::Maximum => format!("{module}::maximum({a}, {b})"),
        Binary::CopySign => format!("{a}.copysign({b})"),
        _ => return no_rule("the operator", op, Scalar::Float(format)),
    })
}

pub fn cast(kind: Cast, from: Scalar, to: Scalar, a: &str) -> Result<String> {
    let ty = to.rust();
    Ok(match (kind, from, to) {
        (Cast::Exact | Cast::Truncating, Scalar::Bool, Scalar::Number(_)) => format!("{a} as {ty}"),
        (Cast::Exact, Scalar::Number(from), Scalar::Number(to)) if !from.always_fits(to) => {
            format!("rt::exact!({a}, {}, {ty})", from.rust())
        }
        (Cast::Exact | Cast::Truncating, Scalar::Number(_), Scalar::Number(_)) => {
            format!("{a} as {ty}")
        }
        // What is left without the fraction has to fit.
        (Cast::Exact | Cast::Truncating, Scalar::Float(_), Scalar::Number(_)) => {
            format!("rt::float_to_int!({a}, {}, {ty})", from.rust())
        }
        (Cast::Saturating, Scalar::Number(from), Scalar::Number(_)) => {
            format!("rt::saturate!({a}, {}, {ty})", from.rust())
        }
        // Rust stops at the ends of the range too, and gives 0 for a NaN.
        (Cast::Saturating, Scalar::Float(_), Scalar::Number(_)) => format!("{a} as {ty}"),
        // To the nearest, and to an even one if two are.
        (Cast::Exact | Cast::Rounding, Scalar::Number(_) | Scalar::Float(_), Scalar::Float(_)) => {
            format!("{a} as {ty}")
        }
        (Cast::Bits, Scalar::Float(format), Scalar::Number(to)) if to.holds_bits_of(format) => {
            format!("{a}.to_bits()")
        }
        (Cast::Bits, Scalar::Number(from), Scalar::Float(format)) if from.holds_bits_of(format) => {
            format!("{ty}::from_bits({a})")
        }
        _ => {
            let from = from.rust();
            return Err(format!(
                "no translation for the cast `{kind:?}` from `{from}` to `{ty}`"
            ));
        }
    })
}

/// The two results of an operator that never overflows, as a Rust tuple. A sum or a difference may take a carry too,
/// and a product two more numbers to add.
pub fn overflowing(name: &str, it: Number, a: &str, b: &str, carry: Option<&str>) -> String {
    let first = format!("{a}.overflowing_{name}({b})");
    match carry {
        None => first,
        // If both steps overflow then a signed number is back in range. An unsigned one overflows once at most.
        Some(carry) => format!(
            "{{ let first = {first}; let second = first.0.overflowing_{name}({carry} as {}); (second.0, first.1 ^ second.1) }}",
            it.rust()
        ),
    }
}

/// The low half, which is unsigned, and the high one.
pub fn widening(it: Number, a: &str, b: &str, more: &[String]) -> Result<String> {
    let Some(double) = it.double() else {
        return no_rule("the operator", "widening_mul", Scalar::Number(it));
    };
    let (ty, unsigned) = (it.rust(), it.unsigned());
    let more: String = more
        .iter()
        .map(|it| format!(".wrapping_add({it} as {double})"))
        .collect();
    Ok(format!(
        "{{ let wide = ({a} as {double}).wrapping_mul({b} as {double}){more}; (wide as {unsigned}, (wide >> {ty}::BITS) as {ty}) }}"
    ))
}

pub fn widening_carryless(it: Number, a: &str, b: &str) -> String {
    let product = carryless(it, a, b);
    format!(
        "{{ let wide = {product}; (wide.0 as {}, wide.1 as {}) }}",
        it.unsigned(),
        it.rust()
    )
}

pub fn funnel(is_left: bool, it: Number, high: &str, low: &str, by: (Number, &str)) -> String {
    let (ty, unsigned) = (it.rust(), it.unsigned());
    let amount = amount(Scalar::Number(by.0), by.1);
    let result = if is_left {
        "high << amount | low >> 1 >> (last - amount)"
    } else {
        "low >> amount | high << 1 << (last - amount)"
    };
    format!(
        "{{ let (high, low, amount, last) = ({high} as {unsigned}, {low} as {unsigned}, {amount}, {ty}::BITS as u64 - 1); \
         rt::must(amount <= last); ({result}) as {ty} }}"
    )
}

/// Literals and switch keys both encode a signed word as its 64-bit bits.
pub fn word_check(it: Number, bits: u128) -> Result<Option<String>> {
    let bits = u64::try_from(bits).map_err(|_| format!("{bits} doesn't fit in `{}`", it.rust()))?;
    Ok(if it.is_signed {
        let value = bits as i64;
        i32::try_from(value)
            .is_err()
            .then(|| format!("rt::signed_word({value}i64)"))
    } else {
        u32::try_from(bits)
            .is_err()
            .then(|| format!("rt::word({bits}u64)"))
    })
}

/// An integer's literal, from its bits. A number too large for a 32-bit `usize` stops the build there.
pub fn literal(it: Number, bits: u128) -> Result<String> {
    let width = it.int.map_or(64, Int::bits);
    if width < 128 && bits >> width != 0 {
        return Err(format!("{bits} doesn't fit in `{}`", it.rust()));
    }
    let ty = it.rust();
    let is_negative = it.is_signed && bits >> (width - 1) == 1;
    let value = if is_negative {
        (bits as i128) | (-1i128).checked_shl(width).unwrap_or(0)
    } else {
        bits as i128
    };
    if it.is_word()
        && let Some(check) = word_check(it, bits)?
    {
        return Ok(format!("{{ const WORD: {ty} = {check}; WORD }}"));
    }
    Ok(if is_negative {
        format!("({value}{ty})")
    } else {
        format!("{bits}{ty}")
    })
}
