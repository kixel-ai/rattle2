//! What the answers are that `interpreter.rs` compares.

/// What the recorded hashes are of.
#[test]
fn answers_are_text() {
    let answer = moq_auth::claims(b"demo\na,\n\ndemo/a\nb,\n\ndemo");
    assert_eq!(answer.bytes(), b"allows yes\npublish [a/b]\nsubscribe\n");
    let answer = moq_auth::claims(b"\na,\n\n\n\na,\na");
    assert_eq!(answer.bytes(), b"allows no\npublish\nsubscribe []\n");
}
