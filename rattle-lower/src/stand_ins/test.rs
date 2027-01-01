use super::*;
use crate::library::Library;
use rattle_ir::pkg::UnverifiedPackage;

const INTERFACE: &str = "public_fn c::f {\nresult \"u32\"\n}\ncrate d\ndeclared d::g {\ntotal\nsource pub fn g() -> u32\nsource     ensures { result ≡ 1 }\n}\n";
const MIR: &str = "fn c::f() -> u32 { let _0: u32 _0 = call d::g() return _0 }
    fn d::g() -> u32 { return 1:u32 }";
const FILE: &str = "the translation to Rust holds only if the module in the place of each crate keeps these contracts and none of these functions unwinds, and nothing here is proven of Rust

axiom d::g, of `::real::d::g`
    // Why: a test compares the two.
    // Each call of it ends.
    pub fn g() -> u32
        ensures { result ≡ 1 }
";

/// The library of `c`, in a repository where `d` has this `snek.toml`.
fn library(rs: &str, axioms: Option<&str>, interface: &str, mir: &str, d: &str) -> Result<()> {
    let place = tempfile::tempdir().expect("a folder");
    let write = |path: &str, text: &str| {
        let path = place.path().join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    };
    write(
        "snek.toml",
        "[rattle]\ncommit = '0123456789012345678901234567890123456789'\nhosts = {}\n",
    );
    write("rattle/group/nested/d/snek.toml", d);
    write(
        "rattle/c/snek.toml",
        &format!("deps = [\"d\"]\n[rs]\nexports = [\"c::f\"]\n{rs}"),
    );
    if let Some(it) = axioms {
        write("rattle/c/stand-ins.axioms", it);
    }
    let package = rattle_fixtures::package("c", interface, mir)?;
    let own = Library::for_testing(
        &place.path().join("rattle/c"),
        UnverifiedPackage::for_testing(package),
        None,
    )?;
    own.lower(&[])?.finalize().map(|_| ())
}

fn stands(axioms: Option<&str>, interface: &str) -> Result<()> {
    let rs = "[rs.stand-ins]\nd = \"real::d\"";
    library(rs, axioms, interface, MIR, "model-only = true")
}

#[track_caller]
fn refuses(it: Result<()>, why: &str) {
    let error = it.expect_err(why);
    assert!(error.contains(why), "{error}");
}

#[test]
fn a_contract_changes_with_its_file() {
    assert_eq!(stands(Some(FILE), INTERFACE), Ok(()));
    let other = "the proof takes other contracts as given";
    refuses(stands(None, INTERFACE), other);
    refuses(stands(Some(FILE), &INTERFACE.replace("≡ 1", "≤ 1")), other);
    refuses(stands(Some(FILE), &INTERFACE.replace("total\n", "")), other);
    refuses(
        stands(Some(&FILE.replace("::real::d::g", "::ours::g")), INTERFACE),
        other,
    );
    let without = FILE.replace("    // Why: a test compares the two.\n", "");
    refuses(stands(Some(&without), INTERFACE), "no line `// Why:`");
    let empty = FILE.replace("a test compares the two.", "");
    refuses(stands(Some(&empty), INTERFACE), "no line `// Why:`");
    // The compiler's interface says nothing of it, so nobody could compare it.
    let (hidden, _) = INTERFACE.split_once("declared").expect("one");
    refuses(stands(Some(FILE), hidden), "d::g has no declaration");
}

#[test]
fn a_model_only_crate_needs_a_stand_in() {
    let of = |rs: &str, d: &str| library(rs, None, INTERFACE, MIR, d);
    assert_eq!(of("", ""), Ok(()));
    refuses(
        of("", "model-only = true"),
        "d::g: the crate `d` is `model-only`",
    );
    // One that nothing reaches does no harm.
    let mir = "fn c::f() -> u32 { return 0:u32 } fn d::g() -> u32 { return 1:u32 }";
    let own = library("", None, INTERFACE, mir, "model-only = true");
    assert_eq!(own, Ok(()));
}

#[test]
fn a_stand_in_that_replaces_the_wrong_thing() {
    let of = |entry: &str| {
        let rs = format!("[rs.stand-ins]\n{entry}");
        library(&rs, Some(FILE), INTERFACE, MIR, "")
    };
    refuses(of("core = \"real::d\""), "`core`, which comes with Rattle");
    refuses(
        of("arena = \"real::d\""),
        "`arena`, which comes with Rattle",
    );
    refuses(of("std = \"real::d\""), "`std`, which comes with Rattle");
    refuses(of("c = \"real::d\""), "`c`, which is the crate itself");
    refuses(
        of("d = \"real::d\"\ne = \"real::e\""),
        "nothing that is exported calls `e`",
    );
    for module in [
        "",
        "::d",
        "real::",
        "real::d()",
        "real d",
        "1d",
        "_",
        "d;x",
        "é",
    ] {
        refuses(
            of(&format!("d = {module:?}")),
            "isn't the path of a module of Rust",
        );
    }
    refuses(
        library("", Some(FILE), INTERFACE, MIR, ""),
        "is of no use, as nothing stands in",
    );
}

#[test]
fn a_model_only_crate_that_c_or_javascript_reaches() {
    let package = rattle_fixtures::package("c", INTERFACE, MIR).expect("a package");
    let exports = ["c::f".to_owned()];
    let check = |models: &[String]| check_models(&package, None, &exports, models);
    assert_eq!(check(&["e".to_owned()]), Ok(()));
    refuses(check(&["d".to_owned()]), "`d` is `model-only`");
}

#[test]
fn two_contracts_must_not_name_one_stand_in() {
    let interface =
        format!("{INTERFACE}declared d::nested::g {{\ntotal\nsource pub fn g() -> u32\n}}\n");
    let mir = format!(
        "{} fn d::nested::g() -> u32 {{ return 2:u32 }}",
        MIR.replace("return _0", "_0 = call d::nested::g() return _0")
    );
    refuses(
        library("[rs.stand-ins]\nd = 'real::d'", None, &interface, &mir, ""),
        "same stand-in",
    );
}
