use super::{
    LANGUAGES, NativeTarget, check_release, is_incompatible, kinds, language_name, parsed,
};
use snek_ffi::lock::{self, Lock};
use std::fs;
use std::path::Path;
use std::process::Command;

type Tested = Result<(), Box<dyn std::error::Error>>;

#[test]
fn a_concurrent_pack_cannot_replace_an_explicit_output() {
    let folder = tempfile::tempdir().unwrap();
    let output = folder.path().join("out");
    let pack = |name: &str| {
        let staging = tempfile::tempdir_in(folder.path()).unwrap();
        let staged = staging.path().join("packed");
        fs::create_dir(&staged).unwrap();
        fs::write(staged.join("file"), name).unwrap();
        super::publish(&staged, &output, false)
    };
    std::thread::scope(|scope| {
        let other = scope.spawn(|| pack("left"));
        let ours = pack("right");
        assert_ne!(ours.is_ok(), other.join().unwrap().is_ok());
        let expected = if ours.is_ok() { "right" } else { "left" };
        assert_eq!(fs::read_to_string(output.join("file")).unwrap(), expected);
        assert!(super::publish(&folder.path().join("missing"), &output, true).is_err());
        assert_eq!(fs::read_to_string(output.join("file")).unwrap(), expected);
    });
}

#[test]
fn only_a_new_series_is_incompatible() -> Tested {
    for (old, new, expected) in [
        ("0.2.3", "0.3.0", true),
        ("0.2.3", "0.2.4", false),
        ("0.2.3", "0.1.9", false),
        ("0.0.1", "0.0.2", true),
        ("1.2.3", "1.3.0", false),
        ("1.2.3", "2.0.0", true),
        ("0.9.0", "1.0.0", true),
        ("1.0.0", "2.0.0-rc.1", true),
        ("1.0.0", "1.1.0-rc.1", false),
        ("1.0.0", "1.0.0", false),
    ] {
        let is = is_incompatible(&parsed(old)?, &parsed(new)?);
        assert_eq!(is, expected, "{old} to {new}");
    }
    Ok(())
}

#[test]
fn every_native_language_has_a_library() {
    for language in LANGUAGES {
        assert!(!kinds(language).is_empty());
        assert!(kinds(language).iter().all(|it| !it.targets.is_empty()));
    }
}

/// Or a build with a bundle would take these from `PATH`, or fail after the rest is built.
#[test]
fn drivers_need_what_filters_and_checks_them() -> Tested {
    let needs = |language, target: &str, has_drivers| {
        let wanted = super::wanted(&[language], &[target.to_owned()])?;
        super::needs(&wanted, false, |_| Ok(has_drivers))
    };
    for (language, target, more) in [
        (Language::C, "linux-arm64", &["clang", "llvm-objcopy"][..]),
        (
            Language::Python,
            "linux-x64",
            &["clang", "llvm-objcopy", "llvm-readobj"],
        ),
        (Language::Kotlin, "android-arm64", &["llvm-objcopy"]),
        (Language::Python, "windows-x64", &[]),
    ] {
        let mut expected = needs(language, target, false)?;
        assert!(more.iter().all(|it| !expected.contains(it)), "{target}");
        expected.extend(more);
        expected.sort_unstable();
        assert_eq!(needs(language, target, true)?, expected, "{target}");
    }
    // Each DLL's exports are checked, whatever its language and with or without a driver.
    for language in LANGUAGES {
        for target in kinds(language).iter().flat_map(|it| it.targets) {
            let is_checked = needs(language, target, false)?.contains(&"llvm-readobj");
            let is_windows = target.starts_with("windows-");
            assert_eq!(
                is_checked,
                is_windows,
                "{} {target}",
                language_name(language)
            );
        }
    }
    // Xcode's links it.
    assert!(needs(Language::C, "mac-arm64", false)?.contains(&"ld64.lld"));
    assert!(!needs(Language::C, "mac-arm64", true)?.contains(&"ld64.lld"));
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let own = [
        "-c",
        "user.name=test",
        "-c",
        "user.email=test@example.com",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "tag.gpgsign=false",
    ];
    let output = Command::new("git")
        .args(own)
        .args(args)
        .current_dir(root)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

/// `slab` in a repository of its own, whose first commit exports a function that it has no more.
#[test]
fn a_break_is_of_the_last_release_and_not_of_the_last_commit() -> Tested {
    let slab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rattle/slab");
    let made = tempfile::tempdir()?;
    let root = made.path();
    let folder = root.join("rattle/slab");
    copy(&slab, &folder)?;
    let manifest = root.join("Cargo.toml");
    let api = folder.join("api.json");
    let now = fs::read_to_string(&api)?;
    let mut old: serde_json::Value = serde_json::from_str(&now)?;
    let functions = old["api"]["functions"]
        .as_array_mut()
        .ok_or("no functions")?;
    let mut one = functions.first().ok_or("no function")?.clone();
    one["path"] = serde_json::json!(["slab", "gone"]);
    functions.push(one);
    let versioned = |it: &str| {
        fs::write(
            &manifest,
            format!("[package]\nname = \"slab\"\nversion = \"{it}\"\n"),
        )
    };
    let checked = |version: &str, baseline: Option<&str>| {
        check_release(
            root,
            &folder,
            &manifest,
            version,
            "slab",
            baseline.map(Into::into),
            &[lock::Language::C],
            || Lock::read(&now).map_err(|it| anyhow::anyhow!(it)),
        )
    };

    git(root, &["init", "-q"])?;
    versioned("0.1.0")?;
    fs::write(&api, old.to_string())?;
    git(root, &["add", "-A"])?;
    git(root, &["commit", "-qm", "released"])?;
    let released = git(root, &["rev-parse", "HEAD"])?;
    fs::write(&api, &now)?;
    git(root, &["commit", "-qam", "break it"])?;
    // Which has the same `api.json` as the commit before.
    versioned("0.1.1")?;
    git(root, &["commit", "-qam", "bump it"])?;

    // No release, nothing to break.
    checked("0.1.1", None)?;
    let refused = checked("0.1.1", Some(&released))
        .err()
        .ok_or("it took a break")?;
    assert!(refused.to_string().contains("slab_gone"), "{refused}");
    checked("0.2.0", Some(&released))?;

    git(root, &["tag", "slab-ffi-v0.1.0", &released])?;
    assert!(checked("0.1.1", None).is_err());
    checked("0.2.0", None)?;
    // The higher version is the last release, whatever the order of the names.
    git(root, &["tag", "slab-ffi-v0.10.0", "HEAD"])?;
    git(root, &["tag", "slab-ffi-v0.9.0", &released])?;
    checked("0.10.1", None)?;

    // What nothing describes may be anything.
    git(root, &["rm", "-q", "--cached", "rattle/slab/api.json"])?;
    git(root, &["commit", "-qm", "without a lock"])?;
    git(root, &["tag", "slab-ffi-v0.11.0"])?;
    assert!(checked("0.11.1", None).is_err());
    checked("0.12.0", None)?;
    Ok(())
}

/// The web package has a gate of its own, by what the lock says of JavaScript there.
#[test]
fn a_break_of_the_web_package_alone_needs_an_incompatible_version() -> Tested {
    let slab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rattle/slab");
    let made = tempfile::tempdir()?;
    let root = made.path();
    let manifest = root.join("Cargo.toml");
    let now = fs::read_to_string(slab.join("api.json"))?;
    let mut old: serde_json::Value = serde_json::from_str(&now)?;
    let declares = &mut old["callers"]["web"]["declares"];
    declares["Api.slab.Cache.gone"] = "(): null".into();
    fs::write(
        &manifest,
        "[package]\nname = \"slab\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(root.join("api.json"), old.to_string())?;
    git(root, &["init", "-q"])?;
    git(root, &["add", "-A"])?;
    git(root, &["commit", "-qm", "released"])?;
    git(root, &["tag", "slab-ffi-v0.1.0"])?;
    let checked = |version: &str, language| {
        check_release(
            root,
            root,
            &manifest,
            version,
            "slab",
            None,
            &[language],
            || Lock::read(&now).map_err(|it| anyhow::anyhow!(it)),
        )
    };
    let refused = checked("0.1.1", lock::Language::Web).err();
    let refused = refused.ok_or("it took a break")?.to_string();
    assert!(
        refused.contains("web: `Api.slab.Cache.gone` is gone"),
        "{refused}"
    );
    checked("0.2.0", lock::Language::Web)?;
    // No other language had it.
    for language in lock::Language::ALL {
        if language != lock::Language::Web {
            checked("0.1.1", language)?;
        }
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for it in fs::read_dir(from)? {
        let it = it?;
        match it.path().is_dir() {
            true => copy(&it.path(), &to.join(it.file_name()))?,
            false => fs::copy(it.path(), to.join(it.file_name())).map(drop)?,
        }
    }
    Ok(())
}

use super::{Digest, Entries, Facts, Language, Pack, archive, check_commits, kotlin, native};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{Read, Write};

const COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn facts() -> Facts {
    Facts {
        cargo_name: "demo".into(),
        version: "1.0.0".into(),
        license: "MIT OR Apache-2.0".into(),
        repository: "https://example.com/owner/demo".into(),
    }
}

static EMPTY: std::collections::BTreeSet<Vec<String>> = std::collections::BTreeSet::new();
fn pack<'a>(root: &'a Path, facts: &'a Facts) -> Pack<'a> {
    pack_named(root, facts, "demo")
}

fn pack_named<'a>(root: &'a Path, facts: &'a Facts, name: &'a str) -> Pack<'a> {
    let all = [
        name.to_owned(),
        format!("{name}_c"),
        format!("{name}_py"),
        format!("{name}_node"),
    ];
    let glue = ["c", "py", "node"].map(|suffix| (format!("{name}_{suffix}"), suffix));
    Pack {
        may_panic: &EMPTY,
        root,
        name,
        facts,
        source_commit: COMMIT,
        rattle_commit: "12345678",
        maven_group: "ai.kixel",
        kotlin: None,
        mir: super::MirInputs {
            all: all.into_iter().map(|name| (name, "mir".into())).collect(),
            glue: glue.into_iter().collect(),
        },
        axioms: [
            (format!("{name}_c"), vec!["raw::open".into()]),
            (format!("{name}_py"), vec!["raw::other".into()]),
        ]
        .into_iter()
        .collect(),
    }
}

#[test]
fn an_attestation_names_the_axioms_of_its_own_language() {
    let facts = facts();
    let info = pack(Path::new(""), &facts).metadata(Some(Language::C));
    assert_eq!(info["axioms"], json!({"demo_c": ["raw::open"]}));
    let text = "head\n\naxiom raw::open, of the symbol `open`\n    // Why: it is.\n";
    assert_eq!(super::axiom_paths(text), ["raw::open"]);
}

fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Tested {
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, bytes)?;
    Ok(())
}

fn library(root: &Path, folder: &str, file: &str, glue: &str) -> Tested {
    let dir = root.join("libraries").join(folder);
    let path = dir.join(file);
    fs::create_dir_all(path.parent().unwrap())?;
    let symbol = if glue.ends_with("_py") && folder.ends_with("abi3t") {
        "PyModExport__native"
    } else if glue.ends_with("_py") {
        "PyInit__native"
    } else if glue.ends_with("_node") {
        "napi_register_module_v1"
    } else {
        glue
    };
    let source = format!("void {symbol}(void) {{}}\n");
    let target = NativeTarget::named(file.split_once('/').unwrap().0)?;
    let mut child = mir2llvm::tools::plain_clang(target)
        .args([
            "-fuse-ld=lld",
            "-nostdlib",
            "-shared",
            "-fPIC",
            "-x",
            "c",
            "-",
            "-o",
        ])
        .arg(&path)
        .stdin(std::process::Stdio::piped())
        .spawn()?;
    child.stdin.take().unwrap().write_all(source.as_bytes())?;
    let status = child.wait()?;
    assert!(status.success(), "clang failed to build {}", path.display());
    let bytes = fs::read(&path)?;
    let said = json!({"source_commit": COMMIT, "crate": glue, "mir": "mir", "files": {file: Digest::of(&bytes)}});
    write(&dir.join("snek-ffi.json"), said.to_string())
}

fn untar(path: &Path) -> anyhow::Result<Entries> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(File::open(path)?));
    let mut files = Entries::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        assert_eq!(entry.header().mode()?, 0o644);
        let mut bytes = vec![];
        entry.read_to_end(&mut bytes)?;
        files.insert(entry.path()?.to_string_lossy().into_owned(), bytes);
    }
    Ok(files)
}

fn unzip(path: &Path) -> anyhow::Result<Entries> {
    let mut zip = zip::ZipArchive::new(File::open(path)?)?;
    let mut files = Entries::new();
    for index in 0..zip.len() {
        let mut file = zip.by_index(index)?;
        assert_eq!(file.unix_mode().unwrap() & 0o777, 0o644);
        let mut bytes = vec![];
        file.read_to_end(&mut bytes)?;
        files.insert(file.name()?.into_owned(), bytes);
    }
    Ok(files)
}

#[test]
fn archives_are_reproducible_and_refuse_timestamps() -> Tested {
    let dir = tempfile::tempdir()?;
    let a = dir.path().join("one");
    let b = dir.path().join("two");
    let files: Entries = [("b".into(), vec![2]), ("a".into(), vec![1])].into();
    for make in [archive::tar, archive::zip] {
        make(&a, &files)?;
        make(&b, &files)?;
        assert_eq!(fs::read(&a)?, fs::read(&b)?);
    }
    let gzip = flate2::write::GzEncoder::new(File::create(&a)?, flate2::Compression::default());
    let mut tar = tar::Builder::new(gzip);
    let mut header = tar::Header::new_gnu();
    header.set_mtime(1);
    header.set_size(1);
    tar.append_data(&mut header, "file", &b"x"[..])?;
    tar.into_inner()?.finish()?;
    assert!(
        archive::verify_tar(&a)
            .unwrap_err()
            .to_string()
            .contains("timestamp")
    );

    let mut zip = zip::ZipWriter::new(File::create(&b)?);
    let options = zip::write::SimpleFileOptions::default()
        .last_modified_time(zip::DateTime::from_date_and_time(1980, 1, 1, 0, 0, 2)?);
    zip.start_file("file", options)?;
    zip.write_all(b"x")?;
    zip.finish()?;
    assert!(
        archive::verify_zip(&b)
            .unwrap_err()
            .to_string()
            .contains("timestamp")
    );
    Ok(())
}

#[test]
fn required_symbols_are_definitions() -> Tested {
    let headers = [("demo.h".into(), b"/* demo_fake() */\n// demo_comment()\n#define demo_macro()\nstatic void demo_local();\nvoid demo_required(void);\n".to_vec())].into();
    let required = native::symbols(&headers)?;
    for (listing, present) in [
        ("another\n", false),
        ("_demo_required\n", true),
        ("__demo_required\n", false),
    ] {
        let result = native::check_exports(
            NativeTarget::IosArm64,
            Path::new("libdemo_c.a"),
            &required,
            |command| {
                assert!(command.get_args().any(|arg| arg == "--defined-only"));
                Ok(listing.into())
            },
        );
        if present {
            result?;
        } else {
            assert!(
                result
                    .unwrap_err()
                    .to_string()
                    .contains("missing exported symbol demo_required")
            );
        }
    }
    Ok(())
}

#[test]
fn foreign_entry_symbols_are_checked_by_language() -> Tested {
    use NativeTarget::{LinuxX64, MacArm64, WindowsX64};
    for (target, path, symbol) in [
        (LinuxX64, "native.so", "PyInit__native"),
        (WindowsX64, "native.pyd", "PyModExport__native"),
        (
            WindowsX64,
            "demo_kt.dll",
            "Java_org_kixel_rattle_demo_Native_contract",
        ),
        (MacArm64, "native.node", "napi_register_module_v1"),
    ] {
        let required = std::collections::BTreeSet::from([symbol.to_owned()]);
        let prefix = if target.is_windows() {
            "Name: "
        } else if target.is_apple() {
            "_"
        } else {
            ""
        };
        for (extra, pass) in [("", true), ("_", false)] {
            let result = native::check_exports(target, Path::new(path), &required, |command| {
                let has = |arg: &str| command.get_args().any(|it| it == arg);
                assert_eq!(has("--dynamic"), target == LinuxX64);
                assert_eq!(has("--coff-exports"), target.is_windows());
                Ok(format!("{prefix}{extra}{symbol}\n"))
            });
            assert_eq!(result.is_ok(), pass, "{path} {extra}{symbol}");
        }
    }
    Ok(())
}

#[test]
fn pkgconfig_is_written_only_for_packed_targets_and_uses_windows_flags() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let facts = facts();
    let pack = pack(root, &facts);
    write(&pack.bindings("include/demo.h"), "void demo_value(void);\n")?;

    let native = Entries::from([
        ("linux-x64/libdemo_c.a".into(), b"linux".to_vec()),
        ("linux-x64/native-libs".into(), b"-lssl".to_vec()),
        ("windows-x64/demo_c.lib".into(), b"windows".to_vec()),
        (
            "windows-x64/native-libs".into(),
            b"kernel32.lib /defaultlib:msvcrt".to_vec(),
        ),
    ]);
    let archive = pack.c_archive(Language::C, &native)?;
    let files = untar(&root.join(archive))?;
    assert!(files.contains_key("pkgconfig/linux-x64/demo.pc"));
    assert!(files.contains_key("pkgconfig/windows-x64/demo.pc"));
    let windows = std::str::from_utf8(&files["pkgconfig/windows-x64/demo.pc"])?;
    assert!(windows.contains("kernel32.lib") && windows.contains("msvcrt.lib"));
    assert!(!windows.contains("-lkernel32") && !windows.contains("-lmsvcrt"));
    assert!(!files.keys().any(|it| it.contains("mac-arm64/demo.pc")));
    write(&pack.bindings("go/demo/demo.go"), "package demo\n")?;
    let files = untar(&root.join(pack.go(&native)?))?;
    let go = std::str::from_utf8(&files["go/demo/snek_ffi_release.go"])?;
    assert!(go.contains("windows-x64/libdemo_c.a -lkernel32 -lmsvcrt"));
    Ok(())
}

#[test]
fn refuses_stale_libraries_before_writing_even_the_first_wheel() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let facts = facts();
    let pack = pack(root, &facts);
    let file = "linux-x64/libdemo_py.so";
    for folder in ["python/abi3", "python/abi3t"] {
        library(root, folder, file, "demo_py")?;
    }
    let check = || native::Libraries::verify(&pack, &[Language::Python]).map(drop);
    check()?;
    let abi = root.join("libraries/python/abi3t");
    let extra = abi.join("linux-x64/unattested.so");
    fs::write(&extra, "unattested")?;
    assert!(
        check()
            .unwrap_err()
            .to_string()
            .contains("differ from the build record")
    );
    fs::remove_file(extra)?;
    let record = abi.join("snek-ffi.json");
    let good: Value = serde_json::from_slice(&fs::read(&record)?)?;
    for (key, error) in [
        ("source_commit", "came from source commit"),
        ("mir", "came from other MIR"),
        ("crate", "came from other MIR"),
    ] {
        let mut bad = good.clone();
        bad[key] = json!("other");
        fs::write(&record, bad.to_string())?;
        assert!(check().unwrap_err().to_string().contains(error));
    }
    fs::write(&record, good.to_string())?;
    fs::write(abi.join(file), "an older one")?;
    assert!(
        pack.write(&[Language::Python])
            .unwrap_err()
            .to_string()
            .contains("isn't the one that was built")
    );
    assert!(!root.read_dir()?.any(|it| {
        it.unwrap()
            .path()
            .extension()
            .is_some_and(|ext| ext == "whl")
    }));
    fs::remove_file(&record)?;
    assert!(
        check()
            .unwrap_err()
            .to_string()
            .contains("has no snek-ffi.json")
    );
    Ok(())
}

#[test]
fn wheel_and_sdist_agree() -> Tested {
    super::python::check_version("1.0.0")?;
    assert!(super::python::check_version("2.0.0-rc.1").is_err());
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let facts = facts();
    let pack = pack(root, &facts);
    write(
        &pack.bindings("python/demo/__init__.py"),
        "from ._native import value\n",
    )?;
    for folder in ["python/abi3", "python/abi3t"] {
        library(root, folder, "mac-arm64/libdemo_py.dylib", "demo_py")?;
    }
    pack.write(&[Language::Python])?;
    let source = untar(&root.join("demo-1.0.0.tar.gz"))?;
    for (tag, abi) in [("cp311", "abi3"), ("cp315", "abi3t")] {
        let wheel = unzip(&root.join(format!("demo-1.0.0-{tag}-{abi}-macosx_13_0_arm64.whl")))?;
        assert!(wheel.contains_key(&format!("demo/_native.{abi}.so")));
        assert!(!wheel.contains_key(&format!("demo/_native.{abi}.dylib")));
        let metadata = &wheel["demo-1.0.0.dist-info/METADATA"];
        assert_eq!(metadata, &source["demo-1.0.0/PKG-INFO"]);
        for line in [
            "Name: demo",
            "Version: 1.0.0",
            "License-Expression: MIT OR Apache-2.0",
        ] {
            assert!(std::str::from_utf8(metadata)?.lines().any(|it| it == line));
        }
        let record = std::str::from_utf8(&wheel["demo-1.0.0.dist-info/RECORD"])?;
        assert!(
            record.contains("demo/py.typed,sha256=47DEQpj8HBSa-_TImW-5JCeuQeRkm5NMpJWZG3hSuFU,0\n")
        );
        assert!(record.ends_with("demo-1.0.0.dist-info/RECORD,,\n"));
        let info: Value = serde_json::from_slice(&wheel["demo-1.0.0.dist-info/snek-ffi.json"])?;
        assert_eq!(info["targets"], json!(["mac-arm64"]));
        assert_eq!(info["files"]["demo/py.typed"], json!(Digest::of(b"")));
    }
    Ok(())
}

#[test]
fn wheel_filenames_normalize_distribution_hyphens() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let facts = facts();
    let pack = pack_named(root, &facts, "demo-widget");
    write(
        &pack.bindings("python/demo_widget/__init__.py"),
        "from ._native import value\n",
    )?;
    for folder in ["python/abi3", "python/abi3t"] {
        library(
            root,
            folder,
            "mac-arm64/libdemo-widget_py.dylib",
            "demo-widget_py",
        )?;
    }
    let artifacts = pack.write(&[Language::Python])?["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|it| it.as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert!(
        artifacts
            .iter()
            .any(|it| it.starts_with("demo_widget-1.0.0-cp311-"))
    );
    assert!(
        artifacts
            .iter()
            .any(|it| it.starts_with("demo_widget-1.0.0-cp315-"))
    );
    assert!(
        artifacts
            .iter()
            .filter(|it| it.ends_with(".whl"))
            .all(|it| !it.starts_with("demo-widget-"))
    );
    assert!(artifacts.iter().any(|it| it == "demo_widget-1.0.0.tar.gz"));
    let source = untar(&root.join("demo_widget-1.0.0.tar.gz"))?;
    assert!(source.contains_key("demo_widget-1.0.0/demo_widget/__init__.py"));
    Ok(())
}

#[test]
fn generated_setup_guards_free_threaded_python_versions() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let setup = root.join("setup.py");
    let setup_source = include_str!("setup.py.in")
        .replace("@NAME@", "demo")
        .replace("@VERSION@", "1.0.0");
    fs::write(&setup, setup_source)?;
    let harness = r#"
import pathlib
import platform
import shutil
import sys
import sysconfig
import types

sys.version_info = (int(sys.argv[2]), int(sys.argv[3]), 0)
sys._is_gil_enabled = lambda: sys.argv[4] == 'true'
sys.platform = sys.argv[5]
platform.machine = lambda: sys.argv[6]
sysconfig.get_platform = lambda: sys.argv[7]
sys.maxsize = 2 ** (int(sys.argv[8]) - 1) - 1
root = pathlib.Path(sys.argv[1]).parent
for abi in ('abi3', 'abi3t'):
    for target in ('linux-x64', 'windows-x64', 'windows-arm64'):
        library = root / 'lib' / abi / target
        library.mkdir(parents=True, exist_ok=True)
        (library / 'native.so').write_bytes(f'{abi}/{target}'.encode())

setuptools = types.ModuleType('setuptools')
setuptools.Distribution = type('Distribution', (), {})
setuptools.find_packages = lambda: []
setuptools.setup = lambda **kwargs: None
sys.modules['setuptools'] = setuptools
exec(compile(pathlib.Path(sys.argv[1]).read_text(), sys.argv[1], 'exec'), {'__file__': sys.argv[1]})
"#;
    let run_on = |major: u32,
                  minor: u32,
                  gil_enabled: bool,
                  platform: &str,
                  machine: &str,
                  python_platform: &str,
                  bits: u32|
     -> std::io::Result<_> {
        Command::new("python3")
            .arg("-c")
            .arg(harness)
            .arg(&setup)
            .arg(major.to_string())
            .arg(minor.to_string())
            .arg(gil_enabled.to_string())
            .arg(platform)
            .arg(machine)
            .arg(python_platform)
            .arg(bits.to_string())
            .output()
    };
    let run = |major, minor, gil_enabled, platform, machine| {
        run_on(major, minor, gil_enabled, platform, machine, "", 64)
    };

    for minor in [13, 14] {
        let output = run(3, minor, false, "linux", "x86_64")?;
        assert!(
            !output.status.success(),
            "Python 3.{minor} accepted free-threaded setup"
        );
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("free-threaded CPython requires >= 3.15 (abi3t / PEP 803)")
                && error.contains(&format!("detected Python 3.{minor}")),
            "{error}"
        );
        assert!(!root.join("demo").exists(), "Python 3.{minor} copied abi3t");
    }

    for (minor, gil_enabled, abi) in [(15, false, "abi3t"), (11, true, "abi3")] {
        let output = run(3, minor, gil_enabled, "linux", "x86_64")?;
        assert!(
            output.status.success(),
            "Python 3.{minor} setup failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(root.join("demo/_native.so"))?,
            format!("{abi}/linux-x64")
        );
        fs::remove_dir_all(root.join("demo"))?;
    }
    // An x64 interpreter that ARM64 Windows emulates still loads only x64 libraries.
    for (machine, python_platform, target) in [
        ("AMD64", "win-amd64", "windows-x64"),
        ("ARM64", "win-amd64", "windows-x64"),
        ("ARM64", "win-arm64", "windows-arm64"),
    ] {
        let output = run_on(3, 11, true, "win32", machine, python_platform, 64)?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(root.join("demo/_native.pyd"))?,
            format!("abi3/{target}")
        );
        fs::remove_dir_all(root.join("demo"))?;
    }
    for (platform, machine, python_platform) in [
        ("win32", "AMD64", "win32"),
        ("linux", "x86_64", "linux-x86_64"),
        ("linux", "aarch64", "linux-aarch64"),
    ] {
        let output = run_on(3, 11, true, platform, machine, python_platform, 32)?;
        assert!(!output.status.success(), "{platform} took 32-bit Python");
        assert!(String::from_utf8_lossy(&output.stderr).contains("32-bit Python"));
        assert!(!root.join("demo").exists(), "{platform} copied a library");
    }
    for (platform, machine, error) in [
        ("freebsd", "x86_64", "unsupported operating system"),
        ("linux", "ppc64le", "unsupported architecture"),
    ] {
        let output = run(3, 11, true, platform, machine)?;
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(error));
    }
    Ok(())
}

#[test]
fn npm_packages_have_one_root_and_distinct_names() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let facts = facts();
    let pack = pack(root, &facts);
    let source = include_str!("../../../../snek-ffi/src/native/node.mjs").replace("NAME", "demo");
    for kind in ["web", "node"] {
        write(&pack.bindings(&format!("{kind}/index.mjs")), &source)?;
        write(
            &pack.bindings(&format!("{kind}/index.d.ts")),
            "export {};\n",
        )?;
    }
    library(root, "node", "linux-x64/demo.node", "demo_node")?;
    let metadata = pack.write(&[Language::Node, Language::Web])?;
    assert_eq!(
        metadata["artifacts"],
        json!(["demo-1.0.0.tgz", "demo-web-1.0.0.tgz"])
    );
    for name in ["demo", "demo-web"] {
        let entries = untar(&root.join(format!("{name}-1.0.0.tgz")))?;
        assert!(entries.keys().all(|it| it.starts_with("package/")));
        let package: Value = serde_json::from_slice(&entries["package/package.json"])?;
        assert_eq!(package["name"], name);
        assert_eq!(package["license"], facts.license);
        assert_eq!(
            package["repository"],
            json!({"type": "git", "url":"git+https://example.com/owner/demo.git"})
        );
        if name == "demo" {
            assert!(entries.contains_key("package/libs/linux-x64/demo.node"));
            assert!(
                std::str::from_utf8(&entries["package/index.mjs"])?
                    .contains("get(`./libs/${target}/demo.node`)")
            );
        }
    }
    write(&pack.bindings("node/index.mjs"), "export {};\n")?;
    assert!(
        pack.write(&[Language::Node])
            .unwrap_err()
            .to_string()
            .contains("doesn't load its addon")
    );
    Ok(())
}

#[test]
fn package_attests_only_its_own_glue() {
    let facts = facts();
    let pack = pack(Path::new("."), &facts);
    for (language, wanted) in [
        (Language::Go, vec!["demo", "demo_c"]),
        (Language::Python, vec!["demo", "demo_py"]),
        (Language::Web, vec!["demo"]),
    ] {
        let info = pack.metadata(Some(language));
        assert_eq!(
            info["mir"].as_object().unwrap().keys().collect::<Vec<_>>(),
            wanted
        );
    }
}

#[test]
fn cargo_metadata_uses_the_workspace_and_refuses_missing_fields() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let workspace = root.join("Cargo.toml");
    let manifest = root.join("demo/Cargo.toml");
    write(
        &manifest,
        "[package]\nname = 'demo'\nversion = '1.0.0'\nlicense.workspace = true\n",
    )?;
    let read = || Facts::read(&manifest, root);
    write(
        &workspace,
        "[workspace.package]\nlicense = 'MIT'\nrepository = 'https://example.com/owner/demo'\n",
    )?;
    let got = read()?;
    assert_eq!(got.license, "MIT");
    assert_eq!(got.repository, facts().repository);
    for (fields, error) in [
        ("license = 'MIT'", "has a repository"),
        (
            "repository = 'https://example.com/owner/demo'",
            "has a license",
        ),
        (
            "license = 'MIT'\nrepository = 'https://example.com/owner'",
            "https://HOST/OWNER/NAME",
        ),
    ] {
        write(&workspace, format!("[workspace.package]\n{fields}\n"))?;
        assert!(read().err().unwrap().to_string().contains(error));
    }
    assert!(check_commits(COMMIT, "12345678").is_ok());
    assert!(check_commits("abc", "12345678").is_err());
    assert!(check_commits(COMMIT, "A2345678").is_err());
    Ok(())
}

#[test]
fn maven_coordinates_and_central_metadata() -> Tested {
    let release = toml::from_str("[ffi.demo]\nmaven_group = 'dev.moq'")?;
    assert_eq!(kotlin::group(None, None, "demo")?, "ai.kixel");
    assert_eq!(
        kotlin::group(Some("com.example"), Some(&release), "demo")?,
        "com.example"
    );
    assert!(kotlin::group(Some("../bad"), None, "demo").is_err());
    let facts = facts();
    let mut pack = pack(Path::new("."), &facts);
    pack.maven_group = kotlin::group(None, Some(&release), "demo")?;
    let pom = pack.pom("2.5.0", Some("1.8.0"))?;
    let doc = roxmltree::Document::parse(&pom)?;
    let root = doc.root_element();
    assert_eq!(
        root.tag_name().namespace(),
        Some("http://maven.apache.org/POM/4.0.0")
    );
    let get = |path: &str| {
        let mut nodes = vec![root];
        for part in path.split('/') {
            nodes = nodes
                .iter()
                .flat_map(|n| n.children())
                .filter(|n| n.has_tag_name(part))
                .collect();
        }
        nodes
            .into_iter()
            .filter_map(|n| n.text())
            .collect::<Vec<_>>()
    };
    assert_eq!(get("groupId"), ["dev.moq"]);
    assert_eq!(get("licenses/license/name"), ["MIT", "Apache-2.0"]);
    assert_eq!(
        get("licenses/license/url")[1],
        "https://spdx.org/licenses/Apache-2.0.html"
    );
    assert_eq!(get("scm/url"), [facts.repository.as_str()]);
    assert_eq!(
        get("developers/developer/organizationUrl"),
        ["https://example.com/owner"]
    );
    assert_eq!(get("dependencies/dependency/version"), ["2.5.0", "1.8.0"]);
    for path in ["name", "description", "url", "scm/connection"] {
        assert!(!get(path)[0].is_empty(), "{path}");
    }
    Ok(())
}

/// Stands in for `kotlinc`, which the ordinary shell doesn't have: it logs its arguments and gives one class.
#[cfg(unix)]
fn kotlin_tools(
    folder: &Path,
    bindings: &Path,
    coroutines: Option<&Path>,
) -> anyhow::Result<kotlin::Tools> {
    let entry = |name: &str, text: &str| Entries::from([(name.into(), text.into())]);
    fs::create_dir_all(folder.join("bin"))?;
    fs::create_dir_all(folder.join("lib"))?;
    archive::zip(
        &folder.join("lib/kotlin-stdlib.jar"),
        &entry("META-INF/MANIFEST.MF", "Implementation-Version: 2.5.0\n"),
    )?;
    archive::zip(&folder.join("class.jar"), &entry("Demo.class", "class"))?;
    let compiler = folder.join("bin/kotlinc");
    let script = "\
root=${0%/bin/kotlinc}
echo \"$@\" >>\"$root/log\"
while [ \"$1\" != -d ]; do shift; done
cp \"$root/class.jar\" \"$2\"
";
    crate::stub::install(&compiler, script)?;
    kotlin::Tools::installed(compiler, bindings, |it| {
        (it == "COROUTINES").then_some(coroutines?.into())
    })
}

#[cfg(unix)]
#[test]
fn kotlin_needs_coroutines_only_to_suspend_and_leaves_no_jar() -> Tested {
    let dir = tempfile::tempdir()?;
    let root = &dir.path().join("packed");
    let bindings = &root.join("bindings");
    write(&bindings.join("compileOnly/FastNative.kt"), "")?;
    write(&bindings.join("kotlin/Bindings.kt"), "")?;
    let native = Entries::from([
        ("linux-x64/libdemo_kt.so".into(), b"linux".to_vec()),
        ("android-arm64/libdemo_kt.so".into(), b"android".to_vec()),
    ]);
    let facts = facts();
    let mut pack = pack(root, &facts);
    let installed = dir.path().join("kotlin");
    let log = installed.join("log");
    let pom = |files: &Entries| {
        String::from_utf8_lossy(&files["META-INF/maven/ai.kixel/demo/pom.xml"]).into_owned()
    };

    // Neither the environment nor the installation has the coroutines.
    pack.kotlin = Some(kotlin_tools(&installed, bindings, None)?);
    let artifacts = pack.kotlin(&native)?;
    assert_eq!(
        artifacts,
        ["demo-1.0.0-android.aar", "demo-1.0.0-maven.jar"]
    );
    let aar = unzip(&root.join(&artifacts[0]))?;
    assert!(aar.contains_key("classes.jar") && aar.contains_key("jni/arm64-v8a/libdemo_kt.so"));
    let manifest = String::from_utf8_lossy(&aar["AndroidManifest.xml"]);
    assert!(manifest.contains("package=\"org.kixel.rattle.demo\""));
    assert!(manifest.contains("minSdkVersion=\"24\""));
    assert!(!pom(&unzip(&root.join(&artifacts[1]))?).contains("coroutines"));
    assert!(!fs::read_to_string(&log)?.contains("coroutines"));
    let mut left: Vec<_> = root
        .read_dir()?
        .map(|it| it.map(|it| it.file_name()))
        .collect::<Result<_, _>>()?;
    left.sort();
    assert_eq!(left, ["bindings", &*artifacts[0], &*artifacts[1]]);

    // A driver is linked for a newer system.
    let mut driven = native.clone();
    driven.insert("android-arm64/native-libs".into(), b"-llog".to_vec());
    let aar = unzip(&root.join(&pack.kotlin(&driven)?[0]))?;
    let manifest = String::from_utf8_lossy(&aar["AndroidManifest.xml"]);
    assert!(manifest.contains("minSdkVersion=\"26\""));

    // Readers have it, and so do async functions. Either is enough.
    let suspends = |readers: bool| {
        let path = bindings.join("kotlin/Readers.kt");
        let own = if readers {
            write(&path, "")?;
            "package demo\n"
        } else {
            fs::remove_file(&path)?;
            "package demo\n\nimport kotlinx.coroutines.CoroutineScope\n"
        };
        write(&bindings.join("kotlin/Bindings.kt"), own)
    };
    for readers in [true, false] {
        suspends(readers)?;
        let error = kotlin_tools(&installed, bindings, None).err().unwrap();
        assert!(error.to_string().contains("set COROUTINES"), "{error}");
    }
    let jar = dir.path().join("coroutines.jar");
    let version = "META-INF/kotlinx_coroutines_core.version";
    archive::zip(&jar, &Entries::from([(version.into(), b"1.8.0".to_vec())]))?;
    pack.kotlin = Some(kotlin_tools(&installed, bindings, Some(&jar))?);
    let artifacts = pack.kotlin(&native)?;
    assert!(pom(&unzip(&root.join(&artifacts[1]))?).contains("<version>1.8.0</version>"));
    assert!(fs::read_to_string(&log)?.contains("coroutines.jar"));

    // Run real `Tools::discover` in a child process whose PATH holds only the stub `kotlinc`
    // (no `javac` or `jar` anywhere on PATH, so any restored probe would fail even on a JDK host).
    let only_kotlinc = installed.join("bin");
    assert!(!only_kotlinc.join("javac").exists() && !only_kotlinc.join("jar").exists());
    let run_discover = |path: &std::ffi::OsStr| -> std::io::Result<std::process::Output> {
        Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "--nocapture",
                "ffi::pack::test::kotlin_discover_in_isolated_path",
            ])
            .env("PATH", path)
            .env("SNEK_TEST_KOTLIN_BINDINGS", bindings)
            .env("KOTLIN_STDLIB", installed.join("lib/kotlin-stdlib.jar"))
            .env("COROUTINES", &jar)
            .output()
    };
    let ok = run_discover(only_kotlinc.as_os_str())?;
    assert!(
        ok.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );
    let missing = run_discover(std::ffi::OsStr::new(""))?;
    assert!(
        !missing.status.success(),
        "empty PATH unexpectedly succeeded"
    );
    let stderr = String::from_utf8_lossy(&missing.stderr);
    let stdout = String::from_utf8_lossy(&missing.stdout);
    assert!(
        stderr.contains("cannot find kotlinc on PATH")
            || stdout.contains("cannot find kotlinc on PATH"),
        "{stdout}\n{stderr}"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn kotlin_discover_in_isolated_path() -> Tested {
    let Some(bindings) = std::env::var_os("SNEK_TEST_KOTLIN_BINDINGS") else {
        return Ok(());
    };
    kotlin::Tools::discover(Path::new(&bindings))?;
    Ok(())
}

#[test]
fn xcframework_describes_the_slices_it_contains() -> Tested {
    let dir = tempfile::tempdir()?;
    let facts = facts();
    let pack = pack(dir.path(), &facts);
    for path in ["demo.h", "demo.hpp", "snek/std.h"] {
        write(&pack.bindings("include").join(path), path)?;
    }
    let targets = ["ios-arm64", "ios-simulator-arm64", "mac-arm64", "mac-x64"];
    let native = targets
        .map(|target| (format!("{target}/libdemo_c.a"), target.as_bytes().to_vec()))
        .into();
    let (entries, built) = pack.xcframework(&native)?;
    assert_eq!(built, targets);
    let xml = std::str::from_utf8(&entries["demo.xcframework/Info.plist"])?;
    let doc = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )?;
    let slices = doc.descendants().find(|n| n.has_tag_name("array")).unwrap();
    let slices: Vec<_> = slices
        .children()
        .filter(|n| n.has_tag_name("dict"))
        .collect();
    assert_eq!(slices.len(), 3);
    for slice in slices {
        let get = |field: &str| {
            slice
                .children()
                .find(|n| n.has_tag_name("key") && n.text() == Some(field))
                .unwrap()
                .next_sibling_element()
                .unwrap()
                .text()
                .unwrap()
        };
        let folder = format!("demo.xcframework/{}", get("LibraryIdentifier"));
        assert!(entries.contains_key(&format!("{folder}/{}", get("LibraryPath"))));
        let headers = format!("{folder}/{}/C_demo", get("HeadersPath"));
        assert!(
            std::str::from_utf8(&entries[&format!("{headers}/module.modulemap")])?
                .contains("header \"demo.h\"")
        );
        assert!(entries.contains_key(&format!("{headers}/demo.h")));
        assert!(entries.contains_key(&format!("{headers}/snek/std.h")));
        assert!(!entries.contains_key(&format!("{headers}/demo.hpp")));
    }
    let both = &entries["demo.xcframework/macos-arm64_x86_64/libdemo.a"];
    let field = |at| u32::from_be_bytes(both[at..at + 4].try_into().unwrap()) as usize;
    for (i, target) in ["mac-arm64", "mac-x64"].iter().enumerate() {
        let at = field(16 + 20 * i);
        let size = field(20 + 20 * i);
        assert_eq!(&both[at..at + size], target.as_bytes());
    }
    Ok(())
}

#[test]
fn static_sdk_dependencies_are_ordered_names() -> Tested {
    let mut files = Entries::new();
    let key = "mac-arm64/native-libs".to_owned();
    files.insert(
        key.clone(),
        b"-lSystem -framework Security -liconv".to_vec(),
    );
    let libs = native::dependencies(&files, "mac-arm64")?;
    assert_eq!(
        libs.iter().map(|it| it.name).collect::<Vec<_>>(),
        ["System", "Security", "iconv"]
    );
    assert!(libs[1].framework);
    files.insert("windows-x64/native-libs".into(), b"kernel32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib synchronization.lib /defaultlib:msvcrt".to_vec());
    let windows = native::dependencies(&files, "windows-x64")?;
    assert_eq!(windows.last().unwrap().name, "msvcrt");
    assert!(windows.iter().any(|it| it.name == "synchronization"));
    for invalid in ["-framework", "-L/tmp", "-l../path", "-lSystem;message"] {
        files.insert(key.clone(), invalid.as_bytes().to_vec());
        assert!(native::dependencies(&files, "mac-arm64").is_err());
    }
    Ok(())
}

#[test]
fn wheels_require_the_glibc_versions_they_import() -> Tested {
    let old = "manylinux_2_28_aarch64";
    assert_eq!(super::python::linux_tag(old, "")?, old);
    let read = "Name: GLIBC_2.2.5\n    Name: GLIBC_2.34\nName: GLIBC_2.17\n";
    assert_eq!(
        super::python::linux_tag(old, read)?,
        "manylinux_2_34_aarch64"
    );
    assert!(super::python::linux_tag(old, "Name: GLIBC_PRIVATE").is_err());
    Ok(())
}

#[test]
fn size_flag_is_web_only_and_forwards_to_snek_js() -> Tested {
    super::check_size(false, &LANGUAGES)?;
    super::check_size(false, &[Language::Web])?;
    super::check_size(true, &[Language::Web])?;

    for (languages, expected) in [
        (&[Language::C][..], "not c"),
        (&[Language::C, Language::Web][..], "not c"),
        (&[Language::Python, Language::Node][..], "not python, node"),
        (
            &LANGUAGES[..],
            "not python, swift, kotlin, c, cpp, go, node",
        ),
    ] {
        let error = super::check_size(true, languages)
            .expect_err("non-web language with --size")
            .to_string();
        assert!(
            error.contains("--size is only supported for --lang web"),
            "{error}"
        );
        assert!(error.contains(expected), "{error}");
    }

    let crates = vec!["slab".to_owned()];
    let out = Path::new("/tmp/web");
    assert_eq!(
        super::web_js_args(&crates, out, false),
        ["js", "slab", "--out", "/tmp/web"]
    );
    assert_eq!(
        super::web_js_args(&crates, out, true),
        ["js", "slab", "--size", "--out", "/tmp/web"]
    );
    Ok(())
}
