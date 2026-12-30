//! Validate the scalar instructions and each set of target intrinsics against the same symbolic MIR.
use mir2llvm::{Facts, Machine, NativeOptions, NativeTarget, Request, UnprovedProgram};
use mir2llvm_tv::{
    subject,
    verdict::{Kind, settle},
};

#[test]
fn bit_operations() {
    let mir = include_str!("../../mir2llvm/tests/bits.mir");
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    let exports: Vec<String> = program.functions.keys().cloned().collect();
    let request = Request {
        exports: &exports,
        ..Request::default()
    };
    for (target, features) in [
        (NativeTarget::LinuxX64, ""),
        (NativeTarget::LinuxX64, "+sha,+pclmul,+bmi2"),
        (NativeTarget::LinuxArm64, "+sha2,+aes"),
    ] {
        let options = NativeOptions {
            facts: Facts::ALL,
            ..NativeOptions::new(Machine::parse(target, "", features).expect("a processor"))
        };
        let module = mir2llvm::translate(
            UnprovedProgram::new(&program).assume_proven_for_testing(),
            &request,
            options,
        )
        .expect("lowered");
        let reports = subject::walk(&program, &module.text, &exports).expect("walk");
        let (all, _) = settle(&[reports], 20, None).expect("solvers");
        for path in &exports {
            assert!(all[0].iter().any(|v| &v.path == path), "{path}");
        }
        for verdict in &all[0] {
            assert_eq!(verdict.kind, Kind::Validated, "{features} {verdict:?}");
        }
    }
}
