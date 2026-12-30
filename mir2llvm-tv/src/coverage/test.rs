use super::*;

#[test]
fn unreached_symbols_do_not_share_a_path_allowlist_entry() {
    let mut entry = Entry::new("fixture", Target::LinuxX64);
    entry.others.insert((Kind::Unreached, "f1.generic".into()));
    let verdicts = vec![
        Verdict {
            kind: Kind::Unreached,
            name: "f1.generic".into(),
            path: "generic".into(),
            findings: Vec::new(),
        },
        Verdict {
            kind: Kind::Unreached,
            name: "f2.generic".into(),
            path: "generic".into(),
            findings: Vec::new(),
        },
    ];
    assert!(compare(&entry, &verdicts[..1], false, true));
    assert!(!compare(&entry, &verdicts, false, true));
    entry.others = BTreeSet::from([(Kind::Unreached, "generic".into())]);
    assert!(!compare(&entry, &verdicts, false, true));
}

#[test]
fn keys_that_a_run_would_ignore_are_refused() {
    let snek = [Target::LinuxX64, Target::Wasm32];
    let count = |text: &str, targets: &[Target]| parse(text, targets).map(|it| it.len());
    let refused = |text: &str, targets: &[Target], why: &str| {
        let result = count(text, targets);
        assert!(
            result.as_ref().is_err_and(|it| it.contains(why)),
            "{text}: {result:?}"
        );
    };
    for (key, value, gate, sweep) in [
        ("native", "[\"linux-arm64\"]", 3, 11),
        ("simd", "true", 4, 13),
        ("units", "4", 3, 13),
    ] {
        let text = format!("[fixture]\n{key} = {value}\n");
        assert_eq!(count(&text, &TARGETS), Ok(gate));
        assert_eq!(count(&text, &[]), Ok(sweep));
        refused(&text, &snek, key);
    }
    let arm = "[fixture.linux-arm64]\nunreached = [\"f1.generic\"]\n";
    assert_eq!(count(arm, &snek), Ok(2));
    for targets in [TARGETS.as_slice(), &[]] {
        refused(arm, targets, "linux-arm64");
    }
    for targets in [TARGETS.as_slice(), &[], &snek] {
        refused("[fixture]\nweb = true\n", targets, "wasm32 table");
        assert!(count("[fixture.wasm32]\nweb = true\n", targets).is_ok());
    }
}

#[test]
fn only_the_repository_gate_has_exemptions() {
    let snek = [Target::LinuxX64, Target::Wasm32];
    for key in ["shadow-exempt = [\"a\"]", "[excluded]\na = \"b\""] {
        assert_eq!(parse(key, &TARGETS).map(|it| it.len()), Ok(0));
        assert!(parse(key, &snek).is_err_and(|it| it.contains("own gate")));
    }
}
