//! Dispatch at exports or SIMD leaves, and only to a set the CPU can run.

/// The files of a crate that exports `c::f`, with this MIR.
fn crate_of(interface: &str, mir: &str, avx2: bool) -> Result<[(&'static str, String); 6], String> {
    crate_of_goal(interface, mir, avx2, mir2rs::Goal::Speed)
}

/// The files of a crate for one optimizer goal, with the fixture's package interface.
fn crate_of_goal(
    interface: &str,
    mir: &str,
    avx2: impl std::fmt::Display,
    goal: mir2rs::Goal,
) -> Result<[(&'static str, String); 6], String> {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    write(
        "snek.toml",
        &format!("[rs]\nexports = [\"c::f\"]\navx2 = {avx2}\n"),
    );
    if interface.contains("declared ") {
        write("stand-ins.axioms", AXIOMS);
    }
    let package = rattle_fixtures::package("c", interface, mir)?;
    mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        )?,
        goal,
    )
}

fn file<'a>(files: &'a [(&'static str, String); 6], name: &str) -> &'a str {
    let found = files.iter().find(|it| it.0 == name);
    &found.unwrap_or_else(|| panic!("no {name}")).1
}

const FLOATS: &str = "public_fn c::f {\nparameter x \"f64\"\nresult \"f64\"\n}\n";
/// `f` reaches `mul_add` in `g`, which also calls `h`.
const REACHES: &str = "\
fn c::f(_0: f64) -> f64 { let _1: f64 _1 = call c::g(_0) return _1 }
fn c::g(_0: f64) -> f64 { hint inline_always let _1: f64 let _2: f64 _1 = mul_add.any_nan f64 _0, _0, _0 _2 = call c::h(_1) return _2 }
fn c::h(_0: f64) -> f64 { return _0 }
";

#[test]
fn leaf_dispatch_keeps_the_caller_and_the_check_out_of_the_copy() {
    let files = crate_of_goal(FLOATS, REACHES, r#""leaves""#, mir2rs::Goal::Speed).unwrap();
    assert!(!file(&files, "api.rs").contains("pick!"));
    let (own, copy) = file(&files, "mir.rs").split_once("pub mod avx2 {").unwrap();
    assert!(own.contains("crate::mir::pick!(f1_g(_0))"), "{own}");
    let map = mir2rs::Map::parse(file(&files, mir2rs::MAP)).unwrap();
    let picked = own
        .lines()
        .position(|line| line.contains("pick!(f1_g("))
        .unwrap();
    assert_eq!(map.at(picked + 1), [("c::f", Some(0))]);
    assert!(
        !copy.contains("fn f0_f(") && !copy.contains("pick!"),
        "{copy}"
    );
    assert!(
        copy.contains("#[target_feature(enable = \"avx2,fma\")]\npub unsafe fn f1_g("),
        "{copy}"
    );
    assert!(copy.contains("fn f2_h("), "{copy}");
}

/// A helper reached both directly and via a vector entry needs different calls in the two bodies.
#[test]
fn shared_callees_pick_only_in_the_ordinary_set() {
    let mir = "fn c::f(_0: f64) -> f64 { let _1: f64 _1 = call c::shared(_0) _1 = call c::outer(_1) return _1 }
        fn c::outer(_0: f64) -> f64 { let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 _1 = call c::shared(_1) return _1 }
        fn c::shared(_0: f64) -> f64 { let _1: f64 _1 = call c::inner(_0) return _1 }
        fn c::inner(_0: f64) -> f64 { let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 return _1 }";
    let files = crate_of_goal(FLOATS, mir, r#""leaves""#, mir2rs::Goal::Speed).unwrap();
    let (own, copy) = file(&files, "mir.rs").split_once("pub mod avx2 {").unwrap();
    assert_eq!(own.matches("pick!(").count(), 2, "{own}");
    assert!(copy.contains("fn f1_shared(") && copy.contains("_inner("));
    assert!(!copy.contains("pick!"), "{copy}");
}

#[test]
fn explicit_roots_can_move_the_check_out_of_a_loop() {
    let mir = "fn c::f(_0: f64) -> f64 { let _1: f64 _1 = call c::looped(_0) return _1 }
        fn c::looped(_0: f64) -> f64 { let _1: f64 block { loop { _1 = call c::g(_0) exit 1 } } return _1 }
        fn c::g(_0: f64) -> f64 { let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 return _1 }";
    let with = |root: &str| {
        crate_of_goal(
            FLOATS,
            mir,
            format!(
                r#""leaves"
avx2-roots = ["{root}"]"#
            ),
            mir2rs::Goal::Speed,
        )
    };
    let files = with("c::looped").unwrap();
    let (own, copy) = file(&files, "mir.rs").split_once("pub mod avx2 {").unwrap();
    assert_eq!(own.matches("pick!(").count(), 1, "{own}");
    assert!(own.contains("pick!(f1_looped("), "{own}");
    assert!(
        copy.contains("fn f1_looped(") && copy.contains("fn f2_g("),
        "{copy}"
    );
    assert!(
        !copy.contains("fn f0_f(") && !copy.contains("pick!"),
        "{copy}"
    );
    let files = with("c::f").unwrap();
    assert!(file(&files, "api.rs").contains("pick!(f0_f("));
    assert!(with("c::typo").unwrap_err().contains("c::typo"));
}

/// What `real::d` keeps, for [`an_unknown_call_is_no_reason_to_copy_its_caller`].
const AXIOMS: &str = "the translation to Rust holds only if the module in the place of each crate keeps these contracts and none of these functions unwinds, and nothing here is proven of Rust

axiom d::other, of `::real::other`
    // Why: nothing runs it.
    pub fn other(it: u32) -> u32
";

#[test]
fn an_unknown_call_is_no_reason_to_copy_its_caller() {
    let mir = r#"
        fn c::f(_0: f64) -> f64 {
            let _1: f64 let _2: raw_pointer let _3: u32
            _2 = function_pointer c::identity
            _1 = call indirect _2(_0)
            _3 = call d::other(0:u32)
            _1 = call c::g(_1)
            return _1
        }
        fn c::identity(_0: f64) -> f64 { return _0 }
        fn d::other(_0: u32) -> u32 { return _0 }
        fn c::g(_0: f64) -> f64 { let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 return _1 }
    "#;
    let declared = "declared d::other {\nsource pub fn other(it: u32) -> u32\n}\n";
    let files = crate_of_goal(
        &format!("{FLOATS}{declared}"),
        mir,
        r#""leaves"
[rs.stand-ins]
d = "real""#,
        mir2rs::Goal::Speed,
    )
    .unwrap();
    let (own, copy) = file(&files, "mir.rs").split_once("pub mod avx2 {").unwrap();
    for name in ["_f(", "_identity(", "_other("] {
        assert!(own.contains(name) && !copy.contains(name), "{name}: {copy}");
    }
    assert!(copy.contains("_g("));
}

#[test]
fn only_the_start_code_scanner_and_its_dependencies_are_copied() {
    for (name, callers) in [
        (
            "kodecs_h264",
            [
                "kodecs_h264::nal::split_annex_b",
                "kodecs_h264::nal::impl-Nalu-a::next",
            ],
        ),
        (
            "moq_mux_core",
            [
                "moq_mux_core::annexb::find_start_code",
                "moq_mux_core::whole::annexb_units",
            ],
        ),
    ] {
        let path = std::path::Path::new("../rattle").join(name);
        let files =
            mir2rs::generate(mir2rs::load(&path).unwrap(), mir2rs::Goal::Speed, None).unwrap();
        let (own, copy) = file(&files, "mir.rs").split_once("pub mod avx2 {").unwrap();
        assert!(!copy.contains("pick!"));
        let map = mir2rs::Map::parse(file(&files, mir2rs::MAP)).unwrap();
        let boundary = own.lines().count();
        let functions = |path: &str| {
            file(&files, "mir.rs")
                .lines()
                .enumerate()
                .filter_map(|(index, line)| {
                    let (name, _) = line.strip_prefix("pub unsafe fn ")?.split_once('(')?;
                    map.at(index + 1)
                        .contains(&(path, None))
                        .then_some((index >= boundary, name))
                })
                .collect::<Vec<_>>()
        };
        for path in callers {
            assert!(matches!(functions(path).as_slice(), [(false, _)]), "{path}");
        }
        let scanner = functions("rbsp::start_code::find");
        let [(false, first), (true, function)] = scanner[..] else {
            panic!("{scanner:?}")
        };
        assert_eq!(first, function);
        assert!(own.contains(&format!("pick!({function}(")), "{function}");
        #[cfg(target_arch = "x86_64")]
        assert!(
            instructions(name).iter().any(|(label, code)| {
                label.contains("4avx2")
                    && label.contains(function)
                    && code.iter().any(|it| it.contains("%ymm"))
            }),
            "{name}: no YMM instructions in {function}"
        );
    }
}

#[test]
fn a_copy_has_all_that_it_calls() {
    let files = crate_of(FLOATS, REACHES, true).expect("a translation");
    assert!(file(&files, "api.rs").contains("mir::pick!(f0_f(a0))"));
    let (own, copy) = file(&files, "mir.rs")
        .split_once("pub mod avx2 {")
        .expect("two copies");
    let features = "#[target_feature(enable = \"avx2,fma\")]\n";
    assert!(!own.contains(features), "{own}");
    // rustc takes no feature with the attribute, and compiles that function as a part of its callers.
    for (attribute, name) in [
        (features, "f0_f"),
        ("#[inline(always)]\n", "f1_g"),
        (features, "f2_h"),
    ] {
        let expected = format!("{attribute}pub unsafe fn {name}(");
        assert!(copy.contains(&expected), "{expected} isn't in {copy}");
    }
}

/// `f` calls the helper `g` itself, and `looped` is a root that does too.
const SHARED: &str = "\
fn c::f(_0: f64) -> f64 { let _1: f64 _1 = call c::g(_0) _1 = call c::looped(_1) return _1 }
fn c::looped(_0: f64) -> f64 { let _1: f64 block { loop { _1 = call c::g(_0) exit 1 } } return _1 }
fn c::g(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 return _1 }
";
const SHARED_ROOT: &str = "\"leaves\"\navx2-roots = [\"c::looped\"]";
const FEATURES: &str = "#[target_feature(enable = \"avx2,fma\")]\n";

/// The ordinary functions, the copies and what `pick!` calls.
fn sets(mir: &str) -> [&str; 3] {
    let (own, copies) = mir.split_once("pub mod avx2 {").expect("two copies");
    let (copies, entries) = copies.split_once("pub mod entry {").expect("entries");
    [own, copies, entries]
}

/// rustc takes no function with both attributes, so each way to call the helper has its own.
#[test]
fn a_shared_helper_has_an_entry_with_the_features_and_a_body_to_inline() {
    let files = crate_of_goal(FLOATS, SHARED, SHARED_ROOT, mir2rs::Goal::Speed).unwrap();
    let mir = file(&files, "mir.rs");
    let [own, copies, entries] = sets(mir);
    for name in ["f1_g", "f2_looped"] {
        assert!(own.contains(&format!("pick!({name}(")), "{name}: {own}");
    }
    assert!(
        own.contains("$crate::mir::avx2::entry::$function("),
        "{own}"
    );
    assert!(
        copies.contains("#[inline(always)]\npub unsafe fn f1_g("),
        "{copies}"
    );
    assert!(copies.contains(" = f1_g("), "{copies}");
    assert_eq!(
        entries.matches("pub unsafe fn ").count(),
        1,
        "only the helper needs another: {entries}"
    );
    let entry = format!("{FEATURES}pub unsafe fn f1_g(a0: f64) -> f64 {{\nsuper::f1_g(a0)\n}}\n");
    assert!(entries.contains(&entry), "{entries}");
    // All three are the same function of Rattle's, and the entry has none of its statements.
    let map = mir2rs::Map::parse(file(&files, mir2rs::MAP)).unwrap();
    for (part, statement, count) in [
        ("fn f1_g(", None, 3),
        ("mul_add", Some(0), 2),
        ("super::f1_g(", None, 1),
    ] {
        let lines: Vec<_> = mir
            .lines()
            .enumerate()
            .filter(|it| it.1.contains(part))
            .collect();
        assert_eq!(lines.len(), count, "{part}: {lines:?}");
        for (index, line) in lines {
            assert_eq!(map.at(index + 1), [("c::g", statement)], "{line}");
        }
    }
}

/// Another body would only be more to compile for these, or wouldn't be sound to inline.
#[test]
fn no_other_helper_gets_a_second_body() {
    let only_entered = "fn c::f(_0: f64) -> f64 { let _1: f64 _1 = call c::g(_0) return _1 }
        fn c::g(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 return _1 }";
    let not_always = SHARED.replace("hint inline_always", "hint inline");
    let recursive = SHARED.replace(
        "_1 = mul_add.any_nan f64 _0, _0, _0 return",
        "_1 = mul_add.any_nan f64 _0, _0, _0 _1 = call c::g(_1) return",
    );
    let addressed = SHARED.replacen(
        "let _1: f64 _1 = call c::g(_0)",
        "let _1: f64 let _2: raw_pointer _2 = function_pointer c::g _1 = call c::g(_0)",
        1,
    );
    let speed = mir2rs::Goal::Speed;
    for (case, mir, roots, goal, attributes) in [
        ("only entered", only_entered, "\"leaves\"", speed, ""),
        (
            "not always inline",
            &not_always,
            SHARED_ROOT,
            speed,
            "#[inline]\n",
        ),
        ("recursive", &recursive, SHARED_ROOT, speed, "#[inline]\n"),
        (
            "address taken",
            &addressed,
            SHARED_ROOT,
            speed,
            "#[inline]\n",
        ),
        (
            "for size",
            SHARED,
            SHARED_ROOT,
            mir2rs::Goal::Size,
            "#[inline]\n",
        ),
    ] {
        let files = crate_of_goal(FLOATS, mir, roots, goal).unwrap();
        let [own, copies, entries] = sets(file(&files, "mir.rs"));
        assert!(!entries.contains("fn "), "{case}: {entries}");
        let helper = own
            .lines()
            .find_map(|it| {
                it.strip_prefix("pub unsafe fn ")
                    .filter(|it| it.contains("_g("))
            })
            .and_then(|it| it.split('(').next())
            .expect(case);
        assert!(own.contains(&format!("pick!({helper}(")), "{case}: {own}");
        let expected = format!("{FEATURES}{attributes}pub unsafe fn {helper}(");
        assert!(copies.contains(&expected), "{case}: {copies}");
    }
}

/// A call from the loop would test again at each tile which way to turn it, and keep LLVM from turning several at once.
#[cfg(target_arch = "x86_64")]
#[test]
fn a_loop_specializes_a_helper_that_another_caller_enters() {
    let path = std::path::Path::new("../rattle/simd_tiles");
    let files = mir2rs::generate(mir2rs::load(path).unwrap(), mir2rs::Goal::Speed, None).unwrap();
    let [_, copies, entries] = sets(file(&files, "mir.rs"));
    let (_, entry) = entries.split_once("pub unsafe fn ").unwrap();
    let (helper, _) = entry.split_once('(').unwrap();
    assert!(helper.ends_with("_turn"), "{helper}");
    let calls = |own: &[String]| -> Vec<String> {
        let calls = own.iter().filter(|it| it.starts_with("call"));
        calls.cloned().collect()
    };
    // Each function of this module, by the end of its symbol.
    let of = |all: &[(String, Vec<String>)], module: &str, name: &str| {
        let found: Vec<_> = all
            .iter()
            .filter(|it| it.0.contains(module) && it.0.ends_with(name))
            .collect();
        assert_eq!(found.len(), 1, "{module} {name}: {found:?}");
        found[0].1.clone()
    };
    let all = instructions("simd_tiles");
    let looped = of(&all, "4avx2", "_turn_all");
    assert_eq!(calls(&looped), [""; 0], "{looped:#?}");
    assert!(looped.iter().any(|it| it.contains("%ymm")), "{looped:#?}");
    let entry = of(&all, "5entry", helper);
    assert_eq!(calls(&entry), [""; 0], "{entry:#?}");
    let other = of(&all, "3mir", "_turned");
    assert!(
        calls(&other)
            .iter()
            .any(|it| it.contains("5entry") && it.ends_with(helper)),
        "{other:#?}"
    );

    // What `mir2rs` wrote before, with and without a hint, still calls it from the loop.
    let body = format!("#[inline(always)]\npub unsafe fn {helper}(");
    assert_eq!(copies.matches(&body).count(), 1);
    for hint in ["", "#[inline]\n"] {
        let mut files = files.clone();
        let mir = files.iter_mut().find(|it| it.0 == "mir.rs").unwrap();
        let (own, avx2) = mir.1.split_once("pub mod avx2 {").unwrap();
        let avx2 = avx2.replacen(
            &body,
            &format!("{FEATURES}{hint}pub unsafe fn {helper}("),
            1,
        );
        mir.1 = format!("{own}pub mod avx2 {{{avx2}");
        let looped = of(&assembly(&files), "4avx2", "_turn_all");
        assert!(
            calls(&looped)
                .iter()
                .any(|it| it.contains("4avx2") && it.ends_with(helper)),
            "{hint:?}: {looped:#?}"
        );
    }
}

#[test]
fn recursive_and_address_taken_helpers_need_their_own_features() {
    let mir = "
        fn c::f(_0: f64) -> f64 {
            let _1: f64 let _2: raw_pointer
            _2 = function_pointer c::taken
            _1 = call c::taken(_0)
            _1 = call c::direct(_1)
            _1 = call c::first(_1)
            return _1
        }
        fn c::taken(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 return _1 }
        fn c::direct(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = call c::direct(_0) return _1 }
        fn c::first(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = call c::second(_0) return _1 }
        fn c::second(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = mul_add.any_nan f64 _0, _0, _0 _1 = call c::first(_1) return _1 }";
    let files = crate_of(FLOATS, mir, true).unwrap();
    let (own, copy) = file(&files, "mir.rs").split_once("pub mod avx2 {").unwrap();
    for name in ["taken", "direct", "first", "second"] {
        let signature = own
            .lines()
            .find(|line| line.starts_with("pub unsafe fn ") && line.contains(&format!("_{name}(")))
            .unwrap();
        assert!(
            own.contains(&format!("#[inline(always)]\n{signature}")),
            "{own}"
        );
        assert!(
            copy.contains(&format!(
                "#[target_feature(enable = \"avx2,fma\")]\n#[inline]\n{signature}"
            )),
            "{copy}"
        );
    }
}

/// The copies have other attributes than what they are copies of, and their lines are from the same statements.
#[test]
fn a_copy_has_its_own_lines() {
    let files = crate_of(FLOATS, REACHES, true).expect("a translation");
    let map = mir2rs::Map::parse(file(&files, mir2rs::MAP)).expect("mir2rs wrote it");
    for (part, path, number) in [
        ("mul_add", "c::g", Some(0)),
        ("fn f1_g(", "c::g", None),
        ("fn f0_f(", "c::f", None),
    ] {
        let lines = file(&files, "mir.rs").lines().enumerate();
        let own: Vec<_> = lines.filter(|it| it.1.contains(part)).collect();
        assert_eq!(own.len(), 2, "{part}: {own:?}");
        for (index, line) in own {
            assert_eq!(map.at(index + 1), [(path, number)], "{line}");
        }
    }
}

#[test]
fn a_crate_that_does_not_ask_has_one_copy() {
    let files = crate_of(FLOATS, REACHES, false).expect("a translation");
    assert!(file(&files, "api.rs").contains("mir::f0_f(a0)"));
    for (name, text) in &files[..3] {
        let other = ["avx2", "pick!"].into_iter().find(|it| text.contains(it));
        assert_eq!(other, None, "{name}");
    }
}

#[test]
fn a_copy_that_would_change_nothing_is_refused() {
    let message = "so `avx2 = true` does nothing";
    let plain = "fn c::f(_0: f64) -> f64 { return _0 }";
    let error = crate_of(FLOATS, plain, true).expect_err("no vector");
    assert!(error.contains(message), "{error}");
    let error =
        crate_of_goal(FLOATS, plain, r#""leaves""#, mir2rs::Goal::Speed).expect_err("no leaf");
    assert!(
        error.contains(r#"`avx2 = "leaves"` does nothing"#),
        "{error}"
    );
    // Rust's own closure is compiled once, so what calls it is too.
    let interface = "public_fn c::f {\nparameter x \"&mut (dyn FnMut() + Unconditional)\"\n}\n";
    let mir = "fn c::f(_0: t1) -> unit { term t0 = unit term t1 = core::object::MutDyn<t0>
                 let _1: f64 _1 = mul_add.any_nan f64 1:f64, 1:f64, 1:f64 return 0:unit }
               type core::object::MutDyn<t0> { variant(non_null, non_null) }";
    let error = crate_of(interface, mir, true).expect_err("a callback");
    assert!(error.contains(message) && error.contains("c::f"), "{error}");
}

/// A program may compare a pointer that a copy made with one of the plain functions'.
#[cfg(target_arch = "x86_64")]
#[test]
fn a_function_has_one_address_in_both_sets() {
    let mir = r#"
        fn c::f(_0: f64) -> f64 {
            let _1: f64 let _2: raw_pointer
            _1 = mul_add.any_nan f64 _0, _0, _0
            _2 = call c::direct() _2 = call c::opened() _2 = call c::stored()
            return _1
        }
        fn c::direct() -> raw_pointer { let _0: raw_pointer _0 = function_pointer c::g return _0 }
        fn c::opened() -> raw_pointer {
            term t0 = u32 term t1 = impl "c::one" let _0: raw_pointer let _1: non_null
            _1 = table_pointer t1
            with_witness _1: c::Named as t2 { _0 = function_pointer method t2.c::Named.0 }
            return _0
        }
        fn c::stored() -> raw_pointer {
            let _0: raw_pointer let _1: non_null
            _1 = static_pointer c::S _0 = load *(_1: raw_pointer) return _0
        }
        fn c::g(_0: f64) -> f64 { hint inline_always let _1: f64 _1 = mul_add.any_nan f64 _0, _0, 1:f64 return _1 }
        static c::S: raw_pointer { initial function c::g }
        impl "c::one" { trait c::Named term t0 = u32 part t0 method c::g }
    "#;
    let files = crate_of(FLOATS, mir, true).expect("a translation");
    let (own, copy) = file(&files, "mir.rs")
        .split_once("pub mod avx2 {")
        .expect("two copies");
    // The number that the one with this name has.
    let named = |name: &str| {
        let end = format!("_{name}(");
        let mut functions = own
            .lines()
            .filter_map(|it| it.strip_prefix("pub unsafe fn "));
        let name = functions.find(|it| it.contains(&end)).expect(name);
        name.split('(').next().expect("a name").to_owned()
    };
    assert!(
        !copy.contains("_g("),
        "a function that is only pointed to needs no copy"
    );
    let mut checks = String::new();
    for name in ["direct", "opened", "stored"].map(named) {
        assert!(copy.contains(&format!(" fn {name}(")), "{name}: {copy}");
        checks += &format!("(mir::{name}(), mir::avx2::{name}()),");
    }
    let folder = tempfile::tempdir().expect("a folder");
    for (name, text) in &files {
        let main = match *name {
            // Whoever has no AVX2 may not call a copy.
            "lib.rs" => format!(
                "\nfn main() {{ if simd::choice::has_avx2() {{ unsafe {{\n\
                 let all = [{checks}];\n\
                 for (own, copy) in all {{ assert_eq!((own, copy), (all[0].0, all[0].0)); }}\n}} }} }}\n"
            ),
            _ => String::new(),
        };
        std::fs::write(folder.path().join(name), text.clone() + &main).expect("a file");
    }
    // Only optimizing copies a function to each part of the crate that uses it, and it may also merge two that do the same.
    let program = folder.path().join("main");
    for level in ["-Copt-level=0", "-Copt-level=3"] {
        for command in [
            std::process::Command::new("rustc")
                .args([
                    "--edition",
                    "2024",
                    "-Cdebug-assertions=on",
                    "-Ccodegen-units=16",
                    level,
                    "-o",
                ])
                .args([&program, &folder.path().join("lib.rs")]),
            &mut std::process::Command::new(&program),
        ] {
            let output = command
                .current_dir(folder.path())
                .output()
                .expect("it starts");
            let errors = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{level}: {errors}");
        }
    }
}

/// Each function that rustc makes of a crate at full speed, with its instructions, for any CPU of this kind.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn instructions(name: &str) -> Vec<(String, Vec<String>)> {
    let folder = tempfile::tempdir().expect("a folder");
    let crate_folder = std::path::Path::new("../rattle").join(name);
    mir2rs::write(&crate_folder, folder.path(), mir2rs::Goal::Speed, None).expect("a translation");
    compiled(folder.path())
}

/// The same of the files of a crate.
#[cfg(target_arch = "x86_64")]
fn assembly(files: &[(&'static str, String); 6]) -> Vec<(String, Vec<String>)> {
    let folder = tempfile::tempdir().expect("a folder");
    for (name, text) in files {
        std::fs::write(folder.path().join(name), text).expect("a file");
    }
    compiled(folder.path())
}

/// The same of the crate in a folder.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn compiled(folder: &std::path::Path) -> Vec<(String, Vec<String>)> {
    let output = std::process::Command::new("rustc")
        .args(["--edition", "2024", "-O", "--crate-type", "lib", "--emit"])
        .args(["asm=lib.s", "lib.rs"])
        .current_dir(folder)
        .output()
        .expect("it starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    functions(&std::fs::read_to_string(folder.join("lib.s")).expect("its text"))
}

/// Each function of an assembly file, with its instructions.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn functions(text: &str) -> Vec<(String, Vec<String>)> {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines() {
        if let Some(label) = line.strip_suffix(':')
            && !label.starts_with(['.', '\t', ' '])
        {
            found.push((label.to_owned(), Vec::new()));
        } else if let Some(it) = line.strip_prefix('\t')
            && !it.starts_with('.')
            && let Some((_, own)) = found.last_mut()
        {
            own.push(it.to_owned());
        }
    }
    found
}

/// No answer shows a copy that was compiled without its features, which is only slow. One that leaks into what every CPU runs
/// is wrong only on an old one.
#[cfg(target_arch = "x86_64")]
#[test]
fn only_the_copies_have_instructions_of_avx2_and_fma() {
    for (name, expected) in [("wire_simd", "%ymm"), ("loudness", "vfmadd")] {
        let (mut count, mut has_own) = (0, false);
        for (function, own) in instructions(name) {
            // Rust's names have the length of each part.
            if function.contains("4avx2") {
                count += own.iter().filter(|it| it.contains(expected)).count();
                let slow = own.iter().find(|it| {
                    it.contains("core_arch") || it.starts_with("call") && it.contains("fma")
                });
                assert_eq!(slow, None, "{function} calls what is one instruction");
            } else {
                // All instructions for wide registers start so, and none that every x86-64 has.
                let leaked = own.iter().find(|it| it.starts_with('v'));
                assert_eq!(leaked, None, "{function} is for every CPU");
                has_own |= function.contains("3mir");
            }
        }
        assert!(count > 0, "no copy of {name} has {expected}");
        assert!(has_own, "{name} has code for every CPU");
    }
}

/// Its answers would be the same with the steps one by one, only later.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[test]
fn a_clamp_to_bytes_and_a_mean_of_bytes_are_an_instruction_each() {
    let functions = instructions("wire_simd");
    let has = |name: &str| {
        let mut all = functions.iter().flat_map(|(_, own)| own);
        all.any(|it| {
            let op = it.split_whitespace().next();
            // Apple puts the lane arrangement on the mnemonic (sqxtun.8b), Linux on the operands.
            #[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
            let op = op.and_then(|word| word.split('.').next());
            op == Some(name)
        })
    };
    let (expected, replaced) = if cfg!(target_arch = "x86_64") {
        (
            ["packuswb", "vpackuswb", "pavgb", "vpavgb"].as_slice(),
            ["pmaxsw", "vpmaxsw", "pminsw", "vpminsw"].as_slice(),
        )
    } else {
        (["sqxtun", "urhadd"].as_slice(), ["smax", "smin"].as_slice())
    };
    for it in expected {
        assert!(has(it), "no {it}");
    }
    // Nothing else there has a least or a greatest lane.
    for it in replaced {
        assert!(!has(it), "it still has {it}");
    }
}

/// Eight lanes of `f32` and four of `f64` take a comparison for each register, and none for a single lane. The answers would be
/// the same with a loop over the lanes, only later.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[test]
fn comparisons_of_floats_are_an_instruction_for_each_register() {
    const OPS: [(&str, &str); 6] = [
        ("Eq", "=="),
        ("Ne", "!="),
        ("Lt", "<"),
        ("Le", "<="),
        ("Gt", ">"),
        ("Ge", ">="),
    ];
    let folder = tempfile::tempdir().expect("a folder");
    for (name, mut text) in crate_of(FLOATS, REACHES, false).expect("a translation") {
        if name == "lib.rs" {
            for (float, bits, count) in [("f32", "i32", 8), ("f64", "i64", 4)] {
                for (op, operator) in OPS {
                    // As `mir2rs` writes it.
                    text += &format!(
                        "\n#[unsafe(no_mangle)] pub fn {op}_{float}(a: [{float}; {count}], b: [{float}; {count}]) -> [{bits}; {count}] {{
                            simd::zip(simd::BUILD, simd::Op::{op}, a, b, |a, b| if {{ a {operator} b }} {{ !(0 as {bits}) }} else {{ 0 }})
                        }}\n"
                    );
                }
            }
        }
        std::fs::write(folder.path().join(name), text).expect("a file");
    }
    check_float_assembly(folder.path(), |set, functions, scalar, registers| {
        for (float, suffix, lanes) in [("f32", "ps", "f32x4"), ("f64", "pd", "f64x2")] {
            for (op, _) in OPS {
                let name = format!("{op}_{float}");
                let (_, own) = functions
                    .iter()
                    .find(|it| it.0.trim_start_matches('_') == name)
                    .unwrap_or_else(|| panic!("no {name} for {set}"));
                let op = op.to_lowercase();
                let is_packed = |it: &str| match set {
                    "wasm" => it == format!("{lanes}.{op}"),
                    // Two of them are others with their operands the other way around.
                    "neon" => ["fcmeq", "fcmgt", "fcmge"].contains(&it.split('.').next().unwrap()),
                    _ => it.trim_start_matches('v').starts_with("cmp") && it.ends_with(suffix),
                };
                let mnemonics = || own.iter().filter_map(|it| it.split_whitespace().next());
                let found = mnemonics().filter(|it| is_packed(it)).count();
                assert_eq!(found, registers, "{name} for {set}: {own:#?}");
                let slow = mnemonics().find(|it| {
                    scalar.iter().any(|slow| it.starts_with(slow))
                        || it.contains("cmp") && (it.ends_with("ss") || it.ends_with("sd"))
                });
                assert_eq!(slow, None, "{name} for {set}: {own:#?}");
            }
        }
    });
}

/// Standalone rustc gets no build script. It must refuse by default even on a fixed compiler.
fn wasm_assembly(rustc: &mut std::process::Command) -> Option<std::process::Output> {
    let refused = rustc.output().unwrap();
    let errors = String::from_utf8_lossy(&refused.stderr);
    assert!(
        !refused.status.success() && errors.contains("https://github.com/kixel-ai/snek/issues/887"),
        "{errors}"
    );
    if !mir2rs::wasm_simd128_lshr_ok(
        std::process::Command::new("rustc"),
        "wasm32-unknown-unknown",
    )
    .unwrap()
    {
        return None;
    }
    Some(
        rustc
            .args(["--cfg", "mir2rs_wasm_simd128_lshr_ok"])
            .output()
            .unwrap(),
    )
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn check_float_assembly(
    folder: &std::path::Path,
    check: impl Fn(&str, &[(String, Vec<String>)], &[&str], usize),
) {
    // Compiler flags, scalar instructions and the number of registers in a 32-byte vector.
    let mut builds = vec![(
        "wasm",
        [
            "--target=wasm32-unknown-unknown",
            "-Ctarget-feature=+simd128",
        ]
        .as_slice(),
        ["f32.", "f64."].as_slice(),
        2,
    )];
    if cfg!(target_arch = "x86_64") {
        let scalar = ["ucomis", "comis", "vucomis", "vcomis"].as_slice();
        builds.push(("sse2", &["-Ctarget-cpu=x86-64"], scalar, 2));
        builds.push(("sse41", &["-Ctarget-feature=+sse4.1"], scalar, 2));
        builds.push(("avx2", &["-Ctarget-feature=+avx2"], scalar, 1));
    } else {
        builds.push(("neon", &[], &["fcmp", "fccmp"], 2));
    }
    for (set, flags, scalar, registers) in builds {
        let mut rustc = std::process::Command::new("rustc");
        rustc
            .args([
                "--edition=2024",
                "-O",
                "--crate-type=lib",
                "--emit=asm=lib.s",
            ])
            .args(flags)
            .arg("lib.rs")
            .current_dir(folder);
        let output = if set == "wasm" {
            let Some(output) = wasm_assembly(&mut rustc) else {
                continue;
            };
            output
        } else {
            rustc.output().expect("rustc starts")
        };
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{set}: {errors}");
        let text = std::fs::read_to_string(folder.join("lib.s")).expect("assembly");
        let functions = functions(&text);
        check(set, &functions, scalar, registers);
    }
}

/// Exercise EachLane itself. The pinned stdlib also expresses some of these as loops or selects.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[test]
fn float_operations_stay_in_registers() {
    let folder = tempfile::tempdir().unwrap();
    let mut mir = String::new();
    let mut lib = String::from("mod mir; mod rt; mod simd;\n");
    let mut entries = Vec::new();
    for (name, from, to, n, operation) in [
        ("abs_f32", "f32", "f32", 8, "abs.strict f32 _2"),
        ("abs_f64", "f64", "f64", 4, "abs.strict f64 _2"),
        ("min_f32", "f32", "f32", 8, "min.strict f32 _2, _3"),
        ("max_f32", "f32", "f32", 8, "max.strict f32 _2, _3"),
        ("min_f64", "f64", "f64", 4, "min.strict f64 _2, _3"),
        ("max_f64", "f64", "f64", 4, "max.strict f64 _2, _3"),
        ("from_i8", "i8", "f32", 8, "cast i8 -> f32 _2"),
        ("from_i16", "i16", "f32", 8, "cast i16 -> f32 _2"),
        (
            "from_i32",
            "i32",
            "f32",
            8,
            "rounding_cast.strict i32 -> f32 _2",
        ),
        (
            "from_u32",
            "u32",
            "f32",
            8,
            "rounding_cast.strict u32 -> f32 _2",
        ),
        ("to_i32", "f32", "i32", 8, "saturating_cast f32 -> i32 _2"),
        ("to_u32", "f32", "u32", 8, "saturating_cast f32 -> u32 _2"),
        ("bits", "f32", "u32", 8, "bit_cast f32 -> u32 _2"),
    ] {
        entries.push(name.to_owned());
        mir += &format!(
            "
            fn {name}(_0: t0, _1: t0) -> t1 {{
                hint inline
                term t0 = [{from}; {n}] term t1 = [{to}; {n}]
                term t2 = simd [{from}; {n}] term t3 = simd [{to}; {n}]
                let _2: t2 let _3: t2 let _4: t3 let _5: t1
                _2 = vector from_array _0
                _3 = vector from_array _1
                _4 = vector each_lane {operation}
                _5 = vector to_array _4
                return _5
            }}\n"
        );
        lib += &format!(
            "
            #[unsafe(no_mangle)]
            pub unsafe fn {name}(a: [{from}; {n}], b: [{from}; {n}]) -> [{to}; {n}] {{
                unsafe {{ mir::{name}(a, b) }}
            }}\n"
        );
    }
    let program = rattle_ir::parse::parse(&mir).unwrap();
    let text = mir2rs::translate_for_testing(&program, &entries).unwrap();
    assert!(!text.contains("array::from_fn"), "{text}");
    for (name, contents) in mir2rs::runtime() {
        std::fs::write(folder.path().join(name), contents).unwrap();
    }
    std::fs::write(folder.path().join("mir.rs"), text).unwrap();
    std::fs::write(folder.path().join("lib.rs"), lib).unwrap();

    check_float_assembly(folder.path(), |set, functions, scalar, registers| {
        for name in &entries {
            let (_, own) = functions
                .iter()
                .find(|it| it.0.trim_start_matches('_') == name)
                .unwrap_or_else(|| panic!("no {name} for {set}"));
            let packed = |line: &str| {
                let mut words = line.split_whitespace();
                let Some(op) = words.next() else { return false };
                let dest = words.next().unwrap_or_default();
                match set {
                    "neon" if name == "bits" => {
                        return dest.starts_with('q') && matches!(op, "str" | "stp" | "stur");
                    }
                    "neon" if !dest.starts_with('v') => return false,
                    "avx2" if !line.contains("%ymm") => return false,
                    "sse2" | "sse41" if !line.contains("%xmm") => return false,
                    _ => {}
                }
                let arm = op.split('.').next().unwrap();
                let x86 = op.trim_start_matches('v');
                let suffix = if name.ends_with("f64") { "pd" } else { "ps" };
                match (name.as_str(), set) {
                    ("bits", "wasm") => op == "v128.store",
                    ("bits", _) => x86.starts_with("mov"),
                    ("abs_f32" | "abs_f64", "wasm") => matches!(op, "f32x4.abs" | "f64x2.abs"),
                    ("abs_f32" | "abs_f64", "neon") => arm == "fabs",
                    ("abs_f32" | "abs_f64", _) => matches!(x86, "andps" | "andpd" | "pand"),
                    ("to_i32", "wasm") => op == "i32x4.trunc_sat_f32x4_s",
                    ("to_u32", "wasm") => op == "i32x4.trunc_sat_f32x4_u",
                    ("to_i32", "neon") => arm == "fcvtzs",
                    ("to_u32", "neon") => arm == "fcvtzu",
                    ("to_i32" | "to_u32", _) => x86 == "cvttps2dq",
                    ("from_u32", "wasm") => op == "f32x4.convert_i32x4_u",
                    ("from_u32", "neon") => arm == "ucvtf",
                    (it, "wasm") if it.starts_with("from_") => op == "f32x4.convert_i32x4_s",
                    (it, "neon") if it.starts_with("from_") => arm == "scvtf",
                    (it, _) if it.starts_with("from_") => x86 == "cvtdq2ps",
                    (_, "wasm") => matches!(op, "f32x4.lt" | "f32x4.gt" | "f64x2.lt" | "f64x2.gt"),
                    (_, "neon") => arm == "fcmgt",
                    _ => x86.starts_with("cmp") && x86.ends_with(suffix),
                }
            };
            let ops = || own.iter().filter_map(|it| it.split_whitespace().next());
            let count = own.iter().filter(|line| packed(line)).count();
            let needed = if name == "bits" && set == "neon" {
                1
            } else {
                registers
            };
            assert!(count >= needed, "{name} for {set}: {own:#?}");
            let slow = ops().find(|op| {
                scalar.iter().any(|slow| op.starts_with(slow))
                    || op.starts_with("call")
                    || *op == "bl"
                    || op.contains("ss2")
                    || op.contains("2ss")
                    || (op.contains("cmp") && (op.ends_with("ss") || op.ends_with("sd")))
                    || (name == "bits" && (op.contains("cvt") || op.contains("convert")))
            });
            assert_eq!(slow, None, "{name} for {set}: {own:#?}");
        }
    });
}

/// Uniform shifts stay a register operation for both optimizer goals on native SIMD targets.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[test]
fn uniform_shifts_are_register_operations_for_speed_and_size() {
    let interface = "public_fn c::f {\nparameter x \"[u16; 16]\"\nparameter amount \"u16\"\nresult \"[u16; 16]\"\n}\n";
    let mir = r#"
        fn c::splat(_0: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _1: t0
            _1 = vector each_lane _0
            return _1
        }
        fn c::shift(_0: t0, _1: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _0, _1
            return _2
        }
        fn c::f(_0: t3, _1: u16) -> t1 {
            term t0 = simd [u16; 16] term t1 = [u16; 16] term t2 = bool term t3 = [u16; 16]
            let _2: t0 let _3: t0 let _4: t0 let _5: t1 let _6: t2
            _2 = vector from_array _0
            _3 = call c::splat(_1)
            _6 = 1:bool
            block {
                loop {
                    _4 = call c::shift(_2, _3)
                    cond _6 { exit 1 }
                }
            }
            _5 = vector to_array _4
            return _5
        }
    "#;
    let byte_interface =
        "public_fn c::f {\nparameter x \"u8\"\nparameter amount \"u8\"\nresult \"[u8; 32]\"\n}\n";
    let byte_mir = r#"
        fn c::f(_0: u8, _1: u8) -> t1 {
            term t0 = simd [u8; 32] term t1 = [u8; 32]
            let _2: t0 let _3: t0 let _4: t1
            _2 = vector each_lane _0
            _3 = vector each_lane shr.wrapping u8 _2, _1
            _4 = vector to_array _3
            return _4
        }
    "#;
    for goal in [mir2rs::Goal::Speed, mir2rs::Goal::Size] {
        let files = crate_of_goal(interface, mir, false, goal).expect("a translation");
        let source = file(&files, "mir.rs");
        assert!(
            source.contains("simd::shift_scalar(SET, false"),
            "{goal:?}: {source}"
        );
        assert!(!source.contains("simd::shift(SET"), "{goal:?}: {source}");

        let byte_files =
            crate_of_goal(byte_interface, byte_mir, false, goal).expect("a byte translation");
        let byte_source = file(&byte_files, "mir.rs");
        assert!(
            byte_source.contains("simd::shift_scalar(SET, false"),
            "{goal:?}: {byte_source}"
        );
        assert!(
            !byte_source.contains("simd::shift(SET"),
            "{goal:?}: {byte_source}"
        );

        let folder = tempfile::tempdir().expect("a folder");
        for (name, text) in &files {
            std::fs::write(folder.path().join(name), text).expect("a file");
        }
        let output = std::process::Command::new("rustc")
            .args([
                "--edition",
                "2024",
                "-O",
                "--crate-type",
                "lib",
                "--emit",
                "asm=lib.s",
                "lib.rs",
            ])
            .current_dir(folder.path())
            .output()
            .expect("rustc starts");
        assert!(
            output.status.success(),
            "{goal:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let assembly = std::fs::read_to_string(folder.path().join("lib.s")).expect("assembly");
        let expected = if cfg!(target_arch = "x86_64") {
            ["psrlw", "vpsrlw"].as_slice()
        } else if cfg!(all(target_arch = "aarch64", target_vendor = "apple")) {
            // Apple LLVM spells a right shift by a negated count as `ushl`.
            ["ushr", "ushl"].as_slice()
        } else {
            // A negative register count shifts right. USHR takes an immediate.
            ["ushl"].as_slice()
        };
        assert!(
            assembly
                .lines()
                .any(|line| expected.iter().any(|it| line.contains(it))),
            "{goal:?}: no native shift in {assembly}"
        );
    }

    let files =
        crate_of_goal(interface, mir, false, mir2rs::Goal::Speed).expect("a wasm translation");
    let folder = tempfile::tempdir().expect("a folder");
    for (name, text) in &files {
        std::fs::write(folder.path().join(name), text).expect("a file");
    }
    let Some(output) = wasm_assembly(
        std::process::Command::new("rustc")
            .args([
                "--edition",
                "2024",
                "-O",
                "--target",
                "wasm32-unknown-unknown",
                "-Ctarget-feature=+simd128",
                "--crate-type",
                "lib",
                "--emit",
                "asm=lib.s",
                "lib.rs",
            ])
            .current_dir(folder.path()),
    ) else {
        return;
    };
    assert!(
        output.status.success(),
        "wasm32: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let assembly = std::fs::read_to_string(folder.path().join("lib.s")).expect("wasm assembly");
    assert!(
        assembly.contains("i16x8.shr_u"),
        "no wasm SIMD shift in {assembly}"
    );
}

#[test]
#[cfg(target_arch = "x86_64")]
fn avx2_without_fma_keeps_runtime_dispatch() {
    let folder = tempfile::tempdir().unwrap();
    for (name, mut text) in crate_of(FLOATS, REACHES, true).unwrap() {
        if name == "lib.rs" {
            text.push_str("\nuse mir::avx2; use simd::choice;\n");
        }
        std::fs::write(folder.path().join(name), text).unwrap();
    }
    let output = std::process::Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "-Ctarget-feature=+avx2,-fma",
            "lib.rs",
        ])
        .current_dir(folder.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
