use super::*;
use alloc::string::ToString;

fn listed(programs: &[(&str, &str)]) -> Vec<(String, Vec<String>)> {
    let folders = |it: &str| it.split_whitespace().map(ToOwned::to_owned).collect();
    programs
        .iter()
        .map(|it| (it.0.to_owned(), folders(it.1)))
        .collect()
}

fn ours() -> Manifest {
    let programs = [
        ("wire", "kio paths wire"),
        ("track", "paths_2 kio paths maps parts track"),
        ("maps", "maps"),
        ("kongest", "kio kongest kongest/facade"),
    ];
    Manifest::new(listed(&programs)).unwrap()
}

#[test]
fn a_crate_brings_those_below_it() {
    let manifest = ours();
    assert_eq!(manifest.chain("wire").unwrap(), ["kio", "paths", "wire"]);
    // The fewest that some program has.
    assert_eq!(manifest.chain("paths").unwrap(), ["kio", "paths"]);
    // It is a program too, which needs none.
    assert_eq!(manifest.chain("maps").unwrap(), ["maps"]);
    // The program has another folder than the library of that name.
    assert_eq!(
        manifest.chain("kongest").unwrap(),
        ["kio", "kongest", "kongest/facade"]
    );
    assert_eq!(
        manifest.chain_of_folder("kongest").unwrap(),
        ["kio", "kongest"]
    );
    assert_eq!(manifest.chain_of_folder("no"), None);
    let crates = manifest.crates();
    assert_eq!(crates.len(), 9);
    assert!(
        crates
            .iter()
            .all(|(folder, chain)| chain.last() == Some(folder))
    );
}

#[test]
fn a_mistake_is_refused_and_named() {
    let unknown = ours().chain("wires").unwrap_err().to_string();
    assert!(
        unknown.starts_with("no crate is named `wires`; there are ") && unknown.ends_with("wire")
    );
    for (programs, expected) in [
        (&[("a", "")][..], Error::Empty("a".to_owned())),
        (&[("a", "std a")], Error::BadName("std".to_owned())),
        (&[("a", "A a")], Error::BadName("A".to_owned())),
        (&[("a", "../b/. a")], Error::BadName(".".to_owned())),
        (&[("a", "9a a")], Error::BadName("9a".to_owned())),
        (
            &[("a", "a"), ("a", "b a")],
            Error::SameProgram("a".to_owned()),
        ),
        (
            &[("a", "x/b y/b a")],
            Error::Twice {
                program: "a".to_owned(),
                name: "b".to_owned(),
            },
        ),
    ] {
        assert_eq!(Manifest::new(listed(programs)).unwrap_err(), expected);
    }
    assert_eq!(check_chain("a", &[]), Err(Error::Empty("a".to_owned())));
}
