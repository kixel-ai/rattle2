use mir2llvm::{Machine, NativeOptions, NativeTarget, Request, hosted};
use rattle_ir::parse::parse;
use std::num::NonZeroUsize;

fn program(body: &str) -> String {
    format!("fn test::main() -> u8 {{ {body} return 0:u8 }}")
}

fn translate(mir: &str, target: NativeTarget) -> Result<String, String> {
    let options = NativeOptions::new(target);
    hosted::translate(&parse(mir)?, "test::main", &options).map(|it| it.text)
}

fn library(mir: &str) -> Result<String, String> {
    let request = Request {
        exports: &["test::main".into()],
        ..Request::default()
    };
    mir2llvm::translate(
        &parse(mir)?,
        &request,
        NativeOptions::new(NativeTarget::LinuxX64),
    )
    .map(|it| it.text)
}

#[test]
fn hosted_debug_and_pie_share_one_module_flags_list() {
    let mir = parse(&program("")).unwrap();
    let options = NativeOptions {
        has_debug: true,
        ..NativeOptions::new(NativeTarget::MacArm64)
    };
    let text = hosted::translate(&mir, "test::main", &options)
        .unwrap()
        .text;
    let mut lists = text
        .lines()
        .filter(|line| line.starts_with("!llvm.module.flags = "));
    let flags = lists.next().unwrap();
    assert!(lists.next().is_none());
    for name in [
        "PIC Level",
        "PIE Level",
        "Dwarf Version",
        "Debug Info Version",
    ] {
        let definition = text.lines().find(|it| it.contains(name)).unwrap();
        let id = definition.split_once(" = ").unwrap().0;
        assert!(
            flags.split(['{', '}', ',', ' ']).any(|it| it == id),
            "{flags} lacks {id}"
        );
    }
}

#[test]
fn carryless_multiply_uses_llvm_feature_names() {
    let mir =
        parse("fn test::main() -> u8 { let _0: u8 _0 = carryless_mul u8 3:u8, 5:u8 return _0 }")
            .unwrap();
    for (target, features, llvm, intrinsic) in [
        (
            NativeTarget::LinuxX64,
            "+pclmulqdq",
            "+pclmul",
            "x86.pclmulqdq",
        ),
        (
            NativeTarget::LinuxArm64,
            "+pmull",
            "+aes",
            "aarch64.neon.pmull64",
        ),
    ] {
        let options =
            NativeOptions::new(Machine::parse(target, "", features).expect("a processor"));
        let text = hosted::translate(&mir, "test::main", &options)
            .unwrap()
            .text;
        assert!(text.contains(&format!("@llvm.{intrinsic}(")), "{text}");
        assert!(
            text.contains(&format!("\"target-features\"=\"{llvm}\"")),
            "{text}"
        );
        let units =
            hosted::translate_units(&mir, "test::main", &options, NonZeroUsize::new(2).unwrap())
                .unwrap();
        let joined: String = units.iter().map(|it| it.text.as_str()).collect();
        assert!(joined.contains(&format!("@llvm.{intrinsic}(")), "{joined}");
        assert!(
            joined.contains(&format!("\"target-features\"=\"{llvm}\"")),
            "{joined}"
        );
    }
}

#[test]
fn only_hosted_processes_can_drop_thread_locals() {
    let mir = format!(
        "{} thread_local os::thread_local::REGISTERED: usize {{ }}",
        program("let _0: non_null _0 = thread_local_pointer os::thread_local::REGISTERED")
    );
    assert!(
        translate(&mir, NativeTarget::LinuxX64)
            .unwrap_err()
            .contains("destroy_all")
    );
    let mir = mir + " fn os::thread_local::destroy_all() -> unit { return 0:unit }";
    assert!(
        library(&mir)
            .unwrap_err()
            .contains("thread local with a drop")
    );
    for target in NativeTarget::ALL {
        let options = NativeOptions::new(target);
        let program = parse(&mir).unwrap();
        let request = Request {
            exports: &["test::main".into()],
            ..Request::default()
        };
        assert!(
            mir2llvm::translate(&program, &request, options)
                .unwrap_err()
                .contains("thread local with a drop"),
            "{}",
            target.name()
        );
        let single = hosted::translate(&program, "test::main", &options);
        let units = hosted::translate_units(
            &program,
            "test::main",
            &options,
            NonZeroUsize::new(4).unwrap(),
        );
        if matches!(
            target,
            NativeTarget::LinuxX64 | NativeTarget::LinuxArm64 | NativeTarget::MacArm64
        ) {
            assert!(single.unwrap().text.contains(".destroy_all()"));
            let units = units.unwrap();
            assert_eq!(units.len(), 4);
            assert!(units[0].text.contains(".destroy_all()"));
            assert_eq!(
                units
                    .iter()
                    .filter(|it| it.text.contains("define i32 @mir2llvm_main"))
                    .count(),
                1
            );
            for unit in units {
                assert!(unit.text.contains(target.triple()));
                assert!(unit.text.contains("declare i64 @mir2llvm_sys_openat"));
            }
        } else {
            for error in [single.unwrap_err(), units.unwrap_err()] {
                assert!(
                    error.contains(target.name()) && error.contains(target.triple()),
                    "{error}"
                );
            }
        }
    }
}

#[test]
fn a_library_does_not_use_the_hosted_runtime() {
    let plain = library(&program("")).unwrap();
    for name in [
        "mir2llvm_sys_",
        "mir2llvm_main",
        "mir2llvm_inputs",
        "mir2llvm_spawn",
        "mir2llvm_map_pages",
    ] {
        assert!(!plain.contains(name));
    }
    let mir = program("let _0: non_null _0 = static_pointer #7d1");
    assert!(library(&mir).unwrap_err().contains("runtime"));
    assert!(
        translate(&mir, NativeTarget::LinuxArm64)
            .unwrap()
            .contains("load ptr, ptr @mir2llvm_inputs")
    );
    assert!(translate(&mir.replace("#7d1", "#7d2"), NativeTarget::LinuxArm64).is_err());
    let mir = program(
        "let _0: raw_pointer let _1: unit
        _0 = intrinsic map_pages(65536:usize)
        _0 = intrinsic remap_pages(_0, 65536:usize, 131072:usize)
        _1 = intrinsic unmap_pages(_0, 131072:usize)",
    );
    assert!(library(&mir).unwrap_err().contains("map_pages"));
    let hosted = translate(&mir, NativeTarget::LinuxArm64).unwrap();
    assert!(hosted.contains("call ptr @mir2llvm_map_pages"));
    assert!(hosted.contains("call ptr @mir2llvm_remap_pages"));
    assert!(hosted.contains("call void @mir2llvm_unmap_pages"));
}

#[test]
fn only_calls_with_a_known_linux_signature() {
    for (name, operands) in [
        ("mkdirat", ""),
        ("exit_group", "0:u32"),
        ("read", "1:u32"),
        ("write", "0:usize, 0:raw_pointer, 1:usize"),
    ] {
        let mir = program(&format!(
            "let _0: isize _0 = intrinsic system_call.{name}({operands})"
        ));
        let error = translate(&mir, NativeTarget::LinuxX64).unwrap_err();
        assert!(error.contains(name), "{error}");
    }
    for bad in [
        "fn test::main(_0: u8) -> u8 { return _0 }",
        "fn test::main() -> unit { return 0:unit }",
    ] {
        assert!(
            translate(bad, NativeTarget::LinuxX64)
                .unwrap_err()
                .contains("test::main")
        );
    }
}

#[test]
fn hosted_units_include_one_process_entry() {
    let mir = program("");
    let options = NativeOptions::new(NativeTarget::LinuxArm64);
    let units = hosted::translate_units(
        &parse(&mir).unwrap(),
        "test::main",
        &options,
        NonZeroUsize::new(4).unwrap(),
    )
    .unwrap();
    assert_eq!(units.len(), 4);
    assert_eq!(
        units
            .iter()
            .filter(|it| it.text.contains("@mir2llvm_main"))
            .count(),
        1
    );
    assert!(
        units
            .iter()
            .any(|it| it.text.contains("define internal fastcc i8 @p"))
    );
}

#[test]
fn hosted_linux_socket_calls_have_exact_signatures_and_refuse_macos() {
    let calls = [
        ("socket", "0:u32, 1:u32, 0:u32"),
        ("socketpair", "1:u32, 1:u32, 0:u32, 0:raw_pointer"),
        ("bind", "0:u32, 0:raw_pointer, 0:u32"),
        (
            "setsockopt_reuseaddr",
            "0:u32, 1:u32, 2:u32, 0:raw_pointer, 4:u32",
        ),
        (
            "setsockopt_nodelay",
            "0:u32, 1:u32, 2:u32, 0:raw_pointer, 4:u32",
        ),
        ("sendmsg", "0:u32, 0:raw_pointer, 0:u32"),
        ("recvmsg", "0:u32, 0:raw_pointer, 0:u32"),
        (
            "prctl_set_no_new_privs",
            "38:u32, 1:usize, 0:usize, 0:usize, 0:usize",
        ),
    ];
    for (name, operands) in calls {
        let mir = program(&format!(
            "let _0: isize _0 = intrinsic system_call.{name}({operands})"
        ));
        for target in [NativeTarget::LinuxX64, NativeTarget::LinuxArm64] {
            let text = translate(&mir, target)
                .unwrap_or_else(|error| panic!("{name} on {target:?}: {error}"));
            assert!(text.contains(&format!("@mir2llvm_sys_{name}")), "{text}");
        }
        let error = translate(&mir, NativeTarget::MacArm64).unwrap_err();
        assert!(error.contains(name) && error.contains("macOS"), "{error}");
    }
}

#[test]
fn hosted_custom_global_allocator_lowers_all_operations() {
    let mir = r#"
        fn test::main() -> u8 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _0: t2
            let _1: t2
            let _2: t2
            let _3: raw_pointer
            let _4: unit
            _0 = call "global::extern-allocate"(32:usize, 8:usize)
            _1 = call "global::extern-allocate_zeroed"(32:usize, 8:usize)
            _3 = extract _0.0.0
            _2 = call "global::extern-reallocate"(_3, 32:usize, 64:usize, 8:usize)
            _3 = extract _2.0.0
            _4 = call "global::extern-deallocate"(_3, 64:usize, 8:usize)
            return 0:u8
        }
        fn "global::extern-allocate"(_0: usize, _1: usize) -> t2 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _2: non_null
            let _3: t2
            _2 = static_pointer test::HEAP
            _3 = call "heap::alloc::impl-Allocator-for-Heap::allocate"(_2, _0, _1)
            return _3
        }
        fn "global::extern-allocate_zeroed"(_0: usize, _1: usize) -> t2 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _2: non_null
            let _3: t2
            _2 = static_pointer test::HEAP
            _3 = call "heap::alloc::impl-Allocator-for-Heap::allocate_zeroed"(_2, _0, _1)
            return _3
        }
        fn "global::extern-reallocate"(_0: raw_pointer, _1: usize, _2: usize, _3: usize) -> t2 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _4: non_null
            let _5: t2
            _4 = static_pointer test::HEAP
            _5 = call "heap::alloc::impl-Allocator-for-Heap::reallocate"(_4, _0, _1, _2, _3)
            return _5
        }
        fn "global::extern-deallocate"(_0: raw_pointer, _1: usize, _2: usize) -> unit {
            let _3: non_null
            let _4: unit
            _3 = static_pointer test::HEAP
            _4 = call "heap::alloc::impl-Allocator-for-Heap::deallocate"(_3, _0, _1, _2)
            return _4
        }
        fn "heap::alloc::impl-Allocator-for-Heap::allocate"(_0: non_null, _1: usize, _2: usize) -> t2 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _3: t2
            return _3
        }
        fn "heap::alloc::impl-Allocator-for-Heap::allocate_zeroed"(_0: non_null, _1: usize, _2: usize) -> t2 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _3: t2
            return _3
        }
        fn "heap::alloc::impl-Allocator-for-Heap::reallocate"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize, _4: usize) -> t2 {
            term t0 = raw_pointer
            term t1 = core::alloc::AllocError
            term t2 = core::result::Result<t0, t1>
            let _5: t2
            return _5
        }
        fn "heap::alloc::impl-Allocator-for-Heap::deallocate"(_0: non_null, _1: raw_pointer, _2: usize, _3: usize) -> unit {
            return 0:unit
        }
        static test::HEAP: unit { initial 0:unit }
        type core::alloc::AllocError { variant() }
        type core::result::Result<t0, t1> { variant(t0) variant(t1) }
    "#;
    let parsed = parse(mir).unwrap();
    for target in [
        NativeTarget::LinuxX64,
        NativeTarget::LinuxArm64,
        NativeTarget::MacArm64,
    ] {
        let options = NativeOptions::new(target);
        let single = hosted::translate(&parsed, "test::main", &options)
            .unwrap_or_else(|error| panic!("{target:?}: {error}"))
            .text;
        let units = hosted::translate_units(
            &parsed,
            "test::main",
            &options,
            NonZeroUsize::new(2).unwrap(),
        )
        .unwrap_or_else(|error| panic!("{target:?} units: {error}"));
        let joined: String = units.iter().map(|it| it.text.as_str()).collect();
        for text in [&single, &joined] {
            for symbol in [
                "call ptr @mir2llvm_allocate(",
                "call ptr @mir2llvm_allocate_zeroed(",
                "call ptr @mir2llvm_reallocate(",
                "call void @mir2llvm_deallocate(",
            ] {
                assert!(text.contains(symbol), "{target:?}: missing {symbol}");
            }
            assert!(
                !text
                    .lines()
                    .any(|line| line.starts_with("declare ") && line.contains("extern-")),
                "{target:?}: global::extern-* must lower as a body, not an external declaration"
            );
        }
        for name in [
            "global::extern-allocate",
            "global::extern-allocate_zeroed",
            "global::extern-reallocate",
            "global::extern-deallocate",
        ] {
            assert!(
                single.contains(name),
                "{target:?}: expected lowered body for {name}"
            );
        }
        assert_eq!(
            single
                .lines()
                .filter(|line| line.starts_with("define internal fastcc "))
                .count(),
            9,
            "{target:?}: expected test::main + 4 custom global::extern-* bodies + 4 HeapOp wrappers"
        );
    }
}
