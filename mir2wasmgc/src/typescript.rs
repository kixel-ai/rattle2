//! The checked caller-facing declarations for a WasmGC package.

use crate::describe::{Description, Is, Parameter};

pub fn generate(description: &Description) -> String {
    let mut out = String::from("/** Generated from index.json. */\n");
    out.push_str(snek_ffi::typescript::PRELUDE);
    out.push_str("\nexport interface Region extends Uint8Region {}\n\n");
    for (index, name) in description.names.iter().enumerate() {
        let short = name.rsplit("::").next().unwrap_or(name);
        out.push_str(&format!(
            "export type T{index} = {};\n",
            type_name(description, index, short)
        ));
    }
    out.push_str("\nexport interface Api {\n");
    out.push_str("  region(offset: U53, length: U53): Region;\n  reserve(length: U53): Region;\n  copy(bytes: Uint8Array): Region;\n  end(): void;\n  call(path: string, ...args: unknown[]): unknown;\n");
    for function in &description.functions {
        let parameters = function
            .parameters
            .iter()
            .enumerate()
            .map(|(i, p)| format!("arg{i}: {}", parameter_type(description, p)))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "  fn_{}({parameters}): T{};\n",
            identifier(&function.call),
            function.result
        ));
    }
    out.push_str("  make(type: U53, tag: string, ...fields: Owned[]): Owned;\n  split(value: Owned): { readonly tag: string; readonly fields: Owned[] };\n  duplicate(value: Owned): Owned;\n  copyIn(type: U53, values: Iterable<unknown>): Owned;\n  copyOut(value: Owned): unknown[];\n  copyInto(value: Owned, bytes: Uint8Array): void;\n}\n\nexport declare function instantiate(wasm: BufferSource, index: string): Promise<Api>;\n");
    out
}

pub fn identifier(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|it| {
            if it.is_ascii_alphanumeric() || it == '_' {
                it
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() {
        out.push_str("value");
    }
    if out.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        out.insert(0, '_');
    }
    out
}

fn parameter_type(description: &Description, parameter: &Parameter) -> String {
    if parameter.lent.is_some() {
        "Region".into()
    } else {
        type_name(description, parameter.of, "value")
    }
}

fn type_name(description: &Description, index: usize, short: &str) -> String {
    match &description.types[index] {
        Is::Unit => "void".into(),
        Is::Boolean => "boolean".into(),
        Is::Character | Is::Single | Is::Double => "number".into(),
        Is::Integer(bits, signed) => match (*bits, *signed) {
            (0..=53, false) => "U53".into(),
            (0..=53, true) => "number".into(),
            (64, false) => "U64".into(),
            (64, true) => "I64".into(),
            (128, false) => "U128".into(),
            (128, true) => "I128".into(),
            _ => "bigint".into(),
        },
        Is::Text(_)
        | Is::String(_)
        | Is::Slice(_)
        | Is::Vec(_)
        | Is::Reference(_)
        | Is::Struct(_)
        | Is::Enum(_) => "Owned".into(),
        Is::Hidden => format!("{{ readonly __type: '{short}' }} & Owned"),
    }
}
