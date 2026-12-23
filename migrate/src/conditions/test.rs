use super::*;
use crate::cfg::test::linux;

fn resolved(text: &str) -> Option<String> {
    let options = Options {
        conditions: &linux(),
        removes_debug_asserts: true,
    };
    run(text, &options).unwrap_or_else(|it| panic!("{}: {}", it.position, it.message))
}

/// Checks the statements of a function.
fn check(before: &str, after: &str) {
    let indented = |it: &str| {
        it.lines()
            .map(|it| format!("    {it}\n").replace("    \n", "\n"))
            .collect::<String>()
    };
    let text = |it: &str| format!("fn f() {{\n{}}}\n", indented(it));
    assert_eq!(resolved(&text(before)).unwrap(), text(after));
}

#[test]
fn a_false_item_goes_and_a_true_one_stays() {
    let text = "\
use a::b;
#[cfg(windows)]
use c::d;

/// The path.
#[cfg(not(unix))]
#[must_use]
fn path() {} // no

/// The other.
#[cfg(unix)] // yes
#[must_use]
fn other() {}

struct S {
    a: A, // one
    #[cfg(windows)]
    b: B, // two
    #[cfg(unix)]
    c: C,
}
";
    let expected = "\
use a::b;

/// The other.
#[must_use]
fn other() {}

struct S {
    a: A, // one
    c: C,
}
";
    assert_eq!(resolved(text).unwrap(), expected);
}

#[test]
fn comments_stay_for_the_alternative() {
    let text = "\
/// The path.
#[cfg(windows)]
fn path() {
    a();
}
#[cfg(target_os = \"wasi\")]
fn path() {}
#[cfg(target_os = \"linux\")]
fn path() {
    b();
}
";
    assert_eq!(
        resolved(text).unwrap(),
        "/// The path.\nfn path() {\n    b();\n}\n"
    );
    let other = "/// Only there.\n#[cfg(windows)]\nfn a() {}\n#[cfg(unix)]\nfn b() {}\n";
    assert_eq!(resolved(other).unwrap(), "fn b() {}\n");
}

#[test]
fn tests_go() {
    let text = "\
#[cfg(all(test, unix))]
mod a {}
/// B.
#[cfg(test)]
#[path = \"c/b.rs\"]
mod b;
#[cfg(not(test))]
fn c() {}
#[test]
#[should_panic]
fn d() {}
#[kio::test(start_paused = true)]
async fn e() {}
#[cfg_attr(test, derive(Debug))]
#[cfg_attr(not(test), derive(Clone))]
struct F {
    #[cfg(test)]
    a: u8,
    b: bool,
}
fn g() -> bool {
    !cfg!(test)
}
";
    let expected = "\
fn c() {}
#[derive(Clone)]
struct F {
    b: bool,
}
fn g() -> bool {
    true
}
";
    assert_eq!(resolved(text).unwrap(), expected);
}

#[test]
fn a_file_may_go() {
    assert_eq!(resolved("//! A.\n#![cfg(windows)]\nfn a() {}\n"), None);
    assert_eq!(
        resolved("//! A.\n#![cfg(unix)]\n\nfn a() {}\n").unwrap(),
        "//! A.\n\nfn a() {}\n"
    );
}

#[test]
fn conditional_attributes_become_plain_or_go() {
    let text = "#[cfg_attr(windows, a)]\n#[cfg_attr(unix, inline(always), b = \"c\")]\n#[cfg_attr(\n    miri,\n    d\n)]\nfn a() {}\n";
    assert_eq!(
        resolved(text).unwrap(),
        "#[inline(always)]\n#[b = \"c\"]\nfn a() {}\n"
    );
    assert_eq!(
        resolved("#![cfg_attr(unix, a)]\nfn a() {}\n").unwrap(),
        "#![a]\nfn a() {}\n"
    );
    assert_eq!(
        resolved("fn f(#[cfg_attr(windows, a)] b: B) {}\n").unwrap(),
        "fn f(b: B) {}\n"
    );
}

#[test]
fn conditional_statements() {
    check(
        "a();\n// Why.\n#[cfg(windows)]\nb();\n#[cfg(unix)]\nc();",
        "a();\n// Why.\nc();",
    );
    check(
        "#[cfg(unix)]\nlet a = 1;\n#[cfg(windows)]\nlet a = 2;\na",
        "let a = 1;\na",
    );
    check(
        "match a {\n    #[cfg(windows)]\n    1 => 2,\n    3 => 4,\n}",
        "match a {\n    3 => 4,\n}",
    );
}

#[test]
fn a_true_block_opens_where_it_can() {
    check(
        "#[cfg(windows)]\nreturn a;\n#[cfg(unix)]\n{\n    // B.\n    let b = 1;\n    b\n}",
        "// B.\nlet b = 1;\nb",
    );
    check(
        "#[cfg(unix)]\n{\n    b();\n    c()\n}\nd()",
        "b();\nc();\nd()",
    );
    check(
        "#[cfg(unix)]\n{\n    let b = 1;\n}\nd()",
        "{\n    let b = 1;\n}\nd()",
    );
    check("#[cfg(unix)]\nunsafe {\n    b()\n}", "unsafe {\n    b()\n}");
    check(
        "#[cfg(unix)]\n{\n    a()\n}\n#[cfg(not(unix))]\n{\n    b()\n}",
        "a()",
    );
}

#[test]
fn a_known_branch_is_taken() {
    check("if cfg!(windows) {\n    a();\n}\nb();", "b();");
    check(
        "if !cfg!(windows) {\n    a();\n    if b {\n        c();\n    }\n}\nd();",
        "a();\nif b {\n    c();\n}\nd();",
    );
    check("if cfg!(windows) {\n    a()\n} else {\n    b()\n}", "b()");
    check(
        "if a {\n    1\n} else if cfg!(windows) {\n    2\n} else {\n    3\n}",
        "if a {\n    1\n} else {\n    3\n}",
    );
    check(
        "if a {\n    b();\n} else if cfg!(windows) {\n    c();\n}\nd();",
        "if a {\n    b();\n}\nd();",
    );
    check(
        "if cfg!(windows) {\n    1\n} else if a {\n    2\n} else {\n    3\n}",
        "if a {\n    2\n} else {\n    3\n}",
    );
    check("if cfg!(unix) {\n    return a;\n}\nb();\nc", "return a;");
}

#[test]
fn a_known_value_is_put_in_its_place() {
    check("let a = if cfg!(windows) { 1 } else { 2 };", "let a = 2;");
    check(
        "let a = (if cfg!(unix) { 1 + 2 } else { 2 }) >> B;",
        "let a = (1 + 2) >> B;",
    );
    check(
        "let a = if cfg!(unix) {\n    b\n        .c()\n} else {\n    d\n};",
        "let a = b\n    .c();",
    );
    check(
        "let a = if cfg!(unix) {\n    // Why.\n    1\n} else {\n    2\n};",
        "let a = {\n    // Why.\n    1\n};",
    );
    check("let a = !cfg!(windows);", "let a = true;");
    check(
        "for _ in 0..if cfg!(miri) { 5 } else { 2_000 } {}",
        "for _ in 0..2_000 {}",
    );
}

#[test]
fn a_known_part_of_a_condition_goes() {
    check("a(cfg!(windows) || b > 0);", "a(b > 0);");
    check(
        "if cfg!(unix) && let Some(b) = a {\n    c();\n}",
        "if let Some(b) = a {\n    c();\n}",
    );
    check("if a && b && cfg!(windows) {\n    c();\n}\nd();", "d();");
    check(
        "if a() && cfg!(windows) {\n    c();\n}",
        "if a() && false {\n    c();\n}",
    );
    check("let a = !(cfg!(windows) || b == c);", "let a = !(b == c);");
    check(
        "match a {\n    b if cfg!(unix) => 1,\n    c if cfg!(windows) => 2,\n    _ => 3,\n}",
        "match a {\n    b => 1,\n    _ => 3,\n}",
    );
    check("while cfg!(windows) && a {\n    b();\n}\nc();", "c();");
}

#[test]
fn debug_assertions_go() {
    check(
        "// Why.\ndebug_assert!(a); // so\nb();\ndebug_assert_eq!(a, b);",
        "b();",
    );
    check(
        "match a {\n    1 => debug_assert!(b),\n    _ => {}\n}",
        "match a {\n    1 => (),\n    _ => {}\n}",
    );
    check("assert!(a);", "assert!(a);");
}

#[test]
fn conditions_in_macros_too() {
    let text = "\
macro_rules! m {
    ($($a:tt)*) => {{
        #[cfg(unix)]
        $crate::b($($a)*);
        #[cfg(windows)]
        $crate::c($($a)*)
    }};
}
thread_local! {
    static A: bool = const { !cfg!(windows) };
}
";
    let expected = "\
macro_rules! m {
    ($($a:tt)*) => {{
        $crate::b($($a)*);
    }};
}
thread_local! {
    static A: bool = const { true };
}
";
    assert_eq!(resolved(text).unwrap(), expected);
}
