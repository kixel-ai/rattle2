//! What rustc says of code beside the opaque types that `mir2rs` writes.

use rattle_ir::pkg::{Package, UnverifiedPackage};
use rattle_lower::library::Library;
use std::collections::BTreeSet;
use std::fmt::Write;
use std::process::Command;

/// Adds a function to the package that borrows each of these types of a module, which have so many lifetimes, and gives their paths.
pub fn borrow(package: &mut Package, module: &str, types: &[(&str, usize)]) -> Vec<String> {
    let (mut interface, mut mir, mut exports) = (String::new(), String::new(), Vec::new());
    for (name, lifetimes) in types {
        let export = format!("{module}::borrow_{}", name.to_lowercase());
        let lifetimes = "lifetime 'x\n".repeat(*lifetimes);
        let _ = write!(
            interface,
            "public_type {module}::{name} {{\n{lifetimes}}}\npublic_fn {export} {{\nparameter x \"&{name}\"\nresult \"()\"\n}}\n"
        );
        let _ = writeln!(
            mir,
            "fn \"{export}\"(_0: non_null) -> unit {{ return 0:unit }}"
        );
        exports.push(export);
    }
    let name = package.interface.name.clone();
    let added = rattle_fixtures::package(&name, &interface, &mir).expect("the functions");
    package
        .interface
        .functions
        .extend(added.interface.functions);
    package.program.functions.extend(added.program.functions);
    exports
}

pub fn generate(
    package: Package,
    exports: &[String],
) -> Result<[(&'static str, String); 6], String> {
    let folder = tempfile::tempdir().expect("a folder");
    // The crate's own asks for a second copy of what uses vectors, which none of these does.
    std::fs::write(folder.path().join("snek.toml"), "[rs]\nexports = []\n").expect("a file");
    let package = UnverifiedPackage::for_testing(package);
    let own = Library::for_testing(folder.path(), package, Some(exports))?;
    mir2rs::files(&own, mir2rs::Goal::Speed)
}

/// Compiles these lines beside the types, and gives the errors of rustc for each, by its number.
pub fn errors(package: Package, exports: &[String], lines: &[String]) -> BTreeSet<(usize, String)> {
    let files = generate(package, exports).expect("a translation");
    let folder = tempfile::tempdir().expect("a folder");
    for (name, text) in files {
        // The crate's own root.
        let name = if name == "lib.rs" { "own.rs" } else { name };
        std::fs::write(folder.path().join(name), text).expect("a file");
    }
    let text = format!(
        "#![allow(warnings)] mod api; mod mir; mod rt; mod simd; use api::*;\n{}\n",
        lines.join("\n")
    );
    std::fs::write(folder.path().join("main.rs"), text).expect("a file");
    let output = Command::new("rustc")
        .args(["--edition=2024", "--crate-type=lib", "--emit=metadata"])
        .args(["--error-format=short", "main.rs"])
        .current_dir(folder.path())
        .output()
        .expect("it starts");
    let text = String::from_utf8(output.stderr).expect("text");
    let errors: BTreeSet<_> = (text.lines())
        .filter(|it| it.contains(": error") && !it.starts_with("error: aborting"))
        .map(|it| {
            let parts: Vec<&str> = it.splitn(4, ':').collect();
            let ["main.rs", line, _, message] = parts[..] else {
                panic!("an error elsewhere: {text}");
            };
            // The first line has the modules.
            let line = line.parse::<usize>().expect("a number") - 2;
            (line, message.trim().to_owned())
        })
        .collect();
    assert_eq!(output.status.success(), errors.is_empty(), "{text}");
    errors
}
