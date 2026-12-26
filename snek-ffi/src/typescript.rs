//! Shared TypeScript vocabulary and generator used by every caller-facing binding.

use serde_json::Value;

/// Exact scalar brands and the common owned-handle protocol.
pub const PRELUDE: &str = r#"/** An integer that Rattle proved fits in JavaScript's exact range. */
export type U53 = number & { readonly __u53: unique symbol };
export type U64 = bigint & { readonly __u64: unique symbol };
export type I64 = bigint & { readonly __i64: unique symbol };
export type U128 = bigint & { readonly __u128: unique symbol };
export type I128 = bigint & { readonly __i128: unique symbol };
export interface Owned { [Symbol.dispose](): void }
export interface Uint8Region { readonly at: U53; readonly length: U53; readonly bytes: Uint8Array }
"#;

/// Generate caller-facing declarations from the backend-neutral binding description.
pub fn generate(description: &Value) -> Result<String, String> {
    let functions = description["functions"]
        .as_array()
        .ok_or("functions is not an array")?;
    let types = description["types"]
        .as_array()
        .ok_or("types is not an array")?;
    let names = description["names"]
        .as_array()
        .ok_or("names is not an array")?;
    let mut out = String::from("/** Generated from a checked snek-ffi description. */\n");
    out.push_str(PRELUDE);
    out.push_str("\nexport interface Region extends Uint8Region {}\n\n");
    for (index, ty) in types.iter().enumerate() {
        out.push_str(&format!(
            "export type T{index} = {};\n",
            type_name(
                ty,
                names.get(index).and_then(Value::as_str).unwrap_or("Value")
            )
        ));
    }
    out.push('\n');
    let mut wrapper_names = std::collections::BTreeSet::new();
    for (index, ty) in types.iter().enumerate() {
        if ty.get("struct").is_some() || ty.get("enum").is_some() {
            let base = named(names.get(index).and_then(Value::as_str).unwrap_or("Value"));
            let name = if wrapper_names.insert(base.clone()) {
                base
            } else {
                format!("{base}_{index}")
            };
            out.push_str(&format!("export interface {name} extends Owned {{ readonly __type{index}: unique symbol }}\n"));
            if let Some(structure) = ty.get("struct") {
                out.push_str(&format!(
                    "export interface {name}Fields {{\n{}\n}}\n",
                    fields(structure)
                ));
            }
            if let Some(variants) = ty.get("enum").and_then(Value::as_array) {
                for variant in variants {
                    let variant_name = identifier(variant["name"].as_str().unwrap_or("Variant"));
                    out.push_str(&format!(
                        "export interface {name}_{variant_name}Fields {{\n{}\n}}\n",
                        fields(variant)
                    ));
                }
            }
        }
    }
    out.push_str("\nexport interface Api {\n");
    out.push_str("  region(offset: U53, length: U53): Region;\n  reserve(length: U53): Region;\n  copy(bytes: Uint8Array): Region;\n  end(): void;\n  call(path: string, ...args: unknown[]): unknown;\n");
    let mut crates: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<String, Vec<String>>,
    > = std::collections::BTreeMap::new();
    for function in functions {
        let export = function["export"]
            .as_str()
            .ok_or("function export is missing")?;
        let call = function["call"].as_str().unwrap_or(export);
        let parameters = function["parameters"]
            .as_array()
            .ok_or("parameters is not an array")?
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let ty = if !p["lent"].is_null() {
                    "Region".to_string()
                } else {
                    let of = p["of"].as_u64().ok_or("parameter type is missing")? as usize;
                    format!("T{of}")
                };
                Ok::<_, String>(format!("arg{i}: {ty}"))
            })
            .collect::<Result<Vec<_>, _>>()?
            .join(", ");
        let result = function["result"]
            .as_u64()
            .ok_or("result type is missing")?;
        let crate_name = export.split("::").next().unwrap_or("crate");
        let (owner, method) = method_name(call, export);
        crates
            .entry(crate_name.to_string())
            .or_default()
            .entry(owner)
            .or_default()
            .push(format!("      {method}({parameters}): T{result};"));
    }
    for (crate_name, owners) in crates {
        out.push_str(&format!("  readonly {}: {{\n", identifier(&crate_name)));
        for (owner, methods) in owners {
            if owner.is_empty() {
                out.push_str(&methods.join("\n"));
                out.push('\n');
            } else {
                out.push_str(&format!(
                    "    readonly {}: {{\n{}\n    }};\n",
                    identifier(&owner),
                    methods.join("\n")
                ));
            }
        }
        out.push_str("  };\n");
    }
    out.push_str("  make(type: U53, tag: string, ...fields: Owned[]): Owned;\n  split(value: Owned): { readonly tag: string; readonly fields: Owned[] };\n  duplicate<T extends Owned>(value: T): T;\n  copyIn(type: U53, values: Iterable<unknown>): Owned;\n  copyOut(value: Owned): unknown[];\n  copyInto(value: Owned, bytes: Uint8Array): void;\n}\n\nexport declare function instantiate(wasm: BufferSource, index: string): Promise<Api>;\n");
    Ok(out)
}

fn named(value: &str) -> String {
    let value = value
        .rsplit("::")
        .next()
        .unwrap_or(value)
        .replace("impl-", "");
    identifier(value.split('<').next().unwrap_or(value.as_str()))
}

fn fields(variant: &Value) -> String {
    variant["members"]
        .as_array()
        .map(|members| {
            members
                .iter()
                .enumerate()
                .filter_map(|(i, member)| {
                    let of = member["of"].as_u64()?;
                    let name = member["name"]
                        .as_str()
                        .map(identifier)
                        .unwrap_or_else(|| format!("_{i}"));
                    Some(format!("  readonly {name}: T{of};"))
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn method_name(call: &str, export: &str) -> (String, String) {
    let parts: Vec<_> = call.split("::").filter(|it| !it.is_empty()).collect();
    let last = parts
        .last()
        .copied()
        .unwrap_or_else(|| export.rsplit("::").next().unwrap_or("call"));
    let owner = parts
        .get(parts.len().saturating_sub(2))
        .copied()
        .unwrap_or_default();
    (owner.replace("impl-", ""), identifier(last))
}

fn type_name(ty: &Value, source: &str) -> String {
    if ty.get("unit").is_some() {
        return "void".into();
    }
    if ty.get("boolean").is_some() {
        return "boolean".into();
    }
    if ty.get("character").is_some() || ty.get("single").is_some() || ty.get("double").is_some() {
        return "number".into();
    }
    if let Some(integer) = ty.get("integer").and_then(Value::as_array) {
        let bits = integer.first().and_then(Value::as_u64).unwrap_or(64);
        let signed = integer.get(1).and_then(Value::as_bool).unwrap_or(false);
        return match (bits, signed) {
            (0..=53, false) => "U53",
            (0..=53, true) => "number",
            (64, false) => "U64",
            (64, true) => "I64",
            (128, false) => "U128",
            (128, true) => "I128",
            _ => "bigint",
        }
        .into();
    }
    if ty.get("struct").is_some() || ty.get("enum").is_some() {
        return named(source);
    }
    if ty.get("text").is_some()
        || ty.get("string").is_some()
        || ty.get("slice").is_some()
        || ty.get("vec").is_some()
        || ty.get("reference").is_some()
        || ty.get("hidden").is_some()
    {
        return "Owned".into();
    }
    "Owned".into()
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

#[cfg(test)]
mod test {
    use super::{PRELUDE, generate};
    #[test]
    fn brands_are_stable() {
        assert!(PRELUDE.contains("U53") && PRELUDE.contains("U128"));
        assert!(PRELUDE.contains("Symbol.dispose"));
    }
    #[test]
    fn generates_namespaces() {
        let value = serde_json::json!({"functions":[{"export":"moq_auth::Claims::validate","call":"Claims::validate","parameters":[],"result":0}],"types":["unit"],"names":["()"]});
        let output = generate(&value).unwrap();
        assert!(
            output.contains("readonly moq_auth")
                && output.contains("readonly Claims")
                && output.contains("validate")
        );
    }
}
