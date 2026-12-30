//! Moves values between registers and memory.

use crate::code::{Code, Kind, Scalar};
use crate::form::{Form, Leaf, Valid};
use rattle_ir::layout::Layout;

/// A value of some type.
#[derive(Clone, Debug)]
pub enum Value {
    /// Each scalar's register or constant.
    Leaves(Vec<String>),
    /// In memory that no place of the program's leads to. If it `is_fixed`, nothing writes there while the value is in use.
    Memory { pointer: String, is_fixed: bool },
    /// Any bytes, for a type that is held in memory.
    Any,
}

impl Value {
    pub fn one(register: String) -> Value {
        Value::Leaves(vec![register])
    }

    pub fn unit() -> Value {
        Value::Leaves(Vec::new())
    }
}

/// Goes on by some bytes. It isn't `inbounds`: MIR lets a pointer hold any address, and only an access has to be in its block.
pub fn at(code: &mut Code, pointer: &str, offset: u64) -> String {
    match offset {
        0 => pointer.into(),
        _ => code.value(format_args!(
            "getelementptr i8, ptr {pointer}, i64 {offset}"
        )),
    }
}

/// Reads one scalar.
///
/// Rattle's proof has each load find a value of its type, so a `bool` is 0 or 1 and a `non_null` isn't 0. LLVM's `!range` and
/// `!nonnull` make any other result poison.
pub fn load_leaf(code: &mut Code, leaf: Leaf, pointer: &str, is_unaligned: bool) -> String {
    let pointer = at(code, pointer, leaf.offset);
    let stored = leaf.scalar.stored();
    let align = if is_unaligned {
        1
    } else {
        stored.bytes(code.width())
    };
    let is_one = leaf.scalar.lanes.is_none();
    let is_on = code.facts().values && is_one;
    let more = match leaf.valid {
        Valid::Bool if code.trusts(is_on) => ", !range !1",
        Valid::NonNull if code.trusts(is_on) => ", !nonnull !0",
        _ => "",
    };
    let ty = stored.text();
    let value = code.value(format_args!(
        "load {ty}, ptr {pointer}, align {align}{more}"
    ));
    if is_on {
        match leaf.valid {
            Valid::Bool => code.checks(format_args!("icmp ult i8 {value}, 2")),
            Valid::NonNull => code.checks(format_args!("icmp ne ptr {value}, null")),
            Valid::Any => {}
        }
    }
    from_stored(code, leaf.scalar, value)
}

/// A `bool` from its byte, and any other scalar as it is.
pub fn from_stored(code: &mut Code, scalar: Scalar, value: String) -> String {
    match scalar.kind {
        Kind::Bool => code.value(format_args!(
            "trunc {} {value} to {}",
            scalar.stored().text(),
            scalar.text()
        )),
        _ => value,
    }
}

pub fn to_stored(code: &mut Code, scalar: Scalar, value: &str) -> String {
    match scalar.kind {
        Kind::Bool => code.value(format_args!(
            "zext {} {value} to {}",
            scalar.text(),
            scalar.stored().text()
        )),
        _ => value.into(),
    }
}

pub fn store_leaf(code: &mut Code, leaf: Leaf, pointer: &str, value: &str, is_unaligned: bool) {
    if value == "undef" {
        return;
    }
    let pointer = at(code, pointer, leaf.offset);
    let stored = leaf.scalar.stored();
    let align = if is_unaligned {
        1
    } else {
        stored.bytes(code.width())
    };
    let value = to_stored(code, leaf.scalar, value);
    code.line(format_args!(
        "store {} {value}, ptr {pointer}, align {align}",
        stored.text()
    ));
}

pub fn copy(code: &mut Code, layout: &Layout, to: &str, from: &str, is_unaligned: bool) {
    let align = if is_unaligned { 1 } else { layout.align };
    if layout.size > 0 && to != from {
        let word = code.word().text();
        code.line(format_args!(
            "call void @llvm.memcpy.p0.p0.{word}(ptr align {align} {to}, ptr align {align} {from}, {word} {}, i1 false)",
            layout.size
        ));
    }
}

/// Puts a value at an address.
pub fn store(code: &mut Code, form: &Form, to: &str, value: &Value, is_unaligned: bool) {
    match (value, &form.leaves) {
        (Value::Leaves(values), Some(leaves)) => {
            for (leaf, value) in leaves.iter().zip(values) {
                store_leaf(code, *leaf, to, value, is_unaligned);
            }
        }
        (Value::Memory { pointer, .. }, _) => copy(code, &form.layout, to, pointer, is_unaligned),
        _ => {}
    }
}

/// The registers, each after its type, that a call passes the value at an address in.
pub fn passed(code: &mut Code, form: &Form, pointer: &str) -> Vec<String> {
    if let Some(leaves) = &form.leaves {
        let one = |leaf: &Leaf| {
            let value = load_leaf(code, *leaf, pointer, false);
            format!("{} {value}", leaf.scalar.text())
        };
        return leaves.iter().map(one).collect();
    }
    let Some(words) = &form.words else {
        return vec![format!("ptr {pointer}")];
    };
    let mut values = Vec::new();
    for (offset, ty) in words {
        let from = at(code, pointer, *offset);
        let align = form.layout.align.min(code.width().bytes());
        let value = code.value(format_args!("load {ty}, ptr {from}, align {align}"));
        values.push(format!("{ty} {value}"));
    }
    values
}

/// Puts what a call gave in registers at an address.
pub fn put(code: &mut Code, form: &Form, registers: &[String], to: &str) {
    match (&form.leaves, &form.words) {
        (Some(leaves), _) => {
            for (leaf, value) in leaves.iter().zip(registers) {
                store_leaf(code, *leaf, to, value, false);
            }
        }
        (None, Some(words)) => {
            for ((offset, ty), value) in words.iter().zip(registers) {
                let to = at(code, to, *offset);
                let align = form.layout.align.min(code.width().bytes());
                code.line(format_args!("store {ty} {value}, ptr {to}, align {align}"));
            }
        }
        (None, None) => {}
    }
}

/// Splits what a call gave into its registers.
pub fn split(code: &mut Code, ty: &str, count: usize, value: String) -> Vec<String> {
    match count {
        0 => Vec::new(),
        1 => vec![value],
        _ => (0..count)
            .map(|it| code.value(format_args!("extractvalue {ty} {value}, {it}")))
            .collect(),
    }
}

/// Returns a value, by the address `%a0` if it is large.
pub fn give(code: &mut Code, form: &Form, value: &Value) {
    let typed: Vec<String> = match (value, &form.leaves, &form.words) {
        (Value::Leaves(values), Some(leaves), _) => leaves
            .iter()
            .zip(values)
            .map(|(leaf, value)| format!("{} {value}", leaf.scalar.text()))
            .collect(),
        (Value::Memory { pointer, .. }, _, Some(_)) => passed(code, form, pointer),
        (_, _, Some(words)) => words.iter().map(|it| format!("{} undef", it.1)).collect(),
        _ => {
            store(code, form, "%a0", value, false);
            Vec::new()
        }
    };
    returns(code, &typed);
}

/// The type in front of a register or a constant. No type of a register has a space outside of its brackets, but a constant
/// can, as `float bitcast (i32 0 to float)` does.
fn type_of(typed: &str) -> &str {
    let mut depth = 0usize;
    let end = typed.find(|it| {
        match it {
            '<' | '[' | '{' => depth += 1,
            '>' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        it == ' ' && depth == 0
    });
    end.map_or(typed, |it| &typed[..it])
}

/// Returns these registers, each after its type.
pub fn returns(code: &mut Code, typed: &[String]) {
    match typed {
        [] => code.line(format_args!("ret void")),
        [only] => code.line(format_args!("ret {only}")),
        _ => {
            let types: Vec<&str> = typed.iter().map(|it| type_of(it)).collect();
            let types = types.join(", ");
            let mut whole = "undef".to_string();
            for (index, it) in typed.iter().enumerate() {
                whole = code.value(format_args!(
                    "insertvalue {{ {types} }} {whole}, {it}, {index}"
                ));
            }
            code.line(format_args!("ret {{ {types} }} {whole}"));
        }
    }
}
