use super::*;
use rattle_ir::parse::parse;
use std::path::Path;
use std::time::Duration;

const MIR: &str = "fn t::f(_0: u32) -> u32 { return _0 }";

fn native(target: NativeTarget) -> NativeOptions {
    NativeOptions::new(target)
}

fn module(options: &NativeOptions) -> Module {
    let request = Request {
        exports: &["t::f".to_string()],
        ..Request::default()
    };
    let program = parse(MIR).unwrap();
    let proven = UnprovedProgram::new(&program).assume_proven_for_testing();
    translate(proven, &request, options).unwrap()
}

/// Each way to compile takes only what was translated for the same options, and says what differs. No tool of LLVM's runs.
#[test]
fn a_module_goes_only_with_its_own_options() {
    let own = native(NativeTarget::LinuxX64);
    let with = |change: fn(&mut NativeOptions)| {
        let mut it = own;
        change(&mut it);
        it
    };
    let folder = Path::new("/nonexistent/mir2llvm");
    for (built, what) in [
        (
            with(|it| it.is_sanitized = true),
            "`is_sanitized` is false, and not true",
        ),
        (with(|it| it.is_checked = true), "`is_checked`"),
        (with(|it| it.has_debug = true), "`has_debug`"),
        (with(|it| it.facts = Facts::ALL), "its facts"),
        (
            native(NativeTarget::LinuxArm64),
            "its target is linux-x64, and not linux-arm64",
        ),
        (
            NativeOptions::new(Machine::parse(NativeTarget::LinuxX64, "haswell", "").unwrap()),
            "its processor",
        ),
        (
            NativeOptions::new(Machine::parse(NativeTarget::LinuxX64, "", "+sha").unwrap()),
            "its features",
        ),
    ] {
        for [made, asked] in [[&own, &built], [&built, &own]] {
            let modules = [module(made)];
            let jobs = NonZeroUsize::MIN;
            let error = units::objects(&modules, folder, 2, asked, jobs, Duration::ZERO);
            let errors = [
                error.unwrap_err(),
                library(modules.to_vec(), 2)
                    .build(asked, folder)
                    .unwrap_err(),
            ];
            for error in errors {
                assert!(
                    error.contains("translated for other options")
                        || error.contains("for this host is sanitized"),
                    "{error}"
                );
                if std::ptr::eq(made, &own) && !error.contains("for this host") {
                    assert!(error.contains(what), "{error}");
                }
            }
        }
    }
    let error = hosted::objects(
        &[module(&own)],
        folder,
        2,
        &own,
        NonZeroUsize::MIN,
        Duration::ZERO,
    );
    let error = error.unwrap_err();
    assert!(
        error.contains("its image is Library, and not Executable"),
        "{error}"
    );
    let main = parse("fn t::main() -> u8 { return 0:u8 }").unwrap();
    let hosted = hosted::translate(&main, "t::main", &own).unwrap();
    let error = library(vec![hosted], 2).build(&own, folder).unwrap_err();
    assert!(
        error.contains("its image is Executable, and not Library"),
        "{error}"
    );
    // It changes no code.
    let report = with(|it| it.has_simd_report = true);
    module(&report).check(&own, Image::Library).unwrap();
}

fn library(modules: Vec<Module>, level: u32) -> library::Library<'static> {
    library::Library {
        name: "t",
        modules,
        sources: Vec::new(),
        drivers: Default::default(),
        exports: BTreeSet::new(),
        host: BTreeSet::new(),
        may_take: BTreeSet::new(),
        dlls: Default::default(),
        root: Path::new("/"),
        level,
        limit: Duration::ZERO,
    }
}

#[test]
fn llvm_has_four_levels() {
    let own = native(NativeTarget::LinuxX64);
    let folder = Path::new("/nonexistent/mir2llvm");
    let (modules, jobs) = ([module(&own)], NonZeroUsize::MIN);
    let limit = Duration::ZERO;
    let main = parse("fn t::main() -> u8 { return 0:u8 }").unwrap();
    let hosted = [hosted::translate(&main, "t::main", &own).unwrap()];
    for error in [
        units::objects(&modules, folder, 4, &own, jobs, limit).unwrap_err(),
        hosted::objects(&hosted, folder, 4, &own, jobs, limit).unwrap_err(),
        library(modules.to_vec(), 4)
            .build(&own, folder)
            .unwrap_err(),
    ] {
        assert!(error.contains("from 0 to 3, and not 4"), "{error}");
    }
}

#[test]
fn a_fact_needs_a_proof() {
    let program = parse(MIR).unwrap();
    let facts = |facts| NativeOptions {
        facts,
        ..native(NativeTarget::LinuxX64)
    };
    let request = Request::default();
    let wraps = Facts {
        wraps: true,
        ..Facts::NONE
    };
    for own in [facts(Facts::ALL), facts(wraps)] {
        let error = translate(&program, &request, own).unwrap_err();
        assert!(error.contains("whose proof is at hand"), "{error}");
        let error = translate_units(&program, &request, &own, NonZeroUsize::MIN).unwrap_err();
        assert!(error.contains("whose proof is at hand"), "{error}");
    }
    translate(&program, &request, facts(Facts::NONE)).unwrap();
    let proof = JoinedProof::compare(b"a", b"a").unwrap();
    translate(proof.of(&program), &request, facts(Facts::ALL)).unwrap();
    assert!(JoinedProof::compare(b"a", b"b").is_err());
}

#[test]
fn a_processor_is_of_the_targets_architecture() {
    for (target, cpu, features) in [
        (NativeTarget::LinuxArm64, "x86-64-v3", ""),
        (NativeTarget::LinuxArm64, "", "+ssse3"),
        (NativeTarget::LinuxX64, "apple-m1", ""),
        (NativeTarget::LinuxX64, "prescott", ""),
        (NativeTarget::LinuxX64, "", "+sha2"),
    ] {
        let error = Machine::parse(target, cpu, features).unwrap_err();
        assert!(error.contains(target.name()), "{error}");
    }
    let x64 = Processor::X64(X64Cpu::X86_64V3, X64Cpu::X86_64V3.features());
    assert!(Machine::new(NativeTarget::LinuxArm64, x64).is_err());
    assert!(Machine::new(NativeTarget::WindowsX64, x64).is_ok());
}

#[test]
fn an_export_takes_no_name_of_another() {
    let error = |names: &[&str], hosted: bool| {
        let mir: String = names
            .iter()
            .map(|it| format!("fn {it}() -> u8 {{ return 0:u8 }} "))
            .collect();
        let program = parse(&(mir + "fn own::main() -> u8 { return 0:u8 }")).unwrap();
        let exports: Vec<String> = names.iter().map(|it| it.to_string()).collect();
        let request = Request {
            exports: &exports,
            ..Request::default()
        };
        let options = native(NativeTarget::LinuxX64);
        match hosted {
            true => hosted::translate_units_with_request(
                &program,
                "own::main",
                &options,
                NonZeroUsize::MIN,
                &request,
            )
            .map(|_| ()),
            false => translate(&program, &request, options).map(|_| ()),
        }
    };
    for names in [
        &["a::b_c", "a_b::c"][..],
        &["mir2llvm_sys_read"],
        &["mir2llvm_wake"],
        &["mir2llvm_main"],
        &["mir2llvm_node_put"],
        &["mir2llvm_py_type"],
        &["memcmp"],
        &["malloc"],
        &["roundeven"],
        &["__muloti4"],
    ] {
        for hosted in [false, true] {
            let error = error(names, hosted).unwrap_err();
            assert!(
                error.contains("two functions of C's") || error.contains("for the runtime"),
                "{error}"
            );
        }
    }
    // Crates of ours are called so.
    error(&["mir2llvm_wide::a", "mir2llvm_wasm_rt::wake"], false).unwrap();
    error(&["main"], false).unwrap();
    assert!(error(&["main"], true).unwrap_err().contains("called main"));
}

/// Both have an item with the number 0 and the name `f`.
#[test]
fn units_of_two_programs_share_no_name() {
    let tag = |path: &str| {
        let program = parse(&format!("fn {path}(_0: u32) -> u32 {{ return _0 }}")).unwrap();
        let exports = [path.to_string()];
        let request = Request {
            exports: &exports,
            ..Request::default()
        };
        let own = native(NativeTarget::LinuxX64);
        let units =
            translate_units(&program, &request, &own, NonZeroUsize::new(2).unwrap()).unwrap();
        let text: String = units.iter().map(|it| it.text.as_str()).collect();
        let start = text.find(" fastcc i32 @p").unwrap() + " fastcc i32 @".len();
        text[start..start + 18].to_string()
    };
    assert_ne!(tag("t::f"), tag("u::f"));
    assert_eq!(tag("t::f"), tag("t::f"));
}
