use super::*;
use alloc::string::ToString;
use alloc::vec;

fn outputs() -> Vec<String> {
    vec!["/proofs/a".to_owned(), "/proofs/b".to_owned()]
}

fn read(frames: &mut Frames, lines: &[&str]) -> Result<Vec<Next>, BadHeader> {
    lines.iter().map(|it| frames.header(it)).collect()
}

#[test]
fn it_takes_the_outputs_in_order() {
    let file = |path: &str, size| Next::File {
        path: path.to_owned(),
        size,
    };
    let mut frames = Frames::new(&outputs(), None);
    let lines = ["status 0", "3 /proofs/a", "0 /proofs/b", "end"];
    let found = read(&mut frames, &lines).unwrap();
    assert_eq!(
        found,
        [
            Next::Header,
            file("/proofs/a", 3),
            file("/proofs/b", 0),
            Next::End(0)
        ]
    );

    // A command that failed has none, but for what a trial keeps.
    let mut frames = Frames::new(&outputs(), Some("/proofs/c"));
    let found = read(&mut frames, &["status 7", "9 /proofs/c", "end"]).unwrap();
    assert_eq!(found, [Next::Header, file("/proofs/c", 9), Next::End(7)]);
}

#[test]
fn it_refuses_anything_else() {
    let bad: [&[&str]; 11] = [
        &["end"],
        &["status"],
        &["status 256"],
        &["3 /proofs/a"],
        &["status 0", "end"],
        &["status 0", "3 /proofs/b"],
        &["status 0", "3 /proofs/a", "end"],
        &["status 0", "3 /proofs/a", "3 /proofs/a"],
        &["status 0", "-3 /proofs/a"],
        &["status 0", "3 /home/a"],
        &["status 1", "3 /proofs/a"],
    ];
    for lines in bad {
        let mut frames = Frames::new(&outputs(), None);
        let refused = read(&mut frames, lines).unwrap_err();
        assert_eq!(refused.0, lines.last().unwrap().to_string());
    }
}
