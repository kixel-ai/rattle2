//! That Rust lets the lifetimes of an opaque type vary as the package of its crate says, and no more.

use rattle_ir::interface::Variance::{self, Contravariant, Covariant, Invariant};
use rattle_ir::pkg::Package;
use std::collections::BTreeSet;
use std::path::Path;

mod rustc;

/// The types of [`vary`](../../rattle/loudness/src/vary.rt) that safe Rust can have, with what the compiler found of each lifetime.
/// `Nested` is linear.
const TYPES: [(&str, &[Variance]); 17] = [
    ("Slice", &[Covariant]),
    ("Listed", &[Covariant]),
    ("Shown", &[Covariant]),
    ("Outer", &[Covariant]),
    ("Lent", &[Covariant, Invariant]),
    ("Owner", &[Covariant]),
    ("Taker", &[Contravariant]),
    ("OwnerIn", &[Covariant]),
    ("TakerIn", &[Contravariant]),
    ("Celled", &[Invariant]),
    ("Hidden", &[Invariant]),
    ("Code", &[Invariant]),
    ("HiddenCode", &[Invariant]),
    ("Gives", &[Invariant]),
    ("CodeIn", &[Invariant]),
    ("CodeListed", &[Invariant]),
    ("Hashed", &[Invariant]),
];

/// The package of `loudness`, and a function for each of those types, which borrows one. No proven code has such a function, but
/// the types, their variances and their destructors are what `mirtext` wrote.
fn package() -> (Package, Vec<String>) {
    let json = rattle_ir::proof::json(Path::new("../rattle/loudness")).expect("its package");
    let mut package = Package::read(&json).expect("a package");
    let types = TYPES.map(|(name, variances)| (name, variances.len()));
    let exports = rustc::borrow(&mut package, "loudness::vary", &types);
    (package, exports)
}

/// The errors of rustc for each of these lines beside the types.
fn errors(lines: &[String]) -> BTreeSet<(usize, String)> {
    let (package, exports) = package();
    rustc::errors(package, &exports, lines)
}

/// Rust checks all of these functions in one build, so one that it refuses doesn't hide another.
#[test]
fn lifetimes_vary_as_the_package_says() {
    let mut lines = Vec::new();
    let mut expected = BTreeSet::new();
    for (name, variances) in TYPES {
        for (index, variance) in variances.iter().enumerate() {
            // The other lifetime stays as it is.
            let with = |it: &str| {
                let mut all = vec!["'c"; variances.len()];
                all[index] = it;
                format!("{name}<{}>", all.join(", "))
            };
            let (long, short) = (with("'l"), with("'s"));
            for (from, to, allowed) in [(&long, &short, Covariant), (&short, &long, Contravariant)]
            {
                if *variance != allowed {
                    expected.insert(lines.len());
                }
                // `Lent<'a, 'b>` needs a `'b` that outlives `'a`, which the signature implies.
                lines.push(format!(
                    "fn f{}<'c, 's, 'l: 's>(x: {from}) -> {to} {{ x }}",
                    lines.len()
                ));
            }
        }
    }
    let found = errors(&lines);
    for (line, message) in &found {
        let is_of_a_lifetime = message.starts_with("error: lifetime may not live long enough");
        assert!(is_of_a_lifetime, "{}: {message}", lines[*line]);
    }
    let found: BTreeSet<_> = found.into_iter().map(|it| it.0).collect();
    let texts = |all: &BTreeSet<usize>| {
        all.iter()
            .map(|it| &lines[*it])
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(&found), texts(&expected), "what Rust refuses");
}

/// A covariant type has a destructor that may read what it borrows, so Rust has to refuse one that outlives that.
#[test]
fn a_destructor_never_runs_after_its_borrow() {
    let line = |name: &str, body: &str| format!("fn {name}() {{ {body} }}");
    let lines = [
        line(
            "ends_first",
            "let bytes = [0u8]; let x = Slice::from(&bytes[..]);",
        ),
        line(
            "same_scope",
            "let (x, bytes); bytes = [0u8]; x = Slice::from(&bytes[..]);",
        ),
        line(
            "inner_scope",
            "let x; { let bytes = [0u8]; x = Slice::from(&bytes[..]); }",
        ),
        line(
            "shortened",
            "let mut all = vec![Slice::from(&[][..])]; { let bytes = [0u8]; all.push(Slice::from(&bytes[..])); }",
        ),
        line(
            "moved",
            "let bytes = vec![0u8]; let x = Slice::from(&bytes[..]); drop(bytes);",
        ),
        line(
            "dropped",
            "let bytes = vec![0u8]; let x = Slice::from(&bytes[..]); drop(x); drop(bytes);",
        ),
    ];
    let lives = "error[E0597]: `bytes` does not live long enough";
    let moves = "error[E0505]: cannot move out of `bytes` because it is borrowed";
    let expected = [(1, lives), (2, lives), (3, lives), (4, moves)];
    let found: Vec<_> = errors(&lines).into_iter().collect();
    let is_expected = |((line, message), (at, start)): (&(usize, String), &(usize, &str))| {
        line == at && message.starts_with(start)
    };
    assert!(
        found.len() == expected.len() && found.iter().zip(&expected).all(is_expected),
        "{found:?}"
    );
}

/// [`Package::read`] refuses it too, but a package needn't come from there.
#[test]
fn a_lifetime_without_a_variance_is_refused() {
    for variances in [vec![], vec![Covariant, Covariant]] {
        let (mut package, exports) = package();
        let message = format!(
            "can't export the type Slice: the package has {} variances for its 1 lifetimes",
            variances.len()
        );
        let shape = package.interface.types.get_mut("loudness::vary::Slice");
        shape.expect("the type").variances = variances;
        let error = rustc::generate(package, &exports).expect_err("another count");
        assert!(error.contains(&message), "{error}");
    }
}
