//! What every extension says of CPython: the same functions of its stable ABI, each with a model for the program to be whole, and
//! what each of them has to do.

use super::HEAD;

const MODELS: &str = include_str!("models.rt");
const AXIOMS: &str = include_str!("imports.axioms");
/// The crate with what an instance has, in both of them.
const RAW: &str = "EXTENSION_pyraw";

/// The path of each function that CPython or `mir2llvm` has, and its name there.
pub fn imports(raw: &str) -> Vec<(String, String)> {
    let all = AXIOMS.lines().filter_map(|it| {
        let (path, symbol) = it.strip_prefix("axiom ")?.split_once(", of the symbol `")?;
        Some((path.replace(RAW, raw), symbol.trim_end_matches('`').into()))
    });
    all.collect()
}

pub fn axioms(raw: &str) -> String {
    let text = AXIOMS.replace(RAW, raw);
    let mut all: Vec<&str> = text.split("\n\naxiom ").map(str::trim_end).collect();
    // Rattle sorts them by their names, which start with a crate's.
    all[1..].sort_by_key(|it| it.split(',').next());
    all.join("\n\naxiom ") + "\n"
}

pub fn rattle(raw: &str) -> String {
    format!(
        r#"{HEAD}{MODELS}
#[unsafe(defines({raw}::value))]
fn value(_object: &Object) -> Option<&{raw}::Value> {{
    None
}}

#[unsafe(defines({raw}::store))]
fn store(
    _python: Python<'_>,
    _class: &Object,
    _value: &mut std::slot::Slot<{raw}::Value>,
    _size: usize,
) -> Result<Owned, Raised> {{
    unsafe {{ Err(model::raise()) }}
}}
"#
    )
}
