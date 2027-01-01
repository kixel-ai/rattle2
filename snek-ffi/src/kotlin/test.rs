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
