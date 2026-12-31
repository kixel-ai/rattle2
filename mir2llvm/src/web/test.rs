use super::RUNTIME;
use super::source::place;
use crate::emit::WASM32_DECLARATIONS;
use rattle_ir::interface::{Field, Shape, Type};

/// The runtime defines just what a module's text says that it can call. `wasm-ld` compares the types.
#[test]
fn the_runtime_has_what_a_module_declares() {
    let declared = WASM32_DECLARATIONS.lines().filter_map(|it| {
        let (_, name) = it.split_once('@')?;
        Some(name.split_once('(')?.0)
    });
    let mut count = 0;
    for name in declared {
        count += 1;
        let is_defined = |it: &str| {
            it.contains(&format!("{name}(")) && it.ends_with('{') && !it.starts_with('\t')
        };
        assert!(RUNTIME.lines().any(is_defined), "wasm32.c has no {name}");
    }
    assert_eq!(count, 7);
}

/// A source of another repository is read from its commit, never from a file of ours, and is never left out.
#[test]
fn a_source_of_another_repository_is_in_its_commit() {
    let root = tempfile::tempdir().expect("a folder");
    let (folder, commits) = (root.path().join("rattle/own"), root.path().join("git"));
    let other = commits.join("c0/rattle/other/src");
    for it in [&folder.join("src"), &other] {
        std::fs::create_dir_all(it).expect("a folder");
        std::fs::write(it.join("lib.rt"), "").expect("a file");
    }
    let place = |path: &str| place(&folder, &commits, path);
    let own = place("rattle/own/src/lib.rt").expect("ours");
    assert_eq!(own, folder.join("src/lib.rt"));
    let theirs = place("c0:rattle/other/src/lib.rt").expect("theirs");
    assert_eq!(theirs, other.join("lib.rt"));
    let error = place("c1:rattle/own/src/lib.rt").expect_err("another commit");
    assert!(
        error.contains("`snek fetch --sources own` gets it"),
        "{error}"
    );
    assert!(place("rattle/other/src/lib.rt").is_err());
}

#[test]
fn a_ghost_does_not_hide_public_fields() {
    let shape = Shape {
        derives: Vec::new(),
        docs: Vec::new(),
        drop: None,
        is_derived_drop: false,
        is_non_exhaustive: false,
        c_order: Vec::new(),
        variances: Vec::new(),
        exposed: Vec::new(),
        fields: vec![Field {
            docs: Vec::new(),
            is_public: true,
            name: "value".into(),
            ty: Type::Scalar("u64".into()),
        }],
        generics: Vec::new(),
        ghosts: vec!["invariant".into()],
        has_owns: false,
        implements: Vec::new(),
        is_send: true,
        is_sync: true,
        lifetimes: Vec::new(),
        reprs: Vec::new(),
        variants: None,
    };
    assert_eq!(super::visibility(&shape), (true, false));
}

#[test]
fn a_non_exhaustive_value_is_refused_but_an_opaque_handle_is_allowed() {
    let shape = Shape {
        derives: Vec::new(),
        docs: Vec::new(),
        drop: None,
        is_derived_drop: false,
        is_non_exhaustive: true,
        c_order: Vec::new(),
        variances: Vec::new(),
        exposed: Vec::new(),
        fields: Vec::new(),
        generics: Vec::new(),
        ghosts: Vec::new(),
        has_owns: false,
        implements: Vec::new(),
        is_send: true,
        is_sync: true,
        lifetimes: Vec::new(),
        reprs: Vec::new(),
        variants: None,
    };
    let error = super::refuse_non_exhaustive_value("c::Visible", &shape, true)
        .expect_err("a value cannot hide the attribute");
    assert!(error.contains("c::Visible"), "{error}");
    super::refuse_non_exhaustive_value("c::Hidden", &shape, false)
        .expect("an opaque handle hides the attribute");
}
