use super::*;
use crate::manifest::{Entry, Root};
use alloc::string::ToString;

/// `app` uses `low`, which `mir2rs` writes, and `serde`, and tests with `record`. `low` tests with `loom`.
const METADATA: &str = r#"{
  "workspace_root": "/w", "workspace_members": ["app#1", "low#1", "mir2rs#1", "record#1"],
  "packages": [
    {"id": "app#1", "name": "app", "version": "0.0.0", "manifest_path": "/w/app/Cargo.toml"},
    {"id": "low#1", "name": "low", "version": "0.0.0", "manifest_path": "/w/generated/low/Cargo.toml"},
    {"id": "mir2rs#1", "name": "mir2rs", "version": "0.0.0", "manifest_path": "/w/mir2rs/Cargo.toml"},
    {"id": "record#1", "name": "record", "version": "0.0.0", "manifest_path": "/w/record/Cargo.toml"},
    {"id": "low#9", "name": "low", "version": "9.0.0", "manifest_path": "/home/low/Cargo.toml"},
    {"id": "serde#1", "name": "serde", "version": "1.0.0", "manifest_path": "/home/serde/Cargo.toml"},
    {"id": "loom#1", "name": "loom", "version": "1.0.0", "manifest_path": "/home/loom/Cargo.toml"}
  ],
  "resolve": {"nodes": [
    {"id": "app#1", "features": [], "deps": [
      {"pkg": "low#1", "dep_kinds": [{"kind": null}]},
      {"pkg": "serde#1", "dep_kinds": [{"kind": null}]},
      {"pkg": "record#1", "dep_kinds": [{"kind": "dev"}]}
    ]},
    {"id": "low#1", "features": [], "deps": [
      {"pkg": "mir2rs#1", "dep_kinds": [{"kind": "build"}]},
      {"pkg": "loom#1", "dep_kinds": [{"kind": "dev"}]}
    ]},
    {"id": "mir2rs#1", "features": [], "deps": [{"pkg": "serde#1", "dep_kinds": [{"kind": null}]}]},
    {"id": "record#1", "features": [], "deps": []},
    {"id": "low#9", "features": [], "deps": []},
    {"id": "serde#1", "features": ["std", "derive"], "deps": []},
    {"id": "loom#1", "features": [], "deps": []}
  ]}
}"#;

const FILES: [&str; 33] = [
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
    "mir2rs/Cargo.toml",
    "mir2rs/src/config.rs",
    "mir2rs/src/lib.rs",
    "mir2rs/src/rt.rs",
    "mir2rs/src/test.rs",
    "mir2rs/tests/planted.txt",
    "rattle-ir/src/proof.rs",
    "rattle/deep/low/answers.txt",
    "rattle/deep/low/mir/calls.txt",
    "rattle/deep/low/mir/interface.txt",
    "rattle/deep/low/mir/program.sha256",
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
    let zeros = "0".repeat(64);
    let root: Root = toml::from_str(&format!(
        "targets = [\"host\"]\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\ncompiler = \"{zeros}\"\n\
         [rattle.stdlib]\nrelease = \"r\"\nsha256 = \"{zeros}\"\n\
         [upstream.moq]\nurl = \"u\"\n[upstream.moq.pins]\nall = \"{0}\"\n",
        "0".repeat(40)
    ))
    .unwrap();
    // `low` has the Rust of the library `part`, and not of `other`.
    let answers =
        "[oracle]\nharness = \"parity/it\"\ncheckout = \"moq.all\"\nanswers = \"moq.txt\"";
    let entries = [
        ("deep/low", "deps = [\"part\"]\n[rs]\nexports = []"),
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
    assert_eq!(app.others, set(&["serde#1 [\"derive\", \"std\"]"]));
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
        "mir2rs/src/config.rs",
        "rattle-ir/src/proof.rs",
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
        "rattle/record/src/calls.rt",
        "record/src/lib.rs",
    ]));
    assert_eq!(workspace.inputs("app").unwrap(), app);
    let own = workspace.inputs("mir2rs").unwrap();
    assert!(own.contains("rattle/slab/snek.toml") && !own.contains("mir2rs/tests/planted.txt"));
}

#[test]
fn the_runtime_is_tested_by_itself() {
    let workspace = workspace();
    let runtime: Vec<_> = workspace.runtime().collect();
    let expected = [
        "mir2rs/src/rt.rs",
        "mir2rs/src/test.rs",
        "mir2rs/Cargo.toml",
        "mir2rs/src/lib.rs",
    ];
    assert_eq!(runtime, expected);
    for (file, text, is_good) in [
        ("mir2rs/src/emit.rs", "crate::parse::parse()", true),
        ("mir2rs/src/emit.rs", "#[test]\nfn f() {}", false),
        ("mir2rs/src/rt.rs", "#[test]\nuse crate::{simd};", false),
        (
            "mir2rs/src/test.rs",
            "use crate::rt::*; use crate::simd;",
            true,
        ),
        (
            "mir2rs/src/test.rs",
            "mycrate::emit(); // of this crate::",
            true,
        ),
        (
            "mir2rs/src/test/rt.rs",
            "crate::rt::f(crate::emit::g)",
            false,
        ),
        ("mir2rs/src/simd.rs", "crate::rtx::f()", false),
    ] {
        assert_eq!(check_runtime(file, text).is_ok(), is_good, "{file}: {text}");
    }
}

#[test]
fn a_member_elsewhere_is_refused() {
    let metadata = METADATA.replace("/w/app/", "/elsewhere/app/");
    let metadata = serde_json::from_str(&metadata).unwrap();
    let manifest = Manifest::new(
        toml::from_str(&format!(
            "targets = []\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\ncompiler = \"{1}\"\n[rattle.stdlib]\nrelease = \"r\"\nsha256 = \"{1}\"\n[upstream]\n",
            "0".repeat(40),
            "0".repeat(64)
        ))
        .unwrap(),
        Vec::new(),
    )
    .unwrap();
    assert!(Workspace::new(metadata, BTreeSet::new(), &manifest).is_err());
}
