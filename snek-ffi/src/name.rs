//! How C and C++ spell a name of Rattle's.

/// Whether C or C++ reads `name` as a keyword, a header that programs often include defines it as a macro, or the C ABI
/// gives a result this name.
fn is_taken(name: &str) -> bool {
    const TAKEN: &[&str] = &[
        "alignas",
        "alignof",
        "alloca",
        "and",
        "and_eq",
        "asm",
        "assert",
        "auto",
        "basename",
        "bitand",
        "bitor",
        "bool",
        "break",
        "case",
        "catch",
        "char",
        "char16_t",
        "char32_t",
        "char8_t",
        "class",
        "co_await",
        "co_return",
        "co_yield",
        "compl",
        "complex",
        "concept",
        "const",
        "const_cast",
        "consteval",
        "constexpr",
        "constinit",
        "continue",
        "data",
        "decltype",
        "default",
        "delete",
        "do",
        "double",
        "dynamic_cast",
        "else",
        "enum",
        "err",
        "errno",
        "explicit",
        "export",
        "extern",
        "false",
        "float",
        "for",
        "friend",
        "goto",
        "i386",
        "if",
        "inline",
        "int",
        "linux",
        "long",
        "major",
        "minor",
        "mutable",
        "namespace",
        "new",
        "noexcept",
        "noreturn",
        "not",
        "not_eq",
        "nullptr",
        "offsetof",
        "operator",
        "or",
        "or_eq",
        "out",
        "private",
        "protected",
        "public",
        "register",
        "reinterpret_cast",
        "requires",
        "restrict",
        "return",
        "short",
        "signed",
        "sizeof",
        "static",
        "static_assert",
        "static_cast",
        "stderr",
        "stdin",
        "stdout",
        "struct",
        "switch",
        "template",
        "this",
        "thread_local",
        "throw",
        "true",
        "try",
        "typedef",
        "typeid",
        "typename",
        "typeof",
        "union",
        "unix",
        "unsigned",
        "using",
        "virtual",
        "void",
        "volatile",
        "wchar_t",
        "while",
        "xor",
        "xor_eq",
    ];
    // `out0`, `out1`, ... are a returned tuple's.
    let is_out = (name.strip_prefix("out"))
        .is_some_and(|it| !it.is_empty() && it.bytes().all(|it| it.is_ascii_digit()));
    is_out || TAKEN.binary_search(&name).is_ok()
}

/// A field's, parameter's or union member's name in C: `_` follows one that C can't have, and comes before a digit. A `_` at
/// its end tells it from one that has it in Rattle, which gets another.
pub fn escape(name: &str) -> String {
    if name.starts_with(|it: char| it.is_ascii_digit()) {
        return format!("_{name}");
    }
    match is_taken(name.trim_end_matches('_')) {
        true => format!("{name}_"),
        false => name.to_string(),
    }
}

/// A parameter's name in C, where the C ABI has two more of its own.
pub fn parameter(name: &str) -> String {
    match name.trim_end_matches('_') {
        "self" | "matched" | "status" => format!("{name}_"),
        _ => escape(name),
    }
}

/// `name` with one `_` of each run, since C++ reserves every name that has `__`.
pub fn single(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for it in name.chars() {
        if !(it == '_' && out.ends_with('_')) {
            out.push(it);
        }
    }
    out
}

/// The C name made of `name` and `part`.
pub fn join(name: &str, part: &str) -> String {
    single(&format!("{name}_{part}"))
}

/// `SocketAddr` as `socket_addr`, and `H264` as `h264`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    let all: Vec<char> = name.chars().collect();
    for (at, it) in all.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|at| all.get(at));
        let starts = it.is_uppercase()
            && before.is_some_and(|before| {
                before.is_lowercase()
                    || before.is_ascii_digit()
                    || (before.is_uppercase()
                        && all.get(at + 1).is_some_and(|it| it.is_lowercase()))
            });
        if starts {
            out.push('_');
        }
        out.extend(it.to_lowercase());
    }
    out
}

/// The member of a data enum's C union for its variant `name`. `tag` is the enum's own member.
pub fn member(name: &str) -> String {
    match snake(name) {
        it if it == "tag" => "tag_".into(),
        it => escape(&it),
    }
}
