use super::RUNTIME;
use super::simd128::{Kind, Simd128Bug, VECTORS, ask, check_body, module, resolve, version, wrong};
use super::source::place;
use crate::emit::WASM32_DECLARATIONS;
use rattle_ir::interface::{Field, Shape, Type};

/// The runtime defines just what a module's text says that it can call. `wasm-ld` compares the types.
#[test]
fn the_runtime_has_what_a_module_declares() {
    let declared = WASM32_DECLARATIONS.lines().filter_map(|it| {
        let (_, name) = it.split_once('@')?;
        Some(name.split_once('(')?.0)
    });
    let mut count = 0;
    for name in declared {
        count += 1;
        let is_defined = |it: &str| {
            it.contains(&format!("{name}(")) && it.ends_with('{') && !it.starts_with('\t')
        };
        assert!(RUNTIME.lines().any(is_defined), "wasm32.c has no {name}");
    }
    assert_eq!(count, 7);
}

/// A source of another repository is read from its commit, never from a file of ours, and is never left out.
#[test]
fn a_source_of_another_repository_is_in_its_commit() {
    let root = tempfile::tempdir().expect("a folder");
    let (folder, commits) = (root.path().join("rattle/own"), root.path().join("git"));
    let other = commits.join("c0/rattle/other/src");
    for it in [&folder.join("src"), &other] {
        std::fs::create_dir_all(it).expect("a folder");
        std::fs::write(it.join("lib.rt"), "").expect("a file");
    }
    let place = |path: &str| place(&folder, &commits, path);
    let own = place("rattle/own/src/lib.rt").expect("ours");
    assert_eq!(own, folder.join("src/lib.rt"));
    let theirs = place("c0:rattle/other/src/lib.rt").expect("theirs");
    assert_eq!(theirs, other.join("lib.rt"));
    let error = place("c1:rattle/own/src/lib.rt").expect_err("another commit");
    assert!(
        error.contains("`snek fetch --sources own` gets it"),
        "{error}"
    );
    assert!(place("rattle/other/src/lib.rt").is_err());
}

#[test]
fn a_ghost_does_not_hide_public_fields() {
    let shape = Shape {
        derives: Vec::new(),
        docs: Vec::new(),
        drop: None,
        equality: None,
        is_derived_drop: false,
        is_non_exhaustive: false,
        c_order: Vec::new(),
        variances: Vec::new(),
        exposed: Vec::new(),
        fields: vec![Field {
            docs: Vec::new(),
            is_public: true,
            name: "value".into(),
            ty: Type::Scalar("u64".into()),
        }],
        generics: Vec::new(),
        ghosts: vec!["invariant".into()],
        has_owns: false,
        implements: Vec::new(),
        is_send: true,
        is_sync: true,
        lifetimes: Vec::new(),
        reprs: Vec::new(),
        variants: None,
    };
    assert_eq!(super::visibility(&shape), (true, false));
}

#[test]
fn a_non_exhaustive_value_is_refused_but_an_opaque_handle_is_allowed() {
    let shape = Shape {
        derives: Vec::new(),
        docs: Vec::new(),
        drop: None,
        equality: None,
        is_derived_drop: false,
        is_non_exhaustive: true,
        c_order: Vec::new(),
        variances: Vec::new(),
        exposed: Vec::new(),
        fields: Vec::new(),
        generics: Vec::new(),
        ghosts: Vec::new(),
        has_owns: false,
        implements: Vec::new(),
        is_send: true,
        is_sync: true,
        lifetimes: Vec::new(),
        reprs: Vec::new(),
        variants: None,
    };
    let error = super::refuse_non_exhaustive_value("c::Visible", &shape, true)
        .expect_err("a value cannot hide the attribute");
    assert!(error.contains("c::Visible"), "{error}");
    super::refuse_non_exhaustive_value("c::Hidden", &shape, false)
        .expect("an opaque handle hides the attribute");
}

#[derive(Clone, Copy)]
enum Lowering {
    GoodO3,
    GoodO0,
    /// `Kind::Const`: negative `i32.const` (-128 / -32768);
    /// `Kind::Scalar`: unmasked `local.get 0` (exact LLVM 23.1.6 bug);
    /// `Kind::Vector`: `extract_lane_s` without mask.
    WrongPrimary,
    /// Extra wrong variant (`Kind::Scalar`: `i32.extend*_s`; `Kind::Const`: `-O0` local; `Kind::Vector`: `-O0` `extract_lane_s`).
    WrongAlt,
    /// Extra wrong variant for `Kind::Scalar`: too-wide mask (`511` / `131071`).
    WrongWideMask,
    /// Extra wrong variant for `Kind::Scalar`: `splat` + `extract_lane_s 0`.
    WrongSplatSign,
    /// Extra valid variant: `extract_lane_s` + mask (for `Vector`), `splat` + `extract_lane_u 0` (for `Scalar`), `v128.and` (for `Const`).
    GoodAlt,
}

fn store_op(lanes: u32, bits: u32) -> &'static str {
    match (lanes, bits) {
        (4, 8) => "v128.store32_lane\t0, 0",
        (8, 8) | (4, 16) => "v128.store64_lane\t0, 0",
        (16, 8) | (8, 16) => "v128.store\t0",
        _ => unreachable!(),
    }
}

fn emit_probe(kind: Kind, lanes: u32, bits: u32, lowering: Lowering) -> String {
    use std::fmt::Write;
    let name = kind.name(lanes, bits);
    let lane = if bits == 8 { "i8x16" } else { "i16x8" };
    let mask = (1u32 << bits) - 1;
    let amt_mask = bits - 1;
    let high_bit = 1i32 << (bits - 1);
    let neg_bit = -high_bit;
    let store = store_op(lanes, bits);
    let sig = match kind {
        Kind::Const => "(v128, i32) -> ()",
        Kind::Scalar => "(i32, v128, i32) -> ()",
        Kind::Vector => "(v128, v128, i32) -> ()",
    };
    let mut out = format!("{name}:    # @{name}\n\t.functype\t{name} {sig}\n");
    let use_o0 = matches!(lowering, Lowering::GoodO0)
        || (matches!(lowering, Lowering::WrongAlt) && matches!(kind, Kind::Const | Kind::Vector));
    if use_o0 {
        let _ = writeln!(out, "\t.local\ti32, i32, i32, v128");
        let base = match kind {
            Kind::Const => 2,
            Kind::Scalar | Kind::Vector => 3,
        };
        let (lhs_local, amt_local, vec_local, dst_param) = (
            base,
            base + 1,
            base + 3,
            if kind == Kind::Const { 1 } else { 2 },
        );
        let by_param = if kind == Kind::Const { 0 } else { 1 };
        match kind {
            Kind::Const => {
                let c = if matches!(lowering, Lowering::WrongAlt) {
                    neg_bit
                } else {
                    high_bit
                };
                let _ = writeln!(out, "\ti32.const\t{c}\n\tlocal.set\t{lhs_local}");
            }
            Kind::Scalar => {
                let _ = writeln!(
                    out,
                    "\tlocal.get\t0\n\ti32.const\t{mask}\n\ti32.and\n\tlocal.set\t{lhs_local}"
                );
            }
            Kind::Vector => {}
        }
        let _ = writeln!(out, "\ti32.const\t{amt_mask}\n\tlocal.set\t{amt_local}");
        for i in 0..lanes {
            if i > 0 {
                let _ = writeln!(out, "\tlocal.get\t{vec_local}");
            }
            match kind {
                Kind::Const | Kind::Scalar => {
                    let _ = writeln!(out, "\tlocal.get\t{lhs_local}");
                }
                Kind::Vector => {
                    let ext = if matches!(lowering, Lowering::WrongAlt) {
                        "extract_lane_s"
                    } else {
                        "extract_lane_u"
                    };
                    let _ = writeln!(out, "\tlocal.get\t0\n\t{lane}.{ext}\t{i}");
                }
            }
            let _ = writeln!(
                out,
                "\tlocal.get\t{by_param}\n\t{lane}.extract_lane_u\t{i}\n\tlocal.get\t{amt_local}\n\ti32.and\n\ti32.shr_u"
            );
            if i == 0 {
                let _ = writeln!(out, "\t{lane}.splat\n\tlocal.set\t{vec_local}");
            } else {
                let _ = writeln!(out, "\t{lane}.replace_lane\t{i}\n\tlocal.set\t{vec_local}");
            }
        }
        let _ = writeln!(
            out,
            "\tlocal.get\t{dst_param}\n\tlocal.get\t{vec_local}\n\t{store}\n\treturn\n\tend_function"
        );
        return out;
    }

    let (dst_param, by_param) = match kind {
        Kind::Const => (1, 0),
        Kind::Scalar | Kind::Vector => (2, 1),
    };
    if matches!(lowering, Lowering::GoodAlt) && kind == Kind::Const {
        let _ = writeln!(out, "\t.local\tv128");
        let _ = writeln!(
            out,
            "\tlocal.get\t{by_param}\n\tv128.const\t{amt_mask}\n\tv128.and\n\tlocal.set\t2"
        );
    }
    let _ = writeln!(out, "\tlocal.get\t{dst_param}");
    for i in 0..lanes {
        match (kind, lowering) {
            (Kind::Const, Lowering::WrongPrimary) => {
                let _ = writeln!(out, "\ti32.const\t{neg_bit}");
            }
            (Kind::Const, _) => {
                let _ = writeln!(out, "\ti32.const\t{high_bit}");
            }
            (Kind::Scalar, Lowering::GoodO3) => {
                if i == 0 {
                    let _ = writeln!(
                        out,
                        "\tlocal.get\t0\n\ti32.const\t{mask}\n\ti32.and\n\tlocal.tee\t0"
                    );
                } else {
                    let _ = writeln!(out, "\tlocal.get\t0");
                }
            }
            (Kind::Scalar, Lowering::GoodAlt) => {
                let _ = writeln!(
                    out,
                    "\tlocal.get\t0\n\t{lane}.splat\n\t{lane}.extract_lane_u\t0"
                );
            }
            (Kind::Scalar, Lowering::WrongPrimary) => {
                let _ = writeln!(out, "\tlocal.get\t0");
            }
            (Kind::Scalar, Lowering::WrongAlt) => {
                let ext = if bits == 8 {
                    "i32.extend8_s"
                } else {
                    "i32.extend16_s"
                };
                let _ = writeln!(out, "\tlocal.get\t0\n\t{ext}");
            }
            (Kind::Scalar, Lowering::WrongWideMask) => {
                let wide = (mask << 1) | 1;
                let _ = writeln!(out, "\tlocal.get\t0\n\ti32.const\t{wide}\n\ti32.and");
            }
            (Kind::Scalar, Lowering::WrongSplatSign) => {
                let _ = writeln!(
                    out,
                    "\tlocal.get\t0\n\t{lane}.splat\n\t{lane}.extract_lane_s\t0"
                );
            }
            (Kind::Vector, Lowering::GoodO3) => {
                let _ = writeln!(out, "\tlocal.get\t0\n\t{lane}.extract_lane_u\t{i}");
            }
            (Kind::Vector, Lowering::GoodAlt) => {
                let _ = writeln!(
                    out,
                    "\tlocal.get\t0\n\t{lane}.extract_lane_s\t{i}\n\ti32.const\t{mask}\n\ti32.and"
                );
            }
            (Kind::Vector, Lowering::WrongPrimary) => {
                let _ = writeln!(out, "\tlocal.get\t0\n\t{lane}.extract_lane_s\t{i}");
            }
            _ => unreachable!(),
        }
        if matches!(lowering, Lowering::GoodAlt) && kind == Kind::Const {
            let _ = writeln!(
                out,
                "\tlocal.get\t2\n\t{lane}.extract_lane_s\t{i}\n\ti32.const\t{amt_mask}\n\ti32.and\n\ti32.shr_u"
            );
        } else {
            let _ = writeln!(
                out,
                "\tlocal.get\t{by_param}\n\t{lane}.extract_lane_u\t{i}\n\ti32.const\t{amt_mask}\n\ti32.and\n\ti32.shr_u"
            );
        }
        if i == 0 {
            let _ = writeln!(out, "\t{lane}.splat");
        } else {
            let _ = writeln!(out, "\t{lane}.replace_lane\t{i}");
        }
    }
    let _ = writeln!(out, "\t{store}\n\tend_function");
    out
}

fn assembly_with(pick: impl Fn(Kind, u32, u32) -> Lowering) -> String {
    let mut out = String::new();
    for (lanes, bits) in VECTORS {
        for kind in Kind::ALL {
            out.push_str(&emit_probe(kind, lanes, bits, pick(kind, lanes, bits)));
        }
    }
    out
}

#[test]
fn each_wrong_shift_of_simd128_is_found() {
    for base in [Lowering::GoodO3, Lowering::GoodO0, Lowering::GoodAlt] {
        assert_eq!(wrong(&assembly_with(|_, _, _| base)), Ok(vec![]));
    }
    // Every single (kind, lanes, bits) probe must independently detect its wrong lowerings.
    for (target_lanes, target_bits) in VECTORS {
        for target_kind in Kind::ALL {
            let wrongs: &[Lowering] = match target_kind {
                Kind::Const => &[Lowering::WrongPrimary, Lowering::WrongAlt],
                Kind::Scalar => &[
                    Lowering::WrongPrimary,
                    Lowering::WrongAlt,
                    Lowering::WrongWideMask,
                    Lowering::WrongSplatSign,
                ],
                Kind::Vector => &[Lowering::WrongPrimary, Lowering::WrongAlt],
            };
            for &bad in wrongs {
                let text = assembly_with(|k, l, b| {
                    if (k, l, b) == (target_kind, target_lanes, target_bits) {
                        bad
                    } else {
                        Lowering::GoodO3
                    }
                });
                assert_eq!(
                    wrong(&text),
                    Ok(vec![target_kind.label(target_lanes, target_bits)]),
                    "{target_kind:?} <{target_lanes} x i{target_bits}>"
                );
            }
        }
    }
    // Fail-closed checks on missing, truncated, or unexpected assembly.
    let whole = assembly_with(|_, _, _| Lowering::GoodO3);
    for cut in [
        "",
        whole.split("shift_vec_8_16:").next().unwrap_or_default(),
        whole.rsplit_once("end_function").unwrap().0,
    ] {
        assert!(wrong(cut).is_err(), "expected fail-closed error");
    }
    for (from, to) in [
        ("v128.store32_lane\t0, 0", "v128.store\t0"),
        ("i32.shr_u", "i32.shr_s"),
        ("(i32, v128, i32) -> ()", "(v128, i32) -> ()"),
        ("end_function", "nop\n\tend_function"),
    ] {
        assert!(
            wrong(&whole.replacen(from, to, 1)).is_err(),
            "{from} -> {to} must fail closed"
        );
    }
    // An unrecognized probe body must not hide wrong shifts already found in other probes.
    let mixed = assembly_with(|k, l, b| {
        if (k, l, b) == (Kind::Const, 4, 8) {
            Lowering::WrongPrimary
        } else {
            Lowering::GoodO3
        }
    });
    let mixed_truncated = mixed.split("shift_vec_8_16:").next().unwrap_or_default();
    assert_eq!(wrong(mixed_truncated), Ok(vec![Kind::Const.label(4, 8)]));

    // Widened legal-lane lowering (all 128/bits lanes) and `i8x16.shuffle` are accepted when every
    // shift's LHS is zero-extended, and still rejected when any widened lane's LHS is unmasked.
    let widened_good = {
        use std::fmt::Write;
        let mut body = String::from(
            "shift_var_4_8:\n\t.functype\tshift_var_4_8 (i32, v128, i32) -> ()\n\t.local\tv128\n\
             \tlocal.get\t0\n\ti8x16.splat\n\tlocal.get\t1\n\ti8x16.shuffle\t0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0\n\tlocal.set\t3\n\
             \tlocal.get\t2\n",
        );
        for i in 0..16 {
            let _ = writeln!(
                body,
                "\tlocal.get\t3\n\ti8x16.extract_lane_u\t{i}\n\tlocal.get\t1\n\ti8x16.extract_lane_u\t{i}\n\ti32.const\t7\n\ti32.and\n\ti32.shr_u"
            );
            if i == 0 {
                body.push_str("\ti8x16.splat\n");
            } else {
                let _ = writeln!(body, "\ti8x16.replace_lane\t{i}");
            }
        }
        body.push_str("\tv128.store32_lane\t0, 0\n\treturn\n\tend_function\n");
        let base = assembly_with(|_, _, _| Lowering::GoodO3);
        let original = emit_probe(Kind::Scalar, 4, 8, Lowering::GoodO3);
        base.replacen(&original, &body, 1)
    };
    assert_eq!(wrong(&widened_good), Ok(vec![]));
    let widened_bad =
        widened_good.replacen("i8x16.extract_lane_u\t15", "i8x16.extract_lane_s\t15", 1);
    assert_eq!(wrong(&widened_bad), Ok(vec![Kind::Scalar.label(4, 8)]));
}

/// Real `llc` output at both `-O3` and `-O0` must parse without fail-closed errors.
#[test]
fn real_llc_o3_and_o0_parse_cleanly() {
    use crate::tools::{command, run_within, save};
    use std::time::Duration;
    let folder = tempfile::tempdir().expect("a folder");
    let path = save(folder.path().join("simd128.ll"), &module()).expect("probe IR");
    let llc_version = version(&|| command("llc")).expect("llc --version");
    for level in [3, 0] {
        let mut cmd = command("llc");
        cmd.arg(format!("-O{level}"))
            .args(["-mattr=+simd128", "-filetype=asm"])
            .arg(&path)
            .args(["-o", "-"]);
        let asm = run_within(&mut cmd, Duration::from_secs(60)).expect("llc runs");
        for (lanes, bits) in VECTORS {
            for kind in Kind::ALL {
                let ok = check_body(&asm, kind, lanes, bits).unwrap_or_else(|e| {
                    panic!("llc -O{level} failed to parse {kind:?} <{lanes} x i{bits}>: {e}")
                });
                if llc_version.contains("LLVM version 23.1.6") {
                    assert_eq!(
                        ok,
                        kind == Kind::Vector,
                        "llc -O{level} {kind:?} <{lanes} x i{bits}>"
                    );
                }
            }
        }
        let found = wrong(&asm).unwrap_or_else(|e| panic!("llc -O{level} failed to parse: {e}"));
        if llc_version.contains("LLVM version 23.1.6") {
            let expected: Vec<String> = VECTORS
                .into_iter()
                .flat_map(|(lanes, bits)| {
                    [
                        Kind::Const.label(lanes, bits),
                        Kind::Scalar.label(lanes, bits),
                    ]
                })
                .collect();
            assert_eq!(found, expected, "llc -O{level}");
        }
    }
}

/// An `llc` that has it fixed passes, and every other is refused, also one of which nothing is known.
#[cfg(unix)]
#[test]
fn only_an_llc_that_gets_simd128_right_may_be_used() {
    use crate::tools::foreign;
    let folder = tempfile::tempdir().expect("a folder");
    let fixed_o3 = assembly_with(|_, _, _| Lowering::GoodO3);
    let fixed_o0 = assembly_with(|_, _, _| Lowering::GoodO0);
    let broken = assembly_with(|kind, _, _| match kind {
        Kind::Const | Kind::Scalar => Lowering::WrongPrimary,
        Kind::Vector => Lowering::GoodO3,
    });
    // By what it writes at each level.
    let asks = |fast: &str, slow: &str| {
        for (name, text) in [("-O3", fast), ("-O0", slow)] {
            std::fs::write(folder.path().join(name), text).expect("a file");
        }
        let script =
            "case $1 in --version) echo '  LLVM version 23.1.9' ;; *) exec cat \"$0/$1\" ;; esac";
        let llc = || {
            let mut llc = foreign("sh");
            llc.args(["-c", script]).arg(folder.path());
            llc
        };
        ask(&llc, &version(&llc)?, folder.path())
    };
    assert_eq!(asks(&fixed_o3, &fixed_o0), Ok(None));
    for (fast, slow, level) in [(&broken, &fixed_o0, 3), (&fixed_o3, &broken, 0)] {
        let why = asks(fast, slow).expect("an answer").expect("a refusal");
        assert_eq!(why.level, level);
        let (why, level) = (why.to_string(), format!("-O{level}"));
        for part in [
            "issues/873",
            "LLVM version 23.1.9",
            &level,
            "`<8 x i16>` (const)",
            "`<8 x i16>` (scalar var)",
        ] {
            assert!(why.contains(part), "{part} in {why}");
        }
    }
    let unknown = |it: Result<Option<Simd128Bug>, String>| {
        let error = it.expect_err("nothing is known");
        assert!(error.starts_with("can't tell whether"), "{error}");
    };
    unknown(asks(&fixed_o3, ""));
    unknown(ask(&|| foreign("false"), "", folder.path()));
    unknown(ask(&|| foreign("/there/is/none"), "", folder.path()));
    // Only the two assembly fixtures survive success, refusal and probe errors.
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 2);
}

/// Another `llc` behind the same name or link is another one.
#[cfg(unix)]
#[test]
fn an_llc_is_known_by_its_file() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;
    let folder = tempfile::tempdir().expect("a folder");
    let root = folder.path().canonicalize().expect("a path");
    let [skipped, one, two, bin] = ["skipped", "one", "two", "bin"].map(|it| root.join(it));
    for (it, mode) in [(&skipped, 0o644), (&one, 0o755), (&two, 0o755)] {
        std::fs::create_dir(it).expect("a folder");
        let file = it.join("llc");
        std::fs::write(&file, "").expect("a file");
        std::fs::set_permissions(file, PermissionsExt::from_mode(mode)).expect("its mode");
    }
    std::fs::create_dir(&bin).expect("a folder");
    let path = std::env::join_paths([&skipped, &bin]).expect("a PATH");
    for it in [&one, &two] {
        let _ = std::fs::remove_file(bin.join("llc"));
        symlink(it.join("llc"), bin.join("llc")).expect("a link");
        assert_eq!(resolve(Path::new("llc"), &path), Ok(it.join("llc")));
        assert_eq!(resolve(&bin.join("llc"), &path), Ok(it.join("llc")));
    }
    assert!(resolve(Path::new("llc"), skipped.as_os_str()).is_err());
}
