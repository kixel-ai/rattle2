//! The checked caller-facing declarations for a WasmGC package.

use crate::describe::{Description, Is};

pub fn generate(description: &Description) -> String {
    let mut out = String::from(
        "/** Generated from index.json. Keep this file beside index.wasm and index.mjs. */\n",
    );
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
            .map(|parameter| {
                if parameter.lent.is_some() {
                    "Region".into()
                } else {
                    format!("T{}", parameter.of)
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "  {}({parameters}): T{};\n",
            identifier(&function.call),
            function.result
        ));
    }
    out.push_str("}\n\nexport declare function instantiate(wasm: BufferSource, index: string): Promise<Api>;\n");
    out
}

fn identifier(name: &str) -> String {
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

fn type_name(description: &Description, index: usize, short: &str) -> String {
    match &description.types[index] {
        Is::Unit => "void".into(),
        Is::Boolean => "boolean".into(),
        Is::Character => "string".into(),
        Is::Integer(bits, signed) => match (*bits, *signed) {
            (0..=32, _) => "number".into(),
            (64, false) => "U64".into(),
            (64, true) => "I64".into(),
            (128, false) => "U128".into(),
            (128, true) => "I128".into(),
            _ => "bigint".into(),
        },
        Is::Single | Is::Double => "number".into(),
        Is::Text(_) | Is::String(_) => "string".into(),
        Is::Slice(list) | Is::Vec(list) => {
            if description.memories[list.memory].of == 1 {
                "Uint8Array".into()
            } else {
                format!("ReadonlyArray<T{}>", description.memories[list.memory].of)
            }
        }
        Is::Reference(of) => format!("T{of}"),
        Is::Struct(variant) => {
            let fields = variant
                .members
                .iter()
                .enumerate()
                .map(|(at, member)| {
                    let name = member
                        .name
                        .as_deref()
                        .map_or_else(|| format!("_{at}"), str::to_string);
                    format!("  {name}: T{};\n", member.of)
                })
                .collect::<String>();
            format!("{{\n{fields}}}")
        }
        Is::Enum(variants) => variants
            .iter()
            .map(|variant| {
                let fields = variant
                    .members
                    .iter()
                    .map(|member| format!("T{}", member.of))
                    .collect::<Vec<_>>()
                    .join(", ");
                if fields.is_empty() {
                    format!("{{ readonly tag: '{}' }}", variant.name)
                } else {
                    format!(
                        "{{ readonly tag: '{}'; readonly fields: [{fields}] }}",
                        variant.name
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(" | "),
        Is::Hidden => format!("{{ readonly __type: '{short}' }} & Owned"),
    }
}
