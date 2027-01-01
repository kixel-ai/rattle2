//! Positive control from llc -O3 -mattr=+simd128 on the five loops expressed as vector loads,
//! explicit i32 zero extension and shifts, and lane inserts (comments and whitespace stripped).
use std::process::Command;
include!("../../mir2rs-rt/src/wasm.rs");

const GOOD: &str = include_str!("wasm/positive.s");

#[test]
fn every_shift_needs_a_narrow_left_operand() {
    assert!(wasm_safe(GOOD));
    for (from, to) in [
        ("i32.const 128", "i32.const -128"),
        ("i32.const 32768", "i32.const -32768"),
        ("i32.const 255", "i32.const 511"),
        ("i32.const 65535", "i32.const 131071"),
        ("local.tee 0", "local.tee 1"),
        ("v128.store64_lane", "v128.store"),
        ("probe_u8_8_const:", "other:"),
        ("i32.shr_u", "i32.shr_s"),
        ("end_function", ""),
        ("local.get 1", "local.get 100"),
    ] {
        assert!(!wasm_safe(&GOOD.replacen(from, to, 1)), "{from} -> {to}");
    }
    assert!(!wasm_safe(GOOD.rsplit_once("end_function").unwrap().0));
    assert!(!wasm_safe(""));
    // The local may be reused. A negative constant unrelated to the LHS doesn't disqualify the shift.
    assert!(wasm_safe(
        &GOOD.replace("local.tee 0", "local.set 0\nlocal.get 0")
    ));
    assert!(wasm_safe(
        &GOOD.replace("i32.const 7", "i32.const -1\ni32.and\ni32.const 7")
    ));
    assert!(wasm_safe(&GOOD.replace(
        "i32.const 255\ni32.and",
        "i8x16.splat\ni8x16.extract_lane_u 0"
    )));
}

#[test]
fn pinned_rustc_miscompiles_constants_and_variables_and_scalar_output_is_inconclusive() {
    let target = "wasm32-wasip1";
    let rustc = || Command::new("rustc");
    let version = rustc().arg("-V").output().unwrap();
    let fast = wasm_assembly(rustc(), target, "3").unwrap();
    if version.stdout.starts_with(b"rustc 1.100.1 ") {
        for (name, bits, lanes) in WASM_SHIFTS {
            assert_eq!(wasm_body(&fast, name, bits, lanes), Some(false), "{name}");
        }
        let scalar = wasm_assembly(rustc(), target, "2").unwrap();
        let body = scalar
            .split_once("probe_u8_16_const:")
            .unwrap()
            .1
            .split_once("end_function")
            .unwrap()
            .0;
        assert!(body.contains("i32.store8") && !body.contains("v128.store"));
        assert!(!wasm_safe(&scalar));
    }
    assert_eq!(
        mir2rs::wasm_simd128_lshr_ok(rustc(), target).unwrap(),
        wasm_safe(&fast)
    );
}

/// Each compiles the same crate, whose temporary files have the same names.
#[test]
fn probes_can_run_at_the_same_time() {
    let probe = || wasm_assembly(Command::new("rustc"), "wasm32-wasip1", "3").unwrap();
    let alone = probe();
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| [probe(), probe(), probe()]))
            .collect();
        for it in all {
            assert!(it.join().unwrap().iter().all(|it| *it == alone));
        }
    });
}

#[test]
fn runtime_script_reports_probe_errors_and_only_probes_wasm_simd128() {
    let folder = tempfile::tempdir().unwrap();
    let script = folder.path().join("build");
    assert!(
        Command::new("rustc")
            .args(["--edition=2024", "../mir2rs-rt/build.rs", "-o"])
            .arg(&script)
            .status()
            .unwrap()
            .success()
    );
    for (arch, features, probe) in [
        ("wasm32", "simd128,bulk-memory", true),
        ("wasm32", "bulk-memory,simd128", true),
        ("wasm32", "relaxed-simd128", false),
        ("wasm64", "simd128", false),
    ] {
        let output = Command::new(&script)
            .env("CARGO_CFG_TARGET_ARCH", arch)
            .env("CARGO_CFG_TARGET_FEATURE", features)
            .env("RUSTC", "rustc")
            .env("TARGET", "invalid-probe-target")
            .output()
            .unwrap();
        assert!(output.status.success());
        let said = String::from_utf8(output.stdout).unwrap();
        assert!(said.contains("cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)"));
        assert!(!said.contains("cargo::rustc-cfg="));
        assert_eq!(said.contains("cargo::warning="), probe, "{said}");
        assert_eq!(said.contains("invalid-probe-target"), probe, "{said}");
    }
}
