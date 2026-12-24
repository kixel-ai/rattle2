//! What the comparison with moq-json doesn't have: the limits of a reader, and what each refusal is.

use rattle_json::window::{Config, Decoder, Encoder};
use rattle_json::{Error, stream};
use serde_json::{Value, json};

fn pushed(change: rattle_json::window::Change<'_>) -> Vec<(u64, Value)> {
    let values = change
        .pushed
        .map(|(index, it)| (index, it.decode().expect("a value")));
    values.collect()
}

#[test]
fn json_window_refusals() {
    let mut reader = Decoder::new(1 << 10, 3);
    let refused = |text: &str, error: Error| {
        let mut reader = Decoder::new(1 << 10, 3);
        assert_eq!(
            reader.op(br#"{"push":1}"#).map(drop),
            Err(Error::MissingHeader)
        );
        assert_eq!(reader.header(text.as_bytes()).map(drop), Err(error));
        assert_eq!(
            reader.op(br#"{"push":1}"#).map(drop),
            Err(Error::MissingHeader)
        );
        assert_eq!(reader.range(), 0..0);
    };
    refused(r#"{"offset":0}"#, Error::NotAFrame);
    refused(r#"{"offset":2,"start":1,"records":[]}"#, Error::NotAFrame);
    refused(r#"{"offset":9007199254740992,"records":[]}"#, Error::TooFar);
    refused(
        r#"{"offset":9007199254740991,"records":[0]}"#,
        Error::TooFar,
    );
    refused(r#"{"offset":0,"records":[0,1,2,3]}"#, Error::TooLarge);
    // Those that it skips count, as the window has them.
    refused(
        r#"{"offset":0,"start":9007199254740991,"records":[]}"#,
        Error::TooLarge,
    );
    let large = json!({"offset": 0, "records": ["a".repeat(1 << 10)]});
    refused(&large.to_string(), Error::TooLarge);
    refused(
        r#"{"offset":0,"records":[],"offset":0}"#,
        Error::DuplicateKey,
    );

    let change = reader
        .header(br#"{"offset":5,"start":6,"records":["b"]}"#)
        .expect("a header");
    assert_eq!((&change.popped, &change.skipped), (&(5..5), &(5..6)));
    assert_eq!(pushed(change), [(6, json!("b"))]);
    reader.op(br#"{"push":null}"#).expect("an entry");
    assert_eq!(reader.op(br#"{"push":0}"#).map(drop), Err(Error::TooLarge));
    assert_eq!(
        reader
            .header(br#"{"offset":4,"records":[0,1,2]}"#)
            .map(drop),
        Err(Error::Backwards)
    );
    assert_eq!(
        reader.header(br#"{"offset":5,"records":[0,1]}"#).map(drop),
        Err(Error::Backwards)
    );
    assert_eq!(reader.range(), 5..8);
    reader
        .header(br#"{"offset":5,"records":["a","b",null]}"#)
        .expect("the same window");
    assert_eq!(reader.op(br#"{"pop":4}"#).map(drop), Err(Error::TooFew));
    // It lost the frames that popped 5, 6 and 8, and pushed 8 and 9.
    let change = reader
        .header(br#"{"offset":9,"records":["e"]}"#)
        .expect("a later header");
    assert_eq!((&change.popped, &change.skipped), (&(5..8), &(8..9)));
    assert_eq!(pushed(change), [(9, json!("e"))]);
}

#[test]
fn json_window_text_that_is_broken() {
    let mut reader = Decoder::new(1 << 10, 10);
    reader
        .header(br#"{"offset":0,"records":[]}"#)
        .expect("a header");
    assert!(matches!(reader.op(b"{"), Err(Error::Json(_))));
    // What was in that frame isn't known, so this could have a wrong index.
    assert_eq!(
        reader.op(br#"{"push":1}"#).map(drop),
        Err(Error::MissingHeader)
    );
    assert_eq!(reader.range(), 0..0);
}

#[test]
fn json_window_small_groups() {
    let mut config = Config::default();
    config.max_group_bytes = 40;
    let mut writer = Encoder::new(config);
    let mut send = |entry: &str| {
        let frame = writer.push(entry).map(|it| {
            let sent = (it.is_header(), it.text().len());
            it.commit();
            sent
        });
        (frame, writer.range())
    };
    assert_eq!(send("aa"), (Ok((true, 29)), 0..1));
    // The op has no room beside the header, and a header has none for both.
    assert_eq!(send("bbbbbbbbb"), (Err(Error::TooLarge), 0..1));
    assert_eq!(send("b"), (Ok((true, 33)), 0..2));
    assert_eq!(writer.window().count(), 2);
    let entries: Vec<_> = writer.window().map(|it| it.0).collect();
    assert_eq!(entries, [0, 1]);
}

#[test]
fn json_stream_gaps() {
    let mut reader = stream::Decoder::new(100);
    assert!(matches!(reader.decode(b"[1"), Err(Error::Json(_))));
    let large = json!("a".repeat(100)).to_string();
    let refused = reader.decode(large.as_bytes()).map(|it| it.index);
    assert_eq!(refused, Err(Error::TooLarge));
    let entry = reader.decode(b"[1]").expect("an entry");
    assert_eq!((entry.index, entry.value.decode()), (2, Ok([1])));
}
