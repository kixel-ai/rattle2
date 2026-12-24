//! What the translator refuses, and what it says of facts. None of this needs LLVM: `tests/check.rs` runs what it makes.

#[allow(dead_code, reason = "`check.rs` uses the rest")]
mod kit;

use mir2llvm::{Facts, Options, Request};

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str, facts: Facts) -> Result<String, String> {
    let mir = format!(
        "fn t::f(_0: usize, _1: non_null) -> usize {{ term t0 = Pair::P let _2: u32 let _3: bool let _4: t0 let _5: f32
         let _6: i32 {statement} return _0 }}
         type Pair::P {{ variant(u8, u32) }}"
    );
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let options = Options {
        facts,
        ..Options::default()
    };
    mir2llvm::translate(&mir, &request, &options)
}

#[track_caller]
fn refuses(statement: &str, message: &str) {
    let error = translate(statement, Facts::default()).expect_err(statement);
    assert!(error.contains(message), "{statement}: {error}");
}

#[test]
fn constructs_without_a_rule() {
    assert!(translate("_2 = load *(_1: t0).0.1", Facts::default()).is_ok());
    for (statement, message) in [
        (
            "_2 = neg u32 1:u32",
            "no translation for the operator `Neg` on `i32`",
        ),
        (
            "_2 = vector other gather",
            "no translation for `vector gather`",
        ),
        (
            "_2 = intrinsic spawn(_1, _0)",
            "no translation for `intrinsic spawn`",
        ),
        (
            "_3 = add.wrapping bool 1:bool, 1:bool",
            "no translation for the operator `Add(Wrapping)` on `i1`",
        ),
        ("_2 = load *(_1: u32)[_0]", "isn't an array"),
        (
            "_5 = intrinsic atomic_load.acq_rel.f32(_1)",
            "no translation for",
        ),
        // What no crate has gets only a number from `mirtext`.
        (
            "_0 = call #7d1(_0)",
            "no translation for a call of foreign code",
        ),
        (
            "_1 = static_pointer #7d1",
            "no translation for a static of Rattle's runtime",
        ),
    ] {
        refuses(statement, message);
    }
}

#[test]
fn types_that_differ() {
    refuses("_2 = 1:u8", "a value is a u8, and not a u32");
    refuses("_0 = call t::f(_0)", "a call of t::f has other arguments");
}

/// Each kind of fact is in the module only if it is on, and never where a rule says that it doesn't hold.
#[test]
fn facts_are_off_unless_asked_for() {
    let none = Facts::default();
    let wraps = Facts {
        wraps: true,
        ..none
    };
    let casts = Facts {
        casts: true,
        ..none
    };
    let values = Facts {
        values: true,
        ..none
    };
    for (statement, facts, text) in [
        (
            "_2 = load *(_1: u32) _2 = add.strict u32 _2, 1:u32",
            wraps,
            "add nuw i32",
        ),
        (
            "_6 = load *(_1: i32) _6 = sub.strict i32 _6, 1:i32",
            wraps,
            "sub nsw i32",
        ),
        ("_2 = cast usize -> u32 _0", casts, "trunc nuw i64"),
        ("_3 = load *(_1: bool)", values, "!range !1"),
        ("_1 = load *(_1: non_null)", values, "!nonnull !0"),
        (
            "_2 = load *(_1: u32) _2 = div.strict u32 7:u32, _2",
            values,
            "@llvm.assume(",
        ),
    ] {
        let without = translate(statement, none).expect(statement);
        assert!(!without.contains(text), "{statement}: {without}");
        let with = translate(statement, facts).expect(statement);
        assert!(with.contains(text), "{statement}: {with}");
    }
    // They may all wrap, push bits out or leave a remainder. The runtime's allocator does give a block that is `noalias`.
    for statement in [
        "_2 = load *(_1: u32) _2 = add.wrapping u32 _2, 1:u32",
        "_2 = load *(_1: u32) _2 = shl.strict u32 _2, 1:u32",
        "_2 = load *(_1: u32) _2 = div.strict u32 _2, 3:u32",
    ] {
        let text = translate(statement, Facts::ALL).expect(statement);
        for flag in [" nuw ", " nsw ", " exact ", "noalias %", "inbounds"] {
            assert!(!text.contains(flag), "{statement} has{flag}: {text}");
        }
    }
}

/// `boundary` has two crates that modules of Rust stand in for, and closures of Rust's as parameters.
#[test]
fn rust_is_refused_by_name() {
    let root = std::env::current_dir().expect("a folder");
    let root = root.ancestors().find(|it| it.join("snek.toml").exists());
    let folder = root.expect("the checkout").join("rattle/boundary");
    let own = kit::Crate::read(&folder).expect("its files");
    for (export, message) in [
        ("count_if", "the callback `&mut (dyn FnMut(u8) -> bool"),
        ("values::chosen", "the callback `&mut (dyn FnMut(Sample,"),
        ("values::piped", "the callback `&mut (dyn FnMut(Vec<u8>)"),
        ("values::sent", "the callback `&(dyn Fn(Message,"),
        ("remaining", "`clock`, which a module of Rust stands in for"),
        (
            "values::coded",
            "`codec`, which a module of Rust stands in for",
        ),
    ] {
        let export = [format!("boundary::{export}")];
        let error = own.translate(&export, &Options::default());
        let error = error.expect_err("it needs Rust");
        let expected = format!("no translation for {message}");
        assert!(error.contains(&expected), "{export:?}: {error}");
    }
}

/// `check.rs` stops what never ends, and says so. It takes nothing that a mistake did for its answer then.
#[test]
fn what_hangs_is_stopped() {
    let mut endless = std::process::Command::new("sleep");
    let limit = std::time::Duration::from_millis(20);
    let error = kit::tools::run_within(endless.arg("600"), limit);
    assert!(error.expect_err("it never ends").contains("it hangs"));
}
