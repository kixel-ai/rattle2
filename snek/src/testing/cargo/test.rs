use super::*;

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|it| (*it).to_owned()).collect()
}

fn workspace() -> Workspace {
    let metadata = r#"{
      "workspace_root": "/w", "workspace_members": ["a#1", "b#1"],
      "packages": [
        {"id": "a#1", "name": "a", "version": "0.0.0", "manifest_path": "/w/a/Cargo.toml"},
        {"id": "b#1", "name": "b", "version": "0.0.0", "manifest_path": "/w/b/Cargo.toml"},
        {"id": "serde#1", "name": "serde", "version": "1.0.0", "manifest_path": "/home/Cargo.toml"}
      ],
      "resolve": {"nodes": []}
    }"#;
    let zeros = "0".repeat(64);
    let root = toml::from_str(&format!(
        "targets = []\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\ncompiler = \"{zeros}\"\n\
         [rattle.stdlib]\nrelease = \"r\"\nsha256 = \"{zeros}\"\n[upstream]\n",
        "0".repeat(40)
    ));
    let manifest = crate::manifest::Manifest::new(root.unwrap(), Vec::new()).unwrap();
    Workspace::new(
        serde_json::from_str(metadata).unwrap(),
        BTreeSet::new(),
        &manifest,
    )
    .unwrap()
}

fn built(lines: &[&str]) -> Built {
    let (workspace, mut built) = (workspace(), Built::default());
    for it in lines {
        built.add(&workspace, serde_json::from_str(it).unwrap());
    }
    built
}

#[test]
fn what_cargo_says_is_sorted_by_crate() {
    let built = built(&[
        r#"{"reason":"compiler-artifact","package_id":"a#1","target":{"name":"a","kind":["lib"]},"profile":{"test":false},"filenames":["/t/liba-1.rlib"],"executable":null,"fresh":true}"#,
        r#"{"reason":"compiler-artifact","package_id":"a#1","target":{"name":"build-script-build","kind":["custom-build"]},"profile":{"test":false},"filenames":["/t/build"],"executable":null}"#,
        r#"{"reason":"compiler-artifact","package_id":"a#1","target":{"name":"cases","kind":["test"]},"profile":{"test":true},"filenames":["/t/cases-1"],"executable":"/t/cases-1"}"#,
        r#"{"reason":"compiler-artifact","package_id":"b#1","target":{"name":"b","kind":["lib"]},"profile":{"test":false},"filenames":["/t/libb-1.rlib"],"executable":null}"#,
        r#"{"reason":"compiler-artifact","package_id":"b#1","target":{"name":"own","kind":["test"]},"profile":{"test":true},"filenames":["/t/own-1"],"executable":"/t/own-1"}"#,
        r#"{"reason":"compiler-artifact","package_id":"serde#1","target":{"name":"serde","kind":["lib"]},"profile":{"test":false},"filenames":["/t/libserde.rlib"],"executable":null}"#,
        r#"{"reason":"build-script-executed","package_id":"a#1","out_dir":"/t/a/out","env":[]}"#,
        r#"{"reason":"compiler-message","package_id":"b#1","target":{"name":"own","kind":["test"]},"message":{"level":"error","rendered":"error: no\n"}}"#,
        r#"{"reason":"compiler-message","package_id":"b#1","target":{"name":"own","kind":["test"]},"message":{"level":"warning","rendered":"warning: hm\n"}}"#,
        r#"{"reason":"build-finished","success":true}"#,
    ]);
    assert_eq!(built.tests["a"]["cases"], "/t/cases-1");
    assert_eq!(built.errors.len(), 1);
    assert_eq!(built.errors["b"], "error: no\n");
    // The tests of a crate below read nothing for this one.
    let made: Vec<_> = built.made("a", &set(&["a", "b"])).flatten().collect();
    assert_eq!(made, ["/t/liba-1.rlib", "/t/cases-1", "/t/libb-1.rlib"]);
    assert_eq!(
        built.written("a").unwrap().collect::<Vec<_>>(),
        ["/t/a/out"]
    );
}

#[test]
fn a_whole_build_says_what_it_wrote() {
    let mut built = Built::default();
    assert_eq!(built.written("a").unwrap().count(), 0);
    built.is_whole = true;
    assert!(built.written("a").is_err());
}

#[test]
fn rustc_lists_what_it_read() {
    let list = "/t/liba-1.rlib: a/src/lib.rs /w/with\\ room/b.rs\n\n/t/a-1.d: a/src/lib.rs c.rs\n\
                a/src/lib.rs:\n# env-dep:OUT_DIR=/t: /not/this\n";
    let expected = ["/w/with room/b.rs", "a/src/lib.rs", "c.rs"];
    assert_eq!(read_in(list), set(&expected));
    assert_eq!(lists_of("/t/liba-1.rlib"), ["/t/a-1.d", "/t/liba-1.d"]);
    assert_eq!(
        lists_of("/t/cases-1.wasm"),
        ["/t/cases-1.d", "/t/libcases-1.d"]
    );
}
