use super::*;
use alloc::vec;

fn wanted() -> Wanted {
    let list = |it: &str| vec![it.to_owned()];
    Wanted {
        shown: list("a::m::g"),
        exports: list("a::f"),
        interpreted: vec!["a::m::f_cases".to_owned(), "a::g".to_owned()],
        calls: None,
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

#[test]
fn an_export_with_no_call_is_named() {
    let list = |it: &[&str]| it.iter().map(|&it| it.to_owned()).collect();
    let wanted = Wanted {
        exports: list(&[
            "a::cut",
            "a::m::impl-Reader-a::next",
            "a::m::impl-Log::next",
            "a::g",
        ]),
        calls: Some("a::calls".to_owned()),
        ..wanted()
    };
    assert_eq!(wanted.ran().last().unwrap().1, "calls.txt");
    let calls = "{\"call\":\"cut\",\"args\":[],\"result\":null}\n{\"call\":\"Reader::next\",\"args\":[],\"result\":1}\n";
    // The interpreter ran `a::g` by itself.
    assert_eq!(wanted.uncalled(calls), ["a::m::impl-Log::next"]);
    assert_eq!(wanted.uncalled(""), wanted.exports[..3]);
    let mentioned = "{\"call\":\"cut\",\"args\":[\"Log::next\"],\"result\":null}\n";
    assert_eq!(wanted.uncalled(mentioned), wanted.exports[1..3]);
    let generic = "{\"call\":\"cut<u8>\",\"args\":[],\"result\":null}\n";
    assert_eq!(wanted.uncalled(generic), wanted.exports[1..3]);
}

#[test]
fn a_line_that_is_not_json_is_named() {
    let whole = "{\"call\":\"Log::next\",\"args\":[{\"object\":\"log\"}],\"result\":null}\n{\"drop\":\"log\"}\n";
    assert_eq!(malformed(whole), None);
    let unnamed = "{\"call\":\"Log::next\",\"args\":[<a value that has no name>],\"result\":null}";
    assert_eq!(malformed(&format!("{whole}{unnamed}\n")), Some(unnamed));
}
