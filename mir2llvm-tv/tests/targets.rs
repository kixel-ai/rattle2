//! Test the actual generated headers, scalar extensions and byte shuffle lowerings.
use mir2llvm::{
    Facts, Features, Machine, NativeOptions, NativeTarget, Options, Request, Target,
    UnprovedProgram, Wasm32Options,
};
use mir2llvm_tv::{
    llvm, subject,
    verdict::{Kind, settle},
};
use rattle_ir::parse::parse;

fn emit(mir: &str, target: impl Into<Target>, cpu: &str, features: &str) -> String {
    let options: Options = match target.into() {
        Target::Native(it) => NativeOptions {
            facts: Facts::ALL,
            ..NativeOptions::new(Machine::parse(it, cpu, features).unwrap())
        }
        .into(),
        Target::Wasm32 => Wasm32Options {
            features: Features::default().parse(features).unwrap(),
            ..Wasm32Options::default()
        }
        .into(),
    };
    mir2llvm::translate(
        UnprovedProgram::new(&parse(mir).unwrap()).assume_proven_for_testing(),
        &Request {
            exports: &["t::f".into()],
            ..Request::default()
        },
        options,
    )
    .unwrap()
    .text
}

fn check(mir: &str, text: &str, expected: Kind) {
    let reports = subject::walk(&parse(mir).unwrap(), text, &["t::f".into()]).unwrap();
    let (all, _) = settle(&[reports], 20, None).unwrap();
    assert!(all[0].iter().any(|v| v.kind == expected), "{all:?}");
    if expected == Kind::Validated {
        assert!(all[0].iter().all(|v| v.kind == expected), "{all:?}");
    }
}

#[test]
fn narrow_arguments_and_results_follow_the_target() {
    let mir = "fn t::f(_0: i16, _1: u8, _2: bool) -> i16 { return _0 }";
    for target in NativeTarget::ALL {
        let text = emit(mir, target, "", "");
        check(mir, &text, Kind::Validated);
        let changed = text.replace(target.data_layout(), "e-p:32:32");
        assert!(llvm::parse(&changed).is_err());
        let (from, to) = match target {
            NativeTarget::LinuxArm64 | NativeTarget::AndroidArm64 | NativeTarget::WindowsArm64 => {
                ("define i16 ", "define signext i16 ")
            }
            NativeTarget::WindowsX64 => ("i1 zeroext ", "i1 "),
            _ => ("define signext i16 ", "define zeroext i16 "),
        };
        assert!(text.contains(from), "{text}");
        check(mir, &text.replacen(from, to, 1), Kind::Failed);
    }
}

#[test]
fn swizzles_check_every_index_including_out_of_range_bytes() {
    for (target, cpu, features, count, intrinsic) in [
        (
            NativeTarget::LinuxX64.into(),
            "x86-64-v3",
            "",
            16,
            "llvm.x86.ssse3.pshuf.b.128",
        ),
        (
            NativeTarget::LinuxX64.into(),
            "",
            "+ssse3",
            16,
            "llvm.x86.ssse3.pshuf.b.128",
        ),
        (
            NativeTarget::LinuxArm64.into(),
            "",
            "",
            8,
            "llvm.aarch64.neon.tbl1.v8i8",
        ),
        (
            NativeTarget::MacArm64.into(),
            "",
            "",
            16,
            "llvm.aarch64.neon.tbl1.v16i8",
        ),
        (Target::Wasm32, "", "+simd128", 16, "llvm.wasm.swizzle"),
    ] {
        let mir = format!(
            "fn t::f(_0: non_null, _1: non_null) -> u8 {{
           term t0 = [u8; 16] term t1 = simd [u8; 16]
           term t2 = [u8; {count}] term t3 = simd [u8; {count}]
           let _2: t0 let _3: t1 let _4: t2 let _5: t3 let _6: u8
           _2 = load *(_0: t0)
           _3 = vector from_array _2
           _4 = load *(_1: t2)
           _5 = vector from_array _4
           _5 = vector swizzle _3, _5
           _4 = vector to_array _5
           _6 = extract _4.0.3
           return _6
         }}"
        );
        let text = emit(&mir, target, cpu, features);
        check(&mir, &text, Kind::Validated);
        let line = text
            .lines()
            .find(|l| l.contains(intrinsic))
            .expect("selected the hardware instruction");
        let (before, _) = line.rsplit_once(" %").unwrap();
        let changed = text.replace(line, &format!("{before} zeroinitializer)"));
        check(&mir, &changed, Kind::Failed);
        let unsupported = if target.is_arm() {
            text.replace(intrinsic, "llvm.wasm.swizzle")
        } else if cpu.is_empty() {
            text.replace(features, &features.replace('+', "-"))
        } else {
            text.replace(cpu, "generic")
        };
        let error = llvm::parse(&unsupported).unwrap_err();
        assert!(error.contains("requires its own architecture"), "{error}");
    }
}
