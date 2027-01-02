//! Plans of crates whose Rust `snek` makes of Rattle's MIR, with a stand-in for `snek`.

use super::*;

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn add_rattle_fixture(root: &Path, path: &str) {
    let source = root.join(path);
    write(&source.join("snek.toml"), "[rs]\nexports = []\n");
    seed::records(&source, &sha256(b"{}\n"));
}

fn rattle_package_without(function: &str) -> Vec<u8> {
    let mut package: Value = serde_json::from_slice(include_bytes!(
        "../../../mir2llvm/src/mir2llvm_wide.rpkg.json"
    ))
    .unwrap();
    package["interface"]["functions"]
        .as_object_mut()
        .unwrap()
        .remove(function)
        .unwrap();
    serde_json::to_vec(&package).unwrap()
}

/// The package of the sample crate, which has one export.
const SAMPLE: &[u8] = include_bytes!("../../../mir2llvm/src/mir2llvm_wide.rpkg.json");
const EXPORTS: &str = "[rs]\nexports = [\"mir2llvm_wide::roundeven\"]\n";

/// Record that the MIR of the crate at `path` is this package, and put that in the cache.
fn install_rattle_package(fixture: &Fixture, path: &str, package: &[u8]) {
    let source = fixture.root.join(path);
    write(&source.join("snek.toml"), EXPORTS);
    let hash = sha256(package);
    seed::records(&source, &hash);
    let cache = fixture.cache().join("snek/mir");
    std::fs::create_dir_all(&cache).unwrap();
    let packed = zstd::stream::encode_all(package, 0).unwrap();
    std::fs::write(cache.join(format!("{hash}.rpkg.zst")), packed).unwrap();
}

#[test]
fn rattle_interface_breaks_gate_exports_and_note_internal_changes() {
    let fixture = Fixture::new(
        "[release]\npolicy = { default = \"additive\" }\n",
        &[("alpha", "0.1.0", "")],
    );
    let old = include_bytes!("../../../mir2llvm/src/mir2llvm_wide.rpkg.json").to_vec();
    install_rattle_package(&fixture, "alpha", &old);
    fixture.commit("feat(alpha): add Rattle package", "");
    fixture.publish();
    let snek = tool(
        &fixture,
        "tools/snek",
        "#!/bin/sh\nset -eu\nmkdir -p alpha/src/generated\nprintf 'pub fn generated() {}\\n' > alpha/src/generated/lib.rs\n",
        "@mkdir alpha\\src\\generated\n@echo pub fn generated() {} > alpha\\src\\generated\\lib.rs\n",
    );
    let snek = fixture.root.join(snek);

    let exported = rattle_package_without("mir2llvm_wide::roundeven");
    install_rattle_package(&fixture, "alpha", &exported);
    fixture.commit("feat(alpha): remove exported Rattle function", "");
    let error = fixture
        .run_with(|command| {
            command.env("SNEK", &snek);
        })
        .unwrap_err();
    assert!(error.contains("Rattle interface compatibility"), "{error}");

    let internal = rattle_package_without("mir2llvm_wide::roundevenf");
    install_rattle_package(&fixture, "alpha", &internal);
    fixture.commit("refactor(alpha): remove internal Rattle function", "");
    let plan = fixture
        .run_with(|command| {
            command.env("SNEK", &snek);
        })
        .unwrap();
    let notes = krate(&plan, "alpha")["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|note| note
            .as_str()
            .unwrap()
            .contains("outside the selected exports")),
        "{plan:#}"
    );

    fixture.check_api();
    fixture.edit("alpha/src/lib.rs", "pub fn wrapper_renamed() {}\n");
    fixture.commit("fix(alpha): break the Rust wrapper", "");
    let error = fixture
        .run_with(|command| {
            command.env("SNEK", &snek);
        })
        .unwrap_err();
    assert!(
        error.contains("breaks: pub fn removed or renamed (function alpha::f"),
        "{error}"
    );
}

/// The MIR is the same, and only the manifest says that Rust loses a constructor or gets one.
#[test]
fn only_a_type_that_leaves_zeroed_is_a_break() {
    let zeroed = format!("{EXPORTS}zeroed = [\"c::State\"]\n");
    for (old, new, is_break) in [
        (zeroed.as_str(), EXPORTS, true),
        (EXPORTS, zeroed.as_str(), false),
    ] {
        let fixture = Fixture::new(
            "[release]\npolicy = { default = \"additive\" }\n",
            &[("alpha", "0.1.0", "")],
        );
        install_rattle_package(&fixture, "alpha", SAMPLE);
        let manifest = fixture.root.join("alpha/snek.toml");
        write(&manifest, old);
        fixture.commit("feat(alpha): add Rattle package", "");
        fixture.publish();
        let snek = fixture.root.join(tool(
            &fixture,
            "tools/snek",
            "#!/bin/sh\nset -eu\nmkdir -p alpha/src/generated\nprintf 'pub fn generated() {}\\n' > alpha/src/generated/lib.rs\n",
            "@mkdir alpha\\src\\generated\n@echo pub fn generated() {} > alpha\\src\\generated\\lib.rs\n",
        ));
        write(&manifest, new);
        fixture.commit("refactor(alpha): list other types", "");
        let plan = fixture.run_with(|command| {
            command.env("SNEK", &snek);
        });
        if is_break {
            let error = plan.unwrap_err();
            assert!(error.contains("Rattle interface compatibility"), "{error}");
        } else {
            expect(&plan.unwrap(), &[("alpha", "0.1.1", "patch")]);
        }
    }
}

#[test]
fn first_rattle_migration_skips_baseline_and_keeps_rust_checks() {
    let fixture = Fixture::new("", &[("alpha", "0.1.0", "")]);
    fixture.publish();
    add_rattle_fixture(&fixture.root, "alpha");
    fixture.commit("feat(alpha): migrate to Rattle", "");
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.commit("fix(alpha): keep the Rust wrapper", "");
    fixture.check_api();

    let snek = tool(
        &fixture,
        "tools/snek",
        "#!/bin/sh\nset -eu\nmkdir -p alpha/src/generated\nprintf 'pub fn generated() {}\\n' > alpha/src/generated/lib.rs\n",
        "@mkdir alpha\\src\\generated\n@echo pub fn generated() {} > alpha\\src\\generated\\lib.rs\n",
    );
    let plan = fixture
        .run_with(|command| {
            command.env("SNEK", fixture.root.join(&snek));
        })
        .unwrap();
    let alpha = krate(&plan, "alpha");
    assert_eq!(alpha["api_checked"], true);
    assert!(alpha["notes"].as_array().unwrap().iter().any(|note| {
        note.as_str()
            .unwrap()
            .contains("alpha-v0.1.0 has no Rattle in alpha/")
    }));

    let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
    fixture.edit(
        "alpha/Cargo.toml",
        &manifest.replace("version = \"0.1.0\"", "version = \"0.1.1\""),
    );
    fixture.lock();
    fixture.commit("chore(alpha): prepare the release", "");

    let mut command = fixture.command();
    command
        .env("SNEK", fixture.root.join(&snek))
        .args(["publish", "--dry-run", "--index"])
        .arg(&fixture.index)
        .args(["--manifest-path"])
        .arg(fixture.root.join("Cargo.toml"));
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "publish dry-run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("alpha 0.1.1"));
}

#[test]
fn release_materializes_standalone_and_nested_rattle_packages() {
    let fixture = Fixture::new(
        "\n[package]\nname = \"rootcrate\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"root\"\n",
        &[("member", "0.1.0", "")],
    );
    add_rattle_fixture(&fixture.root, "member");
    add_rattle_fixture(&fixture.root, "rattle/one");
    add_rattle_fixture(&fixture.root, "rattle/two");
    fixture.publish();
    fixture.edit("src/lib.rs", "pub fn root_change() {}\n");
    fixture.edit("member/src/lib.rs", "pub fn member_change() {}\n");
    fixture.commit("fix: materialize Rattle packages", "");

    let log = fixture.root.join("materialized.log");
    let snek = tool(
        &fixture,
        "tools/snek",
        "#!/bin/sh\nset -eu\nname=$3\ncase \"$3\" in\n  member) dir=member ;;\n  rattle/one|rattle/two) dir=$3; name=${3##*/} ;;\n  *) exit 1 ;;\nesac\nprintf '%s\\n' \"$name\" >> \"$MATERIALIZED_LOG\"\nmkdir -p \"$dir/src/generated\"\nprintf 'pub fn generated() {}\\n' > \"$dir/src/generated/lib.rs\"\n",
        "@echo off\necho %3>>%MATERIALIZED_LOG%\n",
    );
    let plan = fixture
        .run_with(|command| {
            command.env("SNEK", fixture.root.join(snek));
            command.env("MATERIALIZED_LOG", &log);
        })
        .unwrap();
    assert!(
        plan["crates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|krate| { krate["name"] == "rootcrate" })
    );
    assert!(
        plan["crates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|krate| { krate["name"] == "member" })
    );
    let materialized_text = std::fs::read_to_string(log).unwrap();
    let mut materialized: Vec<_> = materialized_text.lines().collect();
    materialized.sort();
    assert_eq!(materialized, ["member", "one", "two"]);
    assert!(!fixture.root.join("member/src/generated").exists());
    assert!(!fixture.root.join("rattle/one/src/generated").exists());
    assert!(!fixture.root.join("rattle/two/src/generated").exists());
}

/// A Cargo package `alpha` at `path` whose Rust `snek` makes, released with this generated Rust, and the stand-in for `snek`, which
/// writes what [`generate`] says.
#[cfg(unix)]
fn generated(path: &str, rust: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::new("", &[(path, "0.1.0", SHIPS)]);
    if path != "alpha" {
        let manifest = fixture.root.join(path).join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest).unwrap();
        write(&manifest, &text.replace(path, "alpha"));
        fixture.lock();
    }
    install_rattle_package(&fixture, path, SAMPLE);
    let snek = fixture.root.join(tool(
        &fixture,
        "tools/snek",
        "#!/bin/sh\nset -eu\ntest \"$1 $2\" = 'rs materialize'\nmkdir -p \"$3/src/generated\"\ncp \"$(dirname \"$0\")\"/../../generated/* \"$3/src/generated/\"\n",
        "",
    ));
    fixture.edit(".gitignore", "/target\ngenerated/\n");
    fixture.commit("feat(alpha): add Rattle", "");
    generate(&fixture, rust, "1");
    materialize(&fixture, &snek, path);
    fixture.publish();
    std::fs::remove_dir_all(fixture.root.join(path).join("src/generated")).unwrap();
    (fixture, snek)
}

const SHIPS: &str = "include = [\"src/**\", \"snek.toml\", \"mir/*\"]\n";

/// Let the stand-in for `snek`, as the translator `translator`, write this Rust.
#[cfg(unix)]
fn generate(fixture: &Fixture, rust: &str, translator: &str) {
    let banner = format!(
        "// Generated by snek from proven Rattle MIR {translator} — do not edit.\n// snek-rpkg-sha256: {translator}\n// snek-translator-sha256: {translator}\n"
    );
    let text = format!("{banner}{rust}");
    let folder = fixture.root.parent().unwrap().join("generated");
    write(&folder.join("lib.rs"), &text);
    write(
        &folder.join("manifest.sha256"),
        &format!("{}  lib.rs\n", sha256(text.as_bytes())),
    );
}

#[cfg(unix)]
fn materialize(fixture: &Fixture, snek: &Path, path: &str) {
    let status = Command::new(snek)
        .args(["rs", "materialize", path])
        .current_dir(&fixture.root)
        .status()
        .unwrap();
    assert!(status.success());
}

#[cfg(unix)]
fn plan_of(fixture: &Fixture, snek: &Path, args: &[&str]) -> Result<Value, String> {
    fixture.run_with(|command| {
        command.env("SNEK", snek).arg("plan").args(args);
    })
}

#[cfg(unix)]
#[test]
fn only_other_generated_code_is_a_change() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    let plan = || plan_of(&fixture, &snek, &[]).unwrap();
    expect(&plan(), &[("alpha", "0.1.0", "none")]);
    // Another `snek` of the same MIR, whose hash is in a comment and in the hashes of the files.
    generate(&fixture, "pub fn g() {}\n", "2");
    expect(&plan(), &[("alpha", "0.1.0", "none")]);
    // Only the lines that `snek` writes above the Rust count as that.
    let inside = "pub fn g() {}\n// snek-translator-sha256: 3\n";
    generate(&fixture, inside, "2");
    expect(&plan(), &[("alpha", "0.1.1", "patch")]);
    generate(&fixture, "// CONDITIONAL\npub fn g() {}\n", "2");
    expect(&plan(), &[("alpha", "0.1.1", "patch")]);
    generate(&fixture, "pub fn g() { let _ = 1; }\n", "2");
    expect(&plan(), &[("alpha", "0.1.1", "patch")]);
    // A file more.
    generate(&fixture, "pub fn g() {}\n", "2");
    expect(&plan(), &[("alpha", "0.1.0", "none")]);
    let more = fixture.root.parent().unwrap().join("generated/more.rs");
    write(&more, "pub fn h() {}\n");
    expect(&plan(), &[("alpha", "0.1.1", "patch")]);
    assert!(!fixture.root.join("alpha/src/generated").exists());
}

#[cfg(unix)]
#[test]
fn other_generated_code_has_its_api_checked() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    fixture.edit(
        "alpha/src/lib.rs",
        "pub mod generated { include!(\"generated/lib.rs\"); }\n",
    );
    let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
    fixture.edit(
        "alpha/Cargo.toml",
        &manifest.replace("version = \"0.1.0\"", "version = \"0.1.1\""),
    );
    fixture.lock();
    fixture.commit("feat(alpha): show the generated Rust", "");
    materialize(&fixture, &snek, "alpha");
    fixture.publish();
    std::fs::remove_dir_all(fixture.root.join("alpha/src/generated")).unwrap();
    fixture.check_api();
    generate(&fixture, "pub fn renamed() {}\n", "2");
    let error = plan_of(&fixture, &snek, &["--max", "fix"]).unwrap_err();
    assert!(error.contains("function alpha::generated::g"), "{error}");
}

#[cfg(unix)]
#[test]
fn an_export_that_only_the_manifest_drops_or_refuses_is_a_break() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    {
        let (manifest, why) = (
            "[rs]\nexports = []\n".to_owned(),
            "export removed (export mir2llvm_wide::roundeven)",
        );
        fixture.edit("alpha/snek.toml", &manifest);
        fixture.commit("fix(alpha): export less", "");
        let plan = plan_of(&fixture, &snek, &[]).unwrap();
        let alpha = krate(&plan, "alpha");
        assert_eq!(alpha["level"], "breaking");
        assert!(
            alpha["breaks"]
                .to_string()
                .contains(why.split(" (").next().unwrap())
        );
        assert!(alpha["notes"].to_string().contains("doesn't compare"));
        let error = plan_of(&fixture, &snek, &["--max", "additive"]).unwrap_err();
        assert!(error.contains("above its additive ceiling"), "{error}");
    }
}

#[cfg(unix)]
#[test]
fn an_export_refusal_is_a_break() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    let refuse = |key| format!("{EXPORTS}[ffi]\n{key} = [\"mir2llvm_wide::roundeven\"]\n");
    fixture.edit("alpha/snek.toml", EXPORTS);
    fixture.commit("chore(alpha): publish", "");
    fixture.git(&["tag", "-f", "alpha-v0.1.0"]);
    fixture.edit("alpha/snek.toml", &refuse("refused"));
    fixture.commit("fix(alpha): refuse more", "");
    let plan = plan_of(&fixture, &snek, &[]).unwrap();
    let breaks = krate(&plan, "alpha")["breaks"].to_string();
    assert!(breaks.contains("export was refused"), "{plan:#}");
}

#[cfg(unix)]
#[test]
fn a_plan_leaves_generated_files_as_they_were() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    let folder = fixture.root.join("alpha/src/generated");
    write(&folder.join("lib.rs"), "// an edit of someone's\n");
    write(&folder.join("own.rs"), "// theirs\n");
    plan_of(&fixture, &snek, &[]).unwrap();
    let mut left: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|it| std::fs::read_to_string(it.unwrap().path()).unwrap())
        .collect();
    left.sort();
    assert_eq!(left, ["// an edit of someone's\n", "// theirs\n"]);
}

#[cfg(unix)]
#[test]
fn a_moved_rattle_crate_is_compared_with_where_it_was() {
    let (fixture, snek) = generated("old", "pub fn g() {}\n");
    fixture.git(&["mv", "old", "new"]);
    let root = std::fs::read_to_string(fixture.root.join("Cargo.toml")).unwrap();
    fixture.edit("Cargo.toml", &root.replace("\"old\"", "\"new\""));
    fixture.lock();
    fixture.commit("refactor(alpha): move", "");
    let plan = plan_of(&fixture, &snek, &[]).unwrap();
    expect(&plan, &[("alpha", "0.1.0", "none")]);

    let without = rattle_package_without("mir2llvm_wide::roundeven");
    install_rattle_package(&fixture, "new", &without);
    fixture.commit("fix(alpha): drop a function", "");
    let plan = plan_of(&fixture, &snek, &[]).unwrap();
    assert!(
        krate(&plan, "alpha")["breaks"]
            .to_string()
            .contains("function mir2llvm_wide::roundeven"),
        "{plan:#}"
    );
}

#[cfg(unix)]
#[test]
fn records_or_a_baseline_that_nothing_can_check_fail_the_plan() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    let sources = fixture.root.join("alpha/mir/sources.sha256");
    let text = std::fs::read_to_string(&sources).unwrap();
    std::fs::remove_file(&sources).unwrap();
    let error = plan_of(&fixture, &snek, &[]).unwrap_err();
    assert!(error.contains("sources.sha256"), "{error}");
    write(&sources, &text);
    plan_of(&fixture, &snek, &[]).unwrap();

    // The release had a manifest that says nothing of its exports.
    let current = std::fs::read_to_string(fixture.root.join("alpha/snek.toml")).unwrap();
    for bad in [None, Some("[rs]\nexports = 1\n")] {
        let path = fixture.root.join("alpha/snek.toml");
        match bad {
            Some(bad) => write(&path, bad),
            None => std::fs::remove_file(&path).unwrap(),
        }
        fixture.commit("chore: break the manifest", "");
        fixture.git(&["tag", "-f", "alpha-v0.1.0"]);
        write(&path, &current);
        fixture.commit("chore: repair the manifest", "");
        let error = plan_of(&fixture, &snek, &[]).unwrap_err();
        assert!(error.contains("alpha-v0.1.0:alpha/snek.toml"), "{error}");
    }
}

#[cfg(unix)]
#[test]
fn changed_follows_the_rattle_crates_that_a_package_is_made_of() {
    changed_dependencies("rattle/*");
    changed_dependencies("rattle");
}

#[cfg(unix)]
fn changed_dependencies(pattern: &str) {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    fixture.edit("snek.toml", &format!("crates = [{pattern:?}]\n"));
    fixture.edit(
        "alpha/snek.toml",
        &format!("deps = [\"direct\"]\n{EXPORTS}"),
    );
    fixture.edit("rattle/direct/snek.toml", "deps = [\"deep\"]\n");
    fixture.edit("rattle/direct/src/lib.rt", "pub fn f() {}\n");
    fixture.edit("linked/snek.toml", "");
    fixture.edit("rattle/other/src/lib.rt", "");
    std::os::unix::fs::symlink("../linked", fixture.root.join("rattle/deep")).unwrap();
    fixture.commit("feat(alpha): use other Rattle", "");
    let changed = || {
        let plan = plan_of(&fixture, &snek, &["--changed", "HEAD"]).unwrap();
        plan["crates"].as_array().unwrap().len()
    };
    assert_eq!(changed(), 0);
    for (path, count) in [
        ("rattle/other/src/lib.rt", 0),
        ("rattle/direct/src/lib.rt", 1),
        ("linked/src/lib.rt", 1),
    ] {
        fixture.edit(path, "pub fn f() -> u32 { 1 }\n");
        assert_eq!(changed(), count, "{path}");
        fixture.commit("fix: Rattle", "");
    }
    // One that went away.
    fixture.git(&["rm", "-rq", "rattle/direct"]);
    assert_eq!(changed(), 1);
}

/// A vendored repository's own `snek.toml` is no crate's, and no change there is one of a package.
#[cfg(unix)]
#[test]
fn changed_never_reads_a_skipped_folder() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    for (pattern, skipped) in [("vendor/*", "vendor/codec"), ("vendor/codec", "vendor")] {
        fixture.edit(
            "snek.toml",
            &format!("crates = [\"rattle/*\", {pattern:?}]\nskipped = [{skipped:?}]\n"),
        );
        fixture.edit("rattle/other/snek.toml", "");
        fixture.edit("alpha/snek.toml", &format!("deps = [\"codec\"]\n{EXPORTS}"));
        fixture.edit("vendor/codec/snek.toml", "crates = [\"rattle/*\"]\n");
        fixture.edit("vendor/codec/src/lib.rt", "pub fn f() {}\n");
        fixture.commit("feat(alpha): use a vendored crate", "");
        fixture.edit("vendor/codec/src/lib.rt", "pub fn f() -> u32 { 1 }\n");
        let plan = plan_of(&fixture, &snek, &["--changed", "HEAD"]).unwrap();
        assert_eq!(plan["crates"], serde_json::json!([]), "{pattern}");
        fixture.commit("fix: vendored", "");
    }
}

/// Rewrite the archive with other contents or modes of its files.
#[cfg(unix)]
fn rewrite(archive: &Path, edit: impl Fn(&str, &mut Vec<u8>, &mut tar::Header)) -> PathBuf {
    let bytes = std::fs::read(archive).unwrap();
    let mut from = tar::Archive::new(flate2::read::GzDecoder::new(&bytes[..]));
    let mut to = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::fast(),
    ));
    for entry in from.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().to_str().unwrap().to_owned();
        let mut contents = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut contents).unwrap();
        let mut header = entry.header().clone();
        edit(&path, &mut contents, &mut header);
        header.set_size(contents.len() as u64);
        to.append_data(&mut header, &path, &contents[..]).unwrap();
    }
    let out = archive.with_extension("rewritten.crate");
    std::fs::write(&out, to.into_inner().unwrap().finish().unwrap()).unwrap();
    out
}

#[cfg(unix)]
#[test]
fn publish_takes_only_the_archive_that_the_commit_makes() {
    let (fixture, snek) = generated("alpha", "pub fn g() {}\n");
    let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.edit(
        "alpha/Cargo.toml",
        &manifest.replace("version = \"0.1.0\"", "version = \"0.1.1\""),
    );
    fixture.lock();
    fixture.commit("fix(alpha): f", "");
    let pack = || {
        materialize(&fixture, &snek, "alpha");
        let status = fixture_command(env!("CARGO"))
            .current_dir(&fixture.root)
            .args(["package", "--no-verify", "--allow-dirty", "--offline"])
            .args(["-p", "alpha", "--target-dir"])
            .arg(fixture.packed())
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::remove_dir_all(fixture.root.join("alpha/src/generated")).unwrap();
        fixture.packed().join("package/alpha-0.1.1.crate")
    };
    let publish_at = |archive: &Path, more: &[&str]| {
        let output = fixture
            .command()
            .env("SNEK", &snek)
            .env("CARGO_NET_OFFLINE", "true")
            .args(["publish", "alpha@0.1.1", "--dry-run", "--archive"])
            .arg(archive)
            .arg("--index")
            .arg(&fixture.index)
            .arg("--manifest-path")
            .arg(fixture.root.join("Cargo.toml"))
            .args(more)
            .output()
            .unwrap();
        match output.status.success() {
            true => Ok(String::from_utf8(output.stdout).unwrap()),
            false => Err(String::from_utf8(output.stderr).unwrap()),
        }
    };
    let publish = |archive: &Path| publish_at(archive, &[]);
    let archive = pack();
    assert!(publish(&archive).unwrap().contains("alpha 0.1.1"));

    for file in ["src/generated/lib.rs", "mir/rpkg.sha256", "src/lib.rs"] {
        let tampered = rewrite(&archive, |path, contents, _| {
            if path == format!("alpha-0.1.1/{file}") {
                contents.extend_from_slice(b"// tampered\n");
            }
        });
        let error = publish(&tampered).unwrap_err();
        assert!(error.contains(&format!("{file} differ")), "{error}");
    }
    let anonymous = rewrite(&archive, |path, contents, _| {
        if path.ends_with(".cargo_vcs_info.json") {
            *contents = b"{}".to_vec();
        }
    });
    assert!(
        publish(&anonymous)
            .unwrap_err()
            .contains(".cargo_vcs_info.json")
    );

    // Git ignores it and Cargo's `include` doesn't, so this checkout's own package has it too.
    let ignored = fixture.root.join("alpha/src/other/generated/lib.rs");
    write(&ignored, "");
    let error = publish(&pack()).unwrap_err();
    assert!(
        error.contains("src/other/generated/lib.rs differ"),
        "{error}"
    );
    std::fs::remove_file(&ignored).unwrap();
    pack();

    for mode in [0o755, 0] {
        let other = rewrite(&archive, |path, _, header| {
            if path.ends_with("src/lib.rs") {
                header.set_mode(mode);
            }
        });
        let error = publish(&other).unwrap_err();
        assert!(error.contains("src/lib.rs differ"), "{error}");
    }

    // The same files of another commit.
    let of = fixture.git(&["rev-parse", "HEAD"]);
    fixture.commit("chore: nothing", "");
    // It has a worktree of its own then.
    let of = ["--commit", of.trim()];
    assert!(publish_at(&archive, &of).unwrap().contains("alpha 0.1.1"));
    let error = publish(&archive).unwrap_err();
    assert!(error.contains("not of the release commit"), "{error}");
    let origin = fixture.root.parent().unwrap().join("origin");
    fixture.git(&["init", "-q", "--bare", origin.to_str().unwrap()]);
    fixture.git(&["remote", "add", "origin", origin.to_str().unwrap()]);
    materialize(&fixture, &snek, "alpha");
    fixture.publish();
    std::fs::remove_dir_all(fixture.root.join("alpha/src/generated")).unwrap();
    fixture.git(&["tag", "-d", "alpha-v0.1.1"]);
    assert!(publish(&pack()).unwrap().contains("alpha 0.1.1"));
}

/// Serve this folder over HTTP for as long as the test runs, as only such an index can be published to.
#[cfg(unix)]
fn serve(folder: PathBuf) -> String {
    use std::io::{BufRead, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = std::io::BufReader::new(&stream).lines();
            let first = lines.next().unwrap().unwrap();
            // All of the request, as a socket closed with some left unread resets.
            for line in lines {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            let path = first.split(' ').nth(1).unwrap().trim_start_matches('/');
            let (status, body) = match std::fs::read(folder.join(path)) {
                Ok(body) => ("200 OK", body),
                Err(_) => ("404 Not Found", Vec::new()),
            };
            let length = body.len();
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    url
}

#[cfg(unix)]
#[test]
fn publish_verifies_a_rattle_package_before_it_uploads() {
    let (fixture, _) = generated("alpha", "pub fn g() {}\n");
    let manifest = std::fs::read_to_string(fixture.root.join("alpha/Cargo.toml")).unwrap();
    fixture.edit("alpha/src/lib.rs", "pub fn f() { let _ = 1; }\n");
    fixture.edit(
        "alpha/Cargo.toml",
        &manifest.replace("version = \"0.1.0\"", "version = \"0.1.1\""),
    );
    fixture.edit("snek.toml", "repository = \"owner/name\"\n");
    fixture.lock();
    let snek = tool(
        &fixture,
        "tools/snek",
        "#!/bin/sh\nset -eu\ncase \"$2\" in\n  materialize) mkdir -p \"$3/src/generated\"; cp \"$(dirname \"$0\")\"/../../generated/* \"$3/src/generated/\" ;;\n  *) exit 1 ;;\nesac\n",
        "",
    );
    tool(
        &fixture,
        "tools/gh",
        "#!/bin/sh\necho 'release not found' >&2\nexit 1\n",
        "",
    );
    fixture.commit("fix(alpha): f", "");
    let origin = fixture.root.parent().unwrap().join("origin");
    fixture.git(&["init", "-q", "--bare", origin.to_str().unwrap()]);
    fixture.git(&["remote", "add", "origin", origin.to_str().unwrap()]);

    let config = fixture.index.join("config.json");
    let mut table: Value = serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
    // Nothing answers there.
    table["api"] = json!("http://127.0.0.1:9");
    write(&config, &table.to_string());
    let tools = fixture.root.join("tools");
    let path = std::env::join_paths(
        std::iter::once(tools).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let snek = fixture.root.join(snek);
    materialize(&fixture, &snek, "alpha");
    let status = fixture_command(env!("CARGO"))
        .current_dir(&fixture.root)
        .args(["package", "--no-verify", "--allow-dirty", "--offline"])
        .args(["-p", "alpha", "--target-dir"])
        .arg(fixture.packed())
        .status()
        .unwrap();
    assert!(status.success());
    let archive = fixture.packed().join("package/alpha-0.1.1.crate");
    let archive = ["alpha@0.1.1", "--archive", archive.to_str().unwrap()];
    let index = serve(fixture.index.clone());
    // What a given archive lacks, the one that it is compared with may lack too.
    for more in [&[][..], &archive] {
        let output = fixture
            .command()
            .env("SNEK", &snek)
            .env("PATH", &path)
            .env("CARGO_NET_OFFLINE", "true")
            .args(["publish", "--index", &index])
            .args(more)
            .arg("--manifest-path")
            .arg(fixture.root.join("Cargo.toml"))
            .output()
            .unwrap();
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success());
        assert!(
            error.contains("snek rs verify-package alpha failed"),
            "{error}"
        );
    }
    assert_eq!(fixture.git(&["ls-remote", "origin"]), "");
}
