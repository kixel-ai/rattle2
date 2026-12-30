//! How C passes a value on each target. LLVM leaves that to whoever writes its text, so this does what `clang` does, and
//! `tests/check.rs` compares the two on random signatures.
//!
//! - x86-64 but on Windows: the System V ABI. A struct of up to 16 bytes goes in registers by its eight-byte parts, if all of them
//!   are still free, and otherwise to the stack.
//! - x86-64 on Windows: a struct of 1, 2, 4 or 8 bytes goes as an integer, and any other by the address of a copy.
//! - ARM64: up to four floats of one size go in as many registers. Any other struct of up to 16 bytes goes as integers, and a larger
//!   one by the address of a copy. Linux and Windows don't extend small integers, and Apple does.
//!
//! No type here has a larger alignment than 8, since `crossing.rs` refuses those.

use crate::code::{Kind, Scalar};
use crate::{NativeTarget, Target};
use rattle_ir::layout::Width;

/// A value that C passes.
#[derive(Clone, Debug)]
pub struct Value {
    pub size: u64,
    pub align: u64,
    /// All scalars in it, with where they are, of each variant if it is an enum with data.
    pub scalars: Vec<(u64, Scalar)>,
    /// A struct or a union to C. One with a single number is passed differently than that number.
    pub is_aggregate: bool,
}

/// What a register gets of a value, or the stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub offset: u64,
    pub ty: String,
    pub bytes: u64,
    /// Such as `zeroext`.
    pub attribute: &'static str,
}

/// How C passes one value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    Parts(Vec<Part>),
    /// By the address of memory that only the callee uses, with LLVM's attributes for it.
    Address(String),
}

pub struct Convention {
    pub parameters: Vec<Way>,
    /// By the address of memory for it, or as at most two parts, of which there is none without a result.
    pub result: Way,
}

/// The most bytes of a struct that any target passes in registers, but for floats.
const MOST: u64 = 16;

/// The registers of the System V ABI that no value before has.
struct Free {
    integers: usize,
    floats: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rules {
    SystemV,
    WindowsX64,
    Arm,
}

fn rules(target: NativeTarget) -> Rules {
    match target {
        NativeTarget::LinuxX64 | NativeTarget::MacX64 | NativeTarget::AndroidX64 => Rules::SystemV,
        NativeTarget::WindowsX64 => Rules::WindowsX64,
        NativeTarget::LinuxArm64
        | NativeTarget::AndroidArm64
        | NativeTarget::WindowsArm64
        | NativeTarget::MacArm64
        | NativeTarget::IosArm64
        | NativeTarget::IosSimulatorArm64 => Rules::Arm,
    }
}

/// The refusal of what C calls, or is called by, where there is no C.
pub fn with_c(target: Target) -> Result<NativeTarget, String> {
    let why = "no translation for a function of C's on wasm32";
    target.native().ok_or_else(|| why.into())
}

pub fn convention(
    target: NativeTarget,
    parameters: &[Value],
    result: Option<&Value>,
) -> Result<Convention, String> {
    let rules = rules(target);
    let result = match result {
        None => Way::Parts(Vec::new()),
        Some(it) if !it.is_aggregate => Way::Parts(vec![scalar(target, it)?]),
        Some(it) => {
            let parts = match rules {
                Rules::SystemV => eightbytes(it)?,
                Rules::WindowsX64 => whole(it),
                // `clang` names just the bytes that it has here, and all of the register in a parameter. An address is a number.
                Rules::Arm => floats(it).or_else(|| match it.size {
                    0..=8 => Some(vec![integer(0, it.size)]),
                    _ => words(it, false),
                }),
            };
            parts.map_or_else(
                || Way::Address(format!("sret([{} x i8]) align {}", it.size, it.align)),
                Way::Parts,
            )
        }
    };
    let mut free = Free {
        integers: 6 - usize::from(matches!(result, Way::Address(_))),
        floats: 8,
    };
    let mut ways = Vec::new();
    for it in parameters {
        ways.push(match rules {
            Rules::SystemV => system_v(target, it, &mut free)?,
            _ if !it.is_aggregate => Way::Parts(vec![scalar(target, it)?]),
            Rules::WindowsX64 => whole(it).map_or_else(by_copy, Way::Parts),
            Rules::Arm => {
                let is_plain = !matches!(
                    target,
                    NativeTarget::LinuxArm64 | NativeTarget::AndroidArm64
                );
                let stacked = |mut it: Vec<Part>| {
                    for part in &mut it {
                        part.attribute = if is_plain { "" } else { "alignstack(8)" };
                    }
                    it
                };
                let parts = floats(it).map(stacked).or_else(|| words(it, true));
                parts.map_or_else(by_copy, Way::Parts)
            }
        });
    }
    Ok(Convention {
        parameters: ways,
        result,
    })
}

fn by_copy() -> Way {
    Way::Address(String::new())
}

/// One number or address, and how its register is filled up.
fn scalar(target: NativeTarget, value: &Value) -> Result<Part, String> {
    let [(0, scalar)] = value.scalars[..] else {
        return Err("a scalar has other parts".into());
    };
    Ok(Part {
        offset: 0,
        ty: scalar.text(),
        bytes: scalar.bytes(Width::Bits64),
        attribute: extension(target, scalar.kind),
    })
}

/// How whoever passes or returns a scalar has to fill up its register, or nothing where the other side can't rely on that.
pub fn extension(target: impl Into<Target>, kind: Kind) -> &'static str {
    let (is_bool, is_small, is_signed) = match kind {
        Kind::Bool => (true, true, false),
        Kind::Int { bits, is_signed } => (false, bits < 32, is_signed),
        Kind::Float(_) | Kind::Pointer => (false, false, false),
    };
    let extends = match target.into() {
        Target::Native(
            NativeTarget::LinuxArm64 | NativeTarget::AndroidArm64 | NativeTarget::WindowsArm64,
        ) => false,
        Target::Native(NativeTarget::WindowsX64) => is_bool,
        _ => is_small,
    };
    match (extends, is_signed) {
        (false, _) => "",
        (true, false) => "zeroext",
        (true, true) => "signext",
    }
}

/// This many bytes there as a number.
fn integer(offset: u64, bytes: u64) -> Part {
    Part {
        offset,
        ty: format!("i{}", 8 * bytes),
        bytes,
        attribute: "",
    }
}

fn is_float(scalar: Scalar) -> bool {
    matches!(scalar.kind, Kind::Float(_))
}

/// An address there. LLVM should see that it is one, wherever `clang` lets it.
fn is_address(value: &Value, offset: u64) -> bool {
    let mut there = value.scalars.iter().filter(|it| it.0 == offset);
    there.clone().count() > 0 && there.all(|it| it.1.kind == Kind::Pointer)
}

// ---- System V

fn system_v(target: NativeTarget, value: &Value, free: &mut Free) -> Result<Way, String> {
    let parts = match value.is_aggregate {
        true => eightbytes(value)?,
        false => Some(vec![scalar(target, value)?]),
    };
    if let Some(parts) = parts {
        let floats = parts.iter().filter(|it| is_in_vector(it)).count();
        let integers = parts.len() - floats;
        if integers <= free.integers && floats <= free.floats {
            free.integers -= integers;
            free.floats -= floats;
            return Ok(Way::Parts(parts));
        }
        if !value.is_aggregate {
            // It goes to the stack by itself.
            return Ok(Way::Parts(parts));
        }
    }
    // As `clang` does. On the stack it is the same, and LLVM knows more of it.
    if free.integers == 0 && value.size <= 8 {
        return Ok(Way::Parts(vec![integer(0, value.size)]));
    }
    Ok(Way::Address(format!(
        "byval([{} x i8]) align 8",
        value.size
    )))
}

fn is_in_vector(part: &Part) -> bool {
    ["float", "double", "<2 x float>"].contains(&part.ty.as_str())
}

/// Each eight bytes as a float if they have nothing else, and otherwise as a number. `None` if it is too large.
fn eightbytes(value: &Value) -> Result<Option<Vec<Part>>, String> {
    if value.size > MOST {
        return Ok(None);
    }
    let mut parts = Vec::new();
    for offset in (0..value.size).step_by(8) {
        let there = |it: &&(u64, Scalar)| (offset..offset + 8).contains(&it.0);
        let scalars: Vec<_> = value.scalars.iter().filter(there).collect();
        if scalars.iter().any(|it| !is_float(it.1)) {
            parts.push(match is_address(value, offset) {
                true => address(offset),
                false => integer(offset, (value.size - offset).min(8)),
            });
            continue;
        }
        let (ty, bytes) = match scalars[..] {
            [(at, it)] if *at == offset => (it.text(), it.bytes(Width::Bits64)),
            [(low, _), (high, _)] if (*low, *high) == (offset, offset + 4) => {
                ("<2 x float>".into(), 8)
            }
            // The variants of an enum have floats of both sizes there.
            _ if scalars.iter().any(|it| it.1.bytes(Width::Bits64) == 8) => ("double".into(), 8),
            _ => return Err("eight bytes with nothing that says how C passes them".into()),
        };
        parts.push(Part {
            offset,
            ty,
            bytes,
            attribute: "",
        });
    }
    Ok(Some(parts))
}

fn address(offset: u64) -> Part {
    Part {
        offset,
        ty: "ptr".into(),
        bytes: 8,
        attribute: "",
    }
}

// ---- Windows on x86-64

/// The value as one integer, if there is one of its size.
fn whole(value: &Value) -> Option<Vec<Part>> {
    matches!(value.size, 1 | 2 | 4 | 8).then(|| vec![integer(0, value.size)])
}

// ---- ARM64

/// Up to four floats of one size, without anything between them.
fn floats(value: &Value) -> Option<Vec<Part>> {
    let (_, first) = *value.scalars.first()?;
    let count = value.scalars.len();
    let is_same = |(index, it): (usize, &(u64, Scalar))| {
        *it == (index as u64 * first.bytes(Width::Bits64), first)
    };
    let is_so = is_float(first)
        && count <= 4
        && value.size == count as u64 * first.bytes(Width::Bits64)
        && value.scalars.iter().enumerate().all(is_same);
    is_so.then(|| {
        vec![Part {
            offset: 0,
            ty: format!("[{count} x {}]", first.text()),
            bytes: value.size,
            attribute: "",
        }]
    })
}

/// One or two registers of eight bytes, if it fits. Two stay together, also on the stack.
fn words(value: &Value, has_addresses: bool) -> Option<Vec<Part>> {
    let is_address = |value, offset| has_addresses && is_address(value, offset);
    let part = match value.size {
        0..=8 if is_address(value, 0) => address(0),
        0..=8 => integer(0, 8),
        9..=MOST => {
            let is_both = is_address(value, 0) && is_address(value, 8);
            Part {
                offset: 0,
                ty: format!("[2 x {}]", if is_both { "ptr" } else { "i64" }),
                bytes: 16,
                attribute: "",
            }
        }
        _ => return None,
    };
    Some(vec![part])
}
