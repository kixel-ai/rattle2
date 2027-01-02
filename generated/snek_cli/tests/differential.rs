//! Exercise the parser through its translated test program. The fixture uses
//! the argument patterns of snek/src/main.rs. No process environment is read.
#![cfg(not(miri))]

fn drive(args: &[&str], env: &[&str]) -> String {
    let input = format!("{}\n{}", env.join("\0"), args.join("\0"));
    String::from_utf8(snek_cli::replay(input.as_bytes())).unwrap()
}

fn accepted(args: &[&str]) {
    let out = drive(args, &[]);
    assert!(out.starts_with("ok\0"), "{args:?}: {out:?}");
}

fn rejected(args: &[&str], kind: &str) {
    let out = drive(args, &[]);
    assert_eq!(out.split('\0').next(), Some(kind), "{args:?}: {out:?}");
}

#[test]
fn global_typed_flags_and_env_precedence() {
    let args = ["-J04", "prove", "a", "--cache-days=0", "--json"];
    assert_eq!(
        drive(
            &args,
            &["SNEK_JOBS=bad", "SNEK_CACHE_GB=18", "SNEK_NO_CACHE=oFF"]
        ),
        "ok\0prove\0cache-days=0\0cache-gb=18\0crates=a\0jobs=4\0json=true\0recheck=false"
    );
    for falsey in ["", "0", "no", "n", "F", "fALse", "off"] {
        assert!(
            drive(&["prove"], &[&format!("SNEK_NO_CACHE={falsey}")]).ends_with("recheck=false")
        );
    }
    assert!(drive(&["prove", "--recheck"], &["SNEK_NO_CACHE=no"]).ends_with("recheck=true"));
    assert!(drive(&["prove"], &["SNEK_NO_CACHE=foo"]).ends_with("recheck=true"));
    assert_eq!(
        drive(&["prove"], &["SNEK_JOBS=0"]),
        "invalid value\0jobs\x000"
    );
    accepted(&["--jobs", "18446744073709551615", "list"]);
    accepted(&["list", "--cache-gb=4294967295"]);
    for text in ["0", "-1", "18446744073709551616", "1.5", ""] {
        rejected(&["prove", &format!("--jobs={text}")], "invalid value");
    }
    rejected(&["list", "--cache-gb=4294967296"], "invalid value");
    for target in ["mir", "x86_64-linux", "mir2llvm-hosted", "trial"] {
        accepted(&["status", "--target", target]);
    }
    rejected(&["status", "--target", "other"], "invalid value");
}

#[test]
fn repetitions_and_pass_through() {
    assert_eq!(
        drive(
            &[
                "check",
                "-jofoo,bar",
                "--only=baz",
                "-o",
                "last",
                "--",
                "--raw",
                "-j",
                "--"
            ],
            &[]
        ),
        "ok\0check\0cache-days=30\0cache-gb=20\0crates=--raw\0crates=-j\0crates=--\0json=true\0only=foo\0only=bar\0only=baz\0only=last"
    );
    accepted(&["prove", "--image=out", "--axiom", "one", "--axiom=two"]);
    accepted(&["lines", "-"]);
    rejected(&["lines"], "required");
    rejected(&["list", "one", "two"], "unexpected");
    rejected(&["list", "name", "--stale"], "conflict");
    rejected(&["check", "--only=x,,z"], "invalid value");
    rejected(&["check", "--only"], "missing value");
    rejected(&["check", "--only", "--json"], "missing value");
    rejected(&["check", "--json=true"], "unexpected value");
    rejected(&["check", "--json", "-j"], "duplicate");
    rejected(&["check", "--raw", "--json"], "conflict");
    rejected(&["check", "--other"], "unknown option");
    rejected(&["check", "-z"], "unknown option");
}

#[test]
fn modes_requirements_and_conflicts() {
    let modes = [
        "--write",
        "--check",
        "--tests",
        "--foreign",
        "--executable",
        "--o3",
        "--unproved",
    ];
    for first in modes {
        accepted(&["prove", first]);
        for second in modes {
            if first == second {
                continue;
            }
            rejected(&["prove", first, second], "conflict");
        }
        if first != "--foreign" {
            accepted(&["prove", first, "--hosted"]);
        }
        if first != "--write" {
            for limited in ["--stale", "--affected"] {
                rejected(&["prove", first, limited], "conflict");
            }
        }
    }
    for option in [
        "--upload",
        "--affected",
        "--stale",
        "--notes",
        "--no-fallback",
        "--hosted",
        "--bootstrap-cases",
        "--axiom=a",
    ] {
        rejected(&["prove", option], "requires");
    }
    rejected(&["prove", "--write", "--bootstrap-cases"], "requires");
    accepted(&["prove", "--write", "--bootstrap-cases", "a"]);
    accepted(&["prove", "--write", "--affected", "a", "--upload"]);
    accepted(&["prove", "--write", "--stale"]);
    accepted(&["prove", "--o3", "--notes", "--no-fallback"]);
    for (one, two) in [
        ("--stale", "a"),
        ("--stale", "--affected"),
        ("--upload", "--json"),
        ("--upload", "--raw"),
        ("--bootstrap-cases", "--stale"),
        ("--bootstrap-cases", "--affected"),
        ("--bootstrap-cases", "--upload"),
    ] {
        rejected(&["prove", "--write", one, two], "conflict");
    }
    for option in [
        "--write",
        "--check",
        "--tests",
        "--foreign",
        "--executable",
        "--o3",
        "--hosted",
    ] {
        rejected(&["prove", "--image=x", option], "conflict");
    }
    rejected(&["prove", "--hosted", "--foreign"], "conflict");
    rejected(
        &["prove", "--image=x", "--axiom=a", "--unproved"],
        "conflict",
    );
    for (one, two) in [
        ("--can-prove", "--llvm"),
        ("--can-prove", "--all"),
        ("--llvm", "--all"),
        ("--llvm", "--unsafe-rust-runner"),
        ("--llvm", "--runner=x"),
        ("--unsafe-rust-runner", "--runner=x"),
    ] {
        rejected(&["toolchain", one, two], "conflict");
    }
}

#[test]
fn nested_commands_and_stable_help() {
    rejected(&[], "missing command");
    rejected(&["rs"], "missing command");
    rejected(&["not-a-command"], "unknown command");
    rejected(&["rs", "bad"], "unknown command");
    rejected(&["rs emit", "crate"], "unknown command");
    rejected(&["rs", "emit"], "required");
    accepted(&["rs", "--jobs=1", "emit", "snek_cli"]);
    assert_eq!(drive(&["--version"], &[]), "snek 1.0\n");
    let help = "Emit Rust\n\nUsage: snek rs emit [OPTIONS] [CRATE]\n\nOptions:\n  -J, --jobs <N> [env: SNEK_JOBS]\n  --cache-days <DAYS> [env: SNEK_CACHE_DAYS] [default: 30]\n  --cache-gb <GB> [env: SNEK_CACHE_GB] [default: 20]\n  --out <FOLDER>\n  --export <PATH>\n  --size\n  --allow-stale-mir\n  --entries <PATH>...\n  -h, --help  Print help\n";
    assert_eq!(drive(&["rs", "emit", "--help"], &[]), help);
    assert_eq!(drive(&["help", "rs", "emit"], &["SNEK_JOBS=secret"]), help);
    assert!(drive(&["-h"], &[]).contains("Commands:\n  check  Try proofs"));
    assert_eq!(drive(&["check", "-jh"], &[]), drive(&["check", "-h"], &[]));
    assert!(drive(&["check", "-joh"], &[]).ends_with("only=h"));
    rejected(&["check", "-zh"], "unknown option");
}

#[test]
fn defaults_and_command_local_version() {
    assert!(drive(&["fmt", "rattle/slab"], &[]).contains("base=origin/main\0"));
    rejected(&["fmt", "--base", "origin/main", "rattle/slab"], "conflict");
    assert!(drive(&["-h"], &[]).contains("-V, --version  Print version"));
    assert_eq!(drive(&["-V"], &[]), "snek 1.0\n");
    rejected(&["test", "--version"], "unknown option");
    rejected(&["test", "-V"], "unknown option");
    rejected(&["ffi", "publish", "a", "--version"], "missing value");
    assert!(
        drive(
            &["ffi", "publish", "a", "--version", "1.0", "--lang", "go"],
            &[]
        )
        .ends_with("programs=publish\0programs=a\0version=1.0")
    );
}

#[test]
fn cargo_tail_and_alternative_inputs() {
    assert_eq!(
        drive(&["test", "--", "--nocapture", "--", "-j"], &[]),
        "ok\0test\0cache-days=30\0cache-gb=20\0cargo=--nocapture\0cargo=--\0cargo=-j"
    );
    accepted(&["test", "one", "two"]);
    rejected(&["test", "one", "--", "two"], "conflict");
    rejected(&["test", "--nocapture"], "unknown option");
    rejected(&["test", "--miri-budget", "--", "arg"], "conflict");
    rejected(&["lookup"], "required");
    accepted(&["lookup", "--rulesets"]);
    accepted(&["lookup", "a", "b", "--rulesets"]);
    accepted(&["lookup", "word"]);
    rejected(&["rs", "emit", "--entries"], "missing value");
    rejected(&["rs", "emit", "a", "--entries", "b"], "conflict");
    rejected(&["rs", "emit", "--entries", "a", "--size"], "requires");
    assert_eq!(
        drive(
            &[
                "rs",
                "emit",
                "--entries",
                "a",
                "b",
                "--entries",
                "c",
                "--allow-stale-mir"
            ],
            &[]
        ),
        "ok\0rs emit\0allow-stale-mir=true\0cache-days=30\0cache-gb=20\0entries=a\0entries=b\0entries=c"
    );
    accepted(&["rs", "emit", "a", "--size", "--export=x", "--export=y"]);
}
