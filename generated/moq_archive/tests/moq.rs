//! Compares the translation with the answers of moq's own `moq-archive`, which `just record moq_archive` wrote.

const RECORDED: &str = include_str!("../../../rattle/moq_archive_objects/moq.txt");

struct Case {
    target: &'static str,
    /// A block of its own, so that a sanitizer sees a read past the end.
    bytes: Box<[u8]>,
    answer: u64,
}

fn cases() -> impl Iterator<Item = Case> {
    let lines = RECORDED.lines().enumerate();
    // Miri would take hours for all.
    let lines = lines.filter(|(index, line)| !cfg!(miri) || (index % 24 == 0 && line.len() < 150));
    lines.map(|(_, line)| {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let bytes = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        Case {
            target,
            bytes,
            answer: answer.parse().expect("a number"),
        }
    })
}

#[test]
fn moq_agrees() {
    let mut count = 0;
    for case in cases() {
        let function = match case.target {
            "keys" => moq_archive::keys_cases,
            "tables" => moq_archive::tables_cases,
            "indexes" => moq_archive::indexes_cases,
            "writes" => moq_archive::writes_cases,
            "written" => moq_archive::written_cases,
            "retained" => moq_archive::retained_cases,
            "tracks" => moq_archive::tracks_cases,
            other => panic!("{other} is new"),
        };
        let answer = function(&case.bytes);
        assert_eq!(answer, case.answer, "{} {:?}", case.target, case.bytes);
        count += 1;
    }
    assert!(cfg!(miri) || count == 2900);
}
