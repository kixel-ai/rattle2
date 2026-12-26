//! Shared TypeScript vocabulary and generator used by every caller-facing binding.

use serde_json::Value;

use crate::ir::{Api, Form, Int, Type};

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
    let type_names = unique_type_names(types, names);
    let mut out = String::from("/** Generated from a checked snek-ffi description. */\n");
    out.push_str(PRELUDE);
    out.push_str("\nexport interface Region extends Uint8Region {}\n\n");
    for (index, ty) in types.iter().enumerate() {
        out.push_str(&format!(
            "export type T{index} = {};\n",
            type_name(ty, index, &type_names, description["memories"].as_array())
        ));
    }
    out.push('\n');
    for (index, ty) in types.iter().enumerate() {
        if ty.get("struct").is_some() || ty.get("enum").is_some() {
            let name = type_names[index].clone();
            out.push_str(&format!("export interface {name} extends Owned {{ readonly __type{index}: unique symbol }}\n"));
            if let Some(structure) = ty.get("struct") {
                out.push_str(&format!(
                    "export interface {name}Fields {{\n{}\n}}\n",
                    fields(structure)
                ));
                out.push_str(&format!(
                    "export interface {name}InputFields {{\n{}\n}}\n",
                    input_fields(
                        structure,
                        types,
                        &type_names,
                        description["memories"].as_array()
                    )
                ));
            }
            if let Some(variants) = ty.get("enum").and_then(Value::as_array) {
                for variant in variants {
                    let variant_name = identifier(variant["name"].as_str().unwrap_or("Variant"));
                    out.push_str(&format!(
                        "export interface {name}_{variant_name}Fields {{\n{}\n}}\n",
                        fields(variant)
                    ));
                    out.push_str(&format!(
                        "export interface {name}_{variant_name}InputFields {{\n{}\n}}\n",
                        input_fields(
                            variant,
                            types,
                            &type_names,
                            description["memories"].as_array()
                        )
                    ));
                }
                let output_fields = variants
                    .iter()
                    .map(|variant| {
                        let variant_name =
                            identifier(variant["name"].as_str().unwrap_or("Variant"));
                        format!("{name}_{variant_name}Fields")
                    })
                    .collect::<Vec<_>>();
                out.push_str(&format!(
                    "export type {name}Fields = {}\n",
                    output_fields.join(" | ")
                ));
                let inputs = variants
                    .iter()
                    .map(|variant| {
                        let variant_name =
                            identifier(variant["name"].as_str().unwrap_or("Variant"));
                        format!("{name}_{variant_name}InputFields")
                    })
                    .collect::<Vec<_>>();
                let split = variants
                    .iter()
                    .map(|variant| {
                        let variant_name = variant["name"].as_str().unwrap_or("Variant");
                        let field_name = identifier(variant_name);
                        format!("{{ readonly tag: \"{variant_name}\"; readonly fields: {name}_{field_name}Fields }}")
                    })
                    .collect::<Vec<_>>();
                out.push_str(&format!(
                    "export type {name}InputFields = {}\n",
                    inputs.join(" | ")
                ));
                out.push_str(&format!(
                    "export type {name}Split = {}\n",
                    split.join(" | ")
                ));
            }
        }
        if ty.get("text").is_some()
            || ty.get("string").is_some()
            || ty.get("slice").is_some()
            || ty.get("vec").is_some()
        {
            let name = &type_names[index];
            out.push_str(&format!("export interface {name} extends Owned {{ readonly __type{index}: unique symbol }}\n"));
        }
    }
    out.push_str("\nexport interface Api {\n");
    out.push_str("  region(offset: number, length: number): Region;\n  reserve(length: number): Region;\n  copy(bytes: Uint8Array): Region;\n  end(): void;\n  call(path: string, ...args: unknown[]): unknown;\n");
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
                    parameter_type(
                        types.get(of).ok_or("parameter type is missing")?,
                        of,
                        types,
                        &type_names,
                        description["memories"].as_array(),
                    )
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
            .push(format!("      \"{method}\"({parameters}): T{result};"));
    }
    for (index, ty) in types.iter().enumerate() {
        if ty.get("struct").is_none()
            && ty.get("enum").is_none()
            && ty.get("text").is_none()
            && ty.get("string").is_none()
            && ty.get("slice").is_none()
            && ty.get("vec").is_none()
        {
            continue;
        }
        let full = names.get(index).and_then(Value::as_str).unwrap_or("Value");
        let crate_name = if ty.get("struct").is_some() || ty.get("enum").is_some() {
            full.split('<')
                .next()
                .unwrap_or(full)
                .split("::")
                .next()
                .unwrap_or("crate")
        } else {
            "types"
        };
        let owner = type_names[index].clone();
        let aggregate = if ty.get("struct").is_some() {
            vec![
                format!("      make(fields: {owner}InputFields): {owner};"),
                format!(
                    "      split(value: {owner}): {{ readonly tag: \"\"; readonly fields: {owner}Fields }};"
                ),
            ]
        } else if ty.get("enum").is_some() {
            let variants = ty["enum"].as_array().ok_or("enum is not an array")?;
            let mut methods = Vec::new();
            for variant in variants {
                let variant_name = variant["name"].as_str().unwrap_or("Variant");
                let field_name = identifier(variant_name);
                methods.push(format!("      make(tag: \"{variant_name}\", fields: {owner}_{field_name}InputFields): {owner};"));
            }
            methods.push(format!("      split(value: {owner}): {owner}Split;"));
            methods
        } else {
            vec![
                format!("      make(values: Iterable<unknown>): {owner};"),
                format!("      split(value: {owner}): unknown[];"),
            ]
        };
        crates
            .entry(crate_name.to_string())
            .or_default()
            .entry(owner)
            .or_default()
            .extend(aggregate);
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

/// Generate the same caller vocabulary from the backend-neutral API used by the
/// native Node and React Native bindings. Keeping this entry point beside the
/// WasmGC adapter prevents each backend from inventing a different namespace.
pub fn generate_api(api: &Api) -> Result<String, String> {
    let mut out = String::from("/** Generated from snek-ffi::ir::Api. */\n");
    out.push_str(PRELUDE);
    out.push_str("\nexport interface Region extends Uint8Region {}\n\n");
    for (index, record) in api.records.iter().enumerate() {
        let name = ir_type_name(&record.path);
        out.push_str(&format!("export interface {name} {{\n"));
        for field in &record.fields {
            out.push_str(&format!(
                "  readonly {}: {};\n",
                identifier(&field.name),
                ir_type(api, &field.ty)
            ));
        }
        out.push_str("}\n");
        if record.opaque.is_some() {
            out.push_str(&format!("export type Record{index} = Owned;\n"));
        }
    }
    for (index, en) in api.enums.iter().enumerate() {
        let name = ir_type_name(&en.path);
        out.push_str(&format!(
            "export interface {name} extends Owned {{ readonly __enum{index}: unique symbol }}\n"
        ));
    }
    for (index, object) in api.objects.iter().enumerate() {
        let name = ir_type_name(&object.path);
        out.push_str(&format!(
            "export interface {name} extends Owned {{ readonly __object{index}: unique symbol }}\n"
        ));
        if let Form::Struct(fields) = &object.form {
            out.push_str(&format!("export interface {name}Fields {{\n"));
            for field in fields {
                out.push_str(&format!(
                    "  readonly {}: {};\n",
                    identifier(&field.name),
                    ir_type(api, &field.ty)
                ));
            }
            out.push_str("}\n");
        }
    }
    let mut crates: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<String, Vec<String>>,
    > = std::collections::BTreeMap::new();
    for (owner, function) in api.all() {
        let crate_name = function.path.first().map(String::as_str).unwrap_or("crate");
        let mut params = Vec::new();
        if let Some(owner) = owner.as_ref()
            && let Some(receiver) = function.receiver
        {
            params.push(format!("self: {}", ir_type(api, &receiver.of(api, owner))));
        }
        params.extend(
            function
                .params
                .iter()
                .map(|param| format!("{}: {}", identifier(&param.name), ir_type(api, &param.ty))),
        );
        let method = identifier(function.name());
        let target = owner
            .as_ref()
            .and_then(|ty| api.path(ty))
            .map(|path| ir_type_name(path));
        let owner = target.unwrap_or_default();
        crates
            .entry(crate_name.to_owned())
            .or_default()
            .entry(owner)
            .or_default()
            .push(format!(
                "      \"{method}\"({}): {};",
                params.join(", "),
                ir_type(api, &function.ok)
            ));
    }
    out.push_str("\nexport interface Api {\n  region(offset: number, length: number): Region;\n  reserve(length: number): Region;\n  copy(bytes: Uint8Array): Region;\n  end(): void;\n");
    for (crate_name, owners) in crates {
        out.push_str(&format!("  readonly {}: {{\n", identifier(&crate_name),));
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
    out.push_str("}\n");
    Ok(out)
}

fn ir_type_name(path: &[String]) -> String {
    path.last()
        .map(|it| identifier(it.split('<').next().unwrap_or(it)))
        .unwrap_or_else(|| "Value".into())
}

fn ir_type(api: &Api, ty: &Type) -> String {
    match ty {
        Type::Unit => "null".into(),
        Type::Bool => "boolean".into(),
        Type::Int(int) => match int {
            Int::U64 => "U64".into(),
            Int::I64 => "I64".into(),
            Int::U8 | Int::U16 | Int::U32 | Int::Usize => "U53".into(),
            Int::I8 | Int::I16 | Int::I32 | Int::Isize => "number".into(),
        },
        Type::U128 => "U128".into(),
        Type::I128 => "I128".into(),
        Type::F32 | Type::F64 => "number".into(),
        Type::Array(_, item) => format!("ReadonlyArray<{}>", ir_type(api, item)),
        Type::Option(item) => format!("{} | null", ir_type(api, item)),
        Type::Result(ok, _) => ir_type(api, ok),
        Type::Tuple(items) => format!(
            "[{}]",
            items
                .iter()
                .map(|it| ir_type(api, it))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Type::Record(index) => ir_type_name(&api.records[*index].path),
        Type::Enum(index) => ir_type_name(&api.enums[*index].path),
        Type::Object(index) | Type::Slice(index) => ir_type_name(&api.objects[*index].path),
        Type::Ref(_, item) => ir_type(api, item),
        Type::Closure(_) => "Owned".into(),
    }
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
                    Some(format!("  readonly \"{name}\": T{of};"))
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn input_fields(
    variant: &Value,
    types: &[Value],
    type_names: &[String],
    memories: Option<&Vec<Value>>,
) -> String {
    variant["members"]
        .as_array()
        .map(|members| {
            members
                .iter()
                .enumerate()
                .filter_map(|(i, member)| {
                    let of = member["of"].as_u64()? as usize;
                    let name = member["name"]
                        .as_str()
                        .map(identifier)
                        .unwrap_or_else(|| format!("_{i}"));
                    Some(format!(
                        "  readonly \"{name}\": {};",
                        parameter_type(&types[of], of, types, type_names, memories)
                    ))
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
    let owner = if export.split("::").any(|part| part.starts_with("impl-")) {
        parts
            .get(parts.len().checked_sub(2).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or_default()
    } else {
        ""
    };
    (owner.replace("impl-", ""), identifier(last))
}

fn parameter_type(
    ty: &Value,
    index: usize,
    types: &[Value],
    type_names: &[String],
    memories: Option<&Vec<Value>>,
) -> String {
    if let Some(reference) = ty.get("reference").and_then(Value::as_u64)
        && let Some(of) = memories
            .and_then(|all| all.get(reference as usize))
            .and_then(|memory| memory.get("of"))
            .and_then(Value::as_u64)
        && let Some(target) = types.get(of as usize)
    {
        return parameter_type(target, of as usize, types, type_names, memories);
    }
    match type_name(ty, index, type_names, memories).as_str() {
        "U53" => "number".into(),
        "U64" | "I64" | "U128" | "I128" | "bigint" => "bigint".into(),
        other => other.into(),
    }
}

fn type_name(
    ty: &Value,
    index: usize,
    type_names: &[String],
    memories: Option<&Vec<Value>>,
) -> String {
    if ty == "unit" {
        return "null".into();
    }
    if ty == "boolean" {
        return "boolean".into();
    }
    if ty == "character" || ty == "single" || ty == "double" {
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
    if ty.get("struct").is_some()
        || ty.get("enum").is_some()
        || ty.get("text").is_some()
        || ty.get("string").is_some()
        || ty.get("slice").is_some()
        || ty.get("vec").is_some()
    {
        return type_names[index].clone();
    }
    if let Some(reference) = ty.get("reference").and_then(Value::as_u64)
        && let Some(memory) = memories.and_then(|all| all.get(reference as usize))
        && let Some(of) = memory.get("of").and_then(Value::as_u64)
    {
        return format!("T{of}");
    }
    if ty.get("reference").is_some() || ty.get("hidden").is_some() {
        return "Owned".into();
    }
    "Owned".into()
}

fn unique_type_names(types: &[Value], names: &[Value]) -> Vec<String> {
    let mut used = std::collections::BTreeSet::new();
    types
        .iter()
        .enumerate()
        .map(|(index, ty)| {
            let named_type = ty.get("struct").is_some()
                || ty.get("enum").is_some()
                || ty.get("text").is_some()
                || ty.get("string").is_some()
                || ty.get("slice").is_some()
                || ty.get("vec").is_some();
            if !named_type {
                return format!("T{index}");
            }
            let full = names
                .get(index)
                .and_then(Value::as_str)
                .unwrap_or("Value")
                .trim_start_matches('&')
                .trim_start_matches("mut ");
            let base = named(full);
            if used.insert(base.clone()) {
                base
            } else {
                identifier(&full.replace("::", "_"))
            }
        })
        .collect()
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
    use super::{PRELUDE, generate, generate_api};
    use crate::ir::Api;
    #[test]
    fn brands_are_stable() {
        assert!(PRELUDE.contains("U53") && PRELUDE.contains("U128"));
        assert!(PRELUDE.contains("Symbol.dispose"));
    }
    #[test]
    fn generates_namespaces() {
        let value = serde_json::json!({"functions":[{"export":"moq_auth::impl-Claims::validate","call":"Claims::validate","parameters":[],"result":0}],"types":["unit"],"names":["()"]});
        let output = generate(&value).unwrap();
        assert!(
            output.contains("readonly moq_auth")
                && output.contains("readonly Claims")
                && output.contains("validate")
        );
    }
    #[test]
    fn native_generator_has_shared_prelude() {
        let output = generate_api(&Api::default()).unwrap();
        assert!(
            output.contains("export interface Region") && output.contains("export interface Api")
        );
    }
}
