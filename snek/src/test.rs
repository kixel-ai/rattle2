use super::*;

fn parse(words: &str) -> Cli {
    Cli::try_parse_from(words.split(' ')).unwrap()
}

#[test]
fn a_trial_takes_more_than_one_prefix() {
    for (words, expected) in [
        ("snek check a", &[][..]),
        ("snek check a --only f", &["f"]),
        ("snek check --only f a --only g-h", &["f", "g-h"]),
        ("snek check a --only f,g-h --only i", &["f", "g-h", "i"]),
    ] {
        let Task::Check { chosen, only, .. } = parse(words).command else {
            panic!("{words}")
        };
        assert_eq!(
            (chosen.crates, only),
            (
                vec!["a".to_owned()],
                expected.iter().map(|it| (*it).to_owned()).collect()
            )
        );
    }
}

/// Every name starts with an empty prefix, so it would try the whole crate.
#[test]
fn a_trial_takes_no_empty_prefix() {
    for words in ["snek check a --only f,", "snek check a --only f,,g"] {
        assert!(Cli::try_parse_from(words.split(' ')).is_err(), "{words}");
    }
}

#[test]
fn any_command_can_limit_the_cache() {
    for words in [
        "snek --cache-days 2 --cache-gb 3 cache prune",
        "snek prove a --cache-days 2 --cache-gb 3",
    ] {
        let limits = parse(words).keep.limits();
        assert_eq!(limits.age, Duration::from_secs(2 * 86400));
        assert_eq!(limits.size, 3_000_000_000);
    }
    for words in [
        "snek cache",
        "snek --cache-days soon status",
        "snek --cache-gb -1 status",
    ] {
        assert!(Cli::try_parse_from(words.split(' ')).is_err(), "{words}");
    }
}

/// `just bench` runs what Rust is made of, and `just mir` also keeps the MIR of what LLVM makes a library of.
#[test]
fn a_library_for_c_is_kept_and_not_run() {
    let manifest = Repo::find().unwrap().manifest().unwrap();
    let own = "c_abi_models".to_owned();
    let rust = programs(&manifest, &[]).unwrap();
    let all = kept(&manifest, &[]).unwrap();
    assert!(rust.contains(&"spike".to_owned()) && !rust.contains(&own));
    assert!(rust.iter().all(|it| all.contains(it)) && all.contains(&own));
    let words = [own];
    assert_eq!(kept(&manifest, &words).unwrap(), words);
    let error = programs(&manifest, &words).unwrap_err().to_string();
    assert!(error.ends_with("whose snek.toml has no [rs]"), "{error}");
}
