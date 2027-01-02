use super::RUNTIME;
use super::simd128::{Simd128Bug, ask, resolve, version, wrong};
use super::source::place;
use crate::emit::WASM32_DECLARATIONS;
use rattle_ir::interface::{Field, Shape, Type};
use rattle_ir::surface::Surface;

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
        equality: None,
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
        equality: None,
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

#[test]
fn references_to_option_are_refused() {
    let named = Surface::Named {
        name: "T".into(),
        lifetimes: Vec::new(),
        is_self: false,
        path: "c::T".into(),
    };
    for is_mut in [false, true] {
        for inner in [Surface::Scalar("u64".into()), named.clone()] {
            let surface = Surface::Reference {
                lifetime: None,
                is_mut,
                target: Box::new(Surface::Option(Box::new(inner))),
            };
            let error = super::check_parameter(&surface)
                .expect_err("web bindings pass Option by value, not by reference");
            assert!(
                error.contains(&format!("no web binding for `{}`", surface.rust())),
                "{error}"
            );
        }
    }
}

/// What an `llc` writes for the five shifts, with this in each function.
fn assembly(body: [&str; 5]) -> String {
    let names = [
        "shift_4_8",
        "shift_8_8",
        "shift_16_8",
        "shift_4_16",
        "shift_8_16",
    ];
    let all = names.iter().zip(body);
    all.map(|(name, body)| {
        format!("{name}:    # @{name}\n{body}\n\tv128.store\t0\n\tend_function\n")
    })
    .collect()
}

/// As LLVM 23.1.6 writes one lane at `-O3`, and as its `-O0` does, through a local.
const WRONG: [&str; 2] = [
    "\ti32.const\t-128\n\tlocal.get\t0\n\ti8x16.extract_lane_u\t0\n\ti32.const\t7\n\ti32.and \n\ti32.shr_u\n\ti8x16.splat",
    "\ti32.const\t-32768\n\tlocal.set\t8\n\tlocal.get\t8\n\tlocal.get\t7\n\ti32.shr_u\n\ti16x8.splat",
];
/// The same with the lane as it is, by the lane or by another way that has no such shift.
const RIGHT: [&str; 2] = [
    "\ti32.const\t128\n\tlocal.get\t0\n\ti8x16.extract_lane_u\t0\n\ti32.const\t7\n\ti32.and \n\ti32.shr_u\n\ti8x16.splat",
    "\ti32.const\t-128\n\ti8x16.splat\n\tlocal.get\t0\n\ti8x16.shr_u",
];

#[test]
fn each_wrong_shift_of_simd128_is_found() {
    for right in RIGHT {
        assert_eq!(wrong(&assembly([right; 5])), Ok(vec![]));
        for at in 0..5 {
            for own in WRONG {
                let mut all = [right; 5];
                all[at] = own;
                let ty = [
                    "<4 x i8>",
                    "<8 x i8>",
                    "<16 x i8>",
                    "<4 x i16>",
                    "<8 x i16>",
                ][at];
                assert_eq!(wrong(&assembly(all)), Ok(vec![format!("`{ty}`")]));
            }
        }
    }
    let whole = assembly([RIGHT[0]; 5]);
    for cut in ["", whole.split("shift_8_16:").next().unwrap_or_default()] {
        let error = wrong(cut).expect_err("a function is missing");
        assert!(error.contains("stores no"), "{error}");
    }
}

/// An `llc` that has it fixed passes, and every other is refused, also one of which nothing is known.
#[cfg(unix)]
#[test]
fn only_an_llc_that_gets_simd128_right_may_be_used() {
    use crate::tools::foreign;
    let folder = tempfile::tempdir().expect("a folder");
    let [fixed, broken] = [RIGHT[0], WRONG[0]].map(|it| assembly([it; 5]));
    let (fixed, broken) = (fixed.as_str(), broken.as_str());
    // By what it writes at each level.
    let asks = |fast: &str, slow: &str| {
        for (name, text) in [("-O3", fast), ("-O0", slow)] {
            std::fs::write(folder.path().join(name), text).expect("a file");
        }
        let script =
            "case $1 in --version) echo '  LLVM version 23.1.9' ;; *) exec cat \"$0/$1\" ;; esac";
        let llc = || {
            let mut llc = foreign("sh");
            llc.args(["-c", script]).arg(folder.path());
            llc
        };
        ask(&llc, &version(&llc)?, folder.path())
    };
    assert_eq!(asks(fixed, fixed), Ok(None));
    for (fast, slow, level) in [(broken, fixed, 3), (fixed, broken, 0)] {
        let why = asks(fast, slow).expect("an answer").expect("a refusal");
        assert_eq!(why.level, level);
        let (why, level) = (why.to_string(), format!("-O{level}"));
        for part in ["issues/873", "LLVM version 23.1.9", &level, "`<8 x i16>`"] {
            assert!(why.contains(part), "{part} in {why}");
        }
    }
    let unknown = |it: Result<Option<Simd128Bug>, String>| {
        let error = it.expect_err("nothing is known");
        assert!(error.starts_with("can't tell whether"), "{error}");
    };
    unknown(asks(fixed, ""));
    unknown(ask(&|| foreign("false"), "", folder.path()));
    unknown(ask(&|| foreign("/there/is/none"), "", folder.path()));
    // Only the two assembly fixtures survive success, refusal and probe errors.
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 2);
}

/// Another `llc` behind the same name or link is another one.
#[cfg(unix)]
#[test]
fn an_llc_is_known_by_its_file() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;
    let folder = tempfile::tempdir().expect("a folder");
    let root = folder.path().canonicalize().expect("a path");
    let [skipped, one, two, bin] = ["skipped", "one", "two", "bin"].map(|it| root.join(it));
    for (it, mode) in [(&skipped, 0o644), (&one, 0o755), (&two, 0o755)] {
        std::fs::create_dir(it).expect("a folder");
        let file = it.join("llc");
        std::fs::write(&file, "").expect("a file");
        std::fs::set_permissions(file, PermissionsExt::from_mode(mode)).expect("its mode");
    }
    std::fs::create_dir(&bin).expect("a folder");
    let path = std::env::join_paths([&skipped, &bin]).expect("a PATH");
    for it in [&one, &two] {
        let _ = std::fs::remove_file(bin.join("llc"));
        symlink(it.join("llc"), bin.join("llc")).expect("a link");
        assert_eq!(resolve(Path::new("llc"), &path), Ok(it.join("llc")));
        assert_eq!(resolve(&bin.join("llc"), &path), Ok(it.join("llc")));
    }
    assert!(resolve(Path::new("llc"), skipped.as_os_str()).is_err());
}
