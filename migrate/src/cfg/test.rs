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
            off: set(&["windows", "miri", "debug_assertions", "test"]),
            values: values.into(),
        },
        features: [("small".to_owned(), true), ("big".to_owned(), false)].into(),
    }
}

#[test]
fn a_condition_is_true_or_false() {
    let holds = |text| linux().holds(text).unwrap();
    assert!(holds("unix"));
    assert!(!holds("not(unix)"));
    assert!(holds("target_os = \"linux\""));
    assert!(!holds(
        "any(\n    windows, // no\n    target_family = \"wasm\",\n)"
    ));
    assert!(!holds("all(test, unix)"));
    assert!(!holds("all(test, windows)"));
    assert!(!holds("any(test, not(unix))"));
    assert!(holds("not(test)"));
    assert!(holds("any(test, not(test))"));
    assert!(holds("feature = \"small\""));
    assert!(!holds("feature = \"big\""));
    assert!(holds("all()"));
    assert!(holds("true"));
}

#[test]
fn an_unknown_name_is_an_error() {
    let error = |text| linux().holds(text).unwrap_err();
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
