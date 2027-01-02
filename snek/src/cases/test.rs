use super::*;
use alloc::string::ToString;

const TEXT: &str = "f_cases 01 7 oracle miri\nf_cases  8 miri\nsaid 01 9 oracle\ng_cases ff\n";

fn answers(all: &[(&str, &str)]) -> BTreeMap<String, String> {
    let all = all.iter();
    all.map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
        .collect()
}

#[test]
fn a_file_is_read_and_written_as_it_was() {
    let cases = read(TEXT).unwrap();
    assert_eq!(write(&cases), TEXT);
    // An input may be empty, and stays a line.
    assert_eq!(inputs(&cases, "f_cases"), "01\n\n");
    assert_eq!(inputs(&cases, "f"), "");
    for wrong in [
        "f",
        "f 0",
        "f 0g",
        "f 0A",
        " 00",
        "f 00 ",
        "f 00 1 moq",
        "f 00 1 oracle x",
        "",
    ] {
        assert_eq!(
            read(&format!("{wrong}\n")),
            Err(Error::Line(wrong.to_owned()))
        );
    }
    let twice = Error::Twice("f".to_owned(), "00".to_owned());
    assert_eq!(read("f 00 1\ng 00 1\nf 00 2 oracle\n"), Err(twice));
}

#[test]
fn a_function_without_a_miri_case_is_seen() {
    let cases = read(TEXT).unwrap();
    assert!(has_miri(&cases, "f_cases"));
    // Another function's mark doesn't count, nor does one's whose name only starts so.
    assert!(!has_miri(&cases, "g_cases"));
    assert!(!has_miri(&cases, "f"));
}

#[test]
fn the_interpreter_answers_what_no_original_did() {
    let mut cases = read(TEXT).unwrap();
    answer(
        &mut cases,
        &answers(&[("f_cases", "7\n10\n"), ("g_cases", "0\n")]),
    )
    .unwrap();
    let new = "f_cases 01 7 oracle miri\nf_cases  10 miri\nsaid 01 9 oracle\ng_cases ff 0\n";
    assert_eq!(write(&cases), new);
}

#[test]
fn an_answer_that_is_not_the_originals_is_refused() {
    let refused = |all: &[(&str, &str)]| {
        let mut cases = read(TEXT).unwrap();
        answer(&mut cases, &answers(all)).unwrap_err().to_string()
    };
    let other = refused(&[("f_cases", "6\n8\n"), ("g_cases", "0\n")]);
    assert!(
        other.contains("`f_cases 01 7 oracle miri`") && other.contains("gives 6"),
        "{other}"
    );
    assert!(refused(&[("f_cases", "7\n"), ("g_cases", "0\n")]).contains("1 answers for f_cases"));
    // A function that has another name now.
    assert!(refused(&[("f_cases", "7\n8\n")]).contains("runs no `g_cases`"));
}

/// A person wrote these inputs, so a person has to choose between two sides of a merge.
#[test]
fn a_merge_conflict_is_refused() {
    // Git names a side by what was merged, which may look like an input.
    for side in ["HEAD", "origin/main", "81612a4f"] {
        for marker in ["<<<<<<<", "|||||||", ">>>>>>>"] {
            let whole = format!("{marker} {side}\nf_cases 01 7 miri\n=======\nf_cases 01 8 miri\n");
            assert!(matches!(read(&whole), Err(Error::Line(_))), "{whole}");
            // The one marker that someone forgot.
            let left = format!("f_cases 01 7 miri\n{marker} {side}\n");
            let refused = read(&left)
                .and_then(|mut cases| answer(&mut cases, &answers(&[("f_cases", "7\n")])));
            assert!(refused.unwrap_err().to_string().contains(marker), "{left}");
        }
    }
}
