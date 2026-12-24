use super::*;
use alloc::vec;

fn wanted() -> Wanted {
    let list = |it: &str| vec![it.to_owned()];
    Wanted {
        shown: Vec::new(),
        exports: list("a::f"),
        interpreted: vec!["a::m::f_cases".to_owned(), "a::g".to_owned()],
    }
}

#[test]
fn each_file_gets_its_text() {
    let files = wanted().files();
    assert_eq!(
        files,
        ["program.mir", "interface.txt", "f_cases.txt", "g.txt"]
    );
    let printed =
        "== program.mir\nfn a\n\n== b\n== interface.txt\n== f_cases.txt\n1\n== g.txt\n2\n";
    assert!(split(printed, &files).is_err());
    let printed = printed.replace("== b\n", "");
    let found = split(&printed, &files).unwrap();
    let texts: Vec<_> = found.iter().map(|it| it.1).collect();
    assert_eq!(texts, ["fn a\n\n", "", "1\n", "2\n"]);
}

#[test]
fn a_file_too_many_or_too_few_is_refused() {
    let files = wanted().files();
    for printed in [
        "",
        "x\n== program.mir\n== interface.txt\n== f_cases.txt\n== g.txt\n",
        "== program.mir\n== interface.txt\n== g.txt\n",
        "== program.mir\n== interface.txt\n== g.txt\n== f_cases.txt\n",
        "== program.mir\n== interface.txt\n== f_cases.txt\n== g.txt\n1\n== ../lib.rs\n",
    ] {
        assert!(split(printed, &files).is_err(), "{printed}");
    }
}
