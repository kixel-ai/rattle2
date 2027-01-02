//! Positive control from llc -O3 -mattr=+simd128 on the six loops expressed as vector loads,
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
        ("probe_u8_8_var:", "other:"),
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
    // Dropping the zero-extension mask from `probe_u8_8_var` specifically must fail.
    let (before, u8_8_var) = GOOD.split_once("probe_u8_8_var:").unwrap();
    let unmasked = format!(
        "{before}probe_u8_8_var:{}",
        u8_8_var.replacen("i32.const 255\ni32.and\nlocal.tee 0\n", "", 1)
    );
    assert_eq!(wasm_body(&unmasked, "probe_u8_8_var", 8, 8), Some(false));
    assert!(!wasm_safe(&unmasked));
}

#[test]
fn build_and_cleanup_errors_never_hide_each_other() {
    use std::io::{Error, ErrorKind};
    assert_eq!(
        finish_wasm_assembly(Ok("asm".into()), Ok(())).unwrap(),
        "asm"
    );
    let build_only = finish_wasm_assembly(Err(Error::other("compile boom")), Ok(())).unwrap_err();
    assert_eq!(build_only.to_string(), "compile boom");
    let cleanup_only = finish_wasm_assembly(
        Ok("asm".into()),
        Err(Error::new(ErrorKind::PermissionDenied, "cleanup boom")),
    )
    .unwrap_err();
    assert_eq!(cleanup_only.kind(), ErrorKind::PermissionDenied);
    assert!(cleanup_only.to_string().contains("cleanup boom"));
    let both = finish_wasm_assembly(
        Err(Error::other("compile boom")),
        Err(Error::new(ErrorKind::NotFound, "cleanup boom")),
    )
    .unwrap_err();
    let text = both.to_string();
    assert!(text.contains("compile boom"), "{text}");
    assert!(text.contains("cleanup boom"), "{text}");

    #[cfg(unix)]
    {
        let mut fake = Command::new("sh");
        fake.args([
            "-c",
            "out=''; prev=''; for a in \"$@\"; do if [ \"$prev\" = -o ]; then out=\"$a\"; fi; prev=\"$a\"; done; rm -rf \"$(dirname \"$out\")\"; echo 'synthetic compile error' >&2; exit 1",
            "fake-rustc",
        ]);
        let error = wasm_assembly(fake, "wasm32-wasip1", "3").unwrap_err();
        let text = error.to_string();
        assert!(text.contains("synthetic compile error"), "{text}");
        assert!(text.contains("probe cleanup also failed"), "{text}");
    }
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
        // Verify why 4-lane `[u8; 4]` and `[u16; 4]` loops are omitted from `WASM_SHIFTS`:
        // rustc 1.100.1 -O3 keeps them scalar (no `v128.store*`). If a newer rustc starts
        // vectorizing them, add them to `WASM_SHIFTS`.
        let folder = tempfile::tempdir().unwrap();
        let four_lane_src = "\
            #![no_std]\n\
            #[unsafe(no_mangle)] pub fn p_u8_4_c(by: &[u8; 4], out: &mut [u8; 4]) { for i in 0..4 { out[i] = 128u8 >> (by[i] & 7); } }\n\
            #[unsafe(no_mangle)] pub fn p_u8_4_v(x: u32, by: &[u8; 4], out: &mut [u8; 4]) { for i in 0..4 { out[i] = (x as u8) >> (by[i] & 7); } }\n\
            #[unsafe(no_mangle)] pub fn p_u16_4_c(by: &[u16; 4], out: &mut [u16; 4]) { for i in 0..4 { out[i] = 32768u16 >> (by[i] & 15); } }\n\
            #[unsafe(no_mangle)] pub fn p_u16_4_v(x: u32, by: &[u16; 4], out: &mut [u16; 4]) { for i in 0..4 { out[i] = (x as u16) >> (by[i] & 15); } }\n";
        let src_path = folder.path().join("four.rs");
        let asm_path = folder.path().join("four.s");
        std::fs::write(&src_path, four_lane_src).unwrap();
        assert!(
            rustc()
                .args([
                    "--edition=2024",
                    "--crate-type=lib",
                    "-Copt-level=3",
                    "--target",
                    target,
                    "-Ctarget-feature=+simd128",
                    "--emit=asm",
                ])
                .arg(&src_path)
                .arg("-o")
                .arg(&asm_path)
                .status()
                .unwrap()
                .success()
        );
        let four_asm = std::fs::read_to_string(&asm_path).unwrap();
        assert!(!four_asm.contains("v128.store"), "{four_asm}");
        assert!(four_asm.contains("i32.store8"), "{four_asm}");
        assert!(four_asm.contains("i32.store16"), "{four_asm}");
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
    let cwd = tempfile::tempdir().unwrap();
    for (arch, features, probe) in [
        ("wasm32", "simd128,bulk-memory", true),
        ("wasm32", "bulk-memory,simd128", true),
        ("wasm32", "relaxed-simd128", false),
        ("wasm64", "simd128", false),
    ] {
        let output = Command::new(&script)
            .current_dir(cwd.path())
            .env("CARGO_CFG_TARGET_ARCH", arch)
            .env("CARGO_CFG_TARGET_FEATURE", features)
            .env("RUSTC", "rustc")
            .env("TARGET", "invalid-probe-target")
            .env("OUT_DIR", "")
            .output()
            .unwrap();
        assert!(output.status.success());
        let said = String::from_utf8(output.stdout).unwrap();
        assert!(said.contains("cargo::rerun-if-changed=build.rs"), "{said}");
        assert!(
            said.contains("cargo::rerun-if-changed=src/wasm.rs"),
            "{said}"
        );
        assert!(said.contains("cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)"));
        assert!(!said.contains("cargo::rustc-cfg="));
        assert_eq!(said.contains("cargo::warning="), probe, "{said}");
        assert_eq!(said.contains("invalid-probe-target"), probe, "{said}");
        // Empty OUT_DIR must fall back to temp_dir and never create probe folders in CWD.
        assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
    }
    // Unset or empty RUSTC falls back to `rustc` on PATH instead of spawning "".
    for rustc_env in [None, Some("")] {
        let mut cmd = Command::new(&script);
        cmd.current_dir(cwd.path())
            .env("CARGO_CFG_TARGET_ARCH", "wasm32")
            .env("CARGO_CFG_TARGET_FEATURE", "simd128")
            .env("TARGET", "invalid-probe-target")
            .env("OUT_DIR", "");
        match rustc_env {
            None => cmd.env_remove("RUSTC"),
            Some(val) => cmd.env("RUSTC", val),
        };
        let output = cmd.output().unwrap();
        assert!(output.status.success());
        let said = String::from_utf8(output.stdout).unwrap();
        assert!(said.contains("cargo::warning="), "{said}");
        assert!(said.contains("invalid-probe-target"), "{said}");
        assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
    }
}
