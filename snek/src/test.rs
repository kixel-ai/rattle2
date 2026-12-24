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
