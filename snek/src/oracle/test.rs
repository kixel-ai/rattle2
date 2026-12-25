use super::*;
use crate::upstream::test::Fixture;

const HARNESS: &str = "[oracle]\nharness = \"parity/c\"\ncheckout = \"moq.pin\"\n";

/// One port, whose harness is this script.
fn fixture(more: &str, script: &str) -> (Fixture, Repo) {
    let mut it = Fixture::new();
    it.commit("pin", &[("a.rs", Some("a"))]);
    it.port("c", format!("{HARNESS}{more}"));
    it.port("other", String::new());
    it.write("parity/c/run.sh", script);
    it.save();
    let repo = Repo::at(it.root()).unwrap();
    (it, repo)
}

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|it| (*it).to_owned()).collect()
}

fn compare(repo: &Repo, crates: &[&str], count: Option<u64>) -> Result<()> {
    let crates = names(crates);
    parity(repo, &Parity { crates, count })
}

#[test]
fn a_harness_is_told_the_crate_and_the_count() {
    let script = "echo \"$@\" >>said && test -e .tmp/c/moq/a.rs";
    let (it, repo) = fixture("count = 7", script);
    compare(&repo, &["c"], None).unwrap();
    compare(&repo, &[], Some(9)).unwrap();
    assert_eq!(it.read("said").unwrap(), "compare c 7\ncompare c 9\n");
}

#[test]
fn a_count_is_for_those_that_take_one() {
    let (mut it, repo) = fixture("count = 7", "echo \"$@\" >>said");
    it.write("parity/d/run.sh", "echo d \"$@\" >>said");
    it.port(
        "d",
        HARNESS.replace("parity/c", "parity/d") + "test = \"session\"",
    );
    it.save();
    let error = compare(&repo, &["c", "d"], Some(9)).unwrap_err();
    assert!(error.to_string().contains("rattle/d is compared by a test"));
    assert_eq!(it.read("said"), None);
    // Cargo finds no such test here, and the other is compared all the same.
    let error = compare(&repo, &[], Some(9)).unwrap_err().to_string();
    assert!(error.ends_with("original: rattle/d"), "{error}");
    assert_eq!(it.read("said").unwrap(), "compare c 9\n");
}

#[test]
fn a_difference_fails_and_names_the_crate() {
    let (_it, repo) = fixture("count = 7", "exit 1");
    let error = compare(&repo, &["c"], None).unwrap_err().to_string();
    assert!(error.contains("rattle/c"), "{error}");
}

#[test]
fn a_crate_without_what_it_takes_is_refused() {
    let (_it, repo) = fixture("", "exit 0");
    let error = compare(&repo, &["other"], None).unwrap_err().to_string();
    assert!(error.contains("no [oracle]"), "{error}");
    let error = compare(&repo, &["c"], None).unwrap_err().to_string();
    assert!(error.contains("no `count`"), "{error}");
    let error = record(&repo, &names(&["c"])).unwrap_err().to_string();
    assert!(error.contains("no `answers`"), "{error}");
}

#[test]
fn answers_are_written_whole_or_not_at_all() {
    let (it, repo) = fixture("answers = \"moq.txt\"", "echo \"$@\"");
    record(&repo, &[]).unwrap();
    let whole = Some("record c\n".to_owned());
    assert_eq!(it.read("rattle/c/moq.txt"), whole);
    for script in ["echo half; exit 1", "exit 0"] {
        it.write("parity/c/run.sh", script);
        let error = record(&repo, &[]).unwrap_err().to_string();
        assert!(error.contains("nothing was written"), "{error}");
        assert_eq!(it.read("rattle/c/moq.txt"), whole, "{script}");
    }
}

fn command(work: Work, more: &str, is_package: bool) -> Vec<String> {
    let (it, repo) = fixture(more, "");
    if is_package {
        it.write("parity/c/Cargo.toml", "");
    }
    let manifest = repo.manifest().unwrap();
    let oracle = manifest.oracle("c").unwrap();
    let command = work.command(&repo.root, "c", oracle, "parity/c").unwrap();
    let words = [command.get_program()]
        .into_iter()
        .chain(command.get_args());
    let root = format!("{}/", repo.root.display());
    let words = words.map(|it| it.to_str().unwrap().replace(&root, ""));
    words.collect()
}

#[test]
fn a_package_runs_with_its_profile_and_a_test_as_one() {
    let run = |profile: &str, words: &[&str]| {
        let cargo = ["cargo", "run", "--profile", profile];
        let path = ["--manifest-path", "parity/c/Cargo.toml", "--"];
        [&cargo[..], &path, words].concat().join(" ")
    };
    let compare = Work::Compare(Some(3));
    assert_eq!(
        command(compare, "", true).join(" "),
        run("fuzz", &["compare", "c", "3"])
    );
    assert_eq!(
        command(Work::Record, "profile = \"cache\"", true).join(" "),
        run("cache", &["record", "c"])
    );
    assert_eq!(
        command(Work::Compare(None), "test = \"session\"", true).join(" "),
        "cargo test --manifest-path parity/c/Cargo.toml --test session"
    );
    assert_eq!(
        command(Work::Record, "", false).join(" "),
        "bash parity/c/run.sh record c"
    );
}
