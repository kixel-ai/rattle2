//! The extra vocabulary for C shims must never weaken ordinary exports or runtime declarations.
use mir2llvm_tv::llvm;

fn module(body: &str) -> String {
    format!(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
target triple = \"x86_64-unknown-linux-gnu\"\n\
attributes #0 = {{ nounwind \"no-builtins\" \"no-builtin-malloc\" \"no-builtin-calloc\" \"no-builtin-realloc\" \"no-builtin-free\" }}\n\
{body}"
    )
}

#[test]
fn unknown_attributes_and_unbound_declarations_are_named() {
    for (line, why) in [
        ("define i32 @f(ptr byref([8 x i8]) %a) #0 {", "byref"),
        (
            "declare void @outside(ptr unexpected) nounwind",
            "unexpected",
        ),
        (
            "declare void @mir2llvm_wake(ptr, i8) nounwind",
            "mir2llvm_wake",
        ),
        ("declare void @outside(ptr) nounwind", "outside"),
    ] {
        let body = if line.starts_with("define") {
            format!("{line}\nentry:\n  ret void\n}}")
        } else {
            line.to_string()
        };
        let error = llvm::parse(&module(&body)).unwrap_err();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn no_import_attributes_on_fast_calls_or_runtime_calls() {
    for bad in [
        "call fastcc void @f(ptr byval([8 x i8]) align 8 %a)",
        "call void @mir2llvm_deallocate(ptr sret([8 x i8]) %a, i64 8, i64 8)",
        "call void @llvm.assume(i1 zeroext true)",
    ] {
        let body = format!(
            "declare void @mir2llvm_deallocate(ptr, i64, i64) nounwind\n\
define void @f(ptr %a) #0 {{\nentry:\n  {bad}\n  ret void\n}}"
        );
        let error = llvm::parse(&module(&body)).unwrap_err();
        assert!(error.contains("attribute"), "{error}");
    }
}
