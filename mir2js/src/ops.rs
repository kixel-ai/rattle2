//! Operators on scalars as TypeScript. `logic/semantics/language/src/Operators.antt` in Rattle says what each computes.
//!
//! An operand's text is a name or a literal in parentheses where it needs them. Integers of up to 32 bits are numbers, and
//! JavaScript's own operators do the most of them. The runtime has a function for each operator on wider ones.

use crate::form::Leaf;
use rattle_ir::plant;
use rattle_ir::syntax::{Binary, Cast, Format, Int, Mode, Rounding, Unary};
use rattle_ir::types::Result;

fn name(leaf: Leaf) -> &'static str {
    match leaf {
        Leaf::Bool => "bool",
        Leaf::Small(int) | Leaf::Wide(int) => int.rust(),
        Leaf::Float(Format::F32) => "f32",
        Leaf::Float(Format::F64) => "f64",
        Leaf::Tag(_) => "an enum's tag",
    }
}

fn no_rule<T>(what: &str, op: impl std::fmt::Debug, leaf: Leaf) -> Result<T> {
    Err(format!(
        "no translation for {what} `{op:?}` on `{}`",
        name(leaf)
    ))
}

/// The least and the greatest number of a type of up to 32 bits.
fn range(int: Int) -> (i64, i64) {
    let half = 1i64 << (int.bits().min(32) - 1);
    match int.is_signed() {
        true => (-half, half - 1),
        false => (0, 2 * half - 1),
    }
}

/// The low bits of a number, which may be any that a 32-bit operator takes, as one of the type.
fn wrap(int: Int, value: &str) -> String {
    match int {
        Int::U8 => format!("({value}) & 255"),
        Int::U16 => format!("({value}) & 65535"),
        Int::U32 => format!("({value}) >>> 0"),
        Int::I8 => format!("(({value}) << 24) >> 24"),
        Int::I16 => format!("(({value}) << 16) >> 16"),
        _ => format!("({value}) | 0"),
    }
}

/// The unsigned number with the same bits.
fn bits_of(int: Int, value: &str) -> String {
    match int {
        Int::I8 => format!("({value} & 255)"),
        Int::I16 => format!("({value} & 65535)"),
        Int::I32 => format!("({value} >>> 0)"),
        _ => value.to_string(),
    }
}

fn float(format: Format, value: String) -> String {
    match format {
        Format::F32 => format!("Math.fround({value})"),
        Format::F64 => value,
    }
}

/// An operator that Rattle proved gives a number of its type. Only a debug build looks.
fn strict(int: Int, value: String, is_debug: bool) -> String {
    let (least, greatest) = range(int);
    match is_debug {
        true => format!("rs.strict({value}, {least}, {greatest})"),
        false => value,
    }
}

pub fn unary(op: Unary, leaf: Leaf, a: &str, is_debug: bool) -> Result<String> {
    Ok(match (leaf, op) {
        (Leaf::Bool, Unary::Not) => format!("!{a}"),
        (Leaf::Small(int), Unary::Not) => match int.is_signed() {
            true => format!("~{a}"),
            false => wrap(int, &format!("~{a}")),
        },
        // The sum with 0 makes a -0 a 0.
        (Leaf::Small(int), Unary::Neg) if int.is_signed() => {
            strict(int, format!("0 - {a}"), is_debug)
        }
        (Leaf::Small(int), Unary::Abs(mode)) if int.is_signed() => match mode {
            Mode::Strict => strict(int, format!("Math.abs({a})"), is_debug),
            Mode::Wrapping => wrap(int, &format!("Math.abs({a})")),
            Mode::Saturating => format!("Math.min(Math.abs({a}), {})", range(int).1),
            Mode::AnyNan => return no_rule("the operator", op, leaf),
        },
        // These give the operand's own type.
        (Leaf::Small(int), Unary::LeadingZeros) => {
            let bits = bits_of(int, a);
            match 32 - int.bits() {
                0 => format!("Math.clz32({bits})"),
                more => format!("Math.clz32({bits}) - {more}"),
            }
        }
        (Leaf::Small(int), Unary::TrailingZeros) => {
            format!("rs.trailingZeros({a}, {})", int.bits())
        }
        (Leaf::Small(int), Unary::CountOnes) => format!("rs.countOnes({})", bits_of(int, a)),
        (Leaf::Small(int), Unary::SwapBytes) => match int.bits() {
            8 => a.to_string(),
            bits => wrap(int, &format!("rs.swapBytes({a}, {bits})")),
        },
        (Leaf::Small(int), Unary::ReverseBits) => {
            wrap(int, &format!("rs.reverseBits({a}, {})", int.bits()))
        }
        (Leaf::Wide(int), Unary::Not) => format!("rs.{}Not({a})", int.rust()),
        (Leaf::Wide(int), Unary::Neg) if int.is_signed() => {
            wide_strict(int, "Sub", "0", a, is_debug)
        }
        (Leaf::Wide(int), Unary::Abs(mode)) if int.is_signed() => {
            let ty = int.rust();
            let how = match (mode, is_debug) {
                (Mode::Strict, true) => "Sub",
                (Mode::Strict, false) | (Mode::Wrapping, _) => "WrappingSub",
                (Mode::Saturating, _) => "SaturatingSub",
                (Mode::AnyNan, _) => return no_rule("the operator", op, leaf),
            };
            format!("(rs.lt({a}, 0) ? rs.{ty}{how}(0, {a}) : {a})")
        }
        (Leaf::Wide(int), Unary::LeadingZeros) => format!("rs.leadingZeros{}({a})", int.bits()),
        (Leaf::Wide(int), Unary::TrailingZeros) => format!("rs.trailingZeros{}({a})", int.bits()),
        (Leaf::Wide(int), Unary::CountOnes) => format!("rs.countOnes{}({a})", int.bits()),
        (Leaf::Wide(int), Unary::SwapBytes) => {
            format!("rs.swapBytes{}({a}, {})", int.bits(), int.is_signed())
        }
        (Leaf::Wide(int), Unary::ReverseBits) => {
            format!("rs.reverseBits{}({a}, {})", int.bits(), int.is_signed())
        }
        (Leaf::Float(_), Unary::Neg) => format!("-{a}"),
        (Leaf::Float(_), Unary::Abs(Mode::Strict)) => format!("Math.abs({a})"),
        (Leaf::Float(_), Unary::IsNan) => format!("Number.isNaN({a})"),
        // A NaN here has no bits, so there is one only.
        (Leaf::Float(_), Unary::Canonical) => a.to_string(),
        (Leaf::Float(format), Unary::Sqrt) => float(format, format!("Math.sqrt({a})")),
        (Leaf::Float(_), Unary::ToWhole(way)) => match way {
            Rounding::TowardZero => format!("Math.trunc({a})"),
            Rounding::TowardNegative => format!("Math.floor({a})"),
            Rounding::TowardPositive => format!("Math.ceil({a})"),
            Rounding::TiesAway => format!("rs.round({a})"),
            Rounding::TiesEven => format!("rs.roundTiesEven({a})"),
        },
        _ => return no_rule("the operator", op, leaf),
    })
}

/// A sum that Rattle proved has room is the same as one that wraps.
fn wide_strict(int: Int, op: &str, a: &str, b: &str, is_debug: bool) -> String {
    let how = if is_debug { "" } else { "Wrapping" };
    format!("rs.{}{how}{op}({a}, {b})", int.rust())
}

pub fn binary(
    op: Binary,
    left: Leaf,
    right: Leaf,
    a: &str,
    b: &str,
    is_debug: bool,
) -> Result<String> {
    if let Binary::Shl(mode) | Binary::Shr(mode) = op {
        return shift(op, mode, left, right, a, b, is_debug);
    }
    if let Binary::RotateLeft | Binary::RotateRight = op {
        let by = amount(right, b).ok_or("a shift isn't by an integer")?;
        let way = if op == Binary::RotateLeft {
            "Left"
        } else {
            "Right"
        };
        return Ok(match left {
            Leaf::Small(int) => wrap(int, &format!("rs.rotate{way}({a}, {by}, {})", int.bits())),
            Leaf::Wide(int) => {
                format!(
                    "rs.rotate{way}{}({a}, {by}, {})",
                    int.bits(),
                    int.is_signed()
                )
            }
            _ => return no_rule("the operator", op, left),
        });
    }
    if left != right {
        return no_rule("an operand of", op, right);
    }
    if let Some(it) = comparison(op, left, a, b) {
        return Ok(it);
    }
    match left {
        Leaf::Small(int) => small(op, int, a, b, is_debug),
        Leaf::Wide(int) => wide(op, int, a, b, is_debug),
        Leaf::Float(format) => float_binary(op, format, a, b),
        Leaf::Bool => Ok(match op {
            Binary::BitAnd => format!("{a} && {b}"),
            Binary::BitOr => format!("{a} || {b}"),
            Binary::BitXor => format!("{a} !== {b}"),
            Binary::BitNand => format!("!({a} && {b})"),
            _ => return no_rule("the operator", op, left),
        }),
        Leaf::Tag(_) => no_rule("the operator", op, left),
    }
}

fn comparison(op: Binary, leaf: Leaf, a: &str, b: &str) -> Option<String> {
    let order = |a: &str, b: &str, less: &str, wide: &str| match leaf {
        Leaf::Wide(_) => format!("rs.{wide}({a}, {b})"),
        // `false` is less than `true` here too, but TypeScript doesn't compare them.
        Leaf::Bool => format!("Number({a}) {less} Number({b})"),
        _ => format!("{a} {less} {b}"),
    };
    let less = plant!(("<", "lt"), "js-less" => ("<=", "le"));
    let is_wide = matches!(leaf, Leaf::Wide(_));
    Some(match op {
        Binary::Eq if is_wide => format!("rs.eq({a}, {b})"),
        Binary::Ne if is_wide => format!("!rs.eq({a}, {b})"),
        Binary::Eq => format!("{a} === {b}"),
        Binary::Ne => format!("{a} !== {b}"),
        Binary::Lt => order(a, b, less.0, less.1),
        Binary::Le => order(a, b, "<=", "le"),
        // No NaN is less than anything, nor is anything less than it, so an operator can't become its opposite's `!`.
        Binary::Gt => order(b, a, "<", "lt"),
        Binary::Ge => order(b, a, "<=", "le"),
        Binary::ThreeWay if !matches!(leaf, Leaf::Float(_)) => match leaf {
            Leaf::Wide(_) => format!("rs.compare({a}, {b})"),
            _ => format!("rs.order(Number({a}), Number({b}))"),
        },
        _ => return None,
    })
}

/// How far to shift, of which JavaScript and the runtime only take the low bits.
fn amount(leaf: Leaf, b: &str) -> Option<String> {
    match leaf {
        Leaf::Small(_) => Some(b.to_string()),
        Leaf::Wide(_) => Some(match b.parse::<u32>() {
            Ok(_) => b.to_string(),
            Err(_) => format!("rs.low({b})"),
        }),
        _ => None,
    }
}

fn shift(
    op: Binary,
    mode: Mode,
    left: Leaf,
    right: Leaf,
    a: &str,
    b: &str,
    is_debug: bool,
) -> Result<String> {
    let bits = match left {
        Leaf::Small(int) | Leaf::Wide(int) => int.bits(),
        _ => return no_rule("the operator", op, left),
    };
    let is_left = matches!(op, Binary::Shl(_));
    let mut by = match (mode, right) {
        (Mode::Strict | Mode::Wrapping, _) => {
            amount(right, b).ok_or("a shift isn't by an integer")?
        }
        _ => return no_rule("the operator", op, left),
    };
    if mode == Mode::Strict && is_debug {
        by = format!("rs.shiftBy({b}, {bits})");
    }
    Ok(match left {
        Leaf::Small(int) => {
            // JavaScript takes the low five bits, and no more are needed of one that Rattle proved is less than the width.
            if bits < 32 && mode == Mode::Wrapping {
                by = format!("({by} & {})", bits - 1);
            }
            match (is_left, int.is_signed()) {
                (true, _) => wrap(int, &format!("{a} << {by}")),
                (false, true) => format!("{a} >> {by}"),
                (false, false) => format!("{a} >>> {by}"),
            }
        }
        _ => {
            let way = if is_left { "Shl" } else { "Shr" };
            format!("rs.{}{way}({a}, {by})", name(left))
        }
    })
}

fn small(op: Binary, int: Int, a: &str, b: &str, is_debug: bool) -> Result<String> {
    let (least, greatest) = range(int);
    let signed = int.is_signed();
    // Every sum is exact, and so is every product that has room. A product can be -0, which `+ 0` makes a 0.
    let by_mode = |sign: char, mode: Mode| -> Result<String> {
        let exact = match sign {
            '*' if signed => format!("{a} * {b} + 0"),
            _ => format!("{a} {sign} {b}"),
        };
        Ok(match mode {
            Mode::Strict => strict(
                int,
                plant!(exact, "js-strict" => format!("{a} {sign} {b} + 1")),
                is_debug,
            ),
            Mode::Wrapping if sign == '*' => wrap(int, &format!("Math.imul({a}, {b})")),
            Mode::Wrapping => wrap(int, &exact),
            Mode::Saturating => plant!(
                format!("rs.clamp({exact}, {least}, {greatest})"),
                "js-saturating" => wrap(int, &exact),
            ),
            Mode::AnyNan => return no_rule("the operator", op, Leaf::Small(int)),
        })
    };
    let divisor = match is_debug {
        true => format!("rs.divisor({b})"),
        false => b.to_string(),
    };
    Ok(match op {
        Binary::Add(mode) => by_mode('+', mode)?,
        Binary::Sub(mode) => by_mode('-', mode)?,
        Binary::Mul(mode) => by_mode('*', mode)?,
        // Only the least number by -1 has no room.
        Binary::Div(mode) => {
            let exact = format!("Math.trunc({a} / {divisor}) + 0");
            match mode {
                Mode::Strict if signed => strict(int, exact, is_debug),
                Mode::Strict | Mode::Wrapping | Mode::Saturating if !signed => {
                    format!("Math.trunc({a} / {divisor})")
                }
                Mode::Wrapping => wrap(int, &exact),
                Mode::Saturating => format!("Math.min({exact}, {greatest})"),
                _ => return no_rule("the operator", op, Leaf::Small(int)),
            }
        }
        Binary::Rem(Mode::Strict | Mode::Wrapping | Mode::Saturating) => match signed {
            true => format!("{a} % {divisor} + 0"),
            false => format!("{a} % {divisor}"),
        },
        Binary::Min => format!("Math.min({a}, {b})"),
        Binary::Max => format!("Math.max({a}, {b})"),
        Binary::BitAnd | Binary::BitOr | Binary::BitXor => {
            let sign = match op {
                Binary::BitAnd => '&',
                Binary::BitOr => '|',
                _ => '^',
            };
            let value = format!("{a} {sign} {b}");
            // JavaScript gives a signed number, which only this type has none of.
            match int {
                Int::U32 => wrap(int, &value),
                _ => value,
            }
        }
        Binary::BitNand => match signed {
            true => format!("~({a} & {b})"),
            false => wrap(int, &format!("~({a} & {b})")),
        },
        _ => return no_rule("the operator", op, Leaf::Small(int)),
    })
}

fn wide(op: Binary, int: Int, a: &str, b: &str, is_debug: bool) -> Result<String> {
    let ty = int.rust();
    let by_mode = |name: &str, mode: Mode| -> Result<String> {
        Ok(match mode {
            Mode::Strict => wide_strict(int, name, a, b, is_debug),
            Mode::Wrapping => format!("rs.{ty}Wrapping{name}({a}, {b})"),
            Mode::Saturating => format!("rs.{ty}Saturating{name}({a}, {b})"),
            Mode::AnyNan => return no_rule("the operator", op, Leaf::Wide(int)),
        })
    };
    Ok(match op {
        Binary::Add(mode) => by_mode("Add", mode)?,
        Binary::Sub(mode) => by_mode("Sub", mode)?,
        Binary::Mul(mode) => by_mode("Mul", mode)?,
        // An unsigned quotient always has room. So does a signed one of any but the least number by -1.
        Binary::Div(Mode::Wrapping) if int.is_signed() => format!("rs.{ty}WrappingDiv({a}, {b})"),
        Binary::Div(Mode::Saturating) if int.is_signed() => {
            format!("rs.{ty}SaturatingDiv({a}, {b})")
        }
        Binary::Div(Mode::Strict | Mode::Wrapping | Mode::Saturating) => {
            format!("rs.{ty}Div({a}, {b})")
        }
        Binary::Rem(Mode::Strict | Mode::Wrapping | Mode::Saturating) => {
            format!("rs.{ty}Rem({a}, {b})")
        }
        Binary::Min => format!("rs.min({a}, {b})"),
        Binary::Max => format!("rs.max({a}, {b})"),
        Binary::BitAnd => format!("rs.{ty}And({a}, {b})"),
        Binary::BitOr => format!("rs.{ty}Or({a}, {b})"),
        Binary::BitXor => format!("rs.{ty}Xor({a}, {b})"),
        Binary::BitNand => format!("rs.{ty}Not(rs.{ty}And({a}, {b}))"),
        _ => return no_rule("the operator", op, Leaf::Wide(int)),
    })
}

fn float_binary(op: Binary, format: Format, a: &str, b: &str) -> Result<String> {
    let has_rule = |mode| matches!(mode, Mode::Strict | Mode::AnyNan);
    let by = |sign: char| float(format, format!("{a} {sign} {b}"));
    // A double has the exact result of two singles closely enough that rounding it again gives the nearest single.
    Ok(match op {
        Binary::Add(mode) if has_rule(mode) => by('+'),
        Binary::Sub(mode) if has_rule(mode) => {
            plant!(by('-'), "js-float" => float(format, format!("{b} - {a}")))
        }
        Binary::Mul(mode) if has_rule(mode) => by('*'),
        Binary::Div(mode) if has_rule(mode) => by('/'),
        Binary::Rem(mode) if has_rule(mode) => by('%'),
        Binary::Min => format!("rs.minNumber({a}, {b})"),
        Binary::Max => format!("rs.maxNumber({a}, {b})"),
        // Of a NaN and a number JavaScript gives the NaN too, and takes -0 for less than 0.
        Binary::Minimum => format!("Math.min({a}, {b})"),
        Binary::Maximum => format!("Math.max({a}, {b})"),
        _ => return no_rule("the operator", op, Leaf::Float(format)),
    })
}

pub fn mul_add(format: Format, [a, b, c]: [&str; 3]) -> String {
    match format {
        Format::F32 => format!("rs.f32MulAdd({a}, {b}, {c})"),
        Format::F64 => format!("rs.f64MulAdd({a}, {b}, {c})"),
    }
}

/// `has_bits` is whether the result is a float whose NaN has bits, which JavaScript doesn't keep.
pub fn cast(
    kind: Cast,
    from: Leaf,
    to: Leaf,
    a: &str,
    has_bits: bool,
    is_debug: bool,
) -> Result<String> {
    let refused = || {
        Err(format!(
            "no translation for the cast `{kind:?}` from `{}` to `{}`",
            name(from),
            name(to)
        ))
    };
    Ok(match (kind, from, to) {
        (Cast::Exact | Cast::Truncating, Leaf::Bool, Leaf::Small(_) | Leaf::Wide(_)) => {
            format!("Number({a})")
        }
        (Cast::Exact, Leaf::Small(own), Leaf::Small(int)) => match own == int {
            true => a.to_string(),
            false => strict(int, a.to_string(), is_debug),
        },
        // One of this few bits is a number and has no limbs.
        (Cast::Exact, Leaf::Wide(_), Leaf::Small(int)) => {
            strict(int, format!("rs.number({a})"), is_debug)
        }
        (Cast::Exact, Leaf::Small(_), Leaf::Wide(int)) => match is_debug && !int.is_signed() {
            true => format!("rs.strict({a}, 0, 4294967295)"),
            false => a.to_string(),
        },
        (Cast::Exact, Leaf::Wide(own), Leaf::Wide(int)) if is_debug && own != int => {
            format!("rs.sameValue({a}, rs.{}Cast({a}))", int.rust())
        }
        (Cast::Exact | Cast::Truncating, Leaf::Wide(own), Leaf::Wide(int)) if own == int => {
            a.to_string()
        }
        (Cast::Exact | Cast::Truncating, Leaf::Small(_) | Leaf::Wide(_), Leaf::Wide(int)) => {
            format!("rs.{}Cast({a})", int.rust())
        }
        (Cast::Truncating, Leaf::Small(own), Leaf::Small(int)) => {
            let (least, greatest) = range(int);
            let (own_least, own_greatest) = range(own);
            match least <= own_least && own_greatest <= greatest {
                true => a.to_string(),
                false => wrap(int, a),
            }
        }
        (Cast::Truncating, Leaf::Wide(_), Leaf::Small(int)) => match int {
            Int::U32 => format!("rs.low({a})"),
            _ => wrap(int, &format!("rs.low({a})")),
        },
        (Cast::Saturating, Leaf::Small(_), Leaf::Small(int)) => {
            let (least, greatest) = range(int);
            format!("rs.clamp({a}, {least}, {greatest})")
        }
        // Rounding keeps the order, so an end of the range is still on the same side.
        (Cast::Saturating, Leaf::Wide(_), Leaf::Small(int)) => {
            let (least, greatest) = range(int);
            format!("rs.clamp(rs.approximate({a}), {least}, {greatest})")
        }
        (Cast::Saturating, Leaf::Small(_) | Leaf::Wide(_), Leaf::Wide(int)) => {
            format!("rs.saturate({a}, {}, {})", int.bits(), int.is_signed())
        }
        // Rattle proved that what is left without the fraction fits. `+ 0` makes a -0 a 0.
        (Cast::Exact | Cast::Truncating, Leaf::Float(_), Leaf::Small(int)) => {
            strict(int, format!("Math.trunc({a}) + 0"), is_debug)
        }
        (Cast::Saturating, Leaf::Float(_), Leaf::Small(int)) => {
            let (least, greatest) = range(int);
            format!("rs.fromFloat({a}, {least}, {greatest})")
        }
        (Cast::Exact | Cast::Truncating | Cast::Saturating, Leaf::Float(_), Leaf::Wide(int)) => {
            format!("rs.wideFromFloat({a}, {}, {})", int.bits(), int.is_signed())
        }
        (Cast::Exact | Cast::Rounding, Leaf::Small(_) | Leaf::Float(_), Leaf::Float(format)) => {
            match (from, format) {
                (Leaf::Float(Format::F32), _) | (_, Format::F64) => a.to_string(),
                _ => float(format, a.to_string()),
            }
        }
        (Cast::Exact | Cast::Rounding, Leaf::Wide(_), Leaf::Float(format)) => match format {
            Format::F64 => format!("rs.approximate({a})"),
            Format::F32 => format!("rs.toSingle({a})"),
        },
        (Cast::Bits, Leaf::Float(Format::F32), Leaf::Small(Int::U32)) => {
            format!("rs.f32ToBits({a})")
        }
        (Cast::Bits, Leaf::Float(Format::F64), Leaf::Wide(Int::U64)) => {
            format!("rs.f64ToBits({a})")
        }
        (Cast::Bits, Leaf::Small(Int::U32), Leaf::Float(Format::F32)) if !has_bits => {
            format!("rs.f32FromBits({a})")
        }
        (Cast::Bits, Leaf::Wide(Int::U64), Leaf::Float(Format::F64)) if !has_bits => {
            format!("rs.f64FromBits({a})")
        }
        (Cast::Bits, _, Leaf::Float(_)) if has_bits => {
            return Err(
                "no translation for a float from bits, since JavaScript may change those of a NaN"
                    .into(),
            );
        }
        _ => return refused(),
    })
}

/// What an operator that never overflows gives, and whether that isn't the exact result.
pub fn overflowing(sign: char, int: Int, a: &str, b: &str) -> [String; 2] {
    let (least, greatest) = range(int);
    if int.bits() <= 32 {
        let exact = format!("{a} {sign} {b}");
        let wrapped = match sign {
            '*' => wrap(int, &format!("Math.imul({a}, {b})")),
            _ => wrap(int, &exact),
        };
        // A product past 2^53 is rounded, and still far out of the range.
        return [
            wrapped,
            format!("rs.isOutside({exact}, {least}, {greatest})"),
        ];
    }
    let (ty, name) = (
        int.rust(),
        match sign {
            '+' => "Add",
            '-' => "Sub",
            _ => "Mul",
        },
    );
    [
        format!("rs.{ty}Wrapping{name}({a}, {b})"),
        format!("rs.{ty}{name}Overflows({a}, {b})"),
    ]
}

/// An integer type with twice the bits.
pub fn double(int: Int) -> Option<Int> {
    Some(match int {
        Int::U8 => Int::U16,
        Int::U16 => Int::U32,
        Int::U32 => Int::U64,
        Int::U64 => Int::U128,
        Int::I8 => Int::I16,
        Int::I16 => Int::I32,
        Int::I32 => Int::I64,
        Int::I64 => Int::I128,
        Int::U128 | Int::I128 => return None,
    })
}

pub fn unsigned(int: Int) -> Int {
    match int {
        Int::I8 => Int::U8,
        Int::I16 => Int::U16,
        Int::I32 => Int::U32,
        Int::I64 => Int::U64,
        Int::I128 => Int::U128,
        it => it,
    }
}

/// The value of an integer constant, from its bits.
pub enum Literal {
    Number(String),
    /// Its limbs, as an object.
    Limbs(String),
}

pub fn integer(int: Int, bits: u128) -> Result<Literal> {
    let width = int.bits();
    if width < 128 && bits >> width != 0 {
        return Err(format!("{bits} doesn't fit in `{}`", int.rust()));
    }
    let is_negative = int.is_signed() && bits >> (width - 1) == 1;
    let value = if is_negative {
        (bits as i128) | (-1i128).checked_shl(width).unwrap_or(0)
    } else {
        bits as i128
    };
    let is_safe = value.unsigned_abs() < 1 << 53 && (value < 0) == is_negative;
    if is_safe {
        return Ok(Literal::Number(match value < 0 {
            true => format!("({value})"),
            false => value.to_string(),
        }));
    }
    let word = |at: u32| (bits >> at) as u32;
    let high = match int.is_signed() {
        true => i64::from(word(width - 32) as i32),
        false => word(width - 32).into(),
    };
    Ok(Literal::Limbs(match width {
        64 => format!("{{ hi: {high}, lo: {} }}", word(0)),
        _ => format!(
            "{{ hi: {high}, w2: {}, w1: {}, lo: {} }}",
            word(64),
            word(32),
            word(0)
        ),
    }))
}

pub fn float_literal(format: Format, bits: u128, has_bits: bool) -> Result<String> {
    let (value, canonical) = match format {
        Format::F32 if bits >> 32 == 0 => (f32::from_bits(bits as u32).into(), bits == 0x7fc0_0000),
        Format::F64 if bits >> 64 == 0 => (f64::from_bits(bits as u64), bits == 0x7ff8 << 48),
        _ => return Err(format!("{bits} doesn't fit in a float")),
    };
    if value.is_nan() {
        return match has_bits && !canonical {
            true => Err("no translation for a NaN with bits of its own".into()),
            false => Ok("NaN".into()),
        };
    }
    Ok(match value {
        f64::INFINITY => "Infinity".into(),
        f64::NEG_INFINITY => "(-Infinity)".into(),
        it if it.is_sign_negative() => format!("({it:?})"),
        it => format!("{it:?}"),
    })
}
