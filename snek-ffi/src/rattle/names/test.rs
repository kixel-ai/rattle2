use super::*;

fn names(files: &[(&str, &str)]) -> Names {
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let own = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("snek-names-{}-{own}", std::process::id()));
    for (path, text) in files {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }
    let mut all = Names::default();
    for name in ["below", "own"] {
        all.add(name, &folder.join(name)).expect("a crate");
    }
    std::fs::remove_dir_all(folder).expect("it is there");
    all
}

/// Each path that a crate can use, and none for what is private.
#[test]
fn a_public_path_leads_to_each_item() {
    let all = names(&[
        (
            "below/src/lib.rt",
            "mod error;\npub mod open;\nmod wide;\npub use error::{Error, Retry as Again};\npub use wide::*;",
        ),
        (
            "below/src/error.rt",
            "pub enum Error { mod, use }\npub struct Retry;\nstruct Own;",
        ),
        (
            "below/src/open.rt",
            "// pub use crate::error::Error;\npub mod inner { pub struct Deep; }\npub struct Open;",
        ),
        ("below/src/wide/mod.rt", "pub mod far;\npub struct Wide;"),
        ("below/src/wide/far.rt", "pub struct Far(&'static str);"),
        (
            "own/src/lib.rt",
            "mod parts;\npub use below::Error as Failure;\npub(crate) use parts::Hidden;\npub use parts::nested::{self, Two};",
        ),
        ("own/src/parts.rt", "pub mod nested;\npub struct Hidden;"),
        (
            "own/src/parts/nested.rt",
            "pub use super::super::parts::Hidden as Shown;\npub struct Two;",
        ),
    ]);
    for (path, wanted) in [
        ("below::error::Error", Some("below::Error")),
        ("below::error::Retry", Some("below::Again")),
        ("below::open::Open", Some("below::open::Open")),
        ("below::open::inner::Deep", Some("below::open::inner::Deep")),
        ("below::wide::Wide", Some("below::Wide")),
        ("below::wide::far::Far", Some("below::far::Far")),
        ("own::run", Some("own::run")),
        ("own::parts::nested::Two", Some("own::Two")),
        ("own::parts::Hidden", Some("own::nested::Shown")),
        ("below::error::Own", None),
        ("other::Item", None),
    ] {
        assert_eq!(all.public(path).as_deref(), wanted, "{path}");
    }
}

/// What looks like a `use` and is none.
#[test]
fn only_items_count() {
    let all = names(&[
        (
            "below/src/lib.rt",
            "mod a;\nfn f() { use a::One; }\nconst TEXT: &str = \"pub use a::One; \\\" }\";\nconst C: char = '{';\n/* pub use a::One; */",
        ),
        ("below/src/a.rt", "pub struct One;"),
        ("own/src/lib.rt", ""),
    ]);
    assert_eq!(all.public("below::a::One"), None);
}

/// Rattle gives each crate with a `main` an allocator of its own, so no other can use it.
#[test]
fn a_program_alone_is_refused() {
    let folder = std::env::temp_dir().join(format!("snek-names-program-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("src")).expect("a folder");
    std::fs::write(folder.join("src/main.rt"), "fn main() {}").expect("a file");
    let refused = Names::default().add("own", &folder);
    std::fs::remove_dir_all(folder).expect("it is there");
    assert!(refused.is_err_and(|it| it.contains("is no library")));
}
