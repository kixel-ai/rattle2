//! The words of MIR that have a translation, as Rattle's semantics calls them.

use crate::syntax::*;

/// A type in one word, which can be a term.
pub fn primitive(word: &str) -> Option<Ty> {
    Some(match word {
        "unit" => Ty::Unit,
        "bool" => Ty::Bool,
        "usize" => Ty::Usize,
        "isize" => Ty::Isize,
        "raw_pointer" => Ty::RawPointer,
        "non_null" => Ty::NonNull,
        "f32" => Ty::Float(Format::F32),
        "f64" => Ty::Float(Format::F64),
        "maybe_nan_f32" => Ty::MaybeNan(Format::F32),
        "maybe_nan_f64" => Ty::MaybeNan(Format::F64),
        _ => match int(word) {
            Some(int) => Ty::Int(int),
            None => Ty::Term(word.strip_prefix('t')?.parse().ok()?),
        },
    })
}

pub fn int(word: &str) -> Option<Int> {
    Some(match word {
        "u8" => Int::U8,
        "u16" => Int::U16,
        "u32" => Int::U32,
        "u64" => Int::U64,
        "u128" => Int::U128,
        "i8" => Int::I8,
        "i16" => Int::I16,
        "i32" => Int::I32,
        "i64" => Int::I64,
        "i128" => Int::I128,
        _ => return None,
    })
}

fn mode(word: &str) -> Option<Mode> {
    Some(match word {
        "strict" => Mode::Strict,
        "wrapping" => Mode::Wrapping,
        "saturating" => Mode::Saturating,
        "any_nan" => Mode::AnyNan,
        _ => return None,
    })
}

pub fn unary(word: &str) -> Option<Unary> {
    let words: Vec<&str> = word.split('.').collect();
    Some(match words[..] {
        ["neg"] => Unary::Neg,
        ["not"] => Unary::Not,
        ["abs", how] => Unary::Abs(mode(how)?),
        ["leading_zeros"] => Unary::LeadingZeros,
        ["trailing_zeros"] => Unary::TrailingZeros,
        ["count_ones"] => Unary::CountOnes,
        ["swap_bytes"] => Unary::SwapBytes,
        ["reverse_bits"] => Unary::ReverseBits,
        ["is_nan"] => Unary::IsNan,
        ["canonical"] => Unary::Canonical,
        ["sqrt", "strict" | "any_nan"] => Unary::Sqrt,
        ["to_whole", "strict" | "any_nan", way] => Unary::ToWhole(match way {
            "toward_zero" => Rounding::TowardZero,
            "toward_negative" => Rounding::TowardNegative,
            "toward_positive" => Rounding::TowardPositive,
            "ties_away" => Rounding::TiesAway,
            "ties_even" => Rounding::TiesEven,
            _ => return None,
        }),
        _ => return None,
    })
}

pub fn binary(word: &str) -> Option<Binary> {
    let words: Vec<&str> = word.split('.').collect();
    Some(match words[..] {
        ["add", how] => Binary::Add(mode(how)?),
        ["sub", how] => Binary::Sub(mode(how)?),
        ["mul", how] => Binary::Mul(mode(how)?),
        ["div", how] => Binary::Div(mode(how)?),
        ["rem", how] => Binary::Rem(mode(how)?),
        ["min", "strict" | "any_nan"] => Binary::Min,
        ["max", "strict" | "any_nan"] => Binary::Max,
        ["minimum", "strict" | "any_nan"] => Binary::Minimum,
        ["maximum", "strict" | "any_nan"] => Binary::Maximum,
        ["copy_sign"] => Binary::CopySign,
        ["bit_and"] => Binary::BitAnd,
        ["bit_or"] => Binary::BitOr,
        ["bit_xor"] => Binary::BitXor,
        ["bit_nand"] => Binary::BitNand,
        ["shl", how] => Binary::Shl(mode(how)?),
        ["shr", how] => Binary::Shr(mode(how)?),
        ["rotate_left"] => Binary::RotateLeft,
        ["rotate_right"] => Binary::RotateRight,
        ["bit_deposit"] => Binary::BitDeposit,
        ["bit_extract"] => Binary::BitExtract,
        ["carryless_mul"] => Binary::CarrylessMul,
        ["eq"] => Binary::Eq,
        ["ne"] => Binary::Ne,
        ["lt"] => Binary::Lt,
        ["le"] => Binary::Le,
        ["gt"] => Binary::Gt,
        ["ge"] => Binary::Ge,
        ["three_way"] => Binary::ThreeWay,
        _ => return None,
    })
}

pub fn cast(word: &str) -> Option<Cast> {
    Some(match word {
        "cast" => Cast::Exact,
        "truncating_cast" => Cast::Truncating,
        "saturating_cast" => Cast::Saturating,
        "rounding_cast.strict" | "rounding_cast.any_nan" => Cast::Rounding,
        "bit_cast" => Cast::Bits,
        _ => return None,
    })
}

pub fn bulk(word: &str) -> Option<Bulk> {
    Some(match word {
        "copy_bytes" => Bulk::Copy,
        "copy_nonoverlapping" => Bulk::CopyNonoverlapping,
        "fill_bytes" => Bulk::Fill,
        "compare_bytes" => Bulk::Compare,
        _ => return None,
    })
}

/// By its name and modes.
pub fn intrinsic(words: &[&str]) -> Option<Intrinsic> {
    Some(match *words {
        ["overflowing_add"] => Intrinsic::OverflowingAdd,
        ["overflowing_sub"] => Intrinsic::OverflowingSub,
        ["overflowing_mul"] => Intrinsic::OverflowingMul,
        ["widening_mul"] => Intrinsic::WideningMul,
        ["widening_carryless_mul"] => Intrinsic::WideningCarrylessMul,
        ["funnel_shl"] => Intrinsic::FunnelShl,
        ["funnel_shr"] => Intrinsic::FunnelShr,
        ["select"] => Intrinsic::Select,
        ["repeat"] => Intrinsic::Repeat,
        ["black_box"] => Intrinsic::BlackBox,
        ["transmute"] => Intrinsic::Transmute,
        ["prefetch"] => Intrinsic::Prefetch,
        ["spin_loop"] => Intrinsic::SpinLoop,
        ["offset"] => Intrinsic::Offset,
        ["distance"] => Intrinsic::Distance,
        ["addr"] => Intrinsic::Addr,
        ["with_addr"] => Intrinsic::WithAddr,
        ["expose_provenance"] => Intrinsic::ExposeProvenance,
        ["with_exposed_provenance"] => Intrinsic::WithExposedProvenance,
        ["map_pages"] => Intrinsic::MapPages,
        ["unmap_pages"] => Intrinsic::UnmapPages,
        ["remap_pages"] => Intrinsic::RemapPages,
        ["spawn"] => Intrinsic::Spawn,
        ["fence"] => Intrinsic::Fence,
        ["wait"] => Intrinsic::Wait,
        ["wake"] => Intrinsic::Wake,
        ["system_call", name] => Intrinsic::SystemCall(name.to_owned()),
        [name, ref op @ .., order] => {
            let order = match order {
                "seq_cst" => Order::SeqCst,
                "acquire_release" => Order::AcquireRelease,
                _ => return None,
            };
            match name {
                "atomic_load" => Intrinsic::AtomicLoad(order),
                "atomic_store" => Intrinsic::AtomicStore(order),
                "swap" => Intrinsic::Swap(order),
                "compare_exchange" => Intrinsic::CompareExchange(order),
                "fetch" => Intrinsic::Fetch(binary(&op.join("."))?, order),
                _ => return None,
            }
        }
        _ => return None,
    })
}
