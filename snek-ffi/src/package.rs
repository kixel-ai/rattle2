//! What `snek ffi` writes for a library.

use crate::abi::Abi;
use crate::collect::collect;
use crate::ir::Api;
use crate::lock::Lock;
use crate::{glue, header};
use mir2rs::Goal;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

/// A library, and all that it exports.
pub struct Library {
    pub name: String,
    pub api: Api,
}

/// The API of the library in this folder: a proven crate of `rattle/`, or several that a `library.toml` lists.
pub fn read(folder: &Path) -> Result<Library> {
    read_without(folder, &[])
}

/// As [`read`], without these of its exports, as a crate of examples has some that no language gets.
pub fn read_without(folder: &Path, left_out: &[&str]) -> Result<Library> {
    let mut source = mir2rs::Library::read(folder)?;
    let mut own = || {
        for path in left_out {
            let mut modules = source.modules.iter_mut();
            let found = modules.find_map(|it| {
                let at = it.exports.iter().position(|own| own == path)?;
                Some(it.exports.remove(at))
            });
            found.ok_or(format!("it doesn't export {path}, which is to be left out"))?;
        }
        Ok(Library {
            name: source.name.clone(),
            api: collect(&source)?,
        })
    };
    own().map_err(|error: String| format!("{}: {error}", folder.display()))
}

impl Library {
    /// What its `api.json` has to be.
    pub fn lock(&self) -> Lock {
        Lock::new(&self.api, &self.name)
    }

    /// What its C header declares, for a review to read.
    pub fn outline(&self) -> Result<String> {
        Ok(header::outline(&Abi::new(&self.api, &self.name)?))
    }
}

/// Paths below the output folder, and the text of each.
pub type Files = Vec<(String, String)>;

/// The C header of a library, the types that every library's header shares, and the glue to build into it.
pub fn files(library: &Library) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    let made = header::header(&abi);
    Ok(vec![
        (format!("include/{}.h", abi.prefix), made.text),
        ("include/snek/std.h".into(), header::STD.into()),
        ("glue.rs".into(), glue::glue(&abi, made.contract)),
    ])
}

/// The Cargo package of a library, beside its [`files`]: the Rust that `mir2rs` makes of it, for one that no folder of
/// `generated/` has. It builds the shared and the static library. `runtime` is the folder of `snek-std`.
pub fn cargo(folder: &Path, runtime: &str, goal: Goal) -> Result<Files> {
    let source = mir2rs::Library::read(folder)?;
    let mut all = rust(&source, goal)?;
    for (file, text) in &mut all {
        if file == "Cargo.toml" {
            *text += &format!(
                r#"
[lib]
crate-type = ["cdylib", "staticlib"]

[dependencies]
snek-std = {{ path = {runtime:?} }}

[profile.release]
lto = "fat"
codegen-units = 1

[workspace]
"#
            );
        } else if file == "src/lib.rs" {
            // The glue names each item by the library's name.
            let name = &source.name;
            *text += &format!("\nextern crate self as {name};\ninclude!(\"../glue.rs\");\n");
        }
    }
    Ok(all)
}

/// The Cargo package with just that Rust, on which other packages depend.
pub fn plain(folder: &Path, goal: Goal) -> Result<Files> {
    rust(&mir2rs::Library::read(folder)?, goal)
}

fn rust(source: &mir2rs::Library, goal: Goal) -> Result<Files> {
    if let Some((name, module)) = source.stand_ins.first_key_value() {
        return Err(format!(
            "no package of {} is written here, as the Rust module {module} stands in for its crate {name}: a package in generated/ has to depend on that",
            source.name
        ));
    }
    let manifest = format!(
        r#"# Written by `snek ffi`. Do not edit.
[package]
name = "{}"
version = "0.0.0"
edition = "2024"
publish = false

[features]
# Only for tests of what mir2rs writes.
sets = []

[lints.rust]
unexpected_cfgs = {{ level = "warn", check-cfg = ["cfg(mir2rs_scalar)"] }}
"#,
        source.name
    );
    let mut all = vec![("Cargo.toml".to_string(), manifest)];
    for (file, text) in source.files(goal)? {
        if file != mir2rs::MAP {
            all.push((format!("src/{file}"), text));
        }
    }
    Ok(all)
}
