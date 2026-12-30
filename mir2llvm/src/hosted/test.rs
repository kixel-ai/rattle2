use super::*;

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
