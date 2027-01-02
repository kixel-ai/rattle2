//! Historical package metadata for release comparisons only. Translation always
//! goes through the current schema's strict reader.

use rattle_ir::pkg::{Package, SCHEMA_VERSION};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug)]
pub enum Baseline {
    Loaded(Box<Package>),
    Historical { version: u32, package: Box<Package> },
    OlderSchema { version: u32 },
}

impl Baseline {
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Header {
            schema_version: u32,
        }
        let mut decoder = serde_json::Deserializer::from_slice(bytes);
        decoder.disable_recursion_limit();
        let version = Header::deserialize(&mut decoder)
            .map_err(|err| format!("MIR package has no schema_version: {err}"))?
            .schema_version;
        match version {
            SCHEMA_VERSION => Ok(Self::Loaded(Box::new(Package::read(bytes)?))),
            1..=4 => Ok(Self::Historical {
                version,
                package: Box::new(historical(bytes, version)?),
            }),
            _ if version < SCHEMA_VERSION => Ok(Self::OlderSchema { version }),
            _ => Err(format!(
                "MIR package schema {version} is newer than {SCHEMA_VERSION}"
            )),
        }
    }

    pub fn note(name: &str, version: u32) -> String {
        if version == 4 {
            return format!("{name}: its baseline has schema 4, which predates MIR provenance.");
        }
        let omitted = match version {
            1 => {
                " C field order, TryFrom errors, derive_where Drop and #[non_exhaustive] are not compared."
            }
            2 => " #[non_exhaustive] is not compared.",
            _ => "",
        };
        format!(
            "{name}: its baseline has schema {version}, which predates translated equality and private Owns.{omitted}"
        )
    }
}

fn historical(json: &[u8], version: u32) -> Result<Package, String> {
    let damaged = |error: serde_json::Error| {
        format!("this isn't a schema v{version} mirtext package: {error}")
    };
    let mut from = serde_json::Deserializer::from_slice(json);
    // Statements are nested as deeply as their source.
    from.disable_recursion_limit();
    let mut value = Value::deserialize(&mut from).map_err(damaged)?;
    from.end().map_err(damaged)?;
    let object = value.as_object_mut().ok_or("expected a mirtext package")?;
    object.insert("schema_version".into(), Value::from(SCHEMA_VERSION));
    if object.contains_key("provenance") {
        return Err(format!("schema v{version} has no MIR provenance"));
    }
    // A historical package is usable only for surface comparisons.
    object.insert(
        "provenance".into(),
        serde_json::json!({"kind":"unproved-mir","axioms":""}),
    );
    let interface = object
        .get_mut("interface")
        .and_then(Value::as_object_mut)
        .ok_or("baseline package has no interface")?;
    // Prior generators could only compare numeric handles and could not
    // distinguish private Owns impls from ordinary private structs.
    if version < 4 {
        interface.insert("private_owns".into(), Value::Array(Vec::new()));
    }
    let types = interface
        .get_mut("types")
        .and_then(Value::as_object_mut)
        .ok_or("baseline package has no interface types")?;
    for shape in types.values_mut().filter_map(Value::as_object_mut) {
        if version < 4 {
            shape.insert("equality".into(), Value::Null);
        }
        if version <= 2 {
            shape.insert("is_non_exhaustive".into(), Value::Bool(false));
        }
    }
    if version == 1 {
        interface.insert("declared".into(), Value::Object(Default::default()));
        interface.insert("drop_trait".into(), Value::String(String::new()));
        interface.insert("fn_trait".into(), Value::String(String::new()));
        interface.insert("fn_mut_trait".into(), Value::String(String::new()));
        interface.insert("needs_64bit".into(), Value::Array(Vec::new()));
        if let Some(types) = interface.get_mut("types").and_then(Value::as_object_mut) {
            for shape in types.values_mut().filter_map(Value::as_object_mut) {
                let derives = shape.get("derives").and_then(Value::as_array);
                let is_derived = derives.is_some_and(|all| all.iter().any(|it| it == "Drop"));
                shape.insert("is_derived_drop".into(), Value::Bool(is_derived));
                // As `mir2rs` had them for each v1 package.
                let lifetimes = shape.get("lifetimes").and_then(Value::as_array);
                let variances = vec![Value::from("invariant"); lifetimes.map_or(0, Vec::len)];
                shape.insert("variances".into(), Value::Array(variances));
                // v1 did not record private fields, so its C layout is unavailable.
                shape.insert("c_order".into(), Value::Array(Vec::new()));
            }
        }
        if let Some(impls) = interface.get_mut("impls").and_then(Value::as_array_mut) {
            for item in impls.iter_mut().filter_map(Value::as_object_mut) {
                item.insert("method_path".into(), Value::String(String::new()));
                item.insert("error".into(), Value::Null);
            }
        }
        if let Some(program) = object.get_mut("program").and_then(Value::as_array_mut) {
            for item in program.iter_mut() {
                if let Some(definition) = item.get_mut("type").and_then(Value::as_object_mut)
                && let Some(variants) = definition.get("variants").and_then(Value::as_array)
                // v1 left out only the implicit numbering.
                && definition.get("discriminants") == Some(&Value::Array(Vec::new()))
                {
                    let discriminants = (0..variants.len()).map(Value::from).collect();
                    definition.insert("discriminants".into(), Value::Array(discriminants));
                }
            }
        }
    }
    Package::read_unproved(&serde_json::to_vec(&value).map_err(|error| error.to_string())?)
}
