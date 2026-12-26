//! Operators on scalars. `logic/semantics/language/src/Operators.antt` in Rattle says what each computes.
//!
//! An integer of fewer than 32 bits is an `i32` with its own value, so with its sign if it has one. Each operator that could leave
//! more bits drops them. One of 128 bits is two of 64, of which the first has the low bits.

use crate::emit::Emitter;
use crate::ir::{Expr, Statement};
use crate::memory::Code;
use crate::shape::Leaf;
use rattle_ir::syntax::{Binary, Cast, Format, Int, Mode, Rounding, Unary};
use rattle_ir::types::Result;
use wasm_encoder::{Instruction as I, ValType};

fn name(leaf: Leaf) -> &'static str {
    match leaf {
        Leaf::Bool => "bool",
        Leaf::Int(int) => int.rust(),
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

fn op1(it: I<'static>, a: Expr) -> Expr {
    Expr::op(it, [a])
}

fn op2(it: I<'static>, a: Expr, b: Expr) -> Expr {
    Expr::op(it, [a, b])
}

fn select(test: Expr, a: Expr, b: Expr) -> Expr {
    Expr::op(I::Select, [a, b, test])
}

fn is_wide(leaf: Leaf) -> bool {
    leaf.value() == ValType::I64
}

fn number(is_wide: bool, it: i64) -> Expr {
    match is_wide {
        true => Expr::I64(it),
        false => Expr::I32(it as i32),
    }
}

/// The least and the greatest number of a type of up to 32 bits.
fn range(int: Int) -> (i64, i64) {
    let half = 1i64 << (int.bits().min(32) - 1);
    match int.is_signed() {
        true => (-half, half - 1),
        false => (0, 2 * half - 1),
    }
}

/// The value of an integer constant from its bits, and its name.
pub fn integer(int: Int, bits: u128) -> Result<(Expr, String)> {
    let width = int.bits();
    if width > 64 || bits >> width != 0 {
        return Err(format!("{bits} doesn't fit in `{}`", int.rust()));
    }
    let up = 64 - width;
    let value = match int.is_signed() {
        true => ((bits as u64) << up) as i64 >> up,
        false => bits as u64 as i64,
    };
    let text = match int.is_signed() {
        true => value.to_string(),
        false => (value as u64).to_string(),
    };
    Ok((number(width == 64, value), text))
}

pub fn float_literal(format: Format, bits: u128) -> Result<Expr> {
    let (is_nan, own) = match format {
        Format::F32 => (f32::from_bits(bits as u32).is_nan(), CANONICAL.0 as u128),
        Format::F64 => (f64::from_bits(bits as u64).is_nan(), CANONICAL.1 as u128),
    };
    if is_nan && bits != own {
        return Err("no translation for a NaN with bits of its own".into());
    }
    match format {
        Format::F32 if bits >> 32 == 0 => Ok(Expr::F32(bits as u32)),
        Format::F64 if bits >> 64 == 0 => Ok(Expr::F64(bits as u64)),
        _ => Err(format!("{bits} doesn't fit in a float")),
    }
}

/// The number of a type that has the low bits of this one.
fn wrap(int: Int, value: Expr) -> Expr {
    match int {
        Int::U8 => op2(I::I32And, value, Expr::I32(0xff)),
        Int::U16 => op2(I::I32And, value, Expr::I32(0xffff)),
        Int::I8 => op1(I::I32Extend8S, value),
        Int::I16 => op1(I::I32Extend16S, value),
        _ => value,
    }
}

/// The bits of a number, with zeros above them.
pub fn bits_of(int: Int, value: Expr) -> Expr {
    match int {
        Int::I8 => wrap(Int::U8, value),
        Int::I16 => wrap(Int::U16, value),
        _ => value,
    }
}

fn extend(int: Int, value: Expr) -> Expr {
    match (int.bits(), int.is_signed()) {
        (64, _) => value,
        (_, true) => op1(I::I64ExtendI32S, value),
        (_, false) => op1(I::I64ExtendI32U, value),
    }
}

fn pick<T>(is_wide: bool, wide: T, small: T) -> T {
    if is_wide { wide } else { small }
}

/// The parameters of a function on two or more `i64`.
const WIDE: [ValType; 4] = [ValType::I64; 4];

fn helper(
    e: &mut Emitter,
    name: &str,
    parameters: &[ValType],
    results: &[ValType],
    given: Vec<Expr>,
    write: impl FnOnce(&mut Emitter, &mut Code, Vec<Expr>) -> Result<Vec<Expr>>,
) -> Result<Expr> {
    let function = e.support(name, parameters, results, |e, code, all| {
        write(e, code, all)
    })?;
    Ok(Expr::Call(function, given))
}

pub fn unary(e: &mut Emitter, code: &mut Code, op: Unary, leaf: Leaf, a: Expr) -> Result<Expr> {
    match leaf {
        Leaf::Bool if op == Unary::Not => Ok(op1(I::I32Eqz, a)),
        Leaf::Int(int) => integer_unary(e, code, op, int, a),
        Leaf::Float(format) => float_unary(e, code, op, format, a),
        _ => no_rule("the operator", op, leaf),
    }
}

fn integer_unary(e: &mut Emitter, code: &mut Code, op: Unary, int: Int, a: Expr) -> Result<Expr> {
    let leaf = Leaf::Int(int);
    let is_wide = is_wide(leaf);
    let num = |it| number(is_wide, it);
    Ok(match op {
        Unary::Not => {
            let ones = match int {
                Int::U8 => 0xff,
                Int::U16 => 0xffff,
                _ => -1,
            };
            op2(pick(is_wide, I::I64Xor, I::I32Xor), a, num(ones))
        }
        Unary::Neg if int.is_signed() => op2(pick(is_wide, I::I64Sub, I::I32Sub), num(0), a),
        Unary::Abs(mode) if int.is_signed() && mode != Mode::AnyNan => {
            let a = code.hold(leaf.value(), a);
            let less = op2(pick(is_wide, I::I64LtS, I::I32LtS), a.clone(), num(0));
            let minus = op2(pick(is_wide, I::I64Sub, I::I32Sub), num(0), a.clone());
            let it = select(less, minus, a);
            match (mode, int.bits()) {
                (Mode::Saturating, 8 | 16) => {
                    let it = code.hold(ValType::I32, it);
                    let most = Expr::I32(range(int).1 as i32);
                    let is_more = op2(I::I32GtS, it.clone(), most.clone());
                    select(is_more, most, it)
                }
                // Only the least number is still negative, and all but its top bit is that of the greatest.
                (Mode::Saturating, bits) => {
                    let it = code.hold(leaf.value(), it);
                    let shift = pick(is_wide, I::I64ShrS, I::I32ShrS);
                    let sign = op2(shift, it.clone(), num(i64::from(bits) - 1));
                    op2(pick(is_wide, I::I64Xor, I::I32Xor), it, sign)
                }
                _ => wrap(int, it),
            }
        }
        Unary::LeadingZeros if is_wide => op1(I::I64Clz, a),
        Unary::LeadingZeros => {
            let all = op1(I::I32Clz, bits_of(int, a));
            op2(I::I32Sub, all, Expr::I32(32 - int.bits() as i32))
        }
        Unary::TrailingZeros if is_wide => op1(I::I64Ctz, a),
        Unary::TrailingZeros => {
            let a = match int.bits() {
                32 => a,
                bits => op2(I::I32Or, a, Expr::I32(1 << bits)),
            };
            op1(I::I32Ctz, a)
        }
        Unary::CountOnes if is_wide => op1(I::I64Popcnt, a),
        Unary::CountOnes => op1(I::I32Popcnt, bits_of(int, a)),
        Unary::SwapBytes => match int.bits() {
            8 => a,
            16 => {
                let a = code.hold(ValType::I32, bits_of(int, a));
                let up = op2(I::I32Shl, a.clone(), Expr::I32(8));
                let down = op2(I::I32ShrU, a, Expr::I32(8));
                wrap(int, op2(I::I32Or, up, down))
            }
            32 => {
                let a = code.hold(ValType::I32, a);
                let even = op2(I::I32Rotl, a.clone(), Expr::I32(8));
                let even = op2(I::I32And, even, Expr::I32(0x00ff_00ff));
                let odd = op2(I::I32Rotr, a, Expr::I32(8));
                let odd = op2(I::I32And, odd, Expr::I32(0xff00_ff00_u32 as i32));
                op2(I::I32Or, even, odd)
            }
            _ => swapped(e, "swap bytes", &[8, 16, 32], a)?,
        },
        Unary::ReverseBits => {
            let all = swapped(e, "reverse bits", &[1, 2, 4, 8, 16, 32], extend(int, a))?;
            if is_wide {
                return Ok(all);
            }
            let down = op2(I::I64ShrU, all, Expr::I64(64 - i64::from(int.bits())));
            wrap(int, op1(I::I32WrapI64, down))
        }
        _ => return no_rule("the operator", op, leaf),
    })
}

/// A number whose groups of so many bits each change places with their neighbors, for one width after another.
fn swapped(e: &mut Emitter, name: &str, widths: &[u32], a: Expr) -> Result<Expr> {
    helper(
        e,
        name,
        &WIDE[..1],
        &WIDE[..1],
        vec![a],
        |_, code, given| {
            let mut all = given[0].clone();
            for &width in widths {
                let it = code.hold(ValType::I64, all);
                // Ones where the lower one of each two is.
                let low = (0..64u32).filter(|at| at / width % 2 == 0);
                let low = Expr::I64(low.fold(0u64, |all, at| all | 1 << at) as i64);
                let by = || Expr::I64(width.into());
                let down = op2(I::I64ShrU, it.clone(), by());
                let down = op2(I::I64And, down, low.clone());
                let up = op2(I::I64Shl, op2(I::I64And, it, low), by());
                all = op2(I::I64Or, down, up);
            }
            Ok(vec![all])
        },
    )
}

/// The bits that Rattle's own operators give a NaN of each format.
const CANONICAL: (u32, u64) = (0x7fc0_0000, 0x7ff8 << 48);

/// A NaN has the bits that Rattle's own operators give one, whatever this engine's do.
pub fn canonical(code: &mut Code, format: Format, a: Expr) -> Expr {
    let (ty, ne, nan) = match format {
        Format::F32 => (ValType::F32, I::F32Ne, Expr::F32(CANONICAL.0)),
        Format::F64 => (ValType::F64, I::F64Ne, Expr::F64(CANONICAL.1)),
    };
    let a = code.hold(ty, a);
    select(op2(ne, a.clone(), a.clone()), nan, a)
}

fn float_unary(
    e: &mut Emitter,
    code: &mut Code,
    op: Unary,
    format: Format,
    a: Expr,
) -> Result<Expr> {
    let is_double = format == Format::F64;
    let leaf = Leaf::Float(format);
    let own =
        |double: I<'static>, single: I<'static>, a: Expr| op1(pick(is_double, double, single), a);
    Ok(match op {
        Unary::Neg => own(I::F64Neg, I::F32Neg, a),
        Unary::Abs(Mode::Strict) => own(I::F64Abs, I::F32Abs, a),
        Unary::IsNan => {
            let a = code.hold(leaf.value(), a);
            op2(pick(is_double, I::F64Ne, I::F32Ne), a.clone(), a)
        }
        Unary::Canonical => canonical(code, format, a),
        Unary::Sqrt => own(I::F64Sqrt, I::F32Sqrt, a),
        Unary::ToWhole(way) => match way {
            Rounding::TowardZero => own(I::F64Trunc, I::F32Trunc, a),
            Rounding::TowardNegative => own(I::F64Floor, I::F32Floor, a),
            Rounding::TowardPositive => own(I::F64Ceil, I::F32Ceil, a),
            Rounding::TiesEven => own(I::F64Nearest, I::F32Nearest, a),
            Rounding::TiesAway => {
                let ty = [leaf.value()];
                let key = format!("round {}", name(leaf));
                return helper(e, &key, &ty, &ty, vec![a], |_, code, given| {
                    let a = given[0].clone();
                    let num = |it: f64| match format {
                        Format::F32 => Expr::F32((it as f32).to_bits()),
                        Format::F64 => Expr::F64(it.to_bits()),
                    };
                    let whole = own(I::F64Trunc, I::F32Trunc, a.clone());
                    let whole = code.hold(ty[0], whole);
                    // The difference is exact.
                    let rest = pick(is_double, I::F64Sub, I::F32Sub);
                    let rest = op2(rest, a.clone(), whole.clone());
                    let rest = own(I::F64Abs, I::F32Abs, rest);
                    let is_up = op2(pick(is_double, I::F64Ge, I::F32Ge), rest, num(0.5));
                    let one = pick(is_double, I::F64Copysign, I::F32Copysign);
                    let one = op2(one, num(1.0), a);
                    let more = op2(pick(is_double, I::F64Add, I::F32Add), whole.clone(), one);
                    Ok(vec![select(is_up, more, whole)])
                });
            }
        },
        _ => return no_rule("the operator", op, leaf),
    })
}

pub fn binary(
    e: &mut Emitter,
    code: &mut Code,
    op: Binary,
    (left, right): (Leaf, Leaf),
    a: Expr,
    b: Expr,
) -> Result<Expr> {
    if let (
        Binary::Shl(_) | Binary::Shr(_) | Binary::RotateLeft | Binary::RotateRight,
        Leaf::Int(int),
        Leaf::Int(by),
    ) = (op, left, right)
    {
        return shift(code, op, int, by, a, b);
    }
    if left != right {
        return no_rule("an operand of", op, right);
    }
    if let Some(it) = comparison(code, op, left, &a, &b) {
        return Ok(it);
    }
    match left {
        Leaf::Int(int) => integer_binary(e, code, op, int, a, b),
        Leaf::Float(format) => float_binary(code, op, format, a, b),
        Leaf::Bool => Ok(match op {
            Binary::BitAnd => op2(I::I32And, a, b),
            Binary::BitOr => op2(I::I32Or, a, b),
            Binary::BitXor => op2(I::I32Xor, a, b),
            Binary::BitNand => op1(I::I32Eqz, op2(I::I32And, a, b)),
            _ => return no_rule("the operator", op, left),
        }),
        Leaf::Tag(_) => no_rule("the operator", op, left),
    }
}

fn comparison(code: &mut Code, op: Binary, leaf: Leaf, a: &Expr, b: &Expr) -> Option<Expr> {
    // Eq, ne, lt, le, gt and ge.
    let all: [I<'static>; 6] = match (leaf.value(), leaf.is_signed()) {
        (ValType::F32, _) => [I::F32Eq, I::F32Ne, I::F32Lt, I::F32Le, I::F32Gt, I::F32Ge],
        (ValType::F64, _) => [I::F64Eq, I::F64Ne, I::F64Lt, I::F64Le, I::F64Gt, I::F64Ge],
        (ValType::I64, true) => [
            I::I64Eq,
            I::I64Ne,
            I::I64LtS,
            I::I64LeS,
            I::I64GtS,
            I::I64GeS,
        ],
        (ValType::I64, false) => [
            I::I64Eq,
            I::I64Ne,
            I::I64LtU,
            I::I64LeU,
            I::I64GtU,
            I::I64GeU,
        ],
        (_, true) => [
            I::I32Eq,
            I::I32Ne,
            I::I32LtS,
            I::I32LeS,
            I::I32GtS,
            I::I32GeS,
        ],
        (_, false) => [
            I::I32Eq,
            I::I32Ne,
            I::I32LtU,
            I::I32LeU,
            I::I32GtU,
            I::I32GeU,
        ],
    };
    let at = match op {
        Binary::Eq => 0,
        Binary::Ne => 1,
        Binary::Lt => 2,
        Binary::Le => 3,
        Binary::Gt => 4,
        Binary::Ge => 5,
        Binary::ThreeWay if !matches!(leaf, Leaf::Float(_)) => {
            let [_, _, less, _, more, _] = all;
            let a = code.hold(leaf.value(), a.clone());
            let b = code.hold(leaf.value(), b.clone());
            let more = op2(more, a.clone(), b.clone());
            return Some(op2(I::I32Sub, more, op2(less, a, b)));
        }
        _ => return None,
    };
    let it = all.into_iter().nth(at)?;
    Some(op2(it, a.clone(), b.clone()))
}

fn shift(code: &mut Code, op: Binary, int: Int, by_int: Int, a: Expr, by: Expr) -> Result<Expr> {
    let leaf = Leaf::Int(int);
    let is_wide = is_wide(leaf);
    if let Binary::Shl(mode) | Binary::Shr(mode) = op
        && !matches!(mode, Mode::Strict | Mode::Wrapping)
    {
        return no_rule("the operator", op, leaf);
    }
    let mut by = match (is_wide, by_int.bits() == 64) {
        (true, false) => op1(I::I64ExtendI32U, by),
        (false, true) => op1(I::I32WrapI64, by),
        _ => by,
    };
    let bits = int.bits() as i32;
    // WebAssembly takes the low bits of it as well, for the widths that it has.
    if bits < 32 && !matches!(op, Binary::Shl(Mode::Strict) | Binary::Shr(Mode::Strict)) {
        by = op2(I::I32And, by, Expr::I32(bits - 1));
    }
    Ok(match op {
        Binary::Shl(_) => wrap(int, op2(pick(is_wide, I::I64Shl, I::I32Shl), a, by)),
        Binary::Shr(_) => match int.is_signed() {
            true => op2(pick(is_wide, I::I64ShrS, I::I32ShrS), a, by),
            false => op2(pick(is_wide, I::I64ShrU, I::I32ShrU), a, by),
        },
        _ if bits >= 32 => {
            let it = match op {
                Binary::RotateLeft => pick(is_wide, I::I64Rotl, I::I32Rotl),
                _ => pick(is_wide, I::I64Rotr, I::I32Rotr),
            };
            op2(it, a, by)
        }
        _ => {
            let a = code.hold(ValType::I32, bits_of(int, a));
            let by = code.hold(ValType::I32, by);
            let rest = op2(I::I32Sub, Expr::I32(bits), by.clone());
            let (up, down) = match op {
                Binary::RotateLeft => (by, rest),
                _ => (rest, by),
            };
            let up = op2(I::I32Shl, a.clone(), up);
            wrap(int, op2(I::I32Or, up, op2(I::I32ShrU, a, down)))
        }
    })
}

fn integer_binary(
    e: &mut Emitter,
    code: &mut Code,
    op: Binary,
    int: Int,
    a: Expr,
    b: Expr,
) -> Result<Expr> {
    let leaf = Leaf::Int(int);
    let is_wide = is_wide(leaf);
    let signed = int.is_signed();
    let num = |it| number(is_wide, it);
    Ok(match op {
        Binary::Add(mode) | Binary::Sub(mode) | Binary::Mul(mode) => {
            let own = match op {
                Binary::Add(_) => [I::I64Add, I::I32Add],
                Binary::Sub(_) => [I::I64Sub, I::I32Sub],
                _ => [I::I64Mul, I::I32Mul],
            };
            let [wide, small] = own;
            match mode {
                // Rattle proved that it fits, so there is nothing to drop.
                Mode::Strict => op2(pick(is_wide, wide, small), a, b),
                Mode::Wrapping => {
                    let all = op2(pick(is_wide, wide, small), a, b);
                    wrap(int, all)
                }
                Mode::Saturating if is_wide => {
                    let key = format!("{op:?} {}", int.rust());
                    let given = vec![a, b];
                    helper(e, &key, &WIDE[..2], &WIDE[..1], given, |e, code, given| {
                        saturating(e, code, op, int, &given)
                    })?
                }
                Mode::Saturating => {
                    let exact = op2(wide, extend(int, a), extend(int, b));
                    // The product of two unsigned numbers can have its top bit set.
                    let is_product = matches!(op, Binary::Mul(_)) && !signed;
                    clamp(code, exact, range(int), !is_product)
                }
                Mode::AnyNan => return no_rule("the operator", op, leaf),
            }
        }
        // Rattle proved that the divisor isn't 0. Only the least number by -1 has no room.
        Binary::Div(mode) if mode != Mode::AnyNan => match (signed, mode) {
            (false, _) => op2(pick(is_wide, I::I64DivU, I::I32DivU), a, b),
            (true, Mode::Strict) => op2(pick(is_wide, I::I64DivS, I::I32DivS), a, b),
            (true, _) => {
                let ty = [leaf.value(); 2];
                let key = format!("{op:?} {}", int.rust());
                let given = vec![a, b];
                helper(e, &key, &ty, &ty[..1], given, |e, code, given| {
                    let [a, b] = &given[..] else {
                        return Err("a quotient is of two numbers".into());
                    };
                    let is_minus = op2(pick(is_wide, I::I64Eq, I::I32Eq), b.clone(), num(-1));
                    let zero = num(0);
                    let mode = Binary::Sub(mode);
                    let (minus, it) =
                        code.within(|code| integer_binary(e, code, mode, int, zero, a.clone()))?;
                    let minus = [minus, vec![Statement::Return(vec![it])]].concat();
                    code.push(Statement::If(is_minus, minus, vec![]));
                    let exact = pick(is_wide, I::I64DivS, I::I32DivS);
                    Ok(vec![op2(exact, a.clone(), b.clone())])
                })?
            }
        },
        // WebAssembly has a 0 for the least number by -1.
        Binary::Rem(mode) if mode != Mode::AnyNan => match signed {
            true => op2(pick(is_wide, I::I64RemS, I::I32RemS), a, b),
            false => op2(pick(is_wide, I::I64RemU, I::I32RemU), a, b),
        },
        Binary::Min | Binary::Max => {
            let a = code.hold(leaf.value(), a);
            let b = code.hold(leaf.value(), b);
            let less = match signed {
                true => pick(is_wide, I::I64LtS, I::I32LtS),
                false => pick(is_wide, I::I64LtU, I::I32LtU),
            };
            let is_less = op2(less, a.clone(), b.clone());
            match op {
                Binary::Min => select(is_less, a, b),
                _ => select(is_less, b, a),
            }
        }
        Binary::BitAnd => op2(pick(is_wide, I::I64And, I::I32And), a, b),
        Binary::BitOr => op2(pick(is_wide, I::I64Or, I::I32Or), a, b),
        Binary::BitXor => op2(pick(is_wide, I::I64Xor, I::I32Xor), a, b),
        Binary::BitNand => {
            let both = op2(pick(is_wide, I::I64And, I::I32And), a, b);
            integer_unary(e, code, Unary::Not, int, both)?
        }
        _ => return no_rule("the operator", op, leaf),
    })
}

/// An `i64` as the nearest number of a type of up to 32 bits.
fn clamp(code: &mut Code, exact: Expr, (least, greatest): (i64, i64), is_signed: bool) -> Expr {
    let exact = code.hold(ValType::I64, exact);
    let more = pick(is_signed, I::I64GtS, I::I64GtU);
    let is_more = op2(more, exact.clone(), Expr::I64(greatest));
    let mut it = select(is_more, Expr::I64(greatest), exact.clone());
    if is_signed {
        let is_less = op2(I::I64LtS, exact, Expr::I64(least));
        it = select(is_less, Expr::I64(least), it);
    }
    op1(I::I32WrapI64, it)
}

fn saturating(
    e: &mut Emitter,
    code: &mut Code,
    op: Binary,
    int: Int,
    given: &[Expr],
) -> Result<Vec<Expr>> {
    let [a, b] = given else {
        return Err("an operator is on two numbers".into());
    };
    let own = match op {
        Binary::Add(_) => Intrinsic::Add,
        Binary::Sub(_) => Intrinsic::Sub,
        _ => Intrinsic::Mul,
    };
    let [all, over] = overflowing(e, code, own, int, a.clone(), b.clone())?;
    let end = match (int.is_signed(), op) {
        (false, Binary::Sub(_)) => Expr::I64(0),
        (false, _) => Expr::I64(-1),
        (true, _) => {
            // A sum has the sign of the first, and a product that of both.
            let sign = match op {
                Binary::Mul(_) => op2(I::I64Xor, a.clone(), b.clone()),
                _ => a.clone(),
            };
            let sign = op2(I::I64ShrS, sign, Expr::I64(63));
            op2(I::I64Xor, sign, Expr::I64(i64::MAX))
        }
    };
    Ok(vec![select(over, end, all)])
}

fn float_binary(code: &mut Code, op: Binary, format: Format, a: Expr, b: Expr) -> Result<Expr> {
    let leaf = Leaf::Float(format);
    let has_rule = |mode| matches!(mode, Mode::Strict | Mode::AnyNan);
    let is_double = format == Format::F64;
    let own = |double: I<'static>, single: I<'static>, a: Expr, b: Expr| {
        op2(pick(is_double, double, single), a, b)
    };
    Ok(match op {
        Binary::Add(mode) if has_rule(mode) => own(I::F64Add, I::F32Add, a, b),
        Binary::Sub(mode) if has_rule(mode) => {
            let (a, b) = (a, b);
            own(I::F64Sub, I::F32Sub, a, b)
        }
        Binary::Mul(mode) if has_rule(mode) => own(I::F64Mul, I::F32Mul, a, b),
        Binary::Div(mode) if has_rule(mode) => own(I::F64Div, I::F32Div, a, b),
        // Of a NaN and a number, these give the number. Equal operands, including signed zeroes,
        // keep the first operand, as MIR's other backends do.
        Binary::Min | Binary::Max => {
            let a = code.hold(leaf.value(), a);
            let b = code.hold(leaf.value(), b);
            let is_nan = |it: &Expr| own(I::F64Ne, I::F32Ne, it.clone(), it.clone());
            let takes_second = match op {
                Binary::Min => own(I::F64Lt, I::F32Lt, b.clone(), a.clone()),
                Binary::Max => own(I::F64Lt, I::F32Lt, a.clone(), b.clone()),
                _ => unreachable!(),
            };
            select(op2(I::I32Or, is_nan(&a), takes_second), b, a)
        }
        Binary::Minimum => own(I::F64Min, I::F32Min, a, b),
        Binary::Maximum => own(I::F64Max, I::F32Max, a, b),
        Binary::CopySign => own(I::F64Copysign, I::F32Copysign, a, b),
        _ => return no_rule("the operator", op, leaf),
    })
}

pub fn cast(code: &mut Code, kind: Cast, from: Leaf, to: Leaf, a: Expr) -> Result<Expr> {
    let refused = || {
        Err(format!(
            "no translation for the cast `{kind:?}` from `{}` to `{}`",
            name(from),
            name(to)
        ))
    };
    Ok(match (kind, from, to) {
        (Cast::Exact | Cast::Truncating, Leaf::Bool, Leaf::Int(int)) => match int.bits() {
            64 => op1(I::I64ExtendI32U, a),
            _ => a,
        },
        (Cast::Exact | Cast::Truncating, Leaf::Int(own), Leaf::Int(int)) => {
            let it = match (own.bits() == 64, int.bits() == 64) {
                (false, true) => return Ok(extend(own, a)),
                (true, true) => return Ok(a),
                (true, false) => op1(I::I32WrapI64, a),
                (false, false) => a,
            };
            let (least, greatest) = range(int);
            let (own_least, own_greatest) = range(own);
            let is_within = own.bits() < 64 && least <= own_least && own_greatest <= greatest;
            match kind == Cast::Exact || is_within {
                true => it,
                false => wrap(int, it),
            }
        }
        (Cast::Saturating, Leaf::Int(own), Leaf::Int(int)) => {
            let a = extend(own, a);
            // One that isn't signed has its top bit set only as a `u64`.
            let is_signed = own != Int::U64;
            if int.bits() < 64 {
                return Ok(clamp(code, a, range(int), is_signed));
            }
            if is_signed == int.is_signed() || own.bits() < 64 && !own.is_signed() {
                return Ok(a);
            }
            let a = code.hold(ValType::I64, a);
            let is_out = op2(I::I64LtS, a.clone(), Expr::I64(0));
            let end = if int.is_signed() { i64::MAX } else { 0 };
            select(is_out, Expr::I64(end), a)
        }
        // Rattle proved that what is left without the fraction fits.
        (Cast::Exact | Cast::Truncating, Leaf::Float(format), Leaf::Int(int)) => {
            let is_wide = int.bits() == 64;
            op1(
                match (format, is_wide, int.is_signed()) {
                    (Format::F32, true, true) => I::I64TruncF32S,
                    (Format::F32, true, false) => I::I64TruncF32U,
                    (Format::F32, false, true) => I::I32TruncF32S,
                    (Format::F32, false, false) => I::I32TruncF32U,
                    (Format::F64, true, true) => I::I64TruncF64S,
                    (Format::F64, true, false) => I::I64TruncF64U,
                    (Format::F64, false, true) => I::I32TruncF64S,
                    (Format::F64, false, false) => I::I32TruncF64U,
                },
                a,
            )
        }
        (Cast::Saturating, Leaf::Float(format), Leaf::Int(int)) => {
            let is_single = format == Format::F32;
            if int.bits() < 64 {
                // No number of up to 32 bits is out of the range of an `i64`, and what is out of that is out of the smaller one.
                let it = pick(is_single, I::I64TruncSatF32S, I::I64TruncSatF64S);
                return Ok(clamp(code, op1(it, a), range(int), true));
            }
            op1(
                match int.is_signed() {
                    true => pick(is_single, I::I64TruncSatF32S, I::I64TruncSatF64S),
                    false => pick(is_single, I::I64TruncSatF32U, I::I64TruncSatF64U),
                },
                a,
            )
        }
        (Cast::Exact | Cast::Rounding, Leaf::Int(own), Leaf::Float(format)) => {
            let is_wide = own.bits() == 64;
            op1(
                match (format, is_wide, own.is_signed()) {
                    (Format::F32, true, true) => I::F32ConvertI64S,
                    (Format::F32, true, false) => I::F32ConvertI64U,
                    (Format::F32, false, true) => I::F32ConvertI32S,
                    (Format::F32, false, false) => I::F32ConvertI32U,
                    (Format::F64, true, true) => I::F64ConvertI64S,
                    (Format::F64, true, false) => I::F64ConvertI64U,
                    (Format::F64, false, true) => I::F64ConvertI32S,
                    (Format::F64, false, false) => I::F64ConvertI32U,
                },
                a,
            )
        }
        (Cast::Exact | Cast::Rounding, Leaf::Float(own), Leaf::Float(format)) => {
            match (own, format) {
                (Format::F32, Format::F64) => op1(I::F64PromoteF32, a),
                (Format::F64, Format::F32) => op1(I::F32DemoteF64, a),
                _ => a,
            }
        }
        (Cast::Bits, Leaf::Float(Format::F32), Leaf::Int(Int::U32)) => op1(I::I32ReinterpretF32, a),
        (Cast::Bits, Leaf::Float(Format::F64), Leaf::Int(Int::U64)) => op1(I::I64ReinterpretF64, a),
        (Cast::Bits, Leaf::Int(Int::U32), Leaf::Float(Format::F32)) => op1(I::F32ReinterpretI32, a),
        (Cast::Bits, Leaf::Int(Int::U64), Leaf::Float(Format::F64)) => op1(I::F64ReinterpretI64, a),
        _ => return refused(),
    })
}

// ---- Two results

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Intrinsic {
    Add,
    Sub,
    Mul,
}

/// What an operator that never overflows gives, and whether that isn't the exact result.
pub fn overflowing(
    e: &mut Emitter,
    code: &mut Code,
    op: Intrinsic,
    int: Int,
    a: Expr,
    b: Expr,
) -> Result<[Expr; 2]> {
    let ty = Leaf::Int(int).value();
    if int.bits() < 64 {
        let own = match op {
            Intrinsic::Add => I::I64Add,
            Intrinsic::Sub => I::I64Sub,
            Intrinsic::Mul => I::I64Mul,
        };
        let exact = code.hold(ValType::I64, op2(own, extend(int, a), extend(int, b)));
        let low = wrap(int, op1(I::I32WrapI64, exact.clone()));
        let low = code.hold(ValType::I32, low);
        let over = op2(I::I64Ne, extend(int, low.clone()), exact);
        return Ok([low, over]);
    }
    let (a, b) = (code.hold(ty, a), code.hold(ty, b));
    let is_signed = int.is_signed();
    let negative = |it: Expr| op2(I::I64LtS, it, Expr::I64(0));
    let differs = |a: &Expr, b: &Expr| op2(I::I64Xor, a.clone(), b.clone());
    Ok(match op {
        Intrinsic::Add => {
            let sum = code.hold(ty, op2(I::I64Add, a.clone(), b.clone()));
            let over = match is_signed {
                true => negative(op2(I::I64And, differs(&a, &sum), differs(&b, &sum))),
                false => op2(I::I64LtU, sum.clone(), a),
            };
            [sum, over]
        }
        Intrinsic::Sub => {
            let rest = code.hold(ty, op2(I::I64Sub, a.clone(), b.clone()));
            let over = match is_signed {
                true => negative(op2(I::I64And, differs(&a, &b), differs(&a, &rest))),
                false => op2(I::I64LtU, a, b),
            };
            [rest, over]
        }
        Intrinsic::Mul => {
            let low = code.hold(ty, op2(I::I64Mul, a.clone(), b.clone()));
            let high = high(e, code, is_signed, a, b)?;
            let fits = match is_signed {
                true => op2(I::I64ShrS, low.clone(), Expr::I64(63)),
                false => Expr::I64(0),
            };
            [low, op2(I::I64Ne, high, fits)]
        }
    })
}

/// The high 64 bits of a product.
fn high(e: &mut Emitter, code: &mut Code, is_signed: bool, a: Expr, b: Expr) -> Result<Expr> {
    let (a, b) = (code.hold(ValType::I64, a), code.hold(ValType::I64, b));
    let given = vec![a.clone(), b.clone()];
    let all = helper(
        e,
        "mul high",
        &WIDE[..2],
        &WIDE[..1],
        given,
        |_, code, given| {
            let low = |it: &Expr| op2(I::I64And, it.clone(), Expr::I64(0xffff_ffff));
            let high = |it: &Expr| op2(I::I64ShrU, it.clone(), Expr::I64(32));
            let times = |a: Expr, b: Expr| op2(I::I64Mul, a, b);
            let plus = |a: Expr, b: Expr| op2(I::I64Add, a, b);
            let (a, b) = (&given[0], &given[1]);
            let first = code.hold(ValType::I64, times(low(a), low(b)));
            let second = plus(times(high(a), low(b)), high(&first));
            let second = code.hold(ValType::I64, second);
            let third = plus(times(low(a), high(b)), low(&second));
            let third = code.hold(ValType::I64, third);
            let all = plus(times(high(a), high(b)), high(&second));
            Ok(vec![plus(all, high(&third))])
        },
    )?;
    if !is_signed {
        return Ok(all);
    }
    // As an unsigned number, a negative one is 2^64 more.
    let more = |a: &Expr, b: &Expr| {
        let sign = op2(I::I64ShrS, a.clone(), Expr::I64(63));
        op2(I::I64And, sign, b.clone())
    };
    let all = op2(I::I64Sub, all, more(&a, &b));
    Ok(op2(I::I64Sub, all, more(&b, &a)))
}

/// The low and the high half of `a * b + c + d`.
pub fn widening(
    e: &mut Emitter,
    code: &mut Code,
    int: Int,
    (a, b): (Expr, Expr),
    more: Vec<Expr>,
) -> Result<[Expr; 2]> {
    let ty = ValType::I64;
    if int.bits() < 64 {
        let mut all = op2(I::I64Mul, extend(int, a), extend(int, b));
        for it in more {
            all = op2(I::I64Add, all, extend(int, it));
        }
        let all = code.hold(ty, all);
        let shift = pick(int.is_signed(), I::I64ShrS, I::I64ShrU);
        let low = wrap(unsigned(int), op1(I::I32WrapI64, all.clone()));
        let high = op2(shift, all, Expr::I64(int.bits().into()));
        return Ok([low, wrap(int, op1(I::I32WrapI64, high))]);
    }
    let (a, b) = (code.hold(ty, a), code.hold(ty, b));
    let mut low = code.hold(ty, op2(I::I64Mul, a.clone(), b.clone()));
    let mut all = high(e, code, int.is_signed(), a, b)?;
    for it in more {
        let it = code.hold(ty, it);
        let sum = code.hold(ty, op2(I::I64Add, low, it.clone()));
        let carry = op1(I::I64ExtendI32U, op2(I::I64LtU, sum.clone(), it.clone()));
        all = op2(I::I64Add, all, carry);
        if int.is_signed() {
            all = op2(I::I64Add, all, op2(I::I64ShrS, it, Expr::I64(63)));
        }
        low = sum;
    }
    Ok([low, all])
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

// ---- 128 bits

fn both(code: &mut Code, all: Vec<Expr>) -> Result<[Expr; 2]> {
    let mut held = all.into_iter().map(|it| code.hold(ValType::I64, it));
    match (held.next(), held.next()) {
        (Some(low), Some(high)) => Ok([low, high]),
        _ => Err("a number of 128 bits isn't two".into()),
    }
}

/// An operator on numbers of 128 bits, whose result is one or a `bool`.
pub fn double(
    e: &mut Emitter,
    code: &mut Code,
    op: Binary,
    signed: bool,
    a: Vec<Expr>,
    b: Vec<Expr>,
) -> Result<Vec<Expr>> {
    let int = if signed { Int::I128 } else { Int::U128 };
    let ([a, x], [b, y]) = (both(code, a)?, both(code, b)?);
    let ty = ValType::I64;
    let plus = |a: Expr, b: Expr| op2(I::I64Add, a, b);
    let less = |(a, x): (&Expr, &Expr), (b, y): (&Expr, &Expr)| {
        let is_same = op2(I::I64Eq, x.clone(), y.clone());
        select(
            is_same,
            op2(I::I64LtU, a.clone(), b.clone()),
            op2(pick(signed, I::I64LtS, I::I64LtU), x.clone(), y.clone()),
        )
    };
    let different = |a: &Expr, x: &Expr, b: &Expr, y: &Expr| {
        let low = op2(I::I64Xor, a.clone(), b.clone());
        op2(I::I64Or, low, op2(I::I64Xor, x.clone(), y.clone()))
    };
    Ok(match op {
        Binary::Eq => vec![op1(I::I64Eqz, different(&a, &x, &b, &y))],
        Binary::Ne => vec![op2(I::I64Ne, different(&a, &x, &b, &y), Expr::I64(0))],
        Binary::Lt => vec![less((&a, &x), (&b, &y))],
        Binary::Gt => vec![less((&b, &y), (&a, &x))],
        Binary::Ge => vec![op1(I::I32Eqz, less((&a, &x), (&b, &y)))],
        Binary::Le => vec![op1(I::I32Eqz, less((&b, &y), (&a, &x)))],
        Binary::ThreeWay => {
            let (is_more, is_less) = (less((&b, &y), (&a, &x)), less((&a, &x), (&b, &y)));
            vec![op2(I::I32Sub, is_more, is_less)]
        }
        Binary::Add(Mode::Strict | Mode::Wrapping) => {
            let low = code.hold(ty, plus(a.clone(), b));
            let carry = op1(I::I64ExtendI32U, op2(I::I64LtU, low.clone(), a));
            vec![low, plus(plus(x, y), carry)]
        }
        Binary::Sub(Mode::Strict | Mode::Wrapping) => {
            let low = op2(I::I64Sub, a.clone(), b.clone());
            let borrow = op1(I::I64ExtendI32U, op2(I::I64LtU, a, b));
            let high = op2(I::I64Sub, x, y);
            vec![low, op2(I::I64Sub, high, borrow)]
        }
        Binary::Mul(Mode::Strict | Mode::Wrapping) => {
            let low = op2(I::I64Mul, a.clone(), b.clone());
            let more = plus(op2(I::I64Mul, a.clone(), y), op2(I::I64Mul, x, b.clone()));
            vec![low, plus(high(e, code, false, a, b)?, more)]
        }
        Binary::Div(mode) | Binary::Rem(mode) if mode != Mode::AnyNan => {
            let is_rest = matches!(op, Binary::Rem(_));
            let function = if !signed {
                e.support("divide u128", &WIDE, &WIDE, divided)?
            } else if matches!(mode, Mode::Strict | Mode::Wrapping) {
                e.support("divide i128", &WIDE, &WIDE, signed_divided)?
            } else {
                return no_rule("the operator", op, Leaf::Int(int));
            };
            let all = e.call(code, function, &WIDE, vec![a, x, b, y]);
            all[if is_rest { 2..4 } else { 0..2 }].to_vec()
        }
        Binary::BitAnd => vec![op2(I::I64And, a, b), op2(I::I64And, x, y)],
        Binary::BitOr => vec![op2(I::I64Or, a, b), op2(I::I64Or, x, y)],
        Binary::BitXor => vec![op2(I::I64Xor, a, b), op2(I::I64Xor, x, y)],
        _ => return no_rule("the operator", op, Leaf::Int(int)),
    })
}

/// Divide magnitudes. The quotient takes the xor of the signs and the remainder the dividend's sign.
/// Negation modulo 2^128 works also for MIN, whose magnitude only fits unsigned.
fn signed_divided(e: &mut Emitter, code: &mut Code, given: Vec<Expr>) -> Result<Vec<Expr>> {
    let [a, x, b, y] = &given[..] else {
        return Err("a quotient is of two numbers".into());
    };
    let negate = |lo: &Expr, hi: &Expr, sign: &Expr| {
        // (value XOR mask) - mask, with a borrow iff negating a nonzero low half.
        let low = op2(I::I64Xor, lo.clone(), sign.clone());
        let borrow = op2(I::I64LtU, low.clone(), sign.clone());
        let high = op2(I::I64Xor, hi.clone(), sign.clone());
        let high = op2(I::I64Sub, high, sign.clone());
        [
            op2(I::I64Sub, low, sign.clone()),
            op2(I::I64Sub, high, op1(I::I64ExtendI32U, borrow)),
        ]
    };
    let [left, right] =
        [x, y].map(|it| code.hold(ValType::I64, op2(I::I64ShrS, it.clone(), Expr::I64(63))));
    let args = [negate(a, x, &left), negate(b, y, &right)].concat();
    let function = e.support("divide u128", &WIDE, &WIDE, divided)?;
    let all = e.call(code, function, &WIDE, args);
    let sign = op2(I::I64Xor, left.clone(), right);
    Ok([
        negate(&all[0], &all[1], &sign),
        negate(&all[2], &all[3], &left),
    ]
    .concat())
}

/// The quotient and the remainder of two unsigned numbers of 128 bits.
fn divided(_: &mut Emitter, code: &mut Code, given: Vec<Expr>) -> Result<Vec<Expr>> {
    let [a, x, b, y] = &given[..] else {
        return Err("a quotient is of two numbers".into());
    };
    let ty = ValType::I64;
    let is_small = op1(I::I64Eqz, op2(I::I64Or, x.clone(), y.clone()));
    let all = vec![
        op2(I::I64DivU, a.clone(), b.clone()),
        Expr::I64(0),
        op2(I::I64RemU, a.clone(), b.clone()),
        Expr::I64(0),
    ];
    code.push(Statement::If(
        is_small,
        vec![Statement::Return(all)],
        vec![],
    ));
    // One bit of the quotient after another. The number moves up through the remainder, and leaves the quotient's bits behind.
    let [low, high, rest, top] = [a.clone(), x.clone(), Expr::I64(0), Expr::I64(0)].map(|it| {
        let own = code.local(ty);
        code.push(Statement::Set(own, it));
        own
    });
    let one = || Expr::I64(1);
    let shifted = |to: u32, from: u32| {
        let up = op2(I::I64Shl, Expr::Local(to), one());
        let in_ = op2(I::I64ShrU, Expr::Local(from), Expr::I64(63));
        Statement::Set(to, op2(I::I64Or, up, in_))
    };
    code.each(Expr::I32(128), Expr::I32(0), |code, _| {
        // A remainder of 128 bits has one more now, if the divisor's top bit is set.
        let is_past = op2(I::I64LtS, Expr::Local(top), Expr::I64(0));
        let is_past = code.hold(ValType::I32, is_past);
        code.push(shifted(top, rest));
        code.push(shifted(rest, high));
        code.push(shifted(high, low));
        code.push(Statement::Set(low, op2(I::I64Shl, Expr::Local(low), one())));
        let is_same = op2(I::I64Eq, Expr::Local(top), y.clone());
        let has_room = select(
            is_same,
            op2(I::I64GeU, Expr::Local(rest), b.clone()),
            op2(I::I64GtU, Expr::Local(top), y.clone()),
        );
        let borrow = op1(
            I::I64ExtendI32U,
            op2(I::I64LtU, Expr::Local(rest), b.clone()),
        );
        let high_rest = op2(I::I64Sub, Expr::Local(top), y.clone());
        let taken = vec![
            Statement::Set(top, op2(I::I64Sub, high_rest, borrow)),
            Statement::Set(rest, op2(I::I64Sub, Expr::Local(rest), b.clone())),
            Statement::Set(low, op2(I::I64Or, Expr::Local(low), one())),
        ];
        code.push(Statement::If(
            op2(I::I32Or, is_past, has_room),
            taken,
            vec![],
        ));
        Ok(())
    })?;
    Ok([low, high, rest, top].map(Expr::Local).to_vec())
}

/// A shift of a number of 128 bits by an `i32` that is less than that.
pub fn double_shift(
    e: &mut Emitter,
    code: &mut Code,
    op: Binary,
    a: Vec<Expr>,
    by: (Int, Expr),
) -> Result<Vec<Expr>> {
    let is_left = match op {
        Binary::Shl(Mode::Strict | Mode::Wrapping) => true,
        Binary::Shr(Mode::Strict | Mode::Wrapping) => false,
        _ => {
            return Err(format!(
                "no translation for the operator `{op:?}` on `u128`"
            ));
        }
    };
    let key = if is_left { "shl u128" } else { "shr u128" };
    let function = e.support(key, &WIDE[..3], &WIDE[..2], |_, code, given| {
        let [low, high, by] = &given[..] else {
            return Err("a shift is of one number by another".into());
        };
        // The half that the bits leave, and the one that they come to.
        let (from, to) = if is_left { (low, high) } else { (high, low) };
        let out = pick(is_left, I::I64Shl, I::I64ShrU);
        let into = pick(is_left, I::I64ShrU, I::I64Shl);
        let is_far = op2(I::I64And, by.clone(), Expr::I64(64));
        let is_far = code.hold(ValType::I32, op2(I::I64Ne, is_far, Expr::I64(0)));
        let left = code.hold(ValType::I64, op2(out.clone(), from.clone(), by.clone()));
        // Two shifts, as one by 64 would be by 0.
        let not = op2(I::I64Xor, by.clone(), Expr::I64(63));
        let come = op2(into.clone(), op2(into, from.clone(), Expr::I64(1)), not);
        let near = op2(I::I64Or, op2(out, to.clone(), by.clone()), come);
        let far = select(is_far.clone(), left.clone(), near);
        let near = select(is_far, Expr::I64(0), left);
        Ok(match is_left {
            true => vec![near, far],
            false => vec![far, near],
        })
    })?;
    let mut given = a;
    given.push(extend(by.0, by.1));
    Ok(e.call(code, function, &WIDE[..2], given))
}

// ---- Vectors

/// An operator on each lane of two vectors.
pub fn lanes(op: Binary, leaf: Leaf, a: Expr, b: Expr) -> Result<Expr> {
    let Leaf::Int(int) = leaf else {
        return no_rule("the operator on each lane", op, leaf);
    };
    let bytes = int.bits() == 8;
    let it = match (op, int.is_signed()) {
        (Binary::BitAnd, _) => I::V128And,
        (Binary::BitOr, _) => I::V128Or,
        (Binary::BitXor, _) => I::V128Xor,
        (Binary::Add(Mode::Wrapping | Mode::Strict), _) if bytes => I::I8x16Add,
        (Binary::Sub(Mode::Wrapping | Mode::Strict), _) if bytes => I::I8x16Sub,
        (Binary::Add(Mode::Saturating), true) if bytes => I::I8x16AddSatS,
        (Binary::Add(Mode::Saturating), false) if bytes => I::I8x16AddSatU,
        (Binary::Sub(Mode::Saturating), true) if bytes => I::I8x16SubSatS,
        (Binary::Sub(Mode::Saturating), false) if bytes => I::I8x16SubSatU,
        _ => return no_rule("the operator on each lane", op, leaf),
    };
    Ok(op2(it, a, b))
}

/// All ones in each lane where a test holds.
pub fn mask(op: Binary, leaf: Leaf, a: Expr, b: Expr) -> Result<Expr> {
    let it = match (op, leaf) {
        (Binary::Eq, Leaf::Int(Int::U8 | Int::I8)) => I::I8x16Eq,
        (Binary::Ne, Leaf::Int(Int::U8 | Int::I8)) => I::I8x16Ne,
        (Binary::Lt, Leaf::Int(Int::U8)) => I::I8x16LtU,
        (Binary::Le, Leaf::Int(Int::U8)) => I::I8x16LeU,
        (Binary::Gt, Leaf::Int(Int::U8)) => I::I8x16GtU,
        (Binary::Ge, Leaf::Int(Int::U8)) => I::I8x16GeU,
        (Binary::Lt, Leaf::Int(Int::I8)) => I::I8x16LtS,
        (Binary::Le, Leaf::Int(Int::I8)) => I::I8x16LeS,
        (Binary::Gt, Leaf::Int(Int::I8)) => I::I8x16GtS,
        (Binary::Ge, Leaf::Int(Int::I8)) => I::I8x16GeS,
        _ => return no_rule("a test of each lane", op, leaf),
    };
    Ok(op2(it, a, b))
}
