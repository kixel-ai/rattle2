//! Which Rust trait bounds hold and which comparisons must be refused.

use rattle_ir::pkg::Package;
use std::path::Path;

#[allow(dead_code)]
mod rustc;

fn fixture() -> Package {
    rattle_ir::proof::package(Path::new("../rattle/mir2rs_portability")).expect("portability")
}

fn exports() -> [String; 3] {
    ["query", "level", "label"].map(|name| format!("mir2rs_portability::equality::{name}"))
}

#[test]
fn a_float_does_not_gain_eq_and_a_translated_comparison_does_not_supply_a_hash() {
    let refused = [
        ("Level", "Eq"),
        ("Level", "Hash"),
        ("TimeRange", "Hash"),
        ("Scope", "Hash"),
        ("Query", "Hash"),
    ];
    let mut lines = vec![String::from(
        "use core::hash::Hash; fn yes() { fn eq<T: Eq>() {} fn partial<T: PartialEq>() {} partial::<Level>(); eq::<TimeRange>(); eq::<Scope>(); eq::<Label<'_>>(); eq::<Query>(); }",
    )];
    for (index, (ty, bound)) in refused.iter().enumerate() {
        lines.push(format!(
            "fn no{index}() {{ fn need<T: {bound}>() {{}} need::<{ty}>(); }}"
        ));
    }
    let errors = rustc::errors(fixture(), &exports(), &lines);
    assert_eq!(errors.len(), refused.len(), "{errors:?}");
    for (index, (ty, bound)) in refused.iter().enumerate() {
        assert!(
            errors.iter().any(|(line, error)| *line == index + 1
                && error.contains("E0277")
                && error.contains(ty)
                && error.contains(bound)),
            "{errors:?}"
        );
    }
}

#[test]
fn comparisons_need_a_monomorphic_method_and_the_declared_traits() {
    let original = fixture();
    let level = "mir2rs_portability::equality::Level";
    let method = &original.interface.types[level]
        .equality
        .as_ref()
        .expect("comparison")
        .method_path;
    for why in [
        "another number of generic arguments",
        "isn't in the input",
        "expected two shared addresses and a bool result",
        "without Eq",
    ] {
        let mut package = original.clone();
        let eq = package
            .interface
            .types
            .get_mut(level)
            .unwrap()
            .equality
            .as_mut()
            .unwrap();
        match why {
            "another number of generic arguments" => {
                package
                    .program
                    .functions
                    .get_mut(method)
                    .unwrap()
                    .generics
                    .parameters = 1
            }
            "isn't in the input" => {
                package.program.functions.remove(method);
            }
            "without Eq" => eq.is_eq = true,
            _ => eq.method_path = exports()[1].clone(),
        }
        let path = eq.method_path.clone();
        let error = rustc::generate(package, &exports()).expect_err(why);
        assert!(error.contains(why) && error.contains(&path), "{error}");
    }
}
