//! Translates a few functions that no crate of ours has the like of, and runs them.

use std::path::Path;
use std::process::Command;

/// The Rust of these functions of this MIR.
fn translate(mir: &str, entries: &[String]) -> Result<String, String> {
    mir2rs::translate_for_testing(&rattle_ir::parse::parse(mir)?, entries)
}

/// Builds this MIR's functions and `main` with rustc's checks for undefined behavior, and gives what it prints.
#[track_caller]
fn run(mir: &str, entries: &[&str], main: &str) -> String {
    let (folder, program) = build(mir, entries, main);
    succeeds(&mut Command::new(program), folder.path())
}

/// The program of [`run`], in a folder that lasts as long as the first of these.
#[track_caller]
fn build(mir: &str, entries: &[&str], main: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let entries: Vec<String> = entries.iter().map(|it| it.to_string()).collect();
    let translated = translate(mir, &entries).expect("a translation");
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    write("mir.rs", &translated);
    for (name, text) in mir2rs::runtime() {
        write(name, &text);
    }
    write(
        "main.rs",
        &format!(
            "mod mir;\n#[allow(warnings)]\nmod rt;\n#[allow(warnings)]\nmod simd;\nfn main() {{ unsafe {{ {main} }} }}\n"
        ),
    );
    let program = folder.path().join("main");
    succeeds(
        Command::new("rustc")
            .args(["--edition", "2024", "-Cdebug-assertions=on", "-o"])
            .args([&program, &folder.path().join("main.rs")]),
        folder.path(),
    );
    (folder, program)
}

/// Rattle proves that none of these happens, and a debug build stops where one does. A cast that doesn't fit is undefined in
/// Rust, and an amount of 2^64 would be 0 if it were cut to 64 bits.
#[test]
fn a_debug_build_stops_at_what_the_proof_excludes() {
    let mir = "
        fn shl(_0: u128, _1: u128) -> u128 { let _2: u128 _2 = shl.strict u128 _0, _1 return _2 }
        fn shr(_0: u32, _1: i128) -> u32 { let _2: u32 _2 = shr.strict u32 _0, _1 return _2 }
        fn funnel(_0: u32, _1: u128) -> u32 { let _2: u32 _2 = intrinsic funnel_shl<u32>(_0, _0, _1) return _2 }
        fn signed(_0: f64) -> i32 { let _1: i32 _1 = cast f64 -> i32 _0 return _1 }
        fn unsigned(_0: f32) -> u8 { let _1: u8 _1 = cast f32 -> u8 _0 return _1 }
        fn word(_0: f64) -> usize { let _1: usize _1 = cast f64 -> usize _0 return _1 }";
    let entries = ["shl", "shr", "funnel", "signed", "unsigned", "word"];
    let fits = [
        ("shl(1, 127)", "170141183460469231731687303715884105728"),
        ("shr(8, 3)", "1"),
        ("funnel(3, 31)", "2147483649"),
        ("signed(-7.9)", "-7"),
        ("unsigned(255.5)", "255"),
        ("word(4294967295.5)", "4294967295"),
    ];
    let stops = [
        "shl(1, 128)",
        "shl(1, 1 << 64)",
        "shr(8, 1 << 64)",
        "shr(8, -1)",
        "funnel(3, 32)",
        "funnel(3, 1 << 64)",
        "signed(f64::NAN)",
        "signed(1e30)",
        "signed(2147483648.0)",
        "signed(f64::NEG_INFINITY)",
        "unsigned(-1.0)",
        "unsigned(256.0)",
        "word(f64::NAN)",
        "word(-1.0)",
    ];
    let calls = fits.iter().map(|it| it.0).chain(stops);
    let arms: String = calls
        .map(|it| format!("{it:?} => println!(\"{{}}\", mir::{it}),"))
        .collect();
    let main = format!(
        "match std::env::args().nth(1).unwrap().as_str() {{ {arms} it => panic!(\"{{it}}\") }}"
    );
    let (folder, program) = build(mir, &entries, &main);
    for (call, result) in fits {
        let printed = succeeds(Command::new(&program).arg(call), folder.path());
        assert_eq!(printed.trim(), result, "{call}");
    }
    for call in stops {
        let output = Command::new(&program).arg(call).output();
        let output = output.expect("it starts");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{call} gives {output:?}");
        assert!(errors.contains("unsafe precondition"), "{call}: {errors}");
    }
}

/// Return false only after seeing the intended refusal, never run a stale wasm file.
fn compile_wasi(path: &Path, level: &str, simd: bool) -> bool {
    static SAFE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        mir2rs::wasm_simd128_lshr_ok(Command::new("rustc"), "wasm32-wasip1").unwrap()
    });
    let mut rustc = Command::new("rustc");
    rustc
        .args(["--edition=2024", "--target=wasm32-wasip1", level, "main.rs"])
        .current_dir(path);
    if simd {
        rustc.arg("-Ctarget-feature=+simd128");
        if !*SAFE {
            let output = rustc.output().unwrap();
            let errors = String::from_utf8_lossy(&output.stderr);
            assert!(
                !output.status.success()
                    && errors.contains("https://github.com/kixel-ai/snek/issues/887"),
                "{errors}"
            );
            return false;
        }
        rustc.args(["--cfg", "mir2rs_wasm_simd128_lshr_ok"]);
    } else {
        rustc.arg("-Ctarget-feature=-simd128");
    }
    succeeds(&mut rustc, path);
    true
}

/// Even an unused lane must fit before a float can be converted without saturation.
#[test]
fn float_lane_bounds_are_checked_in_debug_and_on_wasm32() {
    let mut mir = String::new();
    for (name, op, to) in [
        ("signed", "cast", "i32"),
        ("unsigned", "truncating_cast", "u32"),
    ] {
        mir += &format!(
            "
            fn {name}(_0: t0) -> {to} {{
                term t0 = [f32; 4] term t1 = simd [f32; 4]
                term t2 = simd [{to}; 4] term t3 = [{to}; 4]
                let _1: t1 let _2: t2 let _3: t3 let _4: {to}
                _1 = vector from_array _0
                _2 = vector each_lane {op} f32 -> {to} _1
                _3 = vector to_array _2
                _4 = extract _3.0.0
                return _4
            }}"
        );
    }
    let main = r#"
        match std::env::args().nth(1).as_deref() {
            Some("nan") => { mir::signed([0.0, 1.0, f32::NAN, 2.0]); }
            Some("high") => { mir::signed([0.0, 1.0, 2.0, 2147483648.0]); }
            Some("low") => { mir::unsigned([0.0, -1.0, 1.0, 2.0]); }
            None => {
                assert_eq!(mir::signed([-1.75, -2147483648.0, 0.0, 1.0]), -1);
                assert_eq!(mir::unsigned([1.75, -0.99, 0.0, 4294967040.0]), 1);
            }
            _ => unreachable!(),
        }
    "#;
    let (folder, program) = build(&mir, &["signed", "unsigned"], main);
    let path = folder.path();
    if !compile_wasi(path, "-O", true) {
        compile_wasi(path, "-O", false);
    }
    for wasm in [false, true] {
        let command = || {
            if wasm {
                let mut run = Command::new("wasmtime");
                run.arg("main.wasm");
                run
            } else {
                Command::new(&program)
            }
        };
        let reason = if wasm {
            "arithmetic that Rattle proved only for 64-bit targets has overflowed"
        } else {
            "unsafe precondition"
        };
        succeeds(&mut command(), path);
        for arg in ["nan", "high", "low"] {
            let result = command().arg(arg).current_dir(path).output().unwrap();
            let errors = String::from_utf8_lossy(&result.stderr);
            assert!(
                !result.status.success() && errors.contains(reason),
                "{arg}: {errors}"
            );
        }
    }
}

/// Even ordinary Rust loops can reach the same vector shifts. Keep the splat and amounts
/// opaque at the call site, and compare with arithmetic in a wider type on the host.
#[test]
fn scalar_loops_shift_narrow_unsigned_values_on_wasm32() {
    let mut main = String::from("use std::hint::black_box;\n");
    let mut wanted = String::new();
    for bits in [8, 16] {
        let top = 1u32 << (bits - 1);
        let mask = 2 * top - 1;
        let amounts: Vec<u32> = (0..64).map(|i| (i * 7) % bits).collect();
        for (kind, input) in [("constant", top), ("variable", 0xffff_8183)] {
            let value = if kind == "constant" {
                format!("{top}u{bits}")
            } else {
                format!("(x as u{bits})")
            };
            for (op, expression) in [
                (
                    "strict",
                    format!("unsafe {{ rt::Int::shr({value}, k as u64) }}"),
                ),
                ("wrap", format!("{value}.wrapping_shr(k)")),
                ("rotate", format!("{value}.rotate_right(k)")),
                ("divide", format!("{value} / (1u{bits} << k)")),
                ("wide", format!("(({value} as u32) >> k) as u{bits}")),
            ] {
                let name = format!("{op}_{kind}_{bits}");
                main += &format!(
                    r#"
                    #[inline(never)]
                    fn {name}(x: u32, by: &[u{bits}], out: &mut [u{bits}]) {{
                        for (dst, amount) in out.iter_mut().zip(by) {{
                            let k = (*amount & {last}) as u32;
                            *dst = {expression};
                        }}
                    }}
                    let mut out = [0; 64];
                    {name}(black_box({input}), black_box(&{amounts:?}), &mut out);
                    println!("{name} {{out:?}}");
                "#,
                    last = bits - 1
                );
                let x = input & mask;
                let answers: Vec<_> = amounts
                    .iter()
                    .map(|k| {
                        let low = x / (1 << k);
                        if op == "rotate" {
                            low | ((x << (bits - k)) & mask)
                        } else {
                            low
                        }
                    })
                    .collect();
                wanted += &format!("{name} {answers:?}\n");
            }
        }
    }
    let (folder, program) = build(
        "fn identity(_0: u8) -> u8 { return _0 }",
        &["identity"],
        &main,
    );
    let path = folder.path();
    assert_eq!(succeeds(&mut Command::new(program), path), wanted);
    for level in ["-Copt-level=0", "-Copt-level=2", "-Copt-level=3"] {
        for simd in [false, true] {
            if compile_wasi(path, level, simd) {
                let found = succeeds(Command::new("wasmtime").arg("main.wasm"), path);
                assert_eq!(found, wanted, "{level} simd={simd}");
            }
        }
    }
}

/// What a shift moves, each of which LLVM knows as scalars: one constant, a constant for each lane, one variable, and some of both.
const SHIFTED: [&str; 4] = ["constant", "constants", "splat", "inserted"];

/// LLVM 23's own `lshr` of lanes of 8 and 16 bits by varying amounts is wrong for wasm32 with `simd128` (#873), and rustc has one.
/// `rt::simd` has no such shift there, so it goes lane by lane, and LLVM makes what it likes of that.
#[test]
fn lanes_shift_by_varying_amounts_on_wasm32() {
    let values: [u64; 4] = [0x80, 0xffff_ff01, 0x1234_8000, u64::MAX];
    // The amounts of each lane, before `wrapping` cuts them to the width.
    let amounts: [[u64; 16]; 3] = [
        std::array::from_fn(|lane| lane as u64),
        std::array::from_fn(|lane| (7 * lane as u64 + 1) % 16),
        std::array::from_fn(|lane| 255 - 3 * lane as u64),
    ];
    let (mut mir, mut entries, mut main) = (String::new(), Vec::new(), String::new());
    let mut wanted = String::new();
    for (bits, lanes) in [(8, 4), (8, 8), (8, 16), (16, 4), (16, 8)] {
        for (op, sign) in [("shr", 'u'), ("shr", 'i'), ("shl", 'u')] {
            for shifted in SHIFTED {
                let ty = format!("{sign}{bits}");
                let name = format!("{op}_{ty}_{lanes}_{shifted}");
                let (mask, top) = ((1u64 << bits) - 1, 1u64 << (bits - 1));
                // Each has its top bit, where the two shifts to the right differ.
                let constant = |lane: usize| match shifted {
                    "constant" => Some(top),
                    "constants" => Some(top | lane as u64),
                    "inserted" if lane % 2 == 1 => Some(top | lane as u64),
                    _ => None,
                };
                let signed = |it: u64| match sign {
                    'i' => ((it << (64 - bits)).cast_signed() >> (64 - bits)) as i128,
                    _ => i128::from(it & mask),
                };
                let all: Vec<String> = (0..lanes)
                    .map(|lane| constant(lane).map_or("_2".into(), |it| format!("{it}:{ty}")))
                    .collect();
                mir += &format!(
                    "
                    fn {name}(_0: u64, _1: t0) -> t0 {{
                        term t0 = [{ty}; {lanes}] term t1 = simd [{ty}; {lanes}]
                        let _2: {ty} let _3: t0 let _4: t1 let _5: t1 let _6: t1 let _7: t0
                        _2 = truncating_cast u64 -> {ty} _0
                        _3 = construct t0.0({})
                        _4 = vector from_array _3
                        _5 = vector from_array _1
                        _6 = vector each_lane {op}.wrapping {ty} _4, _5
                        _7 = vector to_array _6
                        return _7
                    }}",
                    all.join(", ")
                );
                for value in values {
                    for by in &amounts {
                        let by: Vec<u64> = by[..lanes].iter().map(|it| it & mask).collect();
                        let of: Vec<i128> = by.iter().map(|&it| signed(it)).collect();
                        main += &format!(
                            "println!(\"{{:?}}\", mir::{name}(black_box({value}), black_box({of:?})));\n"
                        );
                        let answer = by.iter().enumerate().map(|(lane, by)| {
                            let (own, by) = (constant(lane).unwrap_or(value), by % bits);
                            match op {
                                "shl" => signed(own << by),
                                _ => signed(own) >> by,
                            }
                        });
                        wanted += &format!("{:?}\n", answer.collect::<Vec<_>>());
                    }
                }
                entries.push(name);
            }
        }
    }
    let main = format!("use std::hint::black_box;\n{main}");
    let entries: Vec<&str> = entries.iter().map(String::as_str).collect();
    let (folder, program) = build(&mir, &entries, &main);
    let path = folder.path();
    assert_eq!(succeeds(&mut Command::new(program), path), wanted);
    for level in ["-Copt-level=0", "-Copt-level=3"] {
        for simd in [false, true] {
            if !compile_wasi(path, level, simd) {
                continue;
            }
            let found = succeeds(Command::new("wasmtime").arg("main.wasm"), path);
            let each = found.lines().zip(wanted.lines()).enumerate();
            let calls = values.len() * amounts.len();
            let wrong: Vec<String> = each
                .filter(|(_, (own, right))| own != right)
                .map(|(at, (own, right))| format!("{}: {own} and not {right}", entries[at / calls]))
                .collect();
            assert!(wrong.is_empty(), "{level} simd={simd}: {wrong:#?}");
            assert_eq!(found, wanted);
        }
    }
}

#[test]
fn float_bit_casts_require_equal_lane_sizes() {
    for (from, to) in [("f32", "u64"), ("u32", "f64"), ("i32", "f32")] {
        let mir = format!(
            "fn f(_0: t0) -> t1 {{
            term t0 = simd [{from}; 4] term t1 = simd [{to}; 4]
            let _1: t1 _1 = vector each_lane bit_cast {from} -> {to} _0 return _1
        }}"
        );
        let why = translate(&mir, &["f".to_owned()]).unwrap_err();
        assert!(why.contains("no translation for the cast `Bits`"), "{why}");
    }
}

#[track_caller]
fn succeeds(command: &mut Command, folder: &Path) -> String {
    let output = command.current_dir(folder).output().expect("it starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    String::from_utf8(output.stdout).expect("text")
}

/// The guarded transmute has a different matching arm on each target. Each enum goes through a by-value copy
/// with unused bytes before its pointer is read back.
fn width_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
    let mir = r#"
        fn word(_0: usize) -> u64 {
            let _1: usize let _2: bool let _3: u64 let _4: u32
            _1 = size_of usize _2 = eq usize _1, 8:usize
            cond _2 { _3 = intrinsic transmute<usize, u64>(_0) return _3 }
            _4 = intrinsic transmute<usize, u32>(_0)
            _3 = cast u32 -> u64 _4
            return _3
        }
        fn pointers(_0: non_null) -> u8 {
            term t0 = A::Eight term t1 = A::Sixteen term t2 = A::ThirtyTwo
            let _1: t0 let _2: t1 let _3: t2 let _4: u8
            _1 = construct t0.1(_0, 1:u64)
            _1 = intrinsic black_box<t0>(_1)
            _0 = extract _1.1.0
            _2 = construct t1.1(_0, 2:u128)
            _2 = intrinsic black_box<t1>(_2)
            _0 = extract _2.1.0
            _3 = construct t2.1(_0)
            _3 = intrinsic black_box<t2>(_3)
            _0 = extract _3.1.0
            _4 = load *(_0: u8)
            return _4
        }
        fn first(_0: t1) -> u64 {
            term t0 = u8 term t1 = [t0; 16] term t2 = A::Data
            let _1: usize let _2: bool let _3: t2 let _4: u64
            _1 = size_of t2 _2 = eq usize _1, 16:usize
            cond _2 {
                _3 = intrinsic transmute<t1, t2>(_0)
                _4 = extract _3.0.1
                return _4
            }
            return 0:u64
        }
        static A::Bytes: t1 { term t0 = u8 term t1 = [t0; 3] initial bytes t1.0 "123456" }
        static A::Byte: raw_pointer { initial static A::Bytes 1 }
        fn byte() -> u8 {
            let _0: non_null let _1: raw_pointer let _2: u8
            _0 = static_pointer A::Byte _1 = load *(_0: raw_pointer)
            _2 = load *(_1: u8) return _2
        }
        type A::Data { variant(u8, u64) }
        type A::Eight { variant() variant(non_null, u64) }
        type A::Sixteen { variant() variant(non_null, u128) }
        type A::ThirtyTwo { variant() variant(non_null) align 32 }"#;
    let main = r#"
        for word in [0, 7, usize::MAX] {
            assert_eq!(mir::word(word), word as u64);
        }
        assert_eq!(mir::byte(), 0x34);
        let mut byte = 37;
        assert_eq!(mir::pointers(&raw mut byte), 37);
        let input = [0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8];
        let word = u64::from_ne_bytes(input[8..].try_into().unwrap());
        assert_eq!(mir::first(input), if align_of::<u64>() == 4 { 0 } else { word });"#;
    build(mir, &["word", "pointers", "first", "byte"], main)
}

/// Rattle's offset into this static is right for armv7 and wasm32 too, but i686 puts
/// the second field four bytes earlier despite the wrapper keeping its size,
/// alignment and field offset.
fn offset_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
    let mir = r#"
        type A::Data { variant(u8, u64) }
        type A::Wrapper { term t0 = A::Data variant(t0) align 16 }
        static A::S: t1 {
            term t0 = A::Data term t1 = A::Wrapper
            initial construct t1.0(construct t0.0(1:u8, 42:u64))
        }
        static A::At: raw_pointer { initial static A::S 8 }
        fn value() -> u64 {
            let _0: non_null let _1: raw_pointer let _2: u64
            _0 = static_pointer A::At _1 = load *(_0: raw_pointer)
            _2 = load *(_1: u64) return _2
        }"#;
    build(mir, &["value"], "assert_eq!(mir::value(), 42);")
}

#[test]
fn nonzero_static_offsets_on_eight_aligned_targets() {
    let (folder, program) = offset_fixture();
    succeeds(&mut Command::new(program), folder.path());
    check_32_bit_targets(folder.path());
}

#[test]
fn guarded_transmutes_and_enum_copies_on_both_pointer_widths() {
    let (folder, program) = width_fixture();
    let path = folder.path();
    succeeds(&mut Command::new(program), path);
    check_32_bit_targets(path);
}

#[track_caller]
fn check_32_bit_targets(path: &Path) {
    // Generate code, since metadata alone doesn't instantiate the transmute's size assertion.
    succeeds(
        Command::new("rustc").args([
            "--edition=2024",
            "--target=armv7-unknown-linux-gnueabihf",
            "--emit=obj",
            "main.rs",
        ]),
        path,
    );
    succeeds(
        Command::new("rustc").args(["--edition=2024", "--target=wasm32-wasip1", "main.rs"]),
        path,
    );
    succeeds(Command::new("wasmtime").arg("main.wasm"), path);
}

#[test]
#[ignore = "nix develop .#nightly --command quest gate cargo test -p mir2rs --test runs strict_provenance_on_both_pointer_widths -- --ignored"]
fn strict_provenance_on_both_pointer_widths() {
    let miri = |target: &str| {
        let mut command = Command::new("cargo");
        command
            .args(["miri", "run", "--offline", "--target", target])
            .env("MIRIFLAGS", "-Zmiri-strict-provenance");
        command
    };
    let (folder, _) = width_fixture();
    let path = folder.path();
    std::fs::write(
        path.join("Cargo.toml"),
        r#"[package]
name = "widths"
version = "0.0.0"
edition = "2024"
[[bin]]
name = "widths"
path = "main.rs"
"#,
    )
    .unwrap();
    for target in [
        "x86_64-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "i686-unknown-linux-gnu",
        "s390x-unknown-linux-gnu",
    ] {
        succeeds(&mut miri(target), path);
    }
    let zero = nonzero_fixture();
    std::fs::copy(path.join("Cargo.toml"), zero.path().join("Cargo.toml")).unwrap();
    for (target, is_wide) in [
        ("x86_64-unknown-linux-gnu", true),
        ("i686-unknown-linux-gnu", false),
    ] {
        for export in NONZERO {
            let mut run = miri(target);
            run.current_dir(zero.path()).args(["--", export]);
            gives_no_zero(&mut run, is_wide);
        }
    }
    let (offsets, _) = offset_fixture();
    std::fs::copy(path.join("Cargo.toml"), offsets.path().join("Cargo.toml")).unwrap();
    let output = miri("i686-unknown-linux-gnu")
        .current_dir(offsets.path())
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && errors.contains("four-byte u64 alignment"),
        "{errors}"
    );
    succeeds(&mut miri("s390x-unknown-linux-gnu"), offsets.path());
}

#[test]
fn documented_enum_fields_keep_their_discriminants() {
    let interface = r#"public_fn c::round_trip {
parameter value "E" "c::E"
result "E" "c::E"
}
public_type c::E {
derive "Copy"
enum
variant "First" named
field "n" "u8" private
doc A named field.
variant "Second" tuple
field "0" "u8" private
doc A tuple field.
send
sync
}
"#;
    let mir = "type c::E { variant(u8) variant(u8) discriminants [10, 20] }
        fn c::round_trip(_0: t0) -> t0 { term t0 = c::E return _0 }";
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    std::fs::write(
        path.join("snek.toml"),
        "[rs]\nexports = [\"c::round_trip\"]\n",
    )
    .unwrap();
    let package = rattle_fixtures::package("c", interface, mir).unwrap();
    let library = rattle_lower::library::Library::for_testing(
        path,
        rattle_ir::pkg::UnverifiedPackage::for_testing(package),
        None,
    )
    .unwrap();
    for (name, mut text) in mir2rs::files(&library, mir2rs::Goal::Speed).unwrap() {
        if name == "lib.rs" {
            text += r#"
fn main() {
    for (v, expected) in [(E::First { n: 3 }, 10), (E::Second(5), 20)] {
        let result = round_trip(v);
        // SAFETY: the first byte of a repr(u8) enum is its discriminant.
        assert_eq!(unsafe { (&raw const result).cast::<u8>().read() }, expected);
    }
}
"#;
        }
        std::fs::write(path.join(name), text).unwrap();
    }
    let compile = || {
        let mut cmd = Command::new("rustc");
        cmd.current_dir(path)
            .args(["--edition=2024", "lib.rs", "-o", "check"]);
        cmd
    };
    succeeds(&mut compile(), path);
    succeeds(&mut Command::new(path.join("check")), path);

    let api = path.join("api.rs");
    let text = std::fs::read_to_string(&api).unwrap();
    assert!(text.contains("#[repr(u8)]"));
    for number in [10, 20] {
        std::fs::write(&api, text.replacen(&format!(" = {number},"), ",", 1)).unwrap();
        let output = compile().output().unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains("E0080"),
            "{error}"
        );
    }
}

/// The locals that `mir2rs` starts as zeros, in a function that begins with these statements. rustc refuses to build a
/// function that reads one of the others too early.
#[track_caller]
fn zeroed(statements: &str) -> Vec<u32> {
    let mir = format!(
        "fn f(_0: bool, _1: u32) -> u32 {{ let _2: u32 let _3: u32 {statements} return _2 }}"
    );
    run(&mir, &["f"], "mir::f(true, 1); mir::f(false, 2);");
    let text = translate(&mir, &["f".to_string()]).expect("a translation");
    (2..4)
        .filter(|it| text.contains(&format!("let mut _{it}: u32 = rt::zeroed();")))
        .collect()
}

const NONE: [u32; 0] = [];

#[test]
fn only_a_local_that_may_be_read_early_starts_as_zeros() {
    // Every way to the read gives it a value.
    assert_eq!(zeroed("_2 = _1"), NONE);
    assert_eq!(zeroed("cond _0 { _2 = 1:u32 } else { _2 = 2:u32 }"), NONE);
    assert_eq!(zeroed("cond _0 { _2 = 1:u32 } else { return 3:u32 }"), NONE);
    assert_eq!(
        zeroed("switch _1 { 1 => { _2 = 1:u32 } otherwise => { _2 = 2:u32 } }"),
        NONE
    );
    assert_eq!(zeroed("block { loop { _2 = _1 exit 1 } }"), NONE);
    assert_eq!(
        zeroed("block { cond _0 { _2 = 1:u32 exit 0 } _2 = 2:u32 }"),
        NONE
    );

    // One doesn't.
    assert_eq!(zeroed(""), [2]);
    assert_eq!(zeroed("cond _0 { _2 = 1:u32 }"), [2]);
    assert_eq!(zeroed("cond _0 { _2 = 1:u32 } else { _3 = 2:u32 }"), [2]);
    assert_eq!(
        zeroed("switch _1 { 1 => { _2 = 1:u32 } otherwise => { } }"),
        [2]
    );
    assert_eq!(zeroed("block { cond _0 { exit 0 } _2 = 2:u32 }"), [2]);
    assert_eq!(
        zeroed("_2 = 0:u32 block { loop { cond _0 { _2 = _3 exit 1 } _3 = 1:u32 _0 = 1:bool } }"),
        [3]
    );
}

#[test]
fn a_local_without_a_value_is_zero() {
    let mir = "fn f(_0: bool) -> u32 { let _1: u32 cond _0 { _1 = 7:u32 } return _1 }";
    let main = r#"println!("{} {}", mir::f(true), mir::f(false));"#;
    assert_eq!(run(mir, &["f"], main), "7 0\n");
}

/// The first type's valid numbers are of 8 bytes, which it aligns to 4, and `Option` takes one of the others.
#[test]
fn a_tag_can_be_unaligned() {
    let mir = "
        fn some(_0: u32, _1: u32) -> t1 {
            term t0 = A::Pair term t1 = A::Option<t0> let _2: t0 let _3: t1
            _2 = construct t0.0(_0, _1) _3 = construct t1.1(_2) return _3
        }
        fn none() -> t1 { term t0 = A::Pair term t1 = A::Option<t0> let _0: t1 _0 = construct t1.0() return _0 }
        fn variant(_0: non_null) -> u32 {
            term t0 = A::Pair term t1 = A::Option<t0> let _1: u32 _1 = variant_at *(_0: t1) return _1
        }
        fn packed(_0: non_null) -> u32 {
            term t0 = A::Wide let _1: u32 _1 = variant_at *(_0: t0).unaligned return _1
        }
        fn wide(_0: u32) -> t0 { term t0 = A::Wide let _1: t0 _1 = construct t0.1(_0) return _1 }
        type A::Pair { variant(u32, u32) valid 0 1000 }
        type A::Option<t0> { variant() variant(t0) }
        type A::Wide { variant() variant(u32) }";
    let main = r#"
        unsafe fn put<T>(at: *mut u8, it: T) { unsafe { at.cast::<T>().write_unaligned(it) } }
        for shift in 0..2 {
            let mut room = [0u64; 4];
            let at = room.as_mut_ptr().cast::<u32>().add(shift).cast::<u8>();
            put(at, mir::some(5, 0));
            print!("{} ", mir::variant(at));
            put(at, mir::none());
            print!("{} ", mir::variant(at));
            let at = at.add(1);
            put(at, mir::wide(3));
            println!("{}", mir::packed(at));
        }"#;
    let entries = ["some", "none", "variant", "packed", "wide"];
    assert_eq!(run(mir, &entries, main), "1 0 1\n1 0 1\n");
}

#[test]
fn only_a_non_null_pointer_is_never_null() {
    let mir = "
        fn any(_0: non_null) -> raw_pointer { let _1: raw_pointer _1 = load *(_0: raw_pointer) return _1 }
        fn some(_0: non_null) -> non_null { let _1: non_null _1 = load *(_0: non_null) return _1 }";
    let main = r#"
        let (mut null, mut one) = (core::ptr::null_mut::<u8>(), core::ptr::dangling_mut::<u8>());
        println!("{} {}", mir::any((&raw mut null).cast()).addr(), mir::some((&raw mut one).cast()).addr());"#;
    assert_eq!(run(mir, &["any", "some"], main), "0 1\n");
}

/// `A::Any` tells a null pointer from no pointer.
#[test]
fn only_a_non_null_field_is_never_null() {
    let mir = "
        fn any(_0: raw_pointer) -> u32 {
            term t0 = A::Any let _1: t0 let _2: u32 _1 = construct t0.1(_0) _2 = variant_of _1 return _2 }
        fn some(_0: non_null) -> u32 {
            term t0 = A::Some let _1: t0 let _2: u32 _1 = construct t0.1(_0) _2 = variant_of _1 return _2 }
        type A::Any { variant() variant(raw_pointer) }
        type A::Some { variant() variant(non_null) }";
    let entries = ["any", "some"];
    let main = r#"println!("{} {}", mir::any(core::ptr::null_mut()), mir::some(core::ptr::dangling_mut()));"#;
    assert_eq!(run(mir, &entries, main), "1 1\n");
    // A program's answers are the same without the promise.
    let text = translate(mir, &entries.map(String::from)).expect("a translation");
    assert_eq!(
        text.matches("::v1(rt::non_null_field(_0))").count(),
        1,
        "{text}"
    );
}

/// LLVM forgets where a pointer leads if an integer holds it on the way.
#[test]
fn an_enum_with_a_pointer_has_units_that_are_pointers() {
    let units = |field: &str, more: &str| {
        let mir = format!(
            "fn f(_0: usize) -> usize {{ term t0 = A::E let _1: t0 _1 = construct t0.0() return _0 }}
             type A::E {{ {field} }} {more}"
        );
        let text = translate(&mir, &["f".to_string()]).expect("a translation");
        let line = text.lines().find(|it| it.contains("pub struct T0_E("));
        line.expect("the enum").contains(", true>")
    };
    assert!(units("variant() variant(raw_pointer, u64)", ""));
    assert!(units("variant() variant(non_null)", ""));
    assert!(units("term t0 = [non_null; 2] variant() variant(t0)", ""));
    assert!(units(
        "term t0 = maybe_uninit non_null variant() variant(t0)",
        ""
    ));
    assert!(units(
        "term t0 = A::S variant() variant(t0)",
        "type A::S { variant(u8, non_null) }"
    ));
    assert!(!units("variant() variant(u64, usize)", ""));
}

#[test]
fn hints_become_attributes() {
    let with = |hint: &str| {
        let mir = format!("fn f(_0: usize) -> usize {{ {hint} return _0 }}");
        translate(&mir, &["f".to_string()])
    };
    for (hint, expected) in [
        ("hint inline", "#[inline]\n"),
        ("hint inline_always", "#[inline(always)]\n"),
        ("hint inline_never cold", "#[inline(never)]\n#[cold]\n"),
        ("hint cold", "#[cold]\n"),
        ("", ""),
    ] {
        let text = with(hint).expect(hint);
        assert!(
            text.contains(&format!("}};\n{expected}pub unsafe fn f(")),
            "{hint}: {text}"
        );
    }
    let error = with("hint sometimes").expect_err("no such hint");
    assert!(error.contains("a hint has no rule"), "{error}");
}

#[test]
fn only_build_removes_stale_files() {
    if std::env::var_os("MIR2RS_TEST_BUILD").is_some() {
        assert_eq!(mir2rs::build(), std::process::ExitCode::SUCCESS);
        return;
    }

    let out = tempfile::tempdir().unwrap();
    let other = out.path().join("other.rs");
    std::fs::write(&other, "mine").unwrap();
    let folder = Path::new("../rattle/slab");
    mir2rs::write(folder, out.path(), mir2rs::Goal::Speed, None).unwrap();
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "mine");

    let lib = out.path().join("lib.rs");
    let generated = std::fs::read(&lib).unwrap();
    std::fs::remove_file(&lib).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "only_build_removes_stale_files"])
        .env("MIR2RS_TEST_BUILD", "1")
        .env("CARGO_MANIFEST_DIR", "../generated/slab")
        .env("CARGO_PKG_NAME", "slab")
        .env("OPT_LEVEL", "0")
        .env("OUT_DIR", out.path())
        .status()
        .unwrap();
    assert!(status.success());
    assert!(!other.try_exists().unwrap());
    assert_eq!(std::fs::read(&lib).unwrap(), generated);
}

/// A crate that is built for size has the same functions, but rustc may refuse to inline them.
#[test]
fn a_small_crate_always_inlines_nothing() {
    let folder = Path::new("../rattle/slab");
    let of = |goal| {
        let mir = mir2rs::load(folder).expect("its MIR");
        let files = mir2rs::generate(mir, goal, None).expect("a translation");
        let [(_, mir)] = files
            .iter()
            .filter(|it| it.0 == "mir.rs")
            .collect::<Vec<_>>()[..]
        else {
            panic!("one `mir.rs`")
        };
        mir.clone()
    };
    let always = "#[inline(always)]\npub unsafe fn";
    let fast = of(mir2rs::Goal::Speed);
    assert!(fast.contains(always));
    assert_eq!(
        of(mir2rs::Goal::Size),
        fast.replace(always, "#[inline]\npub unsafe fn")
    );
}

/// No answer of the program would tell, since a sleeper may wake for no reason.
#[test]
fn a_wake_has_its_count() {
    for (operands, expected) in [("_0", "_0, u32::MAX"), ("_0, _1", "_0, _1")] {
        let mir = format!(
            "fn f(_0: raw_pointer, _1: u32) -> unit {{ let _2: unit _2 = intrinsic wake({operands}) return _2 }}"
        );
        run(&mir, &["f"], "mir::f(std::ptr::null_mut(), 1);");
        let text = translate(&mir, &["f".to_string()]).expect("a translation");
        assert!(text.contains(&format!("rt::wake({expected})")), "{text}");
    }
}

/// Rattle asks nothing of a pointer to no bytes.
#[test]
fn a_bulk_operation_on_no_bytes_takes_null() {
    let mir = "
        fn f(_0: raw_pointer, _1: raw_pointer, _2: usize) -> i8 {
            let _3: unit let _4: i8
            _3 = bulk fill_bytes(_1, 7:u8, _2)
            _3 = bulk copy_bytes(_0, _1, _2)
            _3 = bulk copy_nonoverlapping(_0, _1, _2)
            _4 = bulk compare_bytes(_0, _1, _2)
            return _4
        }";
    let main = "
        let null = std::ptr::null_mut::<u8>();
        let (mut to, mut from) = ([0u8; 2], [1u8; 2]);
        let none = mir::f(null, null, 0);
        let some = mir::f(to.as_mut_ptr(), from.as_mut_ptr(), 2);
        println!(\"{none} {some} {to:?} {from:?}\");";
    assert_eq!(run(mir, &["f"], main), "0 0 [7, 7] [7, 7]\n");
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    for name in ["fill_bytes", "copy_bytes", "copy_bytes_nonoverlapping"] {
        assert!(text.contains(&format!("rt::{name}(")), "{text}");
    }
    assert!(!text.contains("core::ptr::copy") && !text.contains("write_bytes"));
}

/// Each `dyn`'s type has its own `_3`, and an `exit` goes past where they end.
#[test]
fn a_local_of_a_witness_ends_with_it() {
    let mir = r#"
        fn f(_0: u32) -> u32 {
            term t0 = u32 term t1 = impl "A::I"
            let _1: non_null let _2: u32
            _1 = table_pointer t1
            block { with_witness _1: A::T as t2 { let _3: u32 _3 = _0 _2 = _3 exit 0 } }
            with_witness _1: A::T as t2 { let _3: u32 _2 = add.wrapping u32 _2, _3 }
            return _2
        }
        impl "A::I" { trait A::T term t0 = u32 part t0 }"#;
    assert_eq!(run(mir, &["f"], r#"println!("{}", mir::f(7));"#), "7\n");
}

/// Each of these holds the one before it twice, so the last has 2^40 of the first, and no bytes.
#[test]
fn a_type_that_others_share_is_looked_at_once() {
    let mut mir = String::from(
        "fn f(_0: usize) -> usize { term t0 = A::S40 term t1 = A::E<t0> let _1: t1 _1 = construct t1.0() return _0 }
         type A::E<t0> { variant() variant(u64, t0) }
         type A::S0 { variant() }",
    );
    for index in 1..=40 {
        mir += &format!(
            "type A::S{index} {{ term t0 = A::S{} variant(t0, t0) }}",
            index - 1
        );
    }
    translate(&mir, &["f".to_string()]).expect("a translation");
}

/// How many functions and types a translation has.
fn items(text: &str) -> (usize, usize) {
    let count = |what: &str| text.lines().filter(|it| it.starts_with(what)).count();
    (count("pub unsafe fn "), count("pub struct "))
}

/// `Id` and `Key` have the same layout, and the functions of the one are those of the other.
#[test]
fn what_only_has_another_name_is_there_once() {
    let mir = "
        fn f(_0: u64) -> u64 {
            term t0 = A::Id term t1 = A::Key let _1: t0 let _2: t1 let _3: u64 let _4: u64
            _1 = construct t0.0(_0) _2 = construct t1.0(_0)
            _3 = call inner<t0>(_1) _4 = call inner<t1>(_2) _3 = add.wrapping u64 _3, _4 return _3
        }
        fn inner<t0>(_0: t0) -> u64 { let _1: u64 _1 = call size<t0>(_0) return _1 }
        fn size<t0>(_0: t0) -> u64 { let _1: usize let _2: u64 _1 = size_of t0 _2 = cast usize -> u64 _1 return _2 }
        type A::Id { variant(u64) }
        type A::Key { variant(u64) }";
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert_eq!(items(&text), (3, 1));
    assert_eq!(text.matches("_1 = 8;").count(), 1);
    assert_eq!(run(mir, &["f"], r#"println!("{}", mir::f(1));"#), "16\n");
}

/// `up` and `down` are the same but for what `first` and `second` do below them, and the types but for a field below.
#[test]
fn only_what_does_the_same_is_there_once() {
    let mir = "
        fn f(_0: u64) -> u64 {
            term t0 = u32 term t1 = u64 term t2 = A::Outer<t0> term t3 = A::Outer<t1> let _1: u64 let _2: u64 let _3: usize let _4: usize
            _1 = call up(_0) _2 = call down(_0) _1 = mul.wrapping u64 _1, 100:u64 _1 = add.wrapping u64 _1, _2
            _3 = size_of t2 _4 = size_of t3 _3 = sub.wrapping usize _4, _3 _2 = cast usize -> u64 _3
            _1 = mul.wrapping u64 _1, 100:u64 _1 = add.wrapping u64 _1, _2 return _1
        }
        fn up(_0: u64) -> u64 { let _1: u64 _1 = call first(_0) return _1 }
        fn down(_0: u64) -> u64 { let _1: u64 _1 = call second(_0) return _1 }
        fn first(_0: u64) -> u64 { let _1: u64 _1 = add.wrapping u64 _0, 1:u64 return _1 }
        fn second(_0: u64) -> u64 { let _1: u64 _1 = sub.wrapping u64 _0, 1:u64 return _1 }
        type A::Outer<t0> { term t1 = A::Inner<t0> variant(t1, t1) }
        type A::Inner<t0> { variant(t0) }";
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    // The layout queries need neither Rust storage type.
    assert_eq!(items(&text), (5, 0));
    assert!(text.contains("_3 = 8;\n_4 = 16;"));
    // 5 + 1, 5 - 1, and 16 bytes less 8.
    assert_eq!(run(mir, &["f"], r#"println!("{}", mir::f(5));"#), "60408\n");
}

/// Only one of these checks for zero on 32 bits, though they are laid out alike and do the same otherwise.
#[test]
fn what_makes_a_nonzero_is_not_shared_with_what_makes_another_type() {
    let types = r#"
        type core::num::nonzero::NonZero<t0, t1> { term t2 = part t1.1 variant(t2) }
        type core::num::nonzero::InnerUsize { variant(usize) valid 1 18446744073709551615 }
        type c::Outer { term t0 = c::Inner variant(t0) } type c::Inner { variant(usize) }
        impl "core::num::nonzero::impl-Integer-for-usize" { trait core::num::nonzero::Integer
            term t0 = usize term t1 = core::num::nonzero::InnerUsize part t0 part t1 }"#;
    let terms = r#"term t0 = usize term t1 = impl "core::num::nonzero::impl-Integer-for-usize""#;
    for body in [
        "_1 = construct t2.0(_0) _2 = construct t3.0(_1)",
        "_2 = intrinsic transmute<t0, t3>(_0)",
    ] {
        let one = format!(
            "fn a(_0: usize) -> t3 {{ {terms} term t2 = core::num::nonzero::InnerUsize
                term t3 = core::num::nonzero::NonZero<t0, t1> let _1: t2 let _2: t3 {body} return _2 }}"
        );
        let other = format!(
            "fn b(_0: usize) -> t3 {{ {terms} term t2 = c::Inner term t3 = c::Outer let _1: t2 let _2: t3 {body} return _2 }}"
        );
        for functions in [format!("{one}\n{other}"), format!("{other}\n{one}")] {
            for calls in [
                "_1 = call a(_0) _2 = call b(_0)",
                "_2 = call b(_0) _1 = call a(_0)",
            ] {
                let mir = format!(
                    "fn f(_0: usize) -> usize {{ {terms} term t2 = core::num::nonzero::NonZero<t0, t1> term t3 = c::Outer
                        let _1: t2 let _2: t3 {calls} return _0 }}
                     {functions} {types}"
                );
                let text = translate(&mir, &["f".to_string()]).expect("a translation");
                assert_eq!(items(&text).0, 3, "{text}");
                assert_eq!(text.matches("rt::non_zero(").count(), 1, "{text}");
            }
        }
    }
}

/// `size` of a pointer and of a word do the same on each target, so what calls them does too. Only 32 bits share either.
#[test]
fn functions_that_ask_for_equal_sizes_are_there_once_on_32_bits() {
    let mir = "
        fn f(_0: u64) -> usize {
            term t0 = raw_pointer term t1 = usize term t2 = u64 let _1: usize let _2: usize
            _1 = call outer<t0>(_0) _2 = call outer<t1>(_0) _1 = mul.wrapping usize _1, 100:usize _1 = add.wrapping usize _1, _2
            _2 = call outer<t2>(_0) _1 = mul.wrapping usize _1, 100:usize _1 = add.wrapping usize _1, _2 return _1
        }
        fn outer<t0>(_0: u64) -> usize { let _1: usize _1 = call size<t0>(_0) _1 = add.wrapping usize _1, 1:usize return _1 }
        fn size<t0>(_0: u64) -> usize { let _1: usize let _2: usize _1 = size_of t0 _2 = align_of t0 _1 = add.wrapping usize _1, _2 return _1 }";
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert_eq!(items(&text), (7, 0));
    let aliases: Vec<&str> = text
        .lines()
        .filter(|it| it.contains("use self::"))
        .collect();
    assert_eq!(aliases.len(), 2, "{aliases:?}");
    let cfg = |bits: u32, next: &str| {
        let line = format!("#[cfg(target_pointer_width = \"{bits}\")]\n{next}");
        text.matches(&line).count()
    };
    assert_eq!(
        (cfg(32, "pub use self::"), cfg(64, "pub unsafe fn ")),
        (2, 2)
    );
    assert_eq!(
        run(mir, &["f"], r#"println!("{}", mir::f(0));"#),
        "171717\n"
    );
}

/// Two that call only each other, or themselves, still do the same.
#[test]
fn functions_that_go_round_are_there_once() {
    let mir = "
        fn f(_0: u64) -> u64 { let _1: u64 let _2: u64 _1 = call a(_0) _2 = call b(_0) _1 = add.wrapping u64 _1, _2 return _1 }
        fn a(_0: u64) -> u64 { let _1: bool let _2: u64 _1 = eq u64 _0, 0:u64 cond _1 { return 0:u64 }
            _2 = sub.wrapping u64 _0, 1:u64 _2 = call b(_2) _2 = add.wrapping u64 _2, 2:u64 return _2 }
        fn b(_0: u64) -> u64 { let _1: bool let _2: u64 _1 = eq u64 _0, 0:u64 cond _1 { return 0:u64 }
            _2 = sub.wrapping u64 _0, 1:u64 _2 = call a(_2) _2 = add.wrapping u64 _2, 2:u64 return _2 }";
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert_eq!(items(&text), (2, 0));
    assert_eq!(run(mir, &["f"], r#"println!("{}", mir::f(3));"#), "12\n");
}

const RESULT: &str = "term t0 = raw_pointer term t1 = A::Error term t2 = A::Result<t0, t1>";
const RESULTS: &str =
    "type A::Error { variant() } type A::Result<t0, t1> { variant(t0) variant(t1) }";

/// The program's own `#[global_allocator]` runs, and Rust's allocator only takes the place of the heap below it.
#[test]
fn a_program_can_have_its_own_allocator() {
    let mir = format!(
        r#"
        fn f(_0: usize) -> t2 {{ {RESULT} let _1: t2 _1 = call "global::extern-allocate"(_0, 8:usize) return _1 }}
        fn "global::extern-allocate"(_0: usize, _1: usize) -> t2 {{
            {RESULT} let _2: t2 let _3: bool let _4: t1 let _5: non_null
            _3 = lt usize 100:usize, _0
            cond _3 {{ _4 = construct t1.0() _2 = construct t2.1(_4) return _2 }}
            _5 = static_pointer A::HEAP
            _2 = call "heap::alloc::impl-Allocator-for-Heap::allocate"(_5, _0, _1)
            return _2
        }}
        fn "heap::alloc::impl-Allocator-for-Heap::allocate"(_0: non_null, _1: usize, _2: usize) -> t2 {{ {RESULT} unreachable }}
        static A::HEAP: unit {{ initial 0:unit }}
        {RESULTS}"#
    );
    let main = r#"
        use rt::Enum;
        println!("{} {}", mir::f(100).variant_of(), mir::f(101).variant_of());"#;
    assert_eq!(run(&mir, &["f"], main), "0 1\n");
}

/// Both tables are of the trait `D`, but only `A::Two` has a part of the trait that the body calls.
#[test]
fn an_arm_for_a_part_of_another_trait_is_left_out() {
    // The part's method, here and in a function that takes the part, and its constant.
    for body in [
        "_2 = call method t4.A::Named.0()",
        "_2 = call helper<t4>()",
        "_2 = read_constant t4.A::Named.0",
    ] {
        let mir = format!(
            r#"
        fn f(_0: bool) -> u32 {{
            term t0 = u32 term t1 = impl "A::One" term t2 = impl "A::Two" let _1: non_null let _2: u32
            _1 = table_pointer t1
            cond _0 {{ _1 = table_pointer t2 }}
            cond _0 {{ with_witness _1: D as t3 {{ term t4 = part t3.1 {body} }} }}
            return _2
        }}
        fn helper<t0>() -> u32 {{ let _0: u32 _0 = call method t0.A::Named.0() return _0 }}
        fn seven() -> u32 {{ return 7:u32 }}
        static "S": u32 {{ initial 7:u32 }}
        impl "A::One" {{ trait D term t0 = u32 term t1 = impl "A::other" part t0 part t1 }}
        impl "A::Two" {{ trait D term t0 = u32 term t1 = impl "A::named" part t0 part t1 }}
        impl "A::other" {{ trait A::Other term t0 = u32 part t0 }}
        impl "A::named" {{ trait A::Named term t0 = u32 part t0 constant static "S" method seven }}"#
        );
        let main = r#"println!("{} {}", mir::f(true), mir::f(false));"#;
        assert_eq!(run(&mir, &["f"], main), "7 0\n", "{body}");
    }
}

/// Each of these names the one before it twice, so the last one's name has 2^20 of the first's.
#[test]
fn a_long_name_ends_early() {
    let mut mir = String::from("fn f(_0: usize) -> usize { term t0 = u8 ");
    for index in 1..=20 {
        let before = index - 1;
        mir += &format!("term t{index} = A::Pair<t{before}, t{before}> ");
    }
    mir += "let _1: t21 _1 = construct t21.0() return _0 } type A::Pair<t0, t1> { variant() }";
    let mir = mir.replace("let _1", "term t21 = A::Pair<t20, t20> let _1");
    let text = translate(&mir, &["f".to_string()]).expect("a translation");
    assert!(
        text.len() < 100_000,
        "the names are too long: {}",
        text.len()
    );
}

/// What does one step on eight lanes, or more or less than one, under names that say nothing.
const STEPS: &str = "
    fn s::a(_0: i16) -> t0 { term t0 = simd [i16; 8] let _1: t0 _1 = vector each_lane _0 return _1 }
    fn s::b(_0: u16) -> t0 { term t0 = simd [u16; 8] let _1: t0 _1 = vector each_lane _0 return _1 }
    fn s::c(_0: t0, _1: t0) -> t0 { term t0 = simd [i16; 8] let _2: t0 _2 = vector each_lane max.strict i16 _0, _1 return _2 }
    fn s::d(_0: t0, _1: t0) -> t0 { term t0 = simd [i16; 8] let _2: t0 _2 = vector each_lane min.strict i16 _0, _1 return _2 }
    fn s::e(_0: t0) -> t1 { term t0 = simd [i16; 8] term t1 = simd [u8; 8] let _1: t1 _1 = vector each_lane truncating_cast i16 -> u8 _0 return _1 }
    fn s::f(_0: t0) -> t1 { term t0 = simd [i16; 8] term t1 = simd [u8; 8] let _1: t1 _1 = call s::e(_0) return _1 }
    fn s::g(_0: t0) -> t1 { term t0 = simd [u8; 8] term t1 = simd [u16; 8] let _1: t1 _1 = vector each_lane truncating_cast u8 -> u16 _0 return _1 }
    fn s::h(_0: t0, _1: t0) -> t0 { term t0 = simd [u16; 8] let _2: t0 _2 = vector each_lane add.wrapping u16 _0, _1 return _2 }
    fn s::i(_0: t0, _1: t0) -> t0 { term t0 = simd [u16; 8] let _2: t0 _2 = vector each_lane shr.wrapping u16 _0, _1 return _2 }
    fn s::j(_0: t0) -> t1 { term t0 = simd [u16; 8] term t1 = simd [u8; 8] let _1: t1 _1 = vector each_lane truncating_cast u16 -> u8 _0 return _1 }
    fn s::swapped(_0: t0, _1: t0) -> t0 { term t0 = simd [i16; 8] let _2: t0 _2 = vector each_lane max.strict i16 _1, _0 return _2 }
    fn s::two(_0: t0, _1: t0) -> t0 {
        term t0 = simd [i16; 8] let _2: t0 let _3: t0
        _2 = vector each_lane max.strict i16 _0, _1 _3 = vector each_lane add.wrapping i16 _2, 1:i16 return _3
    }
    fn s::other(_0: bool) -> bool { return _0 }
";

#[test]
fn saturating_a_scalar_in_each_lane() {
    let mir = "fn broadcast(_0: i16) -> t1 {
        term t0 = simd [u8; 8] term t1 = [u8; 8] let _1: t0 let _2: t1
        _1 = vector each_lane saturating_cast i16 -> u8 _0
        _2 = vector to_array _1 return _2
    }";
    run(
        mir,
        &["broadcast"],
        "for i in [-1i16, 0, 42, 255, 256] { assert_eq!(mir::broadcast(i), [i.clamp(0, 255) as u8; 8]); }",
    );
}

/// rustc's LLVM aborts on Rust's own in a debug build, where the branch is always taken.
#[test]
fn saturating_128_bits_in_code_that_never_runs() {
    let mir = "
        fn sum(_0: i128, _1: i128) -> i128 { let _2: i128 _2 = add.saturating i128 _0, _1 return _2 }
        fn difference(_0: i128, _1: i128) -> i128 { let _2: i128 _2 = sub.saturating i128 _0, _1 return _2 }
        fn skips(_0: i128, _1: i128, _2: u16) -> i128 {
            let _3: i128 let _4: bool
            _3 = _0
            block {
                _4 = le u16 _2, _2
                cond _4 { exit 0 }
                _3 = sub.saturating i128 _3, _1
                _3 = add.saturating i128 _3, _1
            }
            return _3
        }";
    run(
        mir,
        &["sum", "difference", "skips"],
        "let all = [i128::MIN, i128::MIN + 1, -1, 0, 1, i128::MAX - 1, i128::MAX];
        for a in all { for b in all {
            assert_eq!(mir::sum(a, b), a.saturating_add(b));
            assert_eq!(mir::difference(a, b), a.saturating_sub(b));
            assert_eq!(mir::skips(a, b, 7), a);
        } }",
    );
}

/// Runs bodies that make `_10`, eight lanes of `u8`, from the vectors `_3` and `_4`, whose lanes have every pair of these
/// values. Beside each body is what a lane is, in Rust, and whether it is to use this function of `simd.rs`.
#[track_caller]
fn fuses(helper: &str, [from, wide]: [&str; 2], values: &str, cases: &[(&str, &str, bool)]) {
    let (mut mir, mut main) = (STEPS.to_string(), format!("let values = {values};"));
    let names: Vec<String> = (0..cases.len()).map(|it| format!("f{it}")).collect();
    for (name, (body, lane, is_fused)) in names.iter().zip(cases) {
        mir += &format!(
            "fn {name}(_0: t0, _1: t0, _2: bool) -> t1 {{
                term t0 = [{from}; 8] term t1 = [u8; 8] term t2 = simd [{from}; 8] term t3 = simd [{wide}; 8] term t4 = simd [u8; 8]
                let _3: t2 let _4: t2 let _5: t3 let _6: t3 let _7: t3 let _8: t3 let _9: t3 let _10: t4 let _11: t1 let _12: {wide} let _13: t3 let _14: t3 let _15: t3
                _3 = vector from_array _0 _4 = vector from_array _1 {body}
                _11 = vector to_array _10 return _11
            }}"
        );
        main += &format!(
            "for a in values {{ for b in values {{ for flag in [false, true] {{
                let lane = |a: {from}, b: {from}| -> u8 {{ {lane} }};
                let expected = [a, b, a, b, a, b, a, b].map(|it| if it == a {{ lane(a, b) }} else {{ lane(b, a) }});
                let found = mir::{name}([a, b, a, b, a, b, a, b], [b, a, b, a, b, a, b, a], flag);
                assert_eq!(found, expected, \"{name} of {{a}} and {{b}}, {{flag}}\");
            }} }} }}"
        );
        let text = translate(&mir, std::slice::from_ref(name)).expect("a translation");
        let found = text.contains(&format!("simd::{helper}(SET, "));
        assert_eq!(found, *is_fused, "{body}: {text}");
    }
    let entries: Vec<&str> = names.iter().map(String::as_str).collect();
    run(&mir, &entries, &main);
}

#[test]
fn a_clamp_and_its_cast_are_one_step() {
    let clamp = "a.clamp(0, 255) as u8";
    fuses(
        "pack_u8",
        ["i16", "i16"],
        "[i16::MIN, -256, -1, 0, 1, 127, 128, 254, 255, 256, i16::MAX]",
        &[
            // As in `blend` of `rattle/wire_simd/src/vectors.rt`, whose cast is a function that calls the one that does it.
            (
                "_9 = _3 _5 = call s::a(0:i16) _6 = call s::c(_9, _5) _7 = call s::a(255:i16) _8 = call s::d(_6, _7) _10 = call s::f(_8)",
                clamp,
                true,
            ),
            // The other bound first, each on the other side, and one with its operands the other way around.
            (
                "_5 = call s::a(255:i16) _6 = call s::d(_5, _3) _7 = call s::a(0:i16) _8 = call s::swapped(_7, _6) _10 = call s::e(_8)",
                clamp,
                true,
            ),
            // With no calls, and a number that isn't a vector yet.
            (
                "_12 = 0:i16 _6 = vector each_lane max.strict i16 _3, _12 _8 = vector each_lane min.strict i16 _6, 255:i16
                 _10 = vector each_lane truncating_cast i16 -> u8 _8",
                clamp,
                true,
            ),
            (
                "_10 = vector each_lane saturating_cast i16 -> u8 _3",
                clamp,
                true,
            ),
            // What a step took may have another value once a later one no longer needs it.
            (
                "_6 = vector each_lane max.strict i16 _3, 0:i16 _8 = vector each_lane min.strict i16 _6, 255:i16 _6 = _4
                 _10 = call s::e(_8)",
                clamp,
                false,
            ),
            // Other bounds, or only one.
            (
                "_6 = vector each_lane max.strict i16 _3, 1:i16 _8 = vector each_lane min.strict i16 _6, 255:i16 _10 = call s::e(_8)",
                "a.clamp(1, 255) as u8",
                false,
            ),
            (
                "_6 = vector each_lane max.strict i16 _3, 0:i16 _8 = vector each_lane min.strict i16 _6, 254:i16 _10 = call s::e(_8)",
                "a.clamp(0, 254) as u8",
                false,
            ),
            (
                "_8 = vector each_lane min.strict i16 _3, 255:i16 _10 = call s::e(_8)",
                "a.min(255) as u8",
                false,
            ),
            // The bounds the wrong way around.
            (
                "_6 = vector each_lane min.strict i16 _3, 0:i16 _8 = vector each_lane max.strict i16 _6, 255:i16 _10 = call s::e(_8)",
                "a.min(0).max(255) as u8",
                false,
            ),
            // A function that does more than one step.
            (
                "_5 = call s::a(0:i16) _6 = call s::two(_3, _5) _8 = vector each_lane min.strict i16 _6, 255:i16 _10 = call s::e(_8)",
                "a.max(0).wrapping_add(1).min(255) as u8",
                false,
            ),
            // The source has another value by then.
            (
                "_6 = vector each_lane max.strict i16 _3, 0:i16 _8 = vector each_lane min.strict i16 _6, 255:i16 _3 = _4 _10 = call s::e(_8)",
                clamp,
                false,
            ),
            (
                "_3 = vector each_lane max.strict i16 _3, 0:i16 _3 = vector each_lane min.strict i16 _3, 255:i16 _10 = call s::e(_3)",
                clamp,
                false,
            ),
            // A call that might do anything.
            (
                "_6 = vector each_lane max.strict i16 _3, 0:i16 _8 = vector each_lane min.strict i16 _6, 255:i16 _2 = call s::other(_2) _10 = call s::e(_8)",
                clamp,
                false,
            ),
            // One of two ways here, or a way around.
            (
                "_6 = _3 cond _2 { _6 = vector each_lane max.strict i16 _3, 0:i16 } _8 = vector each_lane min.strict i16 _6, 255:i16 _10 = call s::e(_8)",
                "if flag { a.clamp(0, 255) as u8 } else { a.min(255) as u8 }",
                false,
            ),
            // What one branch ends with isn't so in the other.
            (
                "_6 = _3 cond _2 { _10 = call s::e(_3) _6 = vector each_lane max.strict i16 _3, 0:i16 } else {
                 _8 = vector each_lane min.strict i16 _6, 255:i16 _10 = call s::e(_8) }",
                "if flag { a as u8 } else { a.min(255) as u8 }",
                false,
            ),
            (
                "_6 = _3 cond _2 { _10 = call s::e(_3) _6 = _4 } else { _5 = vector each_lane max.strict i16 _6, 0:i16
                 _8 = vector each_lane min.strict i16 _5, 255:i16 _10 = call s::e(_8) }",
                "if flag { a as u8 } else { a.clamp(0, 255) as u8 }",
                true,
            ),
            (
                "_6 = vector each_lane max.strict i16 _3, 0:i16 _8 = vector each_lane min.strict i16 _6, 255:i16
                 block { loop { _10 = call s::e(_8) cond _2 { exit 1 } _8 = _4 _2 = 1:bool } }",
                "if flag { a.clamp(0, 255) as u8 } else { b as u8 }",
                false,
            ),
        ],
    );
}

#[test]
fn a_mean_of_bytes_is_one_step() {
    let mean = "((a as u16 + b as u16 + 1) >> 1) as u8";
    fuses(
        "avg_u8",
        ["u8", "u16"],
        "[0, 1, 2, 127, 128, 254, 255]",
        &[
            // As in `blend` of `rattle/wire_simd/src/vectors.rt`.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _8 = call s::b(1:u16) _9 = call s::h(_7, _8)
                 _13 = _9 _14 = call s::b(1:u16) _15 = call s::i(_13, _14) _10 = call s::j(_15)",
                mean,
                true,
            ),
            // Other orders of the sum, one with a number that isn't a vector yet.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _8 = call s::b(1:u16) _7 = call s::h(_8, _5) _9 = call s::h(_6, _7)
                 _15 = vector each_lane shr.wrapping u16 _9, 1:u16 _10 = call s::j(_15)",
                mean,
                true,
            ),
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _12 = 1:u16 _7 = vector each_lane add.wrapping u16 _5, _12 _9 = call s::h(_7, _6)
                 _15 = vector each_lane shr.wrapping u16 _9, _12 _10 = call s::j(_15)",
                mean,
                true,
            ),
            // Rounded down, or by another number.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _9 = call s::h(_5, _6) _15 = vector each_lane shr.wrapping u16 _9, 1:u16 _10 = call s::j(_15)",
                "((a as u16 + b as u16) >> 1) as u8",
                false,
            ),
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _9 = vector each_lane add.wrapping u16 _7, 2:u16
                 _15 = vector each_lane shr.wrapping u16 _9, 1:u16 _10 = call s::j(_15)",
                "((a as u16 + b as u16 + 2) >> 1) as u8",
                false,
            ),
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _9 = vector each_lane add.wrapping u16 _7, 1:u16
                 _15 = vector each_lane shr.wrapping u16 _9, 2:u16 _10 = call s::j(_15)",
                "((a as u16 + b as u16 + 1) >> 2) as u8",
                false,
            ),
            // The amount on the left.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _9 = vector each_lane add.wrapping u16 _7, 1:u16
                 _15 = vector each_lane shr.wrapping u16 1:u16, _9 _10 = call s::j(_15)",
                "1u16.wrapping_shr((a as u16 + b as u16 + 1) as u32) as u8",
                false,
            ),
            // Three samples.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _9 = call s::h(_7, _6)
                 _15 = vector each_lane shr.wrapping u16 _9, 1:u16 _10 = call s::j(_15)",
                "((a as u16 + 2 * b as u16) >> 1) as u8",
                false,
            ),
            // One of the bytes has another value by then.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _9 = vector each_lane add.wrapping u16 _7, 1:u16 _4 = _3
                 _15 = vector each_lane shr.wrapping u16 _9, 1:u16 _10 = call s::j(_15)",
                mean,
                false,
            ),
            // A call that might do anything.
            (
                "_5 = call s::g(_3) _6 = call s::g(_4) _7 = call s::h(_5, _6) _2 = call s::other(_2) _9 = vector each_lane add.wrapping u16 _7, 1:u16
                 _15 = vector each_lane shr.wrapping u16 _9, 1:u16 _10 = call s::j(_15)",
                mean,
                false,
            ),
        ],
    );
}

#[test]
fn shift_wrappers_keep_the_constant_type_of_the_amount() {
    let mir = "
        fn shift(_0: t0) -> t0 {
            term t0 = simd [u8; 16] let _1: t0
            _1 = vector each_lane shl.wrapping u8 _0, 256:u32 return _1
        }
        fn wrapped(_0: t0) -> t0 {
            term t0 = simd [u8; 16] let _1: t0
            _1 = call shift(_0) return _1
        }";
    let text = translate(mir, &["wrapped".into()]).unwrap();
    assert!(
        text.contains("simd::shift_scalar(SET, true, _0.0, 256u32"),
        "{text}"
    );
    run(
        mir,
        &["wrapped"],
        "assert_eq!(mir::wrapped(mir::V0([7; 16])).0, [7; 16]);",
    );
}

#[test]
fn float_comparisons_use_registers_and_obey_nan_semantics() {
    let mir = "
        fn mask(_0: t0, _1: t0) -> t3 {
            term t0 = [f32; 4] term t1 = simd [f32; 4]
            term t2 = simd [i32; 4] term t3 = [i32; 4]
            let _2: t1 let _3: t1 let _4: t2 let _5: t3
            _2 = vector from_array _0 _3 = vector from_array _1
            _4 = vector all_ones_if le f32 _2, _3
            _5 = vector to_array _4 return _5
        }";
    let text = translate(mir, &["mask".into()]).unwrap();
    assert!(text.contains("simd::zip(SET, simd::Op::Le"), "{text}");
    run(
        mir,
        &["mask"],
        "assert_eq!(mir::mask([f32::NAN, -0.0, 2.0, -1.0], [0.0; 4]), [0, -1, 0, -1]);",
    );
}

#[test]
fn arithmetic_rejects_mistyped_carries_and_products() {
    for (name, operands, result) in [
        ("overflowing_add", "1:u8, 2:u8, 1:u8", "bool"),
        ("overflowing_sub", "1:u8, 2:u8, 0:u16", "bool"),
        ("widening_mul", "1:u8, 2:i8", "u8"),
        ("widening_mul", "1:u8, 2:u8, 3:u8, 4:u16", "u8"),
    ] {
        let mir = format!(
            "type Pair {{ variant(u8, {result}) }}
            fn bad() -> t0 {{ term t0 = Pair let _0: t0
                _0 = intrinsic {name}<t0>({operands}) return _0 }}"
        );
        let error = translate(&mir, &["bad".into()]).unwrap_err();
        assert!(error.contains("has other operands"), "{error}");
    }
}

#[test]
fn uniform_shifts_use_scalar_runtime_path() {
    let mir = r#"
        fn f(_0: t0, _1: u16) -> t0 {
            hint inline
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _0, _1
            return _2
        }
    "#;
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert!(text.contains("simd::shift_scalar(SET, false"), "{text}");
    assert!(
        text.contains("#[inline(always)]\npub unsafe fn f("),
        "{text}"
    );
    assert!(!text.contains("amounts.iter().all"), "{text}");
}

#[test]
fn splat_vector_shifts_use_scalar_runtime_path() {
    let mir = r#"
        fn splat(_0: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _1: t0
            _1 = vector each_lane _0
            return _1
        }
        fn f(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0 let _3: t0
            _2 = call splat(_1)
            _3 = vector each_lane shr.wrapping u16 _0, _2
            return _3
        }
    "#;
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert!(text.contains("simd::shift_scalar(SET, false"), "{text}");
}

#[test]
fn wrapped_splat_shifts_use_scalar_runtime_path() {
    let mir = r#"
        fn splat(_0: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _1: t0
            _1 = vector each_lane _0
            return _1
        }
        fn shift(_0: t0, _1: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _0, _1
            return _2
        }
        fn f(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0 let _3: t0
            _2 = call splat(_1)
            _3 = call shift(_0, _2)
            return _3
        }
    "#;
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert!(text.contains("simd::shift_scalar(SET, false"), "{text}");
    assert!(!text.contains("simd::shift(SET, false"), "{text}");
}

#[test]
fn constant_splat_shifts_use_scalar_runtime_path() {
    let mir = r#"
        fn splat(_0: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _1: t0
            _1 = vector each_lane _0
            return _1
        }
        fn shift(_0: t0, _1: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _0, _1
            return _2
        }
        fn f(_0: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _1: t0 let _2: t0
            _1 = call splat(3:u16)
            _2 = call shift(_0, _1)
            return _2
        }
    "#;
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert!(
        text.contains("simd::shift_scalar(SET, false, _0.0, 3u16"),
        "{text}"
    );
}

#[test]
fn loop_hoisted_splats_use_scalar_runtime_path() {
    let mir = r#"
        fn f(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0 let _3: t0 let _4: t0 let _5: bool
            _2 = vector each_lane _1
            _5 = 1:bool
            block {
                loop {
                    _3 = _2
                    _4 = vector each_lane shr.wrapping u16 _0, _3
                    cond _5 { exit 1 }
                }
            }
            return _4
        }
    "#;
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert!(text.contains("simd::shift_scalar(SET, false"), "{text}");
}

#[test]
fn splat_shift_calls_preserve_operands_and_values() {
    let mir = r#"
        fn looped(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16] term t1 = u32 term t2 = bool
            let _2: t0 let _3: t0 let _4: t1 let _5: t2
            _2 = vector each_lane _1
            _4 = 0:u32
            block {
                loop {
                    _3 = vector each_lane shr.wrapping u16 _0, _2
                    _1 = add.wrapping u16 _1, 1:u16
                    _4 = add.wrapping u32 _4, 1:u32
                    _5 = eq u32 _4, 2:u32
                    cond _5 { exit 1 }
                }
            }
            return _3
        }
        fn blocked(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16] term t1 = bool
            let _2: t0 let _3: t0 let _4: t1
            _2 = vector each_lane _1
            _4 = 1:bool
            block {
                _1 = 5:u16
                cond _4 { exit 0 }
                _2 = vector each_lane _1
            }
            _3 = vector each_lane shr.wrapping u16 _0, _2
            return _3
        }
        fn swapped(_0: t0, _1: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _1, _0
            return _2
        }
        fn call_swapped(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0 let _3: t0
            _2 = vector each_lane _1
            _3 = call swapped(_0, _2)
            return _3
        }
        fn ignored(_0: t0, _1: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _0, 3:u16
            return _2
        }
        fn call_ignored(_0: t0, _1: u16) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0 let _3: t0
            _2 = vector each_lane _1
            _3 = call ignored(_0, _2)
            return _3
        }
    "#;
    let main = r#"
        let input = mir::V0([8u16; 16]);
        println!("{} {} {} {}", mir::looped(input, 1).0[0], mir::blocked(input, 1).0[0],
            mir::call_swapped(input, 1).0[0], mir::call_ignored(input, 1).0[0]);
    "#;
    assert_eq!(
        run(
            mir,
            &["looped", "blocked", "call_swapped", "call_ignored"],
            main
        ),
        "4 4 0 1\n"
    );
}

#[test]
fn variable_vector_shifts_keep_variable_runtime_path() {
    let mir = r#"
        fn f(_0: t0, _1: t0) -> t0 {
            term t0 = simd [u16; 16]
            let _2: t0
            _2 = vector each_lane shr.wrapping u16 _0, _1
            return _2
        }
    "#;
    let text = translate(mir, &["f".to_string()]).expect("a translation");
    assert!(text.contains("simd::shift(SET, false"), "{text}");
    assert!(!text.contains("simd::shift_scalar"), "{text}");
}

#[test]
fn bit_operations() {
    let mir = include_str!("../../mir2llvm/tests/bits.mir");
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    let entries: Vec<&str> = program.functions.keys().map(|it| it.as_str()).collect();
    let main = include_str!("../../mir2llvm/tests/kit/bits_main.in");
    let (folder, program) = build(mir, &entries, main);
    succeeds(&mut Command::new(&program), folder.path());
    succeeds(
        Command::new("rustc")
            .args(["--edition", "2024", "--cfg", "mir2rs_scalar", "-o"])
            .args([&program, &folder.path().join("main.rs")]),
        folder.path(),
    );
    succeeds(&mut Command::new(program), folder.path());
    check_32_bit_targets(folder.path());
}

/// Unsafe Rust calls an entry by its own name, so what `mir2rs` numbers gets another.
#[test]
fn an_entry_keeps_a_name_that_looks_numbered() {
    let mir = "
        fn ptr0(_0: u32) -> u32 { let _1: raw_pointer let _2: u32
            _1 = function_pointer other::g _2 = call indirect _1(_0) return _2 }
        fn ptr0_(_0: u32) -> u32 { let _1: u32 _1 = call other::g(_0) return _1 }
        fn f2_g(_0: u32) -> u32 { return _0 }
        fn S0_N(_0: u32) -> u32 { let _1: non_null let _2: u32
            _1 = static_pointer other::N _2 = load *(_1: u32) return _2 }
        fn other::g(_0: u32) -> u32 { let _1: u32 _1 = add.wrapping u32 _0, 1:u32 return _1 }
        static other::N: u32 { initial 7:u32 }";
    let main =
        "assert_eq!([mir::ptr0(1), mir::ptr0_(2), mir::f2_g(3), mir::S0_N(4)], [2, 3, 3, 7]);";
    for entries in [
        ["ptr0", "ptr0_", "f2_g", "S0_N"],
        ["f2_g", "S0_N", "ptr0_", "ptr0"],
    ] {
        let (folder, program) = build(mir, &entries, main);
        succeeds(&mut Command::new(program), folder.path());
    }
}

#[test]
fn narrow_unreachable_aborts_even_without_debug_checks() {
    let (folder, _) = build(
        "fn edge() -> unit { unreachable }",
        &["edge"],
        "mir::edge();",
    );
    succeeds(
        Command::new("rustc").args([
            "--edition=2024",
            "--target=wasm32-wasip1",
            "-Cdebug-assertions=no",
            "main.rs",
        ]),
        folder.path(),
    );
    let output = Command::new("wasmtime")
        .arg("main.wasm")
        .current_dir(folder.path())
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && errors.contains("proved unreachable only for 64-bit"),
        "{errors}"
    );
}

/// Each way that a `NonZero` can get to Rust: by value, in a list or a struct that MIR writes in place, and from bits.
const NONZERO: [&str; 14] = [
    "one",
    "two",
    "array",
    "slice",
    "given",
    "vec",
    "held",
    "exact",
    "bits",
    "container",
    "field",
    "raw",
    "nested",
    "signed",
];

/// The square of 2^16 is 2^32, which is zero in 32 bits.
fn nonzero_fixture() -> tempfile::TempDir {
    // What each function begins with. `t4` is a slice of them, and `t9` a `Vec`.
    let terms = r#"
            term t0 = usize term t1 = impl "core::num::nonzero::impl-Integer-for-usize"
            term t2 = core::num::nonzero::NonZero<t0, t1> term t3 = core::num::nonzero::InnerUsize
            term t4 = core::slice::MutSlice<t2> term t5 = [t2; 1] term t6 = c::Held
            term t7 = alloc::alloc::Global term t8 = impl "alloc::alloc::impl-Allocator-for-Global"
            term t9 = alloc::vec::Vec<t2, t7, t8> term t10 = generated_pair<t2, t0>"#;
    let mir = r#"
        fn c::one(_0: usize) -> t2 { TERMS
            let _1: usize let _2: t3 let _3: t2
            _1 = mul.wrapping usize _0, _0
            _2 = construct t3.0(_1)
            _3 = construct t2.0(_2)
            return _3
        }
        fn c::two(_0: usize) -> t10 { TERMS
            let _1: t2 let _2: t10
            _1 = call c::one(_0)
            _2 = construct t10.0(_1, _0)
            return _2
        }
        fn c::array(_0: usize, _1: non_null) -> unit { TERMS
            let _2: t2
            _2 = call c::one(_0) store *(_1: t5)[0:usize] = _2 return 0:unit
        }
        fn c::slice(_0: usize, _1: t4) -> unit { TERMS
            let _2: t2 let _3: non_null
            _2 = call c::one(_0) _3 = extract _1.0.0 store *(_3: t2) = _2 return 0:unit
        }
        fn c::given(_0: usize, _1: t4) -> t4 { TERMS
            let _2: unit _2 = call c::slice(_0, _1) return _1
        }
        fn c::vec(_0: usize, _1: t9) -> t9 { TERMS
            term t11 = alloc::vec::Header<t2>
            let _2: t2 let _3: t11 let _4: non_null
            _2 = call c::one(_0) _3 = extract _1.0.0 _4 = extract _3.0.0 store *(_4: t2) = _2 return _1
        }
        fn c::held(_0: usize) -> t6 { TERMS
            let _1: t2 let _2: t6 _1 = call c::one(_0) _2 = construct t6.0(_1) return _2
        }
        fn c::exact(_0: usize, _1: non_null) -> unit { TERMS
            let _2: t2 _2 = call c::one(_0) store *(_1: t6).0.0 = _2 return 0:unit
        }
        fn c::bits(_0: usize, _1: non_null) -> unit { TERMS
            let _2: usize let _3: t2
            _2 = mul.wrapping usize _0, _0 _3 = intrinsic transmute<t0, t2>(_2)
            store *(_1: t5)[0:usize] = _3 return 0:unit
        }
        fn c::container(_0: usize) -> t6 { TERMS
            let _1: usize let _2: t6
            _1 = mul.wrapping usize _0, _0
            _2 = intrinsic transmute<t0, t6>(_1) return _2
        }
        fn c::field(_0: usize, _1: non_null) -> unit { TERMS
            let _2: usize _2 = mul.wrapping usize _0, _0
            store *(_1: t6).0.0.0.0.0.0 = _2 return 0:unit
        }
        fn c::plain(_0: usize, _1: non_null) -> unit { TERMS
            let _2: usize _2 = mul.wrapping usize _0, _0
            store *(_1: usize) = _2 return 0:unit
        }
        fn c::raw(_0: usize, _1: non_null) -> unit { TERMS
            let _2: usize let _3: non_null let _4: t6
            _2 = mul.wrapping usize _0, _0
            with_storage _3: usize {
                store *(_3: usize) = _2
                _4 = load *(_3: t6)
                store *(_1: t6) = _4
            }
            return 0:unit
        }
        fn c::nested(_0: usize) -> usize { TERMS
            term t11 = [t10; 1] term t12 = c::Choice<t11>
            term t13 = generated_pair<t0, t0> term t14 = [t13; 1] term t15 = c::Choice<t14>
            let _1: usize let _2: t13 let _3: t14 let _4: t15 let _5: t12
            _1 = mul.wrapping usize _0, _0
            _4 = construct t15.0(0:usize)
            _5 = intrinsic transmute<t15, t12>(_4)
            _2 = construct t13.0(_1, 0:usize) _3 = construct t14.0(_2)
            _4 = construct t15.1(_3)
            _5 = intrinsic transmute<t15, t12>(_4)
            return _1
        }
        fn c::signed(_0: usize) -> usize { TERMS
            term t11 = isize term t12 = impl "core::num::nonzero::impl-Integer-for-isize"
            term t13 = core::num::nonzero::NonZero<t11, t12> term t14 = [t13; 1]
            let _1: usize let _2: t14 _1 = mul.wrapping usize _0, _0
            _2 = intrinsic transmute<t0, t14>(_1) return _1
        }
        type c::Choice<t0> { variant(usize) variant(t0) tag u8 }
        type core::num::nonzero::InnerIsize { variant(isize) valid 1 18446744073709551615 }
        impl "core::num::nonzero::impl-Integer-for-isize" { trait core::num::nonzero::Integer
            term t0 = isize term t1 = core::num::nonzero::InnerIsize part t0 part t1 }
        type generated_pair<t0, t1> { variant(t0, t1) }
        type c::Held { term t0 = usize term t1 = impl "core::num::nonzero::impl-Integer-for-usize"
            term t2 = core::num::nonzero::NonZero<t0, t1> variant(t2) }
        type core::slice::MutSlice<t0> { variant(non_null, usize) }
        type alloc::vec::Vec<t0, t1, t2> { term t3 = alloc::vec::Header<t0> variant(t3, t1) }
        type alloc::vec::Header<t0> { variant(non_null, usize, usize) }
        type alloc::alloc::Global { variant() }
        type core::num::nonzero::NonZero<t0, t1> { term t2 = part t1.1 variant(t2) }
        type core::num::nonzero::InnerUsize { variant(usize) valid 1 18446744073709551615 }
        impl "core::num::nonzero::impl-Integer-for-usize" { trait core::num::nonzero::Integer
            term t0 = usize term t1 = core::num::nonzero::InnerUsize part t0 part t1 }"#
        .replace("TERMS", terms);
    let path = "\"core::num::nonzero::NonZero\"";
    let list = format!("\"alloc::vec::Vec\" {path}");
    let mut interface = "public_type c::Held {\nderive \"Copy\"\nfield \"it\" \"core::num::nonzero::NonZero<usize>\" public\nsend\nsync\n}\n"
        .to_string();
    for (name, more) in [
        ("plain", "parameter to \"&mut usize\"".into()),
        ("one", format!("result \"NonZero<usize>\" {path}")),
        ("two", format!("result \"(NonZero<usize>, usize)\" {path}")),
        (
            "array",
            format!("parameter to \"&mut [NonZero<usize>; 1]\" {path}"),
        ),
        (
            "slice",
            format!("parameter to \"&mut [NonZero<usize>]\" {path}"),
        ),
        (
            "given",
            format!(
                "parameter to \"&mut [NonZero<usize>]\" {path}\nresult \"&mut [NonZero<usize>]\" {path}"
            ),
        ),
        (
            "vec",
            format!(
                "parameter to \"Vec<NonZero<usize>>\" {list}\nresult \"Vec<NonZero<usize>>\" {list}"
            ),
        ),
        ("held", "result \"Held\" \"c::Held\"".into()),
        ("exact", "parameter to \"&mut Held\" \"c::Held\"".into()),
        ("container", "result \"Held\" \"c::Held\"".into()),
        ("field", "parameter to \"&mut Held\" \"c::Held\"".into()),
        ("raw", "parameter to \"&mut Held\" \"c::Held\"".into()),
        ("nested", "result \"usize\"".into()),
        ("signed", "result \"usize\"".into()),
        (
            "bits",
            format!("parameter to \"&mut [NonZero<usize>; 1]\" {path}"),
        ),
    ] {
        interface += &format!("public_fn c::{name} {{\nparameter side \"usize\"\n{more}\n}}\n");
    }
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    let exports: Vec<_> = std::iter::once("plain")
        .chain(NONZERO)
        .map(|it| format!("c::{it}"))
        .collect();
    write("snek.toml", &format!("[rs]\nexports = {exports:?}\n"));
    let package = rattle_fixtures::package("c", &interface, &mir).expect("a package");
    let files = mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        )
        .expect("a test library"),
        mir2rs::Goal::Speed,
    );
    for (name, text) in files.expect("a translation") {
        match name {
            "lib.rs" => {
                let main = "
fn squared(how: &str, side: usize) -> core::num::NonZero<usize> {
    let seven = core::num::NonZero::new(7).unwrap();
    let mut list = [seven];
    match how {
        \"one\" => return one(side),
        \"two\" => return two(side).0,
        \"array\" => array(side, &mut list),
        \"slice\" => slice(side, &mut list),
        \"given\" => return given(side, &mut list)[0],
        \"vec\" => return vec(side, vec![seven])[0],
        \"held\" => return held(side).it,
        \"container\" => return container(side).it,
        \"nested\" => return core::num::NonZero::new(nested(side)).unwrap(),
        \"signed\" => return core::num::NonZero::new(signed(side)).unwrap(),
        \"exact\" | \"field\" | \"raw\" => {
            let mut it = Held { it: seven };
            match how {
                \"exact\" => exact(side, &mut it),
                \"field\" => field(side, &mut it),
                _ => raw(side, &mut it),
            }
            return it.it;
        }
        \"bits\" => bits(side, &mut list),
        _ => panic!(\"{how}\"),
    }
    list[0]
}

fn main() {
    let how = std::env::args().nth(1).unwrap();
    // The same projected address and value as field(), without the NonZero invariant.
    let mut plain_word = 7;
    plain(0, &mut plain_word);
    assert_eq!(plain_word, 0);
    assert_eq!(squared(&how, 3).get(), 9);
    println!(\"fits\");
    println!(\"{}\", squared(&how, 1 << 16));
}
";
                write("main.rs", &(text + main));
            }
            _ => write(name, &text),
        }
    }
    folder
}

/// Rust may take a `NonZero` to have no zero, so 32 bits have to stop before there is one.
#[track_caller]
fn gives_no_zero(run: &mut Command, is_wide: bool) {
    let output = run.output().expect("it starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    let printed = String::from_utf8_lossy(&output.stdout);
    if is_wide {
        assert!(output.status.success(), "{run:?}: {output:?}");
        assert_eq!(printed, "fits\n4294967296\n");
        return;
    }
    assert!(!output.status.success(), "{printed}");
    assert_eq!(printed, "fits\n", "{errors}");
    assert!(
        errors.contains("proved unreachable only for 64-bit")
            && !errors.contains("Undefined Behavior"),
        "{errors}"
    );
}

#[test]
fn a_nonzero_that_wraps_to_zero_aborts_on_32_bits() {
    let folder = nonzero_fixture();
    let path = folder.path();
    let rustc = |arguments: &[&str]| {
        let mut rustc = Command::new("rustc");
        succeeds(
            rustc
                .args(["--edition=2024", "-Cdebug-assertions=no", "main.rs"])
                .args(arguments),
            path,
        );
    };
    rustc(&["-o", "main"]);
    rustc(&["--target=wasm32-wasip1"]);
    for export in NONZERO {
        gives_no_zero(Command::new(path.join("main")).arg(export), true);
        let mut narrow = Command::new("wasmtime");
        gives_no_zero(narrow.args(["main.wasm", export]).current_dir(path), false);
    }
}

#[test]
fn a_folded_size_must_fit_the_targets_word_even_with_capped_lints() {
    let mir = "
        fn size() -> usize {
            term t0 = [u32; 1073741824]
            let _0: usize
            _0 = size_of t0
            return _0
        }";
    let (folder, program) = build(
        mir,
        &["size"],
        "assert_eq!(mir::size() as u64, 1u64 << 32);",
    );
    succeeds(&mut Command::new(program), folder.path());
    let output = Command::new("rustc")
        .args([
            "--edition=2024",
            "--target=wasm32-wasip1",
            "--cap-lints=allow",
            "main.rs",
        ])
        .current_dir(folder.path())
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && errors.contains("a number is too large for a 32-bit target"),
        "{errors}"
    );
}

#[test]
fn switch_keys_must_fit_the_targets_word() {
    let mir = |ty, key| {
        format!(
            "fn pick(_0: {ty}) -> u8 {{ switch _0 {{ 0, {key} => {{ return 1:u8 }} otherwise => {{ return 2:u8 }} }} }}"
        )
    };
    for (ty, key, value) in [
        ("usize", 4294967296u64, "4294967296"),
        ("isize", 2147483648, "2147483648"),
        ("isize", (-2147483649i64) as u64, "-2147483649"),
    ] {
        let call = format!("assert_eq!(mir::pick({value}), 1);");
        let (folder, program) = build(&mir(ty, key), &["pick"], &call);
        succeeds(&mut Command::new(program), folder.path());
        // Only the arm is out of range, even when nothing calls the function.
        std::fs::write(
            folder.path().join("main.rs"),
            "mod mir; mod rt; mod simd; fn main() {}",
        )
        .unwrap();
        let output = Command::new("rustc")
            .args([
                "--edition=2024",
                "--target=wasm32-wasip1",
                "--emit=metadata",
                "main.rs",
            ])
            .current_dir(folder.path())
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success()
                && errors.contains("a number is too large for a 32-bit target"),
            "{ty} {key}: {errors}"
        );
    }
    let (folder, _) = build(
        &mir("isize", i32::MIN as u64),
        &["pick"],
        "assert_eq!(mir::pick(-2147483648), 1); assert_eq!(mir::pick(-1), 2);",
    );
    check_32_bit_targets(folder.path());
}
