use super::*;
use alloc::vec;

fn wanted() -> Wanted {
    let list = |it: &str| vec![it.to_owned()];
    Wanted {
        shown: list("a::m::g"),
        exports: list("a::f"),
        interpreted: vec!["a::m::f_cases".to_owned(), "a::g".to_owned()],
    }
}

#[test]
fn each_file_gets_its_text() {
    let files = wanted().files();
    assert_eq!(files, ["shown.mir", "program.mir", "interface.txt"]);
    let printed = "== shown.mir\n== program.mir\nfn a\n\n== b\n== interface.txt\n1\n";
    assert!(split(printed, &files).is_err());
    let printed = printed.replace("== b\n", "");
    let found = split(&printed, &files).unwrap();
    let texts: Vec<_> = found.iter().map(|it| it.1).collect();
    assert_eq!(texts, ["", "fn a\n\n", "1\n"]);
}

#[test]
fn a_file_too_many_or_too_few_is_refused() {
    let files = wanted().files();
    for printed in [
        "",
        "x\n== shown.mir\n== program.mir\n== interface.txt\n",
        "== shown.mir\n== interface.txt\n",
        "== shown.mir\n== interface.txt\n== program.mir\n",
        "== shown.mir\n== program.mir\n== interface.txt\n1\n== ../lib.rs\n",
    ] {
        assert!(split(printed, &files).is_err(), "{printed}");
    }
}
