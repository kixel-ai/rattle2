//! Check the bytes we will ship against the build record and C headers.
use super::{DESKTOP, Digest, Entries, Language, Pack, directory, kinds, language_name, run_tool};
use anyhow::{Context, Result, ensure};
use mir2llvm::{NativeTarget, tools};
use regex_lite::Regex;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) struct Libraries(BTreeMap<&'static str, Entries>);

#[derive(Deserialize)]
struct Record {
    source_commit: String,
    #[serde(rename = "crate")]
    glue: String,
    mir: String,
    files: BTreeMap<String, Digest>,
}

/// Only direct outputs of each target, never the linker's scratch files in work/.
pub(super) fn files(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut files = BTreeMap::new();
    for target in fs::read_dir(root)? {
        let target = target?;
        if !target.file_type()?.is_dir() {
            continue;
        }
        for file in fs::read_dir(target.path())? {
            let file = file?;
            if file.file_type()?.is_file()
                && (matches!(
                    file.path().extension().and_then(|it| it.to_str()),
                    Some("a" | "so" | "dylib" | "dll" | "lib" | "node" | "pyd")
                ) || (file.file_name() == "native-libs"
                    && ["c", "abi3", "abi3t", "kotlin"]
                        .iter()
                        .any(|dir| root.ends_with(dir))))
            {
                let relative = format!(
                    "{}/{}",
                    target.file_name().to_str().context("non-UTF-8 target")?,
                    file.file_name().to_str().context("non-UTF-8 library")?
                );
                files.insert(relative, file.path());
            }
        }
    }
    Ok(files)
}

impl Libraries {
    pub(super) fn verify(pack: &Pack, languages: &[Language]) -> Result<Self> {
        let mut libraries = BTreeMap::new();
        let mut coff_tools = None;
        for kind in languages.iter().copied().flat_map(kinds) {
            if libraries.contains_key(kind.folder) {
                continue;
            }
            let root = pack.root.join("libraries").join(kind.folder);
            let record = fs::read(root.join("snek-ffi.json"))
                .with_context(|| format!("{} has no snek-ffi.json", root.display()))?;
            let said: Record = serde_json::from_slice(&record)?;
            ensure!(
                said.source_commit == pack.source_commit,
                "native library {} came from source commit {}, expected {}",
                root.display(),
                said.source_commit,
                pack.source_commit
            );
            let glue = format!("{}_{}", pack.name, kind.suffix);
            ensure!(
                said.glue == glue && pack.mir.all.get(&glue) == Some(&said.mir),
                "native library {} came from other MIR of {glue}",
                root.display()
            );
            let required = match kind.suffix {
                "c" => symbols(&pack.headers(false)?)?,
                "py" => BTreeSet::from([if kind.folder.ends_with("/abi3t") {
                    "PyModExport__native"
                } else {
                    "PyInit__native"
                }
                .to_owned()]),
                "kt" => {
                    let package = pack.name.replace('_', "_1");
                    ["contract", "address"]
                        .map(|name| format!("Java_org_kixel_rattle_{package}_Native_{name}"))
                        .into()
                }
                "node" => BTreeSet::from(["napi_register_module_v1".to_owned()]),
                other => anyhow::bail!("no export check for {other}"),
            };
            let mut entries = Entries::new();
            let files = files(&root)?;
            ensure!(
                files.keys().eq(said.files.keys()),
                "native libraries in {} differ from the build record",
                root.display()
            );
            for (relative, path) in files {
                let (target, file) = relative.split_once('/').context("missing library target")?;
                ensure!(
                    kind.targets.contains(&target),
                    "unexpected native library {relative}"
                );
                let bytes = fs::read(&path).with_context(|| path.display().to_string())?;
                ensure!(
                    said.files.get(&relative) == Some(&Digest::of(&bytes)),
                    "native library {} isn't the one that was built",
                    path.display()
                );
                let archive = file.ends_with(".a") || file.ends_with(".lib");
                if file != "native-libs"
                    && !file.ends_with(".dll.lib")
                    && (kind.suffix == "c" || !archive)
                {
                    let target = NativeTarget::named(target).map_err(anyhow::Error::msg)?;
                    // A driverless foreign DLL can be built without the COFF inspector.
                    // Acquire it once for verification and keep its bundle leased throughout.
                    if target.is_windows() && !archive && coff_tools.is_none() {
                        let settings = super::Repo::find()?.settings()?;
                        let tools = super::ToolsBundle::of(Some(&settings), crate::cache()?);
                        tools.ready(&["llvm-readobj"])?;
                        coff_tools = Some(tools);
                    }
                    check_exports(target, &path, &required, run_tool)?;
                }
                entries.insert(relative, bytes);
            }
            ensure!(
                !entries.is_empty(),
                "no native library was built in {}",
                root.display()
            );
            libraries.insert(kind.folder, entries);
        }
        Ok(Self(libraries))
    }

    pub(super) fn get(&self, folder: &str) -> Result<&Entries> {
        self.0
            .get(folder)
            .with_context(|| format!("no libraries in {folder}"))
    }
}

pub(super) fn symbols(headers: &Entries) -> Result<BTreeSet<String>> {
    let comments = Regex::new(r"(?s:/\*.*?\*/)|//[^\n]*")?;
    let functions = Regex::new(r"\b([a-zA-Z_][a-zA-Z0-9_]*)\s*\(")?;
    let mut required = BTreeSet::new();
    for (file, data) in headers {
        let Some(stem) = Path::new(file)
            .file_name()
            .and_then(|it| it.to_str())
            .and_then(|it| it.strip_suffix(".h"))
        else {
            continue;
        };
        if stem == "std" {
            continue;
        }
        let prefix = format!("{stem}_");
        let text = comments.replace_all(std::str::from_utf8(data)?, "");
        let declarations = text
            .lines()
            .map(str::trim_start)
            .filter(|line| {
                !line.starts_with('#') && !line.starts_with("static") && !line.contains('=')
            })
            .collect::<Vec<_>>()
            .join("\n");
        for found in functions.captures_iter(&declarations) {
            let (_, [name]) = found.extract();
            if name.starts_with(&prefix) {
                required.insert(name.to_owned());
            }
        }
    }
    ensure!(!required.is_empty(), "the C headers declare no function");
    Ok(required)
}

pub(super) fn check_exports(
    target: NativeTarget,
    path: &Path,
    required: &BTreeSet<String>,
    run: impl FnOnce(&mut Command) -> Result<String>,
) -> Result<()> {
    let shared = !matches!(
        path.extension().and_then(|it| it.to_str()),
        Some("a" | "lib")
    );
    let dll = shared && target.is_windows();
    let mut command = if dll {
        let mut command = tools::command("llvm-readobj");
        command.arg("--coff-exports");
        command
    } else {
        let mut command = tools::command("llvm-nm");
        command.args(["--extern-only", "--defined-only", "--format=just-symbols"]);
        if shared && !target.is_apple() {
            command.arg("--dynamic");
        }
        command
    };
    let listing = run(command.arg(path))
        .with_context(|| format!("cannot inspect native library {}", path.display()))?;
    let exported: BTreeSet<_> = listing
        .lines()
        .filter_map(|line| {
            let name = line.trim();
            if dll {
                name.strip_prefix("Name: ")
            } else if target.is_apple() {
                Some(name.strip_prefix('_').unwrap_or(name))
            } else {
                Some(name)
            }
        })
        .collect();
    for name in required {
        ensure!(
            exported.contains(name.as_str()),
            "native library {} is missing exported symbol {name}",
            path.display()
        );
    }
    Ok(())
}

pub(super) fn targets(native: &Entries) -> impl Iterator<Item = &str> {
    native
        .keys()
        .filter_map(|name| name.split_once('/').map(|(target, _)| target))
}

fn static_lib(name: &str, target: &str) -> String {
    if target.starts_with("windows-") {
        format!("{name}_c.lib")
    } else {
        format!("lib{name}_c.a")
    }
}

/// Only SDK library names go into release recipes. Reject paths, linker
/// options and syntax of the destination language. Preserve rustc's order.
pub(super) fn dependencies<'a>(native: &'a Entries, target: &str) -> Result<Vec<Dependency<'a>>> {
    let Some(bytes) = native.get(&format!("{target}/native-libs")) else {
        return Ok(Vec::new());
    };
    let mut flags = std::str::from_utf8(bytes)?.split_whitespace();
    let mut libraries = Vec::new();
    while let Some(flag) = flags.next() {
        let framework = flag == "-framework";
        let name = if framework {
            flags.next()
        } else if target.starts_with("windows-") {
            // MSVC's CRT is reported as /defaultlib:msvcrt by rustc.
            flag.strip_prefix("/defaultlib:")
                .or_else(|| flag.strip_suffix(".lib"))
        } else {
            flag.strip_prefix("-l")
        };
        let name = name.with_context(|| format!("unsupported SDK dependency {flag}"))?;
        ensure!(
            !name.is_empty()
                && !name.starts_with('-')
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_+.-".contains(&b)),
            "invalid SDK dependency {name}"
        );
        libraries.push(Dependency { framework, name });
    }
    Ok(libraries)
}

pub(super) struct Dependency<'a> {
    pub framework: bool,
    pub name: &'a str,
}

fn flags(native: &Entries, target: &str, msvc: bool) -> Result<String> {
    let mut flags = String::new();
    for lib in dependencies(native, target)? {
        if lib.framework {
            flags += " -framework ";
            flags += lib.name;
        } else if msvc {
            flags.push(' ');
            flags += lib.name;
            flags += ".lib";
        } else {
            flags += " -l";
            flags += lib.name;
        }
    }
    Ok(flags)
}

impl Pack<'_> {
    pub(super) fn headers(&self, cpp: bool) -> Result<Entries> {
        let mut headers = directory(&self.bindings("include"), "")?;
        headers.retain(|name, _| cpp || !name.ends_with(".hpp"));
        Ok(headers)
    }

    pub(super) fn c_archive(&self, language: Language, native: &Entries) -> Result<String> {
        let name = self.name;
        let mut entries = Entries::new();
        for (path, bytes) in self.headers(language == Language::Cpp)? {
            entries.insert(format!("include/{path}"), bytes);
        }
        for (path, bytes) in native {
            entries.insert(format!("lib/{path}"), bytes.clone());
        }
        let mut cmake = include_str!("Config.cmake.in").replace("@NAME@", name);
        for target in kinds(Language::C).iter().flat_map(|kind| kind.targets) {
            let library = static_lib(name, target);
            if !native.contains_key(&format!("{target}/{library}")) {
                continue;
            }
            let flags = flags(native, target, target.starts_with("windows-"))?;
            if !flags.is_empty() {
                writeln!(
                    cmake,
                    "if(\"${{_snek_system}}-${{_snek_processor}}\" STREQUAL \"{target}\")"
                )?;
                for lib in dependencies(native, target)? {
                    let prefix = if lib.framework { "-framework " } else { "" };
                    writeln!(
                        cmake,
                        "  target_link_libraries({name} INTERFACE \"{prefix}{}\")",
                        lib.name
                    )?;
                }
                cmake += "endif()\n";
            }
            let pc = format!(
                "prefix=${{pcfiledir}}/../..\nName: {name}\nDescription: The C functions of {name}\nVersion: {}\n\
                Cflags: -I${{prefix}}/include\nLibs: ${{prefix}}/lib/{target}/{library}{flags}\n",
                self.facts.version
            );
            entries.insert(format!("pkgconfig/{target}/{name}.pc"), pc.into_bytes());
        }
        entries.insert(format!("cmake/{name}Config.cmake"), cmake.into_bytes());
        self.attest(&mut entries, "snek-ffi.json", language, targets(native))?;
        self.tar(&format!("-{}", language_name(language)), &entries)
    }

    pub(super) fn go(&self, native: &Entries) -> Result<String> {
        let name = self.name;
        let package = name.replace('_', "").to_ascii_lowercase();
        let mut entries = directory(&self.bindings("go"), "go/")?;
        ensure!(
            entries.contains_key(&format!("go/{package}/{package}.go")),
            "no Go package {package}"
        );
        entries.insert(
            "go.mod".into(),
            format!("module {name}\n\ngo 1.24\n").into_bytes(),
        );
        let mut flags = format!("package {package}\n\n/*\n");
        let mut targets = Vec::new();
        for target in DESKTOP {
            let Some(bytes) = native.get(&format!("{target}/{}", static_lib(name, target))) else {
                continue;
            };
            // cgo refuses to link a file ending in .lib.
            let path = format!("lib/{target}/lib{name}_c.a");
            let constraint = target
                .replace("mac", "darwin")
                .replace("x64", "amd64")
                .replace('-', ",");
            let sdk = self::flags(native, target, false)?;
            writeln!(
                flags,
                "#cgo {constraint} LDFLAGS: ${{SRCDIR}}/../../{path}{sdk}"
            )?;
            entries.insert(path, bytes.clone());
            targets.push(target);
        }
        flags.push_str("*/\nimport \"C\"\n");
        entries.insert(
            format!("go/{package}/snek_ffi_release.go"),
            flags.into_bytes(),
        );
        self.attest(&mut entries, "snek-ffi.json", Language::Go, targets)?;
        self.tar("-go", &entries)
    }
}
