//! Writes Rust packages whose safe API is `mir2rs`'s, and whose code is ours. So the tests of `generated/` replay the calls that
//! Rattle's interpreter recorded, on an object of LLVM's.

use super::Crate;
use rattle_ir::syntax::Program;
use rattle_lower::library::Library;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// A crate, the tests of it that run, and the exports that only Rust's own closures can call.
pub struct Subject {
    pub name: &'static str,
    /// Whether the gate also runs it at `-O3`. LLVM takes 8 s of the processor's time for `moq_wire`, and 5 s for `moq_track`, which
    /// has 5 forms of instructions that no other of these has. `moq_wire` has 39.
    pub is_optimized: bool,
    pub tests: &'static [&'static str],
    pub refused: &'static [&'static str],
}

pub const SUBJECTS: [Subject; 10] = [
    Subject {
        name: "mir2rs_portability",
        is_optimized: true,
        tests: &["interpreter", "layout", "equality"],
        refused: &[],
    },
    Subject {
        name: "spike",
        is_optimized: true,
        tests: &["calls", "interpreter"],
        refused: &[],
    },
    Subject {
        name: "varint",
        is_optimized: true,
        tests: &["interpreter"],
        refused: &[],
    },
    Subject {
        name: "wire_simd",
        is_optimized: true,
        tests: &["calls", "interpreter", "reference"],
        refused: &[],
    },
    Subject {
        name: "h264_transform",
        is_optimized: true,
        tests: &["calls", "interpreter", "original", "safe"],
        refused: &[],
    },
    Subject {
        name: "boundary",
        is_optimized: true,
        tests: &[
            "calls",
            "crossing",
            "direct",
            "interpreter",
            "owned",
            "parcels",
            "safe",
            "values",
        ],
        refused: &[
            "boundary::aliases::asked",
            "boundary::cases::count_if",
            "boundary::values::chosen",
            "boundary::values::piped",
            "boundary::values::sent",
        ],
    },
    Subject {
        name: "moq_wire",
        is_optimized: true,
        tests: &["calls", "interpreter", "moq"],
        refused: &[],
    },
    Subject {
        name: "moq_track",
        is_optimized: false,
        tests: &["calls", "interpreter"],
        refused: &[],
    },
    Subject {
        name: "mir2llvm_wasm_rt",
        is_optimized: true,
        tests: &["interpreter"],
        refused: &[],
    },
    Subject {
        name: "mir2llvm_wide",
        is_optimized: false,
        tests: &["interpreter"],
        refused: &[],
    },
];

/// A function that `mir2rs` wrote.
struct Function<'t> {
    path: String,
    parameters: Vec<&'t str>,
    result: &'t str,
}

type Texts = BTreeMap<&'static str, String>;

fn functions<'a>(
    program: &Program,
    texts: &'a Texts,
) -> Result<BTreeMap<&'a str, Function<'a>>, String> {
    let map = mir2rs::Map::parse(&texts[mir2rs::MAP])?;
    let mut found = BTreeMap::new();
    for (index, line) in texts["mir.rs"].lines().enumerate() {
        // Folded functions can have several paths. Only a non-generic one names an exportable symbol.
        if let Some(rest) = line.strip_prefix("pub unsafe fn ")
            && let Some((name, rest)) = rest.split_once('(')
            && let Some((parameters, result)) = rest.rsplit_once(") -> ")
            && let Some((path, _)) = map
                .at(index + 1)
                .into_iter()
                .find(|(path, _)| program.functions[*path].generics.parameters == 0)
        {
            let parameters = parameters.split(", ").filter(|it| !it.is_empty());
            let types = parameters.filter_map(|it| it.split_once(": ").map(|it| it.1));
            found.insert(
                name,
                Function {
                    path: path.to_owned(),
                    parameters: types.collect(),
                    result: result.trim_end_matches(" {"),
                },
            );
        }
    }
    Ok(found)
}

/// Whether C passes it by value, as `mir2llvm` says.
fn is_by_value(ty: &str) -> bool {
    let plain = "u8 u16 u32 u64 i8 i16 i32 i64 usize isize bool f32 f64";
    ty.starts_with("*mut ") || plain.split(' ').any(|it| it == ty)
}

/// A Rust function of the same name and type as `mir2rs`'s, which calls ours.
fn shim(name: &str, function: &Function) -> String {
    let symbol = mir2llvm::symbol(&function.path);
    let (mut own, mut outer, mut given) = (Vec::new(), Vec::new(), Vec::new());
    for (index, ty) in function.parameters.iter().enumerate() {
        own.push(format!("a{index}: {ty}"));
        if is_by_value(ty) {
            outer.push(format!("a{index}: {ty}"));
            given.push(format!("a{index}"));
        } else {
            outer.push(format!("a{index}: *const {ty}"));
            given.push(format!("&raw const a{index}"));
        }
    }
    let result = function.result;
    let (mut arrow, mut start, mut end) = (format!(" -> {result}"), "", "");
    if !is_by_value(result) {
        arrow = String::new();
        if result != "()" {
            outer.insert(0, format!("result: *mut {result}"));
            given.insert(0, "result.as_mut_ptr()".into());
            start = "let mut result = core::mem::MaybeUninit::uninit(); ";
            end = "; result.assume_init()";
        }
    }
    format!(
        "pub unsafe fn {name}({}) -> {result} {{\n    unsafe extern \"C\" {{ fn {symbol}({}){arrow}; }}\n    \
         unsafe {{ {start}{symbol}({}){end} }}\n}}\n",
        own.join(", "),
        outer.join(", "),
        given.join(", ")
    )
}

/// The same C function as ours, of `mir2rs`'s code.
fn counterpart(name: &str, function: &Function) -> String {
    let (mut outer, mut given) = (Vec::new(), Vec::new());
    for (index, ty) in function.parameters.iter().enumerate() {
        let is_by_value = is_by_value(ty);
        outer.push(format!(
            "a{index}: {}{ty}",
            if is_by_value { "" } else { "*const " }
        ));
        given.push(format!(
            "a{index}{}",
            if is_by_value { "" } else { ".read()" }
        ));
    }
    let result = function.result;
    let call = format!("crate::mir::{name}({})", given.join(", "));
    let (arrow, body) = match is_by_value(result) {
        true => (format!(" -> {result}"), call),
        false if result == "()" => (String::new(), call),
        false => {
            outer.insert(0, format!("result: *mut {result}"));
            (String::new(), format!("result.write({call})"))
        }
    };
    format!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}({}){arrow} {{\n    unsafe {{ {body} }}\n}}\n",
        mir2llvm::symbol(&function.path),
        outer.join(", ")
    )
}

/// The types of a module, without its functions and the data that they use.
fn only_types(mir: &str) -> String {
    let mut text = String::new();
    let mut depth = 0;
    let mut inline = None;
    for line in mir.lines() {
        // Generated function bodies contain nested blocks, all starting in column zero.
        if depth != 0
            || line.starts_with("pub unsafe fn ")
            || line.starts_with("unsafe fn check_non_zero_")
            || line.starts_with("std::thread_local! {")
        {
            inline = None;
            depth += line.matches('{').count();
            depth -= line.matches('}').count();
            continue;
        }
        // Keep the attributes of enum constructors and tag readers in the type definitions.
        if line.starts_with("#[inline") {
            inline = Some(line);
            continue;
        }
        let is_of_function = [
            "pub static ",
            "pub use self::",
            "#[cold",
            "#[cfg(target_pointer_width",
        ];
        if !is_of_function.iter().any(|it| line.starts_with(it)) {
            if let Some(attribute) = inline.take() {
                let _ = writeln!(text, "{attribute}");
            }
            let _ = writeln!(text, "{line}");
        }
    }
    assert_eq!(depth, 0, "unterminated generated function");
    text
}

/// The benchmark's program, which is Rattle too. Rust has all modules of a crate in one.
pub fn benchmark(root: &Path, name: &str) -> Result<String, String> {
    let path = root.join(format!("mir2llvm/bench/bench_{name}/src/main.rt"));
    let text = std::fs::read_to_string(&path).map_err(|it| format!("{}: {it}", path.display()))?;
    let modules = ["cases", "leaf", "script"];
    let flat =
        |text: String, it: &&str| text.replace(&format!("{name}::{it}::"), &format!("{name}::"));
    Ok(modules.iter().fold(text, flat))
}

/// The files of `mir2rs`, by name. Our object has one copy of each function, so nothing picks between two, but the tests can still
/// ask for either.
fn rust(own: &Crate) -> Result<(Texts, Program), String> {
    // The emit example can override the LLVM program with --mir. Resolve the map against the Rust input.
    let library = Library::of_crate(rattle_ir::proof::load(&own.folder)?, None)?;
    let files = mir2rs::files(&library, mir2rs::Goal::Speed)?;
    let mut texts: BTreeMap<&str, String> = files.into_iter().collect();
    for (file, from, to) in [
        ("api.rs", "mir::pick!(f", "(mir::f"),
        ("api.rs", "#[cfg(feature = \"sets\")]\n", ""),
    ] {
        if let Some(text) = texts.get_mut(file) {
            *text = text.replace(from, to);
        }
    }
    // The copies come last.
    if let Some(text) = texts.get_mut("mir.rs")
        && let Some((before, _)) = text.split_once("macro_rules! pick {")
    {
        // Include the cfg attribute on the first macro in what is removed.
        text.truncate(before.rfind("#[cfg(").ok_or("missing cfg on pick")?);
    }
    Ok((texts, library.into_package().program))
}

/// Writes `mir2rs`'s files, and beside its `lib.rs` a `c.rs` that exports the same C functions as our object.
pub fn write_rust(own: &Crate, out: &Path) -> Result<(), String> {
    let (texts, program) = rust(own)?;
    let mut exports =
        "#![allow(clippy::all, improper_ctypes_definitions)]\nuse crate::mir::*;\n".to_string();
    for (name, function) in functions(&program, &texts)? {
        if texts["api.rs"].contains(&format!("mir::{name}(")) {
            exports += &counterpart(name, &function);
        }
    }
    std::fs::create_dir_all(out).map_err(|it| it.to_string())?;
    let mut files = vec![
        (
            out.join("c.rs"),
            texts["lib.rs"].clone() + "\nmod exports;\n",
        ),
        (out.join("exports.rs"), exports),
    ];
    files.extend(texts.into_iter().map(|(file, text)| (out.join(file), text)));
    save(files)
}

/// Writes what isn't there yet, as Cargo builds again what is newer.
fn save(files: Vec<(PathBuf, String)>) -> Result<(), String> {
    for (path, text) in files {
        if std::fs::read_to_string(&path).ok().as_ref() != Some(&text) {
            std::fs::write(&path, text).map_err(|it| format!("{}: {it}", path.display()))?;
        }
    }
    Ok(())
}

/// Writes the package, and gives the paths that it calls, which our object has to export.
pub fn write(
    own: &Crate,
    subject: &Subject,
    root: &Path,
    out: &Path,
) -> Result<Vec<String>, String> {
    let (texts, program) = rust(own)?;
    let functions = functions(&program, &texts)?;
    let mut api = String::new();
    let mut ours = "#![allow(clippy::all, dead_code, non_snake_case, improper_ctypes, unsafe_op_in_unsafe_fn, unused_unsafe)]\n\
                    use crate::mir::*;\n"
        .to_string();
    let mut exports = Vec::new();
    let mut refused = Vec::new();
    let mut parts = texts["api.rs"].split("mir::f");
    api += parts.next().unwrap_or_default();
    for part in parts {
        let (name, rest) = part.split_once('(').ok_or("a function without a call")?;
        let name = format!("f{name}");
        let function = functions
            .get(name.as_str())
            .ok_or(format!("{name} has no path that isn't generic"))?;
        if subject.refused.contains(&function.path.as_str()) {
            refused.push(function.path.clone());
            let _ = write!(api, "mir::{name}({rest}");
            continue;
        }
        if !exports.contains(&function.path) {
            exports.push(function.path.clone());
            ours += &shim(&name, function);
        }
        let _ = write!(api, "crate::ours::{name}({rest}");
    }
    if refused != subject.refused {
        return Err(format!("{} refuses {refused:?}", subject.name));
    }
    // Nothing of `mir2rs`'s code is left to run by mistake, unless a closure needs some.
    let mir = match refused.is_empty() {
        true => only_types(&texts["mir.rs"]),
        false => texts["mir.rs"].clone(),
    };
    let lib = texts["lib.rs"].replace("mod mir;", "#[allow(dead_code)]\nmod mir;\nmod ours;");

    let source = out.join("src");
    std::fs::create_dir_all(&source).map_err(|it| it.to_string())?;
    let name = subject.name;
    let mut manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\nautotests = false\n\n\
         [dependencies]\nstand-ins = {{ path = \"{0}/stand-ins\" }}\n\n[dev-dependencies]\nrecord = {{ path = \"{0}/record\" }}\n",
        root.display()
    );
    for test in subject.tests {
        let _ = write!(
            manifest,
            "\n[[test]]\nname = \"{name}_{test}\"\npath = \"{}/generated/{name}/tests/{test}.rs\"\n",
            root.display()
        );
    }
    let build = "fn main() {\n    println!(\"cargo::rustc-link-search=native={}/lib\", env!(\"CARGO_MANIFEST_DIR\"));\n    \
                 println!(\"cargo::rustc-link-lib=dylib=ours\");\n}\n";
    save(vec![
        (out.join("build.rs"), build.to_string()),
        (source.join("api.rs"), api),
        (source.join("lib.rs"), lib),
        (source.join("mir.rs"), mir),
        (source.join("ours.rs"), ours),
        (source.join("rt.rs"), texts["rt.rs"].clone()),
        (source.join("simd.rs"), texts["simd.rs"].clone()),
        (out.join("Cargo.toml"), manifest),
    ])?;
    Ok(exports)
}
