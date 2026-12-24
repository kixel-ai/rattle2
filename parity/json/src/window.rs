//! Windows and streams, by the scripts of `json/tests/steps/window.rs`.

use std::num::NonZeroUsize;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use moq_json::{stream, window};
use serde_json::{Value, json};

use crate::steps::window::{Change, Codec, Edit, run};
use crate::steps::{Port, Sent};
use crate::words::Work;
use crate::{Moq, alike, each, inputs, kind, print_scripts};

pub fn work(work: Work) {
    match work {
        Work::Record => print_scripts(200_000, |random| {
            let script = inputs::window(false, random);
            let answers = compare(&script);
            (script, answers)
        }),
        Work::Compare(count) => {
            many_frames();
            many_bytes();
            deep();
            fuzz(count);
        }
    }
}

impl Codec for Moq {
    type Writer = window::Encoder<Value>;
    type Reader = window::Decoder<Value>;

    fn writer(ops: bool, checkpoint_records: Option<NonZeroUsize>) -> Self::Writer {
        let mut config = window::Config::default().with_ops(ops);
        config.checkpoint_records = checkpoint_records;
        window::Encoder::new(config)
    }

    fn edit(writer: &mut Self::Writer, edit: Edit<'_>, lost: bool) -> Sent {
        let frame = match edit {
            Edit::Push(it) => writer.push(it).map(Some),
            Edit::Pop(count) => writer.pop(count),
            Edit::Restate => writer.snapshot().map(Some),
        };
        let Some(frame) = frame.map_err(kind)? else {
            return Ok(None);
        };
        let sent = (frame.keyframe, frame.payload.to_vec());
        if !lost {
            frame.commit();
        }
        Ok(Some(sent))
    }

    fn reset(writer: &mut Self::Writer) {
        writer.reset();
    }

    fn window(writer: &Self::Writer) -> (Range<u64>, Vec<Value>) {
        (writer.range(), writer.window())
    }

    fn reader() -> Self::Reader {
        window::Decoder::new(Default::default())
    }

    fn group(reader: &mut Self::Reader, texts: &[&[u8]]) -> Vec<Result<Change, &'static str>> {
        let mut group = reader.group();
        let mut changes = Vec::new();
        for text in texts {
            if let Err(error) = group.decode(text) {
                assert_eq!(group.next_event(), None);
                changes.push(Err(kind(error)));
                break;
            }
            let mut change = Change::default();
            while let Some(event) = group.next_event() {
                match event {
                    window::Event::Pop(it) => change.popped = it,
                    window::Event::Skip(it) => change.skipped = it,
                    window::Event::Push { index, value } => change.pushed.push((index, value)),
                    _ => panic!("another event"),
                }
            }
            changes.push(Ok(change));
        }
        changes
    }

    fn range(reader: &Self::Reader) -> Range<u64> {
        reader.range()
    }

    fn encode(entries: &[Value]) -> Vec<Result<Vec<u8>, &'static str>> {
        let mut writer = stream::Encoder::new(Default::default());
        let mut encode = |it| Ok(writer.encode(it).map_err(kind)?.to_vec());
        entries.iter().map(&mut encode).collect()
    }

    fn decode(texts: &[&[u8]]) -> Vec<Result<Value, &'static str>> {
        let mut reader = stream::Decoder::new(Default::default());
        let mut decode = |it: &&[u8]| reader.decode(it).map_err(kind);
        texts.iter().map(&mut decode).collect()
    }
}

fn compare(script: &Value) -> Vec<Value> {
    alike(script, run::<Moq>(script), run::<Port>(script))
}

/// Past the most frames of a group.
fn many_frames() {
    let step = |it| json!([if it % 3 == 2 { "pop" } else { "push" }, 1]);
    let steps: Vec<_> = (0..2100).map(step).collect();
    let answers = compare(&json!(["window", true, 8, steps, [1024, 7], []]));
    let headers: Vec<_> = (0..2100).filter(|it| answers[*it][0][0] == true).collect();
    assert_eq!(headers, [0, 1024, 2048]);
}

/// Past the most bytes of a group and of a frame.
fn many_bytes() {
    let string = |mebibytes: usize| "a".repeat(mebibytes << 20);
    let steps = json!([
        ["push", string(20)],
        ["push", string(11)],
        // A header has no room for both.
        ["push", string(2)],
        ["pop", 1],
        ["push", string(33)],
        ["push", string(20)],
        ["pop", 1],
        ["push", string(10)],
        ["restate"],
    ]);
    let answers = compare(&json!(["window", true, null, steps, [1], []]));
    let kinds = answers[..9].iter().map(|it| match &it[0] {
        Value::Array(it) => it[0].clone(),
        it => it.clone(),
    });
    let kinds: Value = kinds.collect();
    // The push of 33 MiB ended the group, although no other could have it.
    assert_eq!(
        kinds,
        json!([true, false, "large", true, "large", true, false, true, true])
    );
    let entries = [string(32), string(31), "a".repeat((32 << 20) - 2)];
    let answers = compare(&json!(["stream", entries, []]));
    assert_eq!(answers[0], "large");
    assert!(answers[1..].iter().all(Value::is_array));
}

/// As many arrays inside each other as there may be, and one more.
fn deep() {
    let nested = |depth| (0..depth).fold(json!(1), |it, _| json!([it]));
    let steps = json!([
        ["push", nested(125)],
        ["push", nested(126)],
        ["push", nested(125)]
    ]);
    let answers = compare(&json!(["window", true, null, steps, [1], []]));
    assert_eq!(answers[1][0], "json");
    assert!(answers[2][0].is_array());
    // The text of a reader has 127 with those around it.
    let texts = [126, 127].map(|depth| json!({"push": nested(depth)}).to_string());
    let header = json!({"offset": 0, "records": [nested(125)]}).to_string();
    let deeper = json!({"offset": 0, "records": [nested(126)]}).to_string();
    let groups = json!([[[header, texts[0], texts[1]]], [[deeper]]]);
    let answers = compare(&json!(["window", true, null, [], [1], groups]));
    assert_eq!(answers[2][0][2], "json");
    assert_eq!(answers[3][0], json!(["json"]));
    let answers = compare(&json!(["stream", [nested(127), nested(128)], []]));
    assert_eq!(answers[1], "json");
}

/// What a script can have, and how to see it in an answer of a window's writer.
const WORDS: [&str; 5] = [
    "[[true,",
    "[[false,",
    "[\"nothing\"",
    "[\"json\"",
    "\"reset\"",
];

fn fuzz(count: u64) {
    let seen = WORDS.map(|_| AtomicU64::new(0));
    let [streams, frames, taken, pops, skips] = [(); 5].map(|()| AtomicU64::new(0));
    let add = |to: &AtomicU64, count: usize| to.fetch_add(count as u64, Ordering::Relaxed);
    each(count, |random| {
        let script = inputs::window(false, random);
        let answers = compare(&script);
        if script[0] == "stream" {
            add(&streams, 1);
            return;
        }
        let steps = script[3].as_array().expect("steps").len();
        for answer in &answers[..steps] {
            let answer = answer.to_string();
            for (word, seen) in WORDS.iter().zip(&seen) {
                add(seen, answer.starts_with(word).into());
            }
        }
        // Those of the strangers, after the two readers.
        for group in &answers[steps + 2..] {
            for it in group[0].as_array().expect("answers") {
                add(&frames, 1);
                add(&taken, it.is_array().into());
                add(&pops, it[0].is_array().into());
                add(&skips, it[1].is_array().into());
            }
        }
    });
    let seen: Vec<_> = WORDS.iter().zip(&seen).collect();
    println!(
        "the same answers as moq-json to {count} random scripts, {streams:?} of them of streams, with steps of each kind: \
         {seen:?}"
    );
    println!(
        "of {frames:?} frames of strangers, {taken:?} are taken, {pops:?} pop and {skips:?} skip entries"
    );
}
