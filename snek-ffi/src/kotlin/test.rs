use super::*;

#[test]
fn no_fast_loop() {
    let api = crate::read(
        std::path::Path::new("../rattle/slab"),
        crate::Caller::Kotlin,
    )
    .unwrap()
    .api;
    let (owner, f) = api.all().find(|(_, f)| f.name() == "first").unwrap();
    assert!(leaf(f, owner.as_ref()));
    let mut looping = f.clone();
    // The transitive MIR effect of adding a loop, keeping the same plain signature.
    looping.no_block = false;
    assert!(!leaf(&looping, owner.as_ref()));
    let loop_in_mir = api
        .functions
        .iter()
        .find(|f| f.name() == "cache_cases")
        .unwrap();
    assert!(!loop_in_mir.no_block);
    assert!(!leaf(loop_in_mir, None));
}

#[test]
fn opaque_values_have_native_content_equality_and_hashes() {
    for (folder, equals, hashes) in [("../rattle/moq_track", 5, 5), ("../rattle/slab", 3, 3)] {
        let library = crate::read(std::path::Path::new(folder), crate::Caller::Kotlin).unwrap();
        let files = super::files(&library).unwrap();
        let bindings = files
            .iter()
            .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text))
            .unwrap();
        assert_eq!(bindings.matches("override fun equals").count(), equals);
        assert_eq!(bindings.matches("override fun hashCode").count(), hashes);
        assert!(!bindings.contains("bytes.contentEquals"));
    }
}

/// `moq_auth` has an `Answer`. What only async functions need keeps no name from a library without any.
#[test]
fn a_type_named_as_what_is_common() {
    for (folder, suspends) in [("../rattle/moq_auth", false), ("kotlin/gates", true)] {
        let library = crate::read(std::path::Path::new(folder), crate::Caller::Kotlin).unwrap();
        let files = super::files(&library).unwrap();
        let has = |text: &str| files.iter().any(|(_, it)| it.contains(text));
        assert_eq!(has("class TaskAnswer"), suspends);
        assert_eq!(has("import kotlinx.coroutines"), suspends);
        assert_eq!(has("class Answer"), !suspends);
    }
}

#[test]
fn reader_pump_helpers_are_private_to_bindings() {
    let library = crate::read(
        std::path::Path::new("../rattle/moq_track"),
        crate::Caller::Kotlin,
    )
    .unwrap();
    let files = super::files(&library).unwrap();
    let bindings = files
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text))
        .unwrap();
    for method in [
        "internal fun Engine_poll",
        "internal fun Engine_pop_woken",
        "internal fun Engine_hold",
        "internal fun Engine_close_reader",
    ] {
        assert!(bindings.contains(method), "{method}");
    }
}

/// Only a name that `runtime.kt` declares is reserved.
#[test]
fn a_type_may_be_named_nursery() {
    let named = |name: &str| {
        let mut library = crate::read(
            std::path::Path::new("../rattle/slab"),
            crate::Caller::Kotlin,
        )
        .unwrap();
        let objects = &mut library.api.objects;
        let object = objects.iter_mut().find(|it| it.form == Form::Hidden);
        *object.unwrap().path.last_mut().unwrap() = name.into();
        super::files(&library)
    };
    let files = named("Nursery").unwrap();
    let (_, bindings) = files
        .iter()
        .find(|(path, _)| *path == "kotlin/Bindings.kt")
        .unwrap();
    assert_eq!(
        bindings.matches("class Nursery").count(),
        2,
        "it and its Ref"
    );
    assert_eq!(bindings.matches("class NurseryRef").count(), 1);
    assert!(!include_str!("runtime.kt").contains("Nursery"));
    assert_eq!(
        named("Cleanup").unwrap_err(),
        "duplicate Kotlin class Cleanup"
    );
}

fn with_record(folder: &str, name: &str) -> Result<Files> {
    let mut library = crate::read(std::path::Path::new(folder), crate::Caller::Kotlin).unwrap();
    let crate_name = library.api.crates[0].clone();
    library.api.records.push(crate::ir::Record {
        path: vec![crate_name, name.into()],
        docs: String::new(),
        fields: vec![crate::ir::Field {
            name: "value".into(),
            docs: String::new(),
            ty: Type::Int(Int::U64),
        }],
        tuple: false,
        methods: Vec::new(),
        opaque: None,
    });
    super::files(&library)
}

#[test]
fn reserved_runtime_and_stdlib_types_are_refused() {
    for name in [
        "PhantomReference",
        "ReferenceQueue",
        "ConcurrentHashMap",
        "Thread",
        "AutoCloseable",
        "Runnable",
        "IllegalStateException",
        "InterruptedException",
        "ThreadLocal",
        "ByteBuffer",
        "ByteOrder",
        "System",
        "Math",
        "Long",
        "Int",
        "Boolean",
        "Any",
        "Nothing",
    ] {
        assert_eq!(
            with_record("../rattle/slab", name).unwrap_err(),
            format!("duplicate Kotlin class {name}"),
            "{name}"
        );
    }
}

#[test]
fn reader_and_async_types_are_reserved_only_when_used() {
    for name in [
        "ReaderPump",
        "ReaderStep",
        "CancellationException",
        "CompletableDeferred",
        "Flow",
        "Throwable",
    ] {
        let files = with_record("../rattle/slab", name).unwrap_or_else(|e| panic!("{name}: {e}"));
        let bindings = files
            .iter()
            .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text))
            .unwrap();
        assert!(bindings.contains(&format!("data class {name}(")), "{name}");
    }
    for name in [
        "ReaderPump",
        "ReaderStep",
        "CancellationException",
        "CompletableDeferred",
        "Flow",
    ] {
        assert_eq!(
            with_record("../rattle/moq_track", name).unwrap_err(),
            format!("duplicate Kotlin class {name}"),
            "{name}"
        );
    }
    for name in [
        "TaskGiven",
        "TaskStarted",
        "TaskAnswer",
        "Dispatchers",
        "EmptyCoroutineContext",
        "Throwable",
    ] {
        assert_eq!(
            with_record("kotlin/gates", name).unwrap_err(),
            format!("duplicate Kotlin class {name}"),
            "{name}"
        );
    }
}

#[test]
fn frame_is_renamed_not_rejected_unless_snek_frame_collides() {
    let library = crate::read(
        std::path::Path::new("../rattle/slab"),
        crate::Caller::Kotlin,
    )
    .unwrap();
    let files = super::files(&library).unwrap();
    let bindings = files
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text))
        .unwrap();
    assert!(bindings.contains("class SnekFrame "));
    assert_eq!(
        with_record("../rattle/slab", "SnekFrame").unwrap_err(),
        "duplicate Kotlin class SnekFrame"
    );
}

#[test]
fn parameters_shadowing_frame_and_async_locals_are_escaped() {
    let mut gates =
        crate::read(std::path::Path::new("kotlin/gates"), crate::Caller::Kotlin).unwrap();
    let async_fn = &mut gates.api.async_functions[0].function;
    async_fn.params = vec![
        crate::ir::Param {
            name: "work".into(),
            ty: Type::Int(Int::U64),
        },
        crate::ir::Param {
            name: "work_".into(),
            ty: Type::Int(Int::U64),
        },
    ];
    let files = super::files(&gates).unwrap();
    let bindings = files
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text))
        .unwrap();
    assert!(
        bindings.contains("(`work_`: Long, `work__`: Long)"),
        "{bindings}"
    );

    let names = [
        "work",
        "owner",
        "borrow",
        "read",
        "checkStatus",
        "pin",
        "bufferAddress",
        "scratch",
        "done",
        "require",
        "check",
        "call",
        "asynchronous",
    ];
    let mut slab = crate::read(
        std::path::Path::new("../rattle/slab"),
        crate::Caller::Kotlin,
    )
    .unwrap();
    let func = &mut slab.api.objects[0].methods[0];
    func.params = names
        .iter()
        .map(|name| crate::ir::Param {
            name: (*name).into(),
            ty: Type::Int(Int::U64),
        })
        .collect();
    let files = super::files(&slab).unwrap();
    let bindings = files
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text))
        .unwrap();
    for name in names {
        assert!(
            bindings.contains(&format!("`{name}_`: Long")),
            "expected `{name}_` in generated Kotlin"
        );
    }
}

/// Requires `kotlinc` and `$COROUTINES` (run via `nix develop .#kotlin`).
/// Verifies both that escaped parameters and non-poll/non-async names compile cleanly and that
/// each newly reserved Kotlin type name collides with `kotlinc` without reservation.
#[test]
#[ignore = "requires kotlinc and COROUTINES from nix develop .#kotlin"]
fn kotlinc_verifies_reserved_collisions_and_escaped_params() {
    use std::path::Path;
    use std::process::Command;

    let coroutines = std::env::var("COROUTINES").expect("COROUTINES env var");
    let root = std::env::temp_dir().join(format!("snek-ffi-kotlin-hygiene-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();

    let fast = root.join("FastNative.kt");
    std::fs::write(&fast, include_str!("fast.kt")).unwrap();
    let annotations = root.join("annotations.jar");
    let compiled = Command::new("kotlinc")
        .arg(&fast)
        .arg("-d")
        .arg(&annotations)
        .output()
        .expect("kotlinc");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let classpath = format!("{}:{coroutines}", annotations.display());

    let compile_case = |label: &str, files: &[(&str, &str)]| -> std::result::Result<(), String> {
        let dir = root.join(label);
        std::fs::create_dir_all(&dir).unwrap();
        let mut sources = Vec::new();
        for (name, content) in files {
            let path = dir.join(name);
            std::fs::write(&path, content).unwrap();
            sources.push(path);
        }
        let jar = dir.join("out.jar");
        let output = Command::new("kotlinc")
            .args(["-cp", &classpath])
            .args(&sources)
            .arg("-d")
            .arg(&jar)
            .output()
            .expect("kotlinc");
        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        }
    };

    // 1. Positive: non-poll/non-async library compiles with Frame->SnekFrame and all conditional names.
    let mut slab = crate::read(Path::new("../rattle/slab"), crate::Caller::Kotlin).unwrap();
    for name in [
        "ReaderPump",
        "ReaderStep",
        "CancellationException",
        "CompletableDeferred",
        "Flow",
        "Throwable",
    ] {
        slab.api.records.push(crate::ir::Record {
            path: vec!["slab".into(), name.into()],
            docs: String::new(),
            fields: vec![crate::ir::Field {
                name: "value".into(),
                docs: String::new(),
                ty: Type::Int(Int::U64),
            }],
            tuple: false,
            methods: Vec::new(),
            opaque: None,
        });
    }
    let slab_files = super::files(&slab).unwrap();
    let slab_bindings = slab_files
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text.as_str()))
        .unwrap();
    compile_case(
        "positive_slab_conditional",
        &[("Bindings.kt", slab_bindings)],
    )
    .unwrap();

    // 2. Positive: async function with parameter `work` + all escaped Frame method names compiles.
    let mut gates = crate::read(Path::new("kotlin/gates"), crate::Caller::Kotlin).unwrap();
    let shadowed = [
        "work",
        "work_",
        "owner",
        "borrow",
        "read",
        "checkStatus",
        "pin",
        "bufferAddress",
        "scratch",
        "done",
        "require",
        "check",
        "call",
        "asynchronous",
    ];
    gates.api.async_functions[0].function.params = shadowed
        .iter()
        .map(|name| crate::ir::Param {
            name: (*name).into(),
            ty: Type::Int(Int::U64),
        })
        .collect();
    let gates_files = super::files(&gates).unwrap();
    let gates_bindings = gates_files
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text.as_str()))
        .unwrap();
    compile_case("positive_gates_params", &[("Bindings.kt", gates_bindings)]).unwrap();

    // 3. Negative controls: prove each newly reserved type collides under kotlinc without reservation.
    // Use generated Bindings.kt / Readers.kt from real crates and splice in an unreserved record
    // declaration + codec (matching what `files()` would emit if the name were not claimed).
    let base_slab =
        super::files(&crate::read(Path::new("../rattle/slab"), crate::Caller::Kotlin).unwrap())
            .unwrap();
    let base_slab_bindings = base_slab
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text.as_str()))
        .unwrap();
    let base_moq_wire =
        super::files(&crate::read(Path::new("../rattle/moq_wire"), crate::Caller::Kotlin).unwrap())
            .unwrap();
    let base_moq_wire_bindings = base_moq_wire
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text.as_str()))
        .unwrap();
    let base_gates =
        super::files(&crate::read(Path::new("kotlin/gates"), crate::Caller::Kotlin).unwrap())
            .unwrap();
    let base_gates_bindings = base_gates
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text.as_str()))
        .unwrap();
    let base_track = super::files(
        &crate::read(Path::new("../rattle/moq_track"), crate::Caller::Kotlin).unwrap(),
    )
    .unwrap();
    let base_track_bindings = base_track
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Bindings.kt").then_some(text.as_str()))
        .unwrap();
    let base_track_readers = base_track
        .iter()
        .find_map(|(path, text)| (path == "kotlin/Readers.kt").then_some(text.as_str()))
        .unwrap();

    let splice_record = |bindings: &str, name: &str, extra: &str| {
        let marker = "\nobject Bindings {\n";
        let (head, tail) = bindings.split_once(marker).expect("Bindings object");
        format!(
            "{head}\ndata class {name}(val `value`: Long)\n\
             private fun Frame.read_{name}(at: Int): {name} = {name}(b.getLong(at + 0))\n\
             private fun Frame.write_{name}(at: Int, v: {name}) {{ b.putLong(at + 0, v.`value`) }}\n\
             {extra}{marker}{tail}"
        )
    };

    // Baseline sanity check: splicing a non-colliding record compiles in every fixture
    // (including the same-package `Thread.onSpinWait()` and `Readers.kt` type probes).
    compile_case(
        "control_slab",
        &[(
            "Bindings.kt",
            &splice_record(
                base_slab_bindings,
                "BenignRecord",
                "private fun probeThread() { Thread.onSpinWait() }\n",
            ),
        )],
    )
    .unwrap();
    compile_case(
        "control_moq_wire",
        &[(
            "Bindings.kt",
            &splice_record(base_moq_wire_bindings, "BenignRecord", ""),
        )],
    )
    .unwrap();
    compile_case(
        "control_gates",
        &[(
            "Bindings.kt",
            &splice_record(base_gates_bindings, "BenignRecord", ""),
        )],
    )
    .unwrap();
    let control_readers = format!(
        "{base_track_readers}\nprivate fun probe(x: BenignRecord) {{ val _v: Long = x.`value` }}\n"
    );
    compile_case(
        "control_track",
        &[
            (
                "Bindings.kt",
                &splice_record(base_track_bindings, "BenignRecord", ""),
            ),
            ("Readers.kt", &control_readers),
        ],
    )
    .unwrap();

    // Unconditional runtime/JDK/stdlib collisions.
    // Note: `Math.multiplyExact` is emitted for `Vec<u64>` (`moq_wire` has `Vec_u64Ref`),
    // `Outcome` is emitted for fallible functions (`moq_wire` returns `Outcome`), and
    // for `Thread`, Kotlin K2 falls back on `Thread { ... }` overload resolution in `Bindings.kt`
    // alone, whereas same-package callers (like `snek-ffi/kotlin/tasks.kt:87`'s `Thread.onSpinWait()`)
    // resolve `Thread` to the generated class and fail to compile.
    let runtime_cases: Vec<(&str, &str, &str)> = vec![
        ("PhantomReference", base_slab_bindings, ""),
        ("ReferenceQueue", base_slab_bindings, ""),
        ("ConcurrentHashMap", base_slab_bindings, ""),
        (
            "Thread",
            base_slab_bindings,
            "private fun probeThread() { Thread.onSpinWait() }\n",
        ),
        ("AutoCloseable", base_slab_bindings, ""),
        ("Runnable", base_slab_bindings, ""),
        ("IllegalStateException", base_slab_bindings, ""),
        ("InterruptedException", base_slab_bindings, ""),
        ("ThreadLocal", base_slab_bindings, ""),
        ("ByteBuffer", base_slab_bindings, ""),
        ("ByteOrder", base_slab_bindings, ""),
        ("System", base_slab_bindings, ""),
        ("Math", base_moq_wire_bindings, ""),
        ("Long", base_slab_bindings, ""),
        ("Int", base_slab_bindings, ""),
        ("Boolean", base_slab_bindings, ""),
        ("Any", base_slab_bindings, ""),
        ("Nothing", base_moq_wire_bindings, ""),
    ];
    for (name, base, extra) in runtime_cases {
        let code = splice_record(base, name, extra);
        let err = compile_case(&format!("collide_rt_{name}"), &[("Bindings.kt", &code)])
            .expect_err(&format!("expected {name} to collide in kotlinc"));
        assert!(!err.is_empty(), "{name}");
    }

    // Async-only collision: `Throwable` is caught in `tasks.kt`.
    let async_code = splice_record(base_gates_bindings, "Throwable", "");
    compile_case("collide_async_Throwable", &[("Bindings.kt", &async_code)])
        .expect_err("expected Throwable to collide in async Bindings.kt");

    // Poll-only collisions: `ReaderPump`/`ReaderStep` collide directly, and
    // `CancellationException`/`CompletableDeferred`/`Flow` are imported in `Readers.kt`
    // and collide when a crate type of that name is referenced across the package (`Readers.kt`).
    for name in ["ReaderPump", "ReaderStep"] {
        let code = splice_record(base_track_bindings, name, "");
        compile_case(
            &format!("collide_poll_{name}"),
            &[("Bindings.kt", &code), ("Readers.kt", base_track_readers)],
        )
        .expect_err(&format!("expected {name} to collide with Readers.kt"));
    }
    for name in ["CancellationException", "CompletableDeferred", "Flow"] {
        let code = splice_record(base_track_bindings, name, "");
        let readers_ref = format!(
            "{base_track_readers}\nprivate fun probe(x: {name}) {{ val _v: Long = x.`value` }}\n"
        );
        compile_case(
            &format!("collide_poll_{name}"),
            &[("Bindings.kt", &code), ("Readers.kt", &readers_ref)],
        )
        .expect_err(&format!("expected {name} to collide in Readers.kt"));
    }

    let _ = std::fs::remove_dir_all(&root);
}
