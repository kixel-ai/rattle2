//! Runs what `mir2js` writes.

use std::path::{Path, PathBuf};
use std::process::Command;

/// What each output has to run in.
pub const ENGINES: [&[&str]; 2] = [
    &["node", "--disable-warning=ExperimentalWarning"],
    &["bun", "run"],
];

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

/// Has `tsc --strict` look at the module in this folder.
#[track_caller]
pub fn check_types(folder: &Path) {
    let options = r#"{
        "compilerOptions": {
            "allowImportingTsExtensions": true, "erasableSyntaxOnly": true, "lib": ["es2024", "dom"], "module": "esnext",
            "moduleResolution": "bundler", "noEmit": true, "noImplicitOverride": true, "strict": true, "target": "es2024",
            "types": [], "verbatimModuleSyntax": true
        },
        "files": ["index.ts"]
    }"#;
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

#[track_caller]
pub fn succeeds(command: &mut Command) -> String {
    let output = command.output().expect("it starts");
    let [printed, errors] =
        [output.stdout, output.stderr].map(|it| String::from_utf8_lossy(&it).into_owned());
    assert!(output.status.success(), "{command:?}: {printed}{errors}");
    printed
}
