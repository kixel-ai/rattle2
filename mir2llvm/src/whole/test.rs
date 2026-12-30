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

fn part(file: &str, dumped: &str) -> (String, Vec<Bitcode>) {
    (file.into(), symbols(dumped))
}

#[test]
fn one_definition_prevails() {
    let head = "version: 4\nproducer: 23.1.6\ntarget triple: arm64-apple-macosx12.3.0\nsource filename: a.ll\n";
    let first =
        format!("{head}H--W---X _weak\nDU-----X _main\nH--W---X _strong\nDU----T- _local\n\n");
    let parts = [
        part("a.bc", &first),
        part("b.bc", "H--W---X _weak\nD------X _main\nH------X _strong\n"),
        part("c.bc", "H--W---X _weak\nHU-----X _strong\n"),
    ];
    assert_eq!(
        resolutions(&parts).unwrap(),
        [
            "a.bc,_weak,px",
            "a.bc,_main,x",
            "a.bc,_strong,x",
            "a.bc,_local,x",
            "b.bc,_weak,x",
            "b.bc,_main,px",
            "b.bc,_strong,px",
            "c.bc,_weak,x",
            "c.bc,_strong,x",
        ]
    );
    let twice = [part("a.bc", "D------X _f\n"), part("b.bc", "D------X _f\n")];
    let error = resolutions(&twice).unwrap_err();
    assert!(error.contains("a.bc and b.bc both define _f"), "{error}");
    let comma = [part("a.bc", "D------X _f<a, b>\n")];
    assert!(resolutions(&comma).unwrap_err().contains("can't be told"));
}

#[test]
fn a_word_stays_one() {
    assert_eq!(quoted_word(r#"a b\c"d"#), r#""a b\\c\"d""#);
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
