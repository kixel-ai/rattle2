use crate::mir::{Kind, Mirs};
use crate::store::Limits;
use anyhow::Result;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[path = "../../build/translator.rs"]
mod translator;

/// `build.rs` has no `snek`, so both sides know where the MIR is.
#[test]
fn a_build_reads_what_snek_keeps() {
    let mirs = Mirs::new(&crate::caches().unwrap().join("snek"), Kind::Mir);
    let digest = snek::Digest::of(b"");
    let theirs = mir2rs::store().unwrap().join(format!("{digest}.rpkg.zst"));
    assert_eq!(mirs.path(digest), theirs);
}

#[test]
fn concurrent_writers_replace_the_whole_output() {
    let folder = tempfile::tempdir().unwrap();
    let out = folder.path().join("generated");
    let start = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        for text in ["a", "b", "c", "d"] {
            let (out, start) = (&out, &start);
            scope.spawn(move || {
                let files = ["lib.rs", "mir.rs"]
                    .map(|name| (name.into(), text.into()))
                    .to_vec();
                start.wait();
                super::write_output(out, &files).unwrap();
            });
        }
    });
    assert_eq!(
        fs::read(out.join("lib.rs")).unwrap(),
        fs::read(out.join("mir.rs")).unwrap()
    );
}

/// An edit to the translator makes no proof stale, since nothing that proves has any of it.
#[test]
fn only_this_module_uses_the_translator() {
    let folder = crate::repo::Repo::find().unwrap().root.join("snek/src");
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|it| it.unwrap().path())
        .collect();
    files.retain(|it| it.extension().is_some_and(|it| it == "rs"));
    let uses = |it: &std::path::PathBuf| std::fs::read_to_string(it).unwrap().contains("mir2rs::");
    files.retain(uses);
    let names: Vec<_> = files
        .iter()
        .filter_map(|it| it.file_name()?.to_str())
        .collect();
    assert_eq!(names, ["rs.rs"]);
}

fn digest(root: &Path) -> String {
    translator::digest(root).unwrap().0
}

/// What an edit of the rest of `snek` leaves as it is, or each would write every crate's Rust again.
#[test]
fn the_digest_is_of_the_translator_alone() {
    let own: snek::Digest = super::TRANSLATOR.parse().unwrap();
    let root = crate::repo::Repo::find().unwrap().root;
    assert_eq!(own.to_string(), digest(&root), "build.rs ran too early");

    let folder = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let path = folder.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    translator::digest(folder.path()).expect_err("there is no translator");
    for name in ["mir2rs", "rattle-ir", "rattle-lower", "snek-manifest"] {
        write(&format!("{name}/Cargo.toml"), "");
        write(&format!("{name}/src/lib.rs"), "mod deep;");
        write(&format!("{name}/src/deep/mod.rs"), "");
    }
    let mut before = digest(folder.path());
    assert_eq!(before.len(), 64);
    for path in ["snek/src/main.rs", "snek/Cargo.toml", "mir2rs/tests/all.rs"] {
        write(path, "new");
        assert_eq!(digest(folder.path()), before, "{path}");
    }
    write("mir2rs-rt/src/lib.rs", "new");
    write("mir2rs-rt/Cargo.toml", "new");
    for path in [
        "mir2rs/Cargo.toml",
        "mir2rs/src/new.rs",
        "rattle-ir/src/deep/mod.rs",
        "rattle-lower/src/lib.rs",
        "rattle-lower/Cargo.toml",
        "snek-manifest/src/lib.rs",
        "mir2rs-rt/src/lib.rs",
    ] {
        write(path, "newer");
        let after = digest(folder.path());
        assert_ne!(after, before, "{path}");
        before = after;
    }
}

#[test]
fn target_resolves_a_library_folder() {
    let repo = crate::repo::Repo::find().unwrap();
    let manifest = repo.manifest().unwrap();
    let target = super::target(&repo, &manifest, "ffi").unwrap();
    match target {
        super::Target::Library { folder, name } => {
            assert_eq!(folder, repo.root.join("ffi"));
            assert_eq!(name, "snek_moq");
        }
        super::Target::Crate { .. } => panic!("ffi is a library.toml folder"),
    }
}

#[test]
fn library_cache_key_includes_missing_mir_and_goal() {
    let one = super::LibraryCrate {
        name: "one".into(),
        manifest: b"[rs]\n".to_vec(),
        mir: None,
        trusted: String::new(),
    };
    let two = super::LibraryCrate {
        name: "two".into(),
        manifest: b"[rs]\n".to_vec(),
        mir: None,
        trusted: String::new(),
    };
    let first = super::library_key(b"name = \"lib\"", &[one], mir2rs::Goal::Speed);
    let second = super::library_key(b"name = \"lib\"", &[two], mir2rs::Goal::Speed);
    let size = super::library_key(
        b"name = \"lib\"",
        &[super::LibraryCrate {
            name: "one".into(),
            manifest: b"[rs]\n".to_vec(),
            mir: None,
            trusted: String::new(),
        }],
        mir2rs::Goal::Size,
    );
    assert_ne!(first, second);
    assert_ne!(first, size);
    let trusting = super::LibraryCrate {
        name: "one".into(),
        manifest: b"[rs]\n".to_vec(),
        mir: None,
        trusted: "none tls".into(),
    };
    let key = super::library_key(b"name = \"lib\"", &[trusting], mir2rs::Goal::Speed);
    assert_ne!(first, key);
}

#[test]
fn library_emit_is_compilable_and_reuses_the_warm_cache() -> Result<()> {
    let repo = crate::repo::Repo::find()?;
    let source = repo.root.join("ffi");
    let first = super::library_rust(&source, mir2rs::Goal::Speed, None)?;
    let second = super::library_rust(&source, mir2rs::Goal::Speed, None)?;
    assert_eq!(first, second);

    let out = tempfile::tempdir()?;
    for (name, text) in &first {
        fs::write(out.path().join(name), text)?;
    }
    let status = Command::new("rustc")
        .args(["--edition", "2024", "--crate-type", "lib"])
        .arg(out.path().join("lib.rs"))
        .arg("-o")
        .arg(out.path().join("liblibrary.rlib"))
        .status()?;
    assert!(status.success());
    Ok(())
}

#[test]
fn library_and_package_only_commands_refuse_their_misuse() {
    let limits = Limits {
        age: Duration::ZERO,
        size: 0,
    };
    let error = super::run(
        super::Task::Emit(super::Emit {
            program: Some("ffi".into()),
            out: None,
            export: vec!["anything".into()],
            size: false,
            allow_stale_mir: false,
            entries: Vec::new(),
        }),
        limits,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("--export cannot be used"), "{error}");

    for task in [
        super::Task::Materialize {
            program: "ffi".into(),
        },
        super::Task::VerifyPackage {
            program: "ffi".into(),
        },
    ] {
        let error = super::run(task, limits).unwrap_err().to_string();
        assert!(error.contains("library.toml folder"), "{error}");
    }
}

/// The Rust of a program is worth less than its MIR if other Rust runs in the place of what the proof used.
#[test]
fn a_package_says_that_its_stand_ins_are_trusted() {
    let made = |rs: &str| super::Made {
        files: vec![("lib.rs".to_owned(), "mod api;\n".to_owned())],
        mir: snek::Digest::of(b"mir"),
        manifest: format!("[rs]\nexports = []\n{rs}"),
    };
    let root = |rs: &str| {
        let files = super::package::packaged(made(rs), "0").expect("a package");
        files[0].1.clone()
    };
    let word = rattle_lower::stand_ins::CONDITIONAL;
    assert!(root("stand-ins = { tls = \"ours::tls\" }").contains(word));
    assert!(!root("").contains("conditional"));
}

/// Both production loaders must refuse unproved MIR even with a valid package digest.
#[cfg(feature = "llvm")]
#[test]
fn unproved_mir_cannot_supply_either_translator() -> Result<()> {
    use rattle_ir::proof;
    const CHILD: &str = "SNEK_UNPROVED_PACKAGE_TEST";
    if let Some(folder) = std::env::var_os(CHILD) {
        let folder = Path::new(&folder);
        let error = mir2rs::load(folder).unwrap_err();
        assert!(error.contains("UnprovedMir is not a verdict"), "{error}");
        let options = mir2llvm::NativeOptions::new(mir2llvm::NativeTarget::LinuxX64);
        let error = mir2llvm::library::module(folder, &mir2llvm::Binding::default(), &options)
            .expect_err("an unproved library");
        assert!(error.contains("UnprovedMir is not a verdict"), "{error}");
        fs::write(folder.join("rejected"), b"")?;
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    let folder = root.path();
    let store = folder.join("snek/mir");
    fs::create_dir_all(&store)?;
    fs::create_dir(folder.join("mir"))?;
    let mut json: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../mir2llvm/src/mir2llvm_wide.rpkg.json"
    ))?;
    json["schema_version"] = rattle_ir::pkg::SCHEMA_VERSION.into();
    json["provenance"] = serde_json::json!({"kind":"unproved-mir","axioms":""});
    let bytes = serde_json::to_vec(&json)?;
    rattle_ir::pkg::Package::read_unproved(&bytes).expect("valid unproved input");
    let hash = proof::hash_of(&bytes);
    fs::write(
        store.join(proof::file_name(&hash)),
        zstd::encode_all(bytes.as_slice(), 1)?,
    )?;
    fs::write(folder.join("mir/sources.sha256"), b"")?;
    fs::write(
        folder.join(proof::HASH),
        format!(
            "{hash}  rpkg.json\n{}  sources.sha256\n",
            proof::hash_of(b"")
        ),
    )?;
    assert_eq!(proof::json_from(&store, folder).unwrap(), bytes);
    let status = Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "rs::test::unproved_mir_cannot_supply_either_translator",
        ])
        .env(CHILD, folder)
        .env("XDG_CACHE_HOME", folder)
        .status()?;
    assert!(status.success() && folder.join("rejected").exists());
    Ok(())
}
