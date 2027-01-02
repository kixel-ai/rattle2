use super::*;
use crate::Machine;

/// `MIR2LLVM_WRITE_HEADER=1 cargo test -p mir2llvm --lib hosted_h` writes it again.
#[test]
fn hosted_h_is_what_the_table_says() {
    if std::env::var_os("MIR2LLVM_WRITE_HEADER").is_some() {
        std::fs::write("src/hosted.h", header()).unwrap();
        return;
    }
    assert_eq!(HEADER, header(), "src/hosted.h is of another table");
}

/// `clang` only sees a definition that has no prototype, or another. This sees a prototype without one.
#[test]
fn linux_has_each_call() {
    let (_, linux) = RUNTIME
        .split_once("\n#else\n#include <sys/syscall.h>")
        .unwrap();
    for (name, _) in CALLS {
        let own = format!("\nlong mir2llvm_sys_{name}(");
        assert_eq!(linux.matches(&own).count(), 1, "{name}");
    }
    for (name, ..) in HOOKS {
        assert!(linux.contains(&format!("{name}(")), "{name}");
    }
}

#[test]
fn each_name_is_there_once() {
    let mut names = names();
    names.extend(CALLS.iter().map(|it| it.0));
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count);
}

#[test]
fn a_program_says_what_it_needs_of_the_processor() {
    let mir = rattle_ir::parse::parse("fn t::main() -> u8 { return 0:u8 }").unwrap();
    let text = |target, features| {
        let machine = Machine::parse(target, "", features).unwrap();
        let options = NativeOptions::new(machine);
        let whole = translate(&mir, "t::main", &options).unwrap().text;
        let units = translate_units(&mir, "t::main", &options, NonZeroUsize::new(3).unwrap());
        let units: String = units.unwrap().into_iter().map(|it| it.text).collect();
        [whole, units]
    };
    for (target, features, bits) in [
        (NativeTarget::LinuxX64, "", 0),
        // With all that LLVM takes them to need.
        (NativeTarget::LinuxX64, "+sha", 1 << 11),
        (NativeTarget::LinuxX64, "+avx2", 0b1001_0000_0000_1111),
        (NativeTarget::LinuxX64, "+avx2,-sse4.2,+bmi", 1 << 7 | 0b111),
        (NativeTarget::LinuxArm64, "", 0),
        (NativeTarget::LinuxArm64, "+sha2", 2),
        (NativeTarget::MacArm64, "+crypto", 3),
    ] {
        for text in text(target, features) {
            let own = format!("@mir2llvm_features = constant i32 {bits}\n");
            assert_eq!(text.matches(&own).count(), 1, "{features}: {text}");
        }
    }
}

/// LLVM would use what else such a processor has, and no test at the start looks for that.
#[test]
fn a_program_is_for_no_processor_by_name() {
    let mir = rattle_ir::parse::parse("fn t::main() -> u8 { return 0:u8 }").unwrap();
    for (target, cpu, told) in [
        (
            NativeTarget::LinuxX64,
            "x86-64-v4",
            "`+popcnt,+lzcnt,+movbe,+bmi,+bmi2,+f16c,+fma,+avx2`",
        ),
        (NativeTarget::LinuxArm64, "neoverse-n1", "`+aes,+sha2`"),
        (NativeTarget::MacArm64, "apple-m1", "`+aes,+sha2`"),
    ] {
        let named = Machine::parse(target, cpu, "").unwrap();
        let error = translate(&mir, "t::main", &NativeOptions::new(named)).unwrap_err();
        assert!(error.contains(cpu) && error.contains(told), "{error}");
        let own = named.over_baseline();
        assert_eq!(
            own,
            Machine::parse(target, "", told.trim_matches('`')).unwrap()
        );
        let text = translate(&mir, "t::main", &NativeOptions::new(own))
            .unwrap()
            .text;
        assert!(!text.contains("target-cpu"), "{text}");
    }
}

#[test]
fn baseline_flags_match_each_hosted_architecture() {
    assert_eq!(baseline_flags(NativeTarget::LinuxX64), &["-march=x86-64"]);
    assert_eq!(
        baseline_flags(NativeTarget::LinuxArm64),
        &["-march=armv8-a", "-mcpu=generic"]
    );
    assert_eq!(
        baseline_flags(NativeTarget::MacArm64),
        &["-march=armv8-a", "-mcpu=generic"]
    );
}
