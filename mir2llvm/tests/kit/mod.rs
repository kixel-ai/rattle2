//! What the tests and the measurements share.

pub mod caller;
pub mod cases;
pub mod replay;
pub mod tools;

use mir2llvm::{Binding, Options, Request, Target};
use rattle_ir::interface::{self, Interface};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What the command line calls a target.
pub fn name(target: Target) -> &'static str {
    match target {
        Target::LinuxX64 => "linux-x64",
        Target::LinuxArm64 => "linux-arm64",
        Target::MacX64 => "mac-x64",
        Target::MacArm64 => "mac-arm64",
        Target::IosArm64 => "ios-arm64",
        Target::AndroidX64 => "android-x64",
        Target::AndroidArm64 => "android-arm64",
        Target::WindowsX64 => "windows-x64",
        Target::WindowsArm64 => "windows-arm64",
        _ => unreachable!("a target without a name"),
    }
}

/// What the `[c]` of a crate says.
pub struct Foreign {
    pub binding: Binding,
    /// The C files that are part of the library.
    pub sources: Vec<PathBuf>,
    /// The names that only the process has which loads it.
    pub host: BTreeSet<String>,
}

pub fn foreign(folder: &Path) -> Result<Foreign, String> {
    let path = folder.join("snek.toml");
    let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
    let manifest: toml::Table = text.parse().map_err(|it| format!("{path:?}: {it}"))?;
    let c = manifest.get("c").ok_or("the crate has no [c]")?;
    let names = |key: &str| {
        let all = c.get(key).and_then(|it| it.as_table());
        let all = all.into_iter().flatten();
        all.filter_map(|(path, name)| Some((path.clone(), name.as_str()?.to_string())))
            .collect()
    };
    let list = |key: &str| {
        let all = c.get(key).and_then(|it| it.as_array());
        let all = all.into_iter().flatten();
        all.filter_map(|it| Some(it.as_str()?.to_string()))
            .collect::<Vec<_>>()
    };
    Ok(Foreign {
        binding: Binding {
            exports: names("exports"),
            imports: names("imports"),
            opaque: list("opaque").into_iter().collect(),
        },
        sources: list("sources").iter().map(|it| folder.join(it)).collect(),
        host: list("host").into_iter().collect(),
    })
}

/// A Rattle crate that has a translation.
pub struct Crate {
    pub folder: PathBuf,
    pub mir: String,
    pub interface: Interface,
    /// The functions that `snek.toml` exports to Rust.
    pub exports: Vec<String>,
    /// The crates that a module of Rust stands in for.
    pub stand_ins: Vec<String>,
}

impl Crate {
    pub fn read(folder: &Path) -> Result<Crate, String> {
        let path = folder.join("snek.toml");
        let text = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
        let manifest: toml::Table = text.parse().map_err(|it| format!("{path:?}: {it}"))?;
        let rs = manifest.get("rs").ok_or("the crate has no [rs]")?;
        let exports = rs.get("exports").and_then(|it| it.as_array());
        let exports: Vec<String> = exports
            .ok_or("the crate has no exports")?
            .iter()
            .filter_map(|it| it.as_str().map(String::from))
            .collect();
        let stand_ins = rs.get("stand-ins").and_then(|it| it.as_table());
        let stand_ins = stand_ins.map(|it| it.keys().cloned().collect());
        let first = exports.first().ok_or("the crate has no exports")?;
        let name = first.split("::").next().unwrap_or_default();
        let text = rattle_ir::proof::interface(folder)?;
        Ok(Crate {
            folder: folder.into(),
            mir: rattle_ir::proof::mir(folder)?,
            interface: interface::parse(name, &text)?,
            exports,
            stand_ins: stand_ins.unwrap_or_default(),
        })
    }

    pub fn translate(&self, exports: &[String], options: &Options) -> Result<String, String> {
        let request = Request {
            exports,
            interface: Some(&self.interface),
            stand_ins: &self.stand_ins,
            ..Request::default()
        };
        mir2llvm::translate(&self.mir, &request, options)
    }
}
