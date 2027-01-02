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

/// Not every host has its source, so nothing says how others name what is in it.
#[test]
fn a_crate_of_another_repository_is_only_noted() {
    let mut all = names(&[
        ("below/src/lib.rt", ""),
        ("own/src/lib.rt", "pub use other::One;\npub struct Two;"),
    ]);
    all.add_outside("other");
    assert!(all.is_outside("other::One") && !all.is_outside("own::other"));
    assert_eq!(all.public("other::a::One"), None);
    assert_eq!(all.public("own::Two").as_deref(), Some("own::Two"));
}

fn bytes_map(files: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    files
        .iter()
        .map(|(path, text)| ((*path).to_string(), text.as_bytes().to_vec()))
        .collect()
}

/// Verified in-memory bytes parse the same module and re-export tree as files on disk.
#[test]
fn in_memory_bytes_match_disk_resolution() {
    let mut all = Names::default();
    all.add_files(
        "below",
        &bytes_map(&[
            (
                "src/lib.rt",
                "mod error;\npub mod open;\nmod wide;\npub use error::{Error, Retry as Again};\npub use wide::*;",
            ),
            (
                "src/error.rt",
                "pub enum Error { mod, use }\npub struct Retry;\nstruct Own;",
            ),
            (
                "src/open.rt",
                "pub mod inner { pub struct Deep; }\npub struct Open;",
            ),
            ("src/wide/mod.rt", "pub mod far;\npub struct Wide;"),
            ("src/wide/far.rt", "pub struct Far(&'static str);"),
        ]),
    )
    .expect("below");
    all.add_files(
        "own",
        &bytes_map(&[(
            "src/lib.rt",
            "pub use below::open;\npub use below::Error as Failure;",
        )]),
    )
    .expect("own");
    for (path, wanted) in [
        ("below::error::Error", Some("below::Error")),
        ("below::error::Retry", Some("below::Again")),
        ("below::open::Open", Some("below::open::Open")),
        ("below::open::inner::Deep", Some("below::open::inner::Deep")),
        ("below::wide::Wide", Some("below::Wide")),
        ("below::wide::far::Far", Some("below::far::Far")),
        ("below::error::Own", None),
    ] {
        assert_eq!(all.public(path).as_deref(), wanted, "{path}");
    }
    // Missing `src/lib.rt` and invalid UTF-8 both fail closed.
    let missing =
        Names::default().add_files("empty", &bytes_map(&[("src/main.rt", "fn main() {}")]));
    assert!(missing.is_err_and(|it| it.contains("is no library")));
    let mut bad_utf8 = BTreeMap::new();
    bad_utf8.insert("src/lib.rt".to_string(), vec![0xff, 0xfe]);
    let refused = Names::default().add_files("bad", &bad_utf8);
    assert!(refused.is_err_and(|it| it.contains("invalid UTF-8")));
}

/// Transitive-only external crates resolve through directly dependable re-exports without
/// becoming direct glue roots themselves.
#[test]
fn transitive_external_crate_resolves_only_through_direct_reexports() {
    let mut all = Names::default();
    // `alpha` sorts alphabetically before `mid` and `zebra`, so if it were a direct root
    // `public` would wrongly emit `alpha::Thing` and break `zebra_c/snek.toml`.
    all.add_transitive_files(
        "alpha",
        &bytes_map(&[
            (
                "src/lib.rt",
                "pub mod inner;\nmod hidden;\npub use hidden::Exposed;",
            ),
            ("src/inner.rt", "pub struct Thing;\npub struct Unexported;"),
            ("src/hidden.rt", "pub struct Exposed;"),
        ]),
    )
    .expect("alpha");
    all.add_files(
        "mid",
        &bytes_map(&[(
            "src/lib.rt",
            "pub use alpha::inner;\npub use alpha::Exposed;",
        )]),
    )
    .expect("mid");
    all.add_files(
        "zebra",
        &bytes_map(&[("src/lib.rt", "pub use mid::inner::Thing;")]),
    )
    .expect("zebra");

    // Re-exported by `zebra`: shortest path is `zebra::Thing`.
    assert_eq!(
        all.public("alpha::inner::Thing").as_deref(),
        Some("zebra::Thing")
    );
    // Re-exported only by direct external `mid`, not `zebra`: resolves via `mid::Exposed`.
    assert_eq!(
        all.public("alpha::hidden::Exposed").as_deref(),
        Some("mid::Exposed")
    );
    // Not re-exported by any directly dependable crate: `alpha::inner` is re-exported by `mid`,
    // so `mid::inner::Unexported` is reachable through `mid`.
    assert_eq!(
        all.public("alpha::inner::Unexported").as_deref(),
        Some("mid::inner::Unexported")
    );

    // If `mid` does NOT publicly re-export `alpha`, glue cannot name `alpha` directly.
    let mut private = Names::default();
    private
        .add_transitive_files("alpha", &bytes_map(&[("src/lib.rt", "pub struct Secret;")]))
        .expect("alpha");
    private
        .add_files("mid", &bytes_map(&[("src/lib.rt", "use alpha::Secret;")]))
        .expect("mid");
    assert_eq!(private.public("alpha::Secret"), None);
}
