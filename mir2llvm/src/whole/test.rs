use super::*;

#[test]
fn the_runtime_names_no_processor() {
    let text = "source_filename = \"/tmp/staged-runtime.123.c\"\ndefine void @f() #0 {\nattributes #0 = { nounwind \"no-builtin-malloc\" \"target-cpu\"=\"generic\" \"target-features\"=\"+neon,+v8a\" \"tune-cpu\"=\"generic\" }\n";
    let plain = without_processor(text).unwrap();
    assert_eq!(
        plain,
        "source_filename = \"runtime.c\"\ndefine void @f() #0 {\nattributes #0 = { nounwind \"no-builtin-malloc\" }\n"
    );
    without_processor("attributes #0 = { \"target-cpu\"=\"generic }").unwrap_err();
}

#[test]
fn a_runtime_whose_allocator_llvm_knows_is_refused() {
    check_opaque("declare ptr @malloc(i64) #1\nattributes #1 = { \"no-builtin-malloc\" }\n")
        .unwrap();
    for known in ["allockind(\"free\")", "\"alloc-family\"=\"malloc\""] {
        let error = check_opaque(&format!("attributes #1 = {{ {known} }}\n")).unwrap_err();
        assert!(error.contains("the runtime has"), "{error}");
    }
}

#[test]
fn staged_runtime_files_keep_their_language_suffix() {
    assert_eq!(
        temporary_path(Path::new("runtime.c"), "123"),
        Path::new("runtime.tmp-123.c")
    );
    assert_eq!(
        temporary_path(Path::new("runtime.bc.stamp"), "123"),
        Path::new("runtime.bc.tmp-123.stamp")
    );
}
