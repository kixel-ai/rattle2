use super::*;

/// Linux with the feature `small`, not `big`.
pub(crate) fn linux() -> Conditions {
    let set = |names: &[&str]| names.iter().map(|&it| it.to_owned()).collect();
    let values = [
        ("target_os", vec!["linux"]),
        ("target_family", vec!["unix"]),
        ("target_pointer_width", vec!["64"]),
    ];
    let values = values.map(|(name, values)| {
        (
            name.to_owned(),
            values.into_iter().map(str::to_owned).collect(),
        )
    });
    Conditions {
        target: Target {
            on: set(&["unix"]),
            off: set(&["windows", "miri", "debug_assertions"]),
            values: values.into(),
        },
        features: [("small".to_owned(), true), ("big".to_owned(), false)].into(),
    }
}

#[test]
fn a_condition_is_true_or_false_or_about_tests() {
    let truth = |text| linux().truth(text).unwrap();
    assert_eq!(truth("unix"), Truth::True);
    assert_eq!(truth("not(unix)"), Truth::False);
    assert_eq!(truth("target_os = \"linux\""), Truth::True);
    assert_eq!(
        truth("any(\n    windows, // no\n    target_family = \"wasm\",\n)"),
        Truth::False
    );
    assert_eq!(truth("all(test, unix)"), Truth::Test);
    assert_eq!(truth("all(test, windows)"), Truth::False);
    assert_eq!(truth("any(test, not(unix))"), Truth::Test);
    assert_eq!(truth("not(test)"), Truth::NotTest);
    assert_eq!(truth("any(test, not(test))"), Truth::True);
    assert_eq!(truth("feature = \"small\""), Truth::True);
    assert_eq!(truth("feature = \"big\""), Truth::False);
    assert_eq!(truth("all()"), Truth::True);
    assert_eq!(truth("true"), Truth::True);
}

#[test]
fn an_unknown_name_is_an_error() {
    let error = |text| linux().truth(text).unwrap_err();
    assert_eq!(
        error("windoes"),
        "the target doesn't say whether `windoes` holds"
    );
    assert_eq!(
        error("target_arch = \"x86_64\""),
        "the target has no value for `target_arch`"
    );
    assert_eq!(
        error("feature = \"smal\""),
        "the crate has no feature `smal`"
    );
    assert_eq!(error("not(unix, test)"), "`not` with 2 conditions");
    assert_eq!(
        error("unix windows"),
        "`windows` after the condition `unix windows`"
    );
}

#[test]
fn two_conditions_hold_together() {
    assert_eq!(Truth::Test.and(Truth::True), Truth::Test);
    assert_eq!(Truth::Test.and(Truth::NotTest), Truth::False);
    assert_eq!(Truth::True.and(Truth::True), Truth::True);
}
