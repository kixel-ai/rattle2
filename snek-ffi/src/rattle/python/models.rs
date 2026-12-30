//! What every extension says of CPython: the same functions of its stable ABI, each with a model for the program to be whole, and
//! what each of them has to do.

use super::HEAD;

const MODELS: &str = include_str!("models.rt");
const AXIOMS: &str = include_str!("imports.axioms");
/// The crate with what an instance has, in both of them.
const RAW: &str = "EXTENSION_pyraw";

/// What a library with asynchronous calls also imports.
const PROCESS: &str = "

axiom EXTENSION_pyraw::process, of the symbol `mir2llvm_py_process`
    // Why: it only asks the system for the number of this process, which each has, and where no process forks it is always 1.
    #[never_panics]
    pub safe fn process() -> u32;
";

fn all(has_tasks: bool) -> String {
    match has_tasks {
        true => AXIOMS.trim_end().to_string() + PROCESS,
        false => AXIOMS.into(),
    }
}

/// The path of each function that CPython or `mir2llvm` has, and its name there.
pub fn imports(raw: &str, has_tasks: bool) -> Vec<(String, String)> {
    let all = all(has_tasks);
    let all = all.lines().filter_map(|it| {
        let (path, symbol) = it.strip_prefix("axiom ")?.split_once(", of the symbol `")?;
        Some((path.replace(RAW, raw), symbol.trim_end_matches('`').into()))
    });
    all.collect()
}

pub fn axioms(raw: &str, has_tasks: bool) -> String {
    let text = all(has_tasks).replace(RAW, raw);
    let mut all: Vec<&str> = text.split("\n\naxiom ").map(str::trim_end).collect();
    // Rattle sorts them by their names, which start with a crate's.
    all[1..].sort_by_key(|it| it.split(',').next());
    all.join("\n\naxiom ") + "\n"
}

pub fn rattle(raw: &str, has_tasks: bool) -> String {
    let process = match has_tasks {
        true => {
            format!("\n#[unsafe(defines({raw}::process))]\nfn process() -> u32 {{\n    1\n}}\n")
        }
        false => String::new(),
    };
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
) -> Result<Owned, Raised> {{
    unsafe {{ Err(model::raise()) }}
}}
{process}"#
    )
}
