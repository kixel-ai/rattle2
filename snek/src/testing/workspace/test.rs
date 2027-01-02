use super::*;
use crate::manifest::{Entry, Root};
use alloc::string::ToString;
use alloc::vec;

/// `app` uses `low`, which `mir2rs` writes, and `serde`, and tests with `record`. `low` tests with `loom`.
const METADATA: &str = r#"{
  "workspace_root": "/w", "workspace_members": ["app#1", "low#1", "mir2rs#1", "record#1"],
  "packages": [
    {"id": "app#1", "name": "app", "version": "0.0.0", "manifest_path": "/w/app/Cargo.toml", "metadata": {"snek": {"inputs": ["generated/sorted.rs"]}}},
    {"id": "low#1", "name": "low", "version": "0.0.0", "manifest_path": "/w/generated/low/Cargo.toml", "metadata": {"snek": {"inputs": ["generated/sorted.rs"]}}},
    {"id": "mir2rs#1", "name": "mir2rs", "version": "0.0.0", "manifest_path": "/w/mir2rs/Cargo.toml", "metadata": {"snek": {"inputs": ["rattle/boundary/mir/rpkg.sha256", "rattle/boundary/snek.toml", "rattle/loudness/mir/rpkg.sha256", "rattle/loudness/snek.toml", "rattle/slab/mir/rpkg.sha256", "rattle/slab/snek.toml", "rattle/wire_simd/mir/rpkg.sha256", "rattle/wire_simd/snek.toml"]}}},
    {"id": "record#1", "name": "record", "version": "0.0.0", "manifest_path": "/w/record/Cargo.toml"},
    {"id": "low#9", "name": "low", "version": "9.0.0", "manifest_path": "/home/low/Cargo.toml"},
    {"id": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "name": "serde", "version": "1.0.0", "manifest_path": "/home/serde/Cargo.toml"},
    {"id": "loom#1", "name": "loom", "version": "1.0.0", "manifest_path": "/home/loom/Cargo.toml"}
  ],
  "resolve": {"nodes": [
    {"id": "app#1", "features": [], "deps": [
      {"pkg": "low#1", "dep_kinds": [{"kind": null}]},
      {"pkg": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "dep_kinds": [{"kind": null}]},
      {"pkg": "record#1", "dep_kinds": [{"kind": "dev"}]}
    ]},
    {"id": "low#1", "features": [], "deps": [
      {"pkg": "mir2rs#1", "dep_kinds": [{"kind": "build"}]},
      {"pkg": "loom#1", "dep_kinds": [{"kind": "dev"}]}
    ]},
    {"id": "mir2rs#1", "features": [], "deps": [{"pkg": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "dep_kinds": [{"kind": null}]}]},
    {"id": "record#1", "features": [], "deps": []},
    {"id": "low#9", "features": [], "deps": []},
    {"id": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "features": ["std", "derive"], "deps": []},
    {"id": "loom#1", "features": [], "deps": []}
  ]}
}"#;

const FILES: [&str; 38] = [
    "app/Cargo.toml",
    "app/benches/fast.rs",
    "app/run.sh",
    "app/src/lib.rs",
    "app/tests/app.rs",
    "application/src/lib.rs",
    "generated/build.rs",
    "generated/lib.rs",
    "generated/low/Cargo.toml",
    "generated/low/tests/interpreter.rs",
    "generated/low/tests/said/mod.rs",
    "generated/sorted.rs",
    "mir2rs-rt/Cargo.toml",
    "mir2rs-rt/build.rs",
    "mir2rs-rt/src/lib.rs",
    "mir2rs-rt/src/rt.rs",
    "mir2rs-rt/src/test.rs",
    "mir2rs/Cargo.toml",
    "mir2rs/build.rs",
    "mir2rs/src/cache.rs",
    "mir2rs/src/config.rs",
    "mir2rs/src/lib.rs",
    "rattle-ir/src/proof.rs",
    "rattle-lower/src/library.rs",
    "snek-manifest/src/lib.rs",
    "rattle/deep/low/answers.txt",
    "rattle/deep/low/mir/calls.txt",
    "rattle/deep/low/mir/rpkg.sha256",
    "rattle/deep/low/snek.toml",
    "rattle/deep/low/src/cases.rt",
    "rattle/deep/low/src/lib.rt",
    "rattle/deep/low/src/notes.txt",
    "rattle/other/moq.txt",
    "rattle/part/moq.txt",
    "rattle/part/notes.txt",
    "rattle/record/src/calls.rt",
    "record/src/lib.rs",
    "record/tests/own.rs",
];

fn workspace() -> Workspace {
    let root: Root = toml::from_str(&format!(
        "targets = [\"host\"]\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n\
         [upstream.moq]\nurl = \"u\"\n[upstream.moq.pins]\nall = \"{0}\"\n",
        "0".repeat(40)
    ))
    .unwrap();
    // `low` has the Rust of the library `part`, and not of `other`.
    let answers =
        "[oracle]\nharness = \"parity/it\"\ncheckout = \"moq.all\"\nanswers = \"moq.txt\"";
    let entries = [
        ("deep/low", "deps = [\"part\"]\n[rs]\nexports = ['p::f']"),
        ("other", answers),
        ("part", answers),
    ];
    let entries = entries.map(|(folder, text)| {
        let entry: Entry = toml::from_str(text).unwrap();
        (folder.to_owned(), entry)
    });
    let manifest = Manifest::new(root, entries.into()).unwrap();
    let metadata = serde_json::from_str(METADATA).unwrap();
    Workspace::new(metadata, FILES.map(str::to_owned).into(), &manifest).unwrap()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn a_crate_is_made_of_all_below_it() {
    let workspace = workspace();
    let app = workspace.closure("app").unwrap();
    assert_eq!(app.own, set(&["app", "low", "record"]));
    // What `mir2rs` uses stands behind the Rust that it writes, and only the tests of `low` use `loom`.
    assert_eq!(
        app.others,
        set(&[
            "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0 [\"derive\", \"std\"]"
        ])
    );
    // A build without tests has nothing of `record`.
    assert_eq!(workspace.below("app").unwrap(), set(&["app", "low"]));
    let low = workspace.closure("low").unwrap();
    assert_eq!((low.own, low.others), (set(&["low"]), set(&["loom#1 []"])));
    let own = workspace.closure("mir2rs").unwrap();
    assert_eq!(own.own, set(&["mir2rs"]));
    assert!(workspace.closure("serde").is_err());
    assert_eq!(workspace.member("low#9"), None);
    assert_eq!(workspace.member("low#1"), Some("low"));
    assert_eq!(workspace.spec("low").unwrap(), "low@0.0.0");
}

#[test]
fn a_key_has_each_file_that_a_test_reads() {
    let workspace = workspace();
    let of_low = [
        "generated/build.rs",
        "generated/lib.rs",
        "generated/low/Cargo.toml",
        "mir2rs/Cargo.toml",
        "mir2rs/build.rs",
        "mir2rs/src/cache.rs",
        "mir2rs/src/config.rs",
        "mir2rs-rt/src/wasm.rs",
        "rattle-ir/src/proof.rs",
        "rattle-lower/src/library.rs",
        "snek-manifest/src/lib.rs",
        "rattle/deep/low/answers.txt",
        "rattle/deep/low/mir/calls.txt",
        "rattle/deep/low/src/cases.rt",
        "rattle/part/moq.txt",
    ];
    let mut low = set(&of_low);
    let mut app = low.clone();
    // `said` reads what several crates share.
    low.extend(set(&[
        "generated/low/tests/interpreter.rs",
        "generated/low/tests/said/mod.rs",
        "generated/sorted.rs",
    ]));
    assert_eq!(workspace.inputs("low").unwrap(), low);
    // Its own tests, and not those of the crates below, nor a script.
    app.extend(set(&[
        "app/Cargo.toml",
        "app/src/lib.rs",
        "app/tests/app.rs",
        "generated/sorted.rs",
        "rattle/record/src/calls.rt",
        "record/src/lib.rs",
    ]));
    assert_eq!(workspace.inputs("app").unwrap(), app);
    let own = workspace.inputs("mir2rs").unwrap();
    assert!(own.contains("rattle/slab/snek.toml"));
    assert!(own.contains("rattle/wire_simd/snek.toml"));
}

#[test]
fn a_hyphenated_workspace_member_uses_its_crate_folder() {
    let root: Root = toml::from_str(
        "targets = [\"host\"]\nrepository = \"a/b\"\ncrates = [\"foo-*\"]\n[rattle]\ncommit = \"0000000000000000000000000000000000000000\"\nhosts = {}\n",
    )
    .unwrap();
    let entry: Entry = toml::from_str("[rs]\nexports = [\"foo_bar::f\"]").unwrap();
    let manifest = Manifest::new(root, [("foo-bar".to_owned(), entry)].into()).unwrap();
    let metadata = serde_json::from_str(
        r#"{"workspace_root":"/w","workspace_members":["foo#1"],"packages":[{"id":"foo#1","name":"foo-bar","version":"0.0.0","manifest_path":"/w/foo-bar/Cargo.toml"}],"resolve":{"nodes":[{"id":"foo#1","features":[],"deps":[]}]}}"#,
    )
    .unwrap();
    let files = [
        "foo-bar/Cargo.toml",
        "foo-bar/snek.toml",
        "foo-bar/src/lib.rs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let workspace = Workspace::new(metadata, files, &manifest).unwrap();
    assert_eq!(workspace.folder("foo-bar").unwrap(), "foo-bar");
    assert!(workspace.is_generated("foo-bar"));
}

#[test]
fn the_runtime_is_tested_by_itself() {
    let workspace = workspace();
    let runtime: Vec<_> = workspace.runtime().collect();
    let expected = [
        "mir2rs-rt/src/lib.rs",
        "mir2rs-rt/src/rt.rs",
        "mir2rs-rt/src/test.rs",
        "mir2rs-rt/Cargo.toml",
        "mir2rs-rt/build.rs",
    ];
    assert_eq!(runtime, expected);
}

#[test]
fn a_member_elsewhere_is_refused() {
    let metadata = METADATA.replace("/w/app/", "/elsewhere/app/");
    let metadata = serde_json::from_str(&metadata).unwrap();
    let manifest = Manifest::new(
        toml::from_str(&format!(
            "targets = []\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n[upstream]\n",
            "0".repeat(40)
        ))
        .unwrap(),
        Vec::new(),
    )
    .unwrap();
    assert!(Workspace::new(metadata, BTreeSet::new(), &manifest).is_err());
}

/// In another repository `mir2rs` is a dependency, whose sources aren't there.
#[test]
fn another_repository_has_no_files_of_the_translator() {
    let ours = workspace();
    assert!(ours.has_translator());
    let mut other = workspace();
    other.members.remove("mir2rs");
    assert!(!other.has_translator());
    let known = other.inputs("low").unwrap();
    assert!(known.is_subset(&ours.inputs("low").unwrap()));
    assert!(known.contains("rattle/deep/low/mir/calls.txt"));
    assert!(!known.contains("mir2rs/src/config.rs") && !known.contains("generated/build.rs"));
}

#[test]
fn a_program_beside_its_package_names_it() {
    let manifest = |package: &str| {
        let root = toml::from_str(&format!(
            "targets = []\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n[upstream]\n",
            "0".repeat(40)
        ));
        let entry = toml::from_str(&format!("[rs]\n{package}exports = ['p::f']")).unwrap();
        let library = toml::from_str("deps = []").unwrap();
        let entries = vec![("low".to_owned(), entry), ("part".to_owned(), library)];
        Manifest::new(root.unwrap(), entries).unwrap()
    };
    let plain = manifest("");
    assert_eq!(misplaced(&plain, "low", "rattle/low"), None);
    // It has no Rust that `mir2rs` writes.
    assert_eq!(misplaced(&plain, "part", "rattle/part"), None);
    let other = misplaced(&plain, "the_low", "rattle/low").unwrap();
    assert!(other.contains("is for the package `low`"), "{other}");
    let named = manifest("package = \"the_low\"\n");
    assert_eq!(misplaced(&named, "the_low", "rattle/low"), None);
    let outside = misplaced(&plain, "low", "low").unwrap();
    assert!(outside.contains("low/snek.toml is outside"), "{outside}");
}

#[test]
fn package_metadata_requires_a_known_role_and_individual_targets() {
    let metadata = |fields: &str| {
        let text = METADATA.replacen(r#""inputs": ["generated/sorted.rs"]"#, fields, 1);
        serde_json::from_str::<Metadata>(&text)
    };
    for fields in [r#""target": ["debug"]"#, r#""role": "tools""#] {
        assert!(metadata(fields).is_err(), "{fields}");
    }
    let root = toml::from_str(&format!(
        "repository = 'a/b'\n[rattle]\ncommit = '{}'\nhosts = {{}}",
        "0".repeat(40)
    ))
    .unwrap();
    let manifest = Manifest::new(root, Vec::new()).unwrap();
    for name in ["host", "debig", "wasm"] {
        let data = metadata(&format!(r#""targets": ["debug", "{name}"]"#)).unwrap();
        let error = Workspace::new(data, BTreeSet::new(), &manifest)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(name) && error.contains("/w/app/Cargo.toml"),
            "{error}"
        );
    }
    let data = metadata(r#""targets": ["debug", "neon", "avx2", "miri", "interp"]"#).unwrap();
    Workspace::new(data, BTreeSet::new(), &manifest).unwrap();
}

#[test]
fn a_workspace_package_cannot_claim_external_targets() {
    let root = toml::from_str(&format!(
        "repository = 'a/b'\n[rattle]\ncommit = '{}'\nhosts = {{}}",
        "0".repeat(40)
    ))
    .unwrap();
    let entry = toml::from_str("[rs]\nexports = ['app::f']\ntargets = 'external'").unwrap();
    let manifest = Manifest::new(root, Vec::from([("app".to_owned(), entry)])).unwrap();
    let error = Workspace::new(
        serde_json::from_str(METADATA).unwrap(),
        BTreeSet::new(),
        &manifest,
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("app is a workspace member"),
        "{error}"
    );
}
