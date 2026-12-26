//! Runs what `mir2js` writes.
#![allow(dead_code, reason = "no test uses all of it")]

pub mod engines;
pub mod oracle;

use engines::{Engine, at_exit, at_once, succeeds};
use mir2js::{Exports, Output, Source, generate};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// The crate whose package all others import.
pub const LIBRARY: &str = "js_std";

/// What runs a script that is made for it alone.
pub const ENGINES: [&[&str]; 2] = [
    &["node", "--disable-warning=ExperimentalWarning"],
    &["bun", "run"],
];

/// Both the engine lists and the script commands start with Node. Only local runs can opt out of the rest.
pub fn selected<T>(engines: &[T]) -> &[T] {
    match std::env::var_os("MIR2JS_ENGINE") {
        None => engines,
        Some(it) if it == "node" => &engines[..1],
        Some(it) => panic!("MIR2JS_ENGINE can only be `node`, not {it:?}"),
    }
}

/// The folder that this file's crate is in.
pub fn here() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("Cargo sets it")
        .into()
}

pub fn write(folder: &Path, files: &[(String, String)]) {
    for (name, text) in files {
        let path = folder.join(name);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }
}

/// The folder of a crate whose MIR the gate knows that these tests read, so it runs them again once that changes.
#[track_caller]
pub fn source(name: &str) -> PathBuf {
    let checks = std::fs::read_to_string(here().join("../quest.toml")).expect("a quest.toml");
    let own = checks
        .split("\n[tests.")
        .find(|it| it.starts_with("mir2js]"));
    let path = format!("\"rattle/{name}/mir/**\"");
    assert!(
        own.is_some_and(|it| it.contains(&path)),
        "[tests.mir2js] in quest.toml has no {path}"
    );
    here().join("../rattle").join(name)
}

pub fn library() -> &'static Source {
    static LIBRARY_: OnceLock<Source> = OnceLock::new();
    LIBRARY_.get_or_init(|| Source::read(&source(LIBRARY)).expect("the library's proof"))
}

/// The library for a test of what is refused, which doesn't depend on its exports. It takes a while to write those.
pub fn library_without_exports() -> Source {
    let all = library();
    Source {
        name: all.name.clone(),
        package: all.package.clone(),
        exports: Exports::default(),
    }
}

/// The folder that has the packages of all crates of one kind side by side, for as long as the process runs.
pub fn workspace(is_debug: bool) -> PathBuf {
    static WORKSPACE: Mutex<Option<tempfile::TempDir>> = Mutex::new(None);
    /// No destructor of a static runs.
    extern "C" fn delete() {
        drop(
            WORKSPACE
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
    }
    let mut all = WORKSPACE.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_with(|| {
        at_exit(delete);
        tempfile::tempdir().expect("a folder")
    });
    all.path().join(is_debug.to_string())
}

/// The folder of a crate's package in the workspace, where the one of the library is beside it. Only the first test that asks for
/// one writes it. It fails if the library's isn't the same as without the crate.
#[track_caller]
pub fn package(name: &str, is_debug: bool) -> PathBuf {
    type Files = Vec<(String, String)>;
    type Cell = Arc<OnceLock<Files>>;
    static WRITTEN: Mutex<BTreeMap<(String, bool), Cell>> = Mutex::new(BTreeMap::new());
    let cell = |name: &str| -> Cell {
        let mut all = WRITTEN.lock().unwrap_or_else(PoisonError::into_inner);
        all.entry((name.to_string(), is_debug)).or_default().clone()
    };
    let workspace = workspace(is_debug);
    let alone = cell(LIBRARY);
    let alone = alone.get_or_init(|| {
        let mut output = packages(None, is_debug, &workspace);
        let files = output.packages.remove(0).files;
        refuse_casts(&files);
        files
    });
    if name != LIBRARY {
        cell(name).get_or_init(|| {
            let own = Source::read(&source(name)).expect("its proof");
            let mut output = generate(library(), Some(&own), is_debug).expect("TypeScript");
            let library = output.packages.remove(0).files;
            assert!(library == *alone, "{name} comes with another library");
            refuse_casts(&output.packages[0].files);
            write_all(&workspace, &output);
            // Nothing asks for these.
            Files::new()
        });
    }
    workspace.join(name)
}

/// Writes the packages of a crate side by side in a folder, with what its exports take in a `types.json`.
#[track_caller]
pub fn packages(own: Option<&Source>, is_debug: bool, folder: &Path) -> Output {
    let output = generate(library(), own, is_debug).expect("TypeScript");
    write_all(folder, &output);
    output
}

pub fn write_all(folder: &Path, output: &Output) {
    for it in &output.packages {
        write(&folder.join(&it.name), &it.files);
    }
    let types = serde_json::to_string(&output.description).expect("JSON");
    let last = output.packages.last().expect("a package");
    std::fs::write(folder.join(&last.name).join("types.json"), types).expect("a file");
}

/// What `replay.mjs` didn't compare.
#[derive(Debug, Default, PartialEq)]
pub struct Left {
    /// The calls that the module has no export for.
    pub skipped: Vec<String>,
    /// The calls of an object that one of those had changed.
    pub lost: Vec<String>,
    /// The exports that nothing called.
    pub uncalled: Vec<String>,
}

/// Has `replay.mjs` compare a module with the lines in `CRATE/mir`, in each of these engines: one after another for a large module,
/// and else at once.
#[track_caller]
pub fn replays(module: &Path, crate_: &Path, cases: &[String], engines: &[Engine]) -> Left {
    let engines = selected(engines);
    let mut arguments = [module, crate_]
        .map(|it| it.to_str().expect("UTF-8").to_string())
        .to_vec();
    arguments.extend_from_slice(cases);
    let script = here().join("tests/replay.mjs");
    let run = |&engine: &Engine| engine.main(&script, &arguments);
    let run = &run;
    let size = std::fs::metadata(module.join("index.ts")).expect("a module");
    // This is for less CPU time, although it takes longer.
    let seen: Vec<Value> = if size.len() > 10 << 20 {
        engines.iter().map(run).collect()
    } else {
        at_once(engines.iter().map(|it| move || run(it)).collect())
    };
    let mut left = seen.iter().map(compared);
    let first = left.next().expect("an engine");
    for (it, engine) in left.zip(&engines[1..]) {
        assert_eq!(it, first, "{engine:?} left others than {:?}", engines[0]);
    }
    first
}

/// What `replay.mjs` says, which has to be something and all right.
#[track_caller]
fn compared(seen: &Value) -> Left {
    let count = |it: &str| seen[it].as_u64().expect("a count");
    assert_eq!(count("wrong"), 0, "{seen:#}");
    assert!(count("calls") + count("cases") > 0, "{seen}");
    let names = |it: &str| {
        let calls = seen[it].as_object().expect("an object");
        calls.keys().cloned().collect()
    };
    let uncalled = seen["uncalled"].as_array().expect("a list");
    let uncalled = uncalled.iter().filter_map(|it| it.as_str());
    Left {
        skipped: names("skipped"),
        lost: names("lost"),
        uncalled: uncalled.map(str::to_string).collect(),
    }
}

/// The name that a line of `calls.txt` has for the function at this path.
pub fn called(path: &str) -> String {
    let mut parts = path.rsplit("::");
    let last = parts.next().unwrap_or(path);
    match parts.next().and_then(|it| it.strip_prefix("impl-")) {
        Some(owner) => format!("{owner}::{last}"),
        None => last.to_string(),
    }
}

/// The functions of a crate that the interpreter ran on the lines of `cases.txt`, each as its name there and the export that has
/// to give the same answers.
#[track_caller]
pub fn cases(name: &str, own: &Source) -> Vec<String> {
    let text = std::fs::read_to_string(source(name).join("snek.toml")).expect("a snek.toml");
    let manifest: toml::Table = text.parse().expect("TOML");
    let interpreted = manifest.get("rs").map(|it| it["interpreted"].clone());
    let interpreted: Vec<String> =
        interpreted.map_or(Vec::new(), |it| it.try_into().expect("paths"));
    let mut cases = Vec::new();
    for path in interpreted {
        let last = called(&path);
        match path.as_str() {
            // It has a `requires`, so `sum_of` calls it.
            "spike::sum" => cases.push("sum=sum_of".to_string()),
            // The interpreter's own way to `comb`, which isn't exported.
            "comb::cases::comb_cases" => {}
            // These are refused, so a script calls what they call.
            "moq_msf::tracks_cases" | "moq_msf::values_cases" => {
                cases.push(format!("{last}=msf.mjs"));
            }
            // These aren't, but don't call every export themselves.
            "moq_msf::inits_cases" => {
                cases.extend([format!("{last}={last}"), format!("{last}=msf.mjs")]);
            }
            "moq_json::frames_cases" => {
                cases.extend([format!("{last}={last}"), format!("{last}=json.mjs")]);
            }
            _ if own.exports.plain.contains(&path) => cases.push(format!("{last}={last}")),
            _ => assert!(
                own.exports.refused.contains(&path),
                "{path} is tested nowhere"
            ),
        }
    }
    cases
}

/// Fails for a type assertion. Only the runtime may tell TypeScript what that can't know.
#[track_caller]
pub fn refuse_casts(files: &[(String, String)]) {
    for (name, text) in files.iter().filter(|it| !it.0.starts_with("rs/")) {
        for it in [" as ", "any", "@ts-", "!."] {
            assert!(!has(text, it), "{name} has `{it}`");
        }
    }
}

/// Whether a line has this as code, and not in a comment, a string or the names that a module imports and exports.
fn has(text: &str, what: &str) -> bool {
    let is_name = |it: Option<char>| it.is_some_and(|it| it.is_alphanumeric() || it == '_');
    text.lines()
        .filter(|it| !it.starts_with("import ") && !it.starts_with("export {"))
        .filter(|it| !it.trim_start().starts_with(['*', '/']))
        .map(|it| it.split("//").next().unwrap_or(it))
        .flat_map(|it| it.split('"').step_by(2))
        .any(|it| {
            it.match_indices(what).any(|(at, _)| {
                !is_name(it[..at].chars().next_back())
                    && !is_name(it[at + what.len()..].chars().next())
                    || what != "any"
            })
        })
}

/// Has `tsc --strict` look at these files in a folder, and at all that they import.
#[track_caller]
pub fn check_types(folder: &Path, files: &[String]) {
    let options = r#"{
        "compilerOptions": {
            "allowImportingTsExtensions": true, "erasableSyntaxOnly": true, "lib": ["es2024", "dom"], "module": "esnext",
            "moduleResolution": "bundler", "noEmit": true, "noImplicitOverride": true, "strict": true, "target": "es2024",
            "types": [], "verbatimModuleSyntax": true
        },
        "files": FILES
    }"#;
    let options = options.replace("FILES", &format!("{files:?}"));
    std::fs::write(folder.join("tsconfig.json"), options).expect("a file");
    succeeds(Command::new("tsc").arg("-p").arg(folder));
}

/// What a script in this folder prints.
#[track_caller]
pub fn script(engine: &[&str], name: &str, arguments: &[&Path]) -> String {
    let script = here().join("tests").join(name);
    let mut command = Command::new(engine[0]);
    command.args(&engine[1..]).arg(script).args(arguments);
    succeeds(&mut command)
}
