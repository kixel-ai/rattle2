//! The same for windows and streams.
//!
//! A window's script is `["window", ops, checkpoint_records, steps, kept, strangers]`. The steps are of the writer: `"push"` and
//! `"pop"` with what they take, `"lose push"` and `"lose pop"`, whose frames are dropped, `"restate"` and `"reset"`. One reader
//! gets all frames, and another only so many of each group as `kept` says in turn. Each of the `strangers` is a list of groups
//! of texts, which a reader of its own reads. It reads each group up to the first text that is refused.
//!
//! A stream's script is `["stream", entries, texts]`, for a writer and for a reader.

use std::num::NonZeroUsize;
use std::ops::Range;

use serde_json::{Value, json};

use super::{Port, Sent, kind, own};

pub enum Edit<'a> {
    Push(&'a Value),
    Pop(u64),
    Restate,
}

pub trait Codec {
    type Writer;
    type Reader;

    fn writer(ops: bool, checkpoint_records: Option<NonZeroUsize>) -> Self::Writer;
    /// Sends an edit. The frame is dropped if it is `lost`.
    fn edit(writer: &mut Self::Writer, edit: Edit<'_>, lost: bool) -> Sent;
    fn reset(writer: &mut Self::Writer);
    /// The window's indexes, and the entries that a header would have.
    fn window(writer: &Self::Writer) -> (Range<u64>, Vec<Value>);

    fn reader() -> Self::Reader;
    /// Reads a group up to the first text that is refused.
    fn group(reader: &mut Self::Reader, texts: &[&[u8]]) -> Vec<Result<Change, &'static str>>;
    fn range(reader: &Self::Reader) -> Range<u64>;

    /// The texts of a stream's entries.
    fn encode(entries: &[Value]) -> Vec<Result<Vec<u8>, &'static str>>;
    fn decode(texts: &[&[u8]]) -> Vec<Result<Value, &'static str>>;
}

/// What a frame changes.
#[derive(Debug, Default)]
pub struct Change {
    pub popped: Range<u64>,
    pub skipped: Range<u64>,
    pub pushed: Vec<(u64, Value)>,
}

fn answer(range: &Range<u64>) -> Value {
    if range.is_empty() {
        return Value::Null;
    }
    json!([range.start, range.end])
}

/// A frame that was sent, and the window after it.
struct Frame {
    text: Vec<u8>,
    window: Range<u64>,
}

/// The entries that a reader has: `None` is one that it was told to skip.
#[derive(Default)]
struct Kept {
    front: u64,
    entries: Vec<Option<Value>>,
}

impl Kept {
    fn end(&self) -> u64 {
        self.front + self.entries.len() as u64
    }

    fn apply(&mut self, change: &Change) {
        if !change.popped.is_empty() {
            assert_eq!(change.popped.start, self.front);
            self.entries
                .drain(..(change.popped.end - self.front) as usize);
            self.front = change.popped.end;
        }
        if !change.skipped.is_empty() {
            assert_eq!(change.skipped.start, self.end());
            let count = change.skipped.end - change.skipped.start;
            self.entries.extend((0..count).map(|_| None));
        }
        for (index, value) in &change.pushed {
            assert_eq!(*index, self.end());
            self.entries.push(Some(value.clone()));
        }
    }
}

/// Reads so many frames of each group, or all, and checks that the reader then has what the writer had.
fn follow<C: Codec>(
    groups: &[Vec<Frame>],
    log: &[Value],
    mut kept: Option<impl FnMut() -> usize>,
) -> Value {
    let mut reader = C::reader();
    let mut own = Kept::default();
    let mut answers = Vec::new();
    for frames in groups {
        let count = kept.as_mut().map_or(usize::MAX, |it| it());
        let frames = &frames[..count.min(frames.len())];
        let texts: Vec<_> = frames.iter().map(|it| &it.text[..]).collect();
        let changes = C::group(&mut reader, &texts);
        assert_eq!(changes.len(), frames.len());
        for (frame, change) in frames.iter().zip(changes) {
            let change = change.expect("a reader takes what its writer sent");
            if answers.is_empty() {
                // It begins with the first window that it gets.
                own.front = frame.window.start;
            }
            own.apply(&change);
            // Entries that it skips and that are gone already aren't in the window.
            let gone = frame.window.start.saturating_sub(own.front) as usize;
            own.entries.drain(..gone.min(own.entries.len()));
            own.front = frame.window.start;
            assert_eq!(own.end(), frame.window.end);
            for (index, entry) in frame.window.clone().zip(&own.entries) {
                match entry {
                    Some(it) => assert_eq!(it.to_string(), log[index as usize].to_string()),
                    None => assert!(kept.is_some(), "a reader of all frames skips no entry"),
                }
            }
            answers.push(shown(&change));
        }
        if !frames.is_empty() {
            assert_eq!(
                Some(C::range(&reader)),
                frames.last().map(|it| it.window.clone())
            );
        }
    }
    json!(answers)
}

fn shown(it: &Change) -> Value {
    let pushed = it.pushed.iter().map(|(index, value)| json!([index, value]));
    json!([
        answer(&it.popped),
        answer(&it.skipped),
        pushed.collect::<Value>()
    ])
}

/// The first mistake of a text with several is found in another order.
fn refusal(text: &[u8], kind: &'static str) -> Value {
    if serde_json::from_slice::<Value>(text).is_err() {
        json!("json")
    } else {
        json!(kind)
    }
}

pub fn run<C: Codec>(script: &Value) -> Vec<Value> {
    if script[0] == "stream" {
        return stream::<C>(script);
    }
    let most = script[2].as_u64().map(|it| {
        NonZeroUsize::new(usize::try_from(it).expect("a count")).expect("one entry or more")
    });
    let mut writer = C::writer(script[1].as_bool().expect("a boolean"), most);
    let mut groups: Vec<Vec<Frame>> = Vec::new();
    let mut log: Vec<Value> = Vec::new();
    let mut answers = Vec::new();
    for step in script[3].as_array().expect("steps") {
        let what = step[0].as_str().expect("a name");
        let (edit, lost) = match what {
            "push" | "lose push" => (Edit::Push(&step[1]), what != "push"),
            "pop" | "lose pop" => (Edit::Pop(step[1].as_u64().expect("a count")), what != "pop"),
            "restate" => (Edit::Restate, false),
            "reset" => {
                C::reset(&mut writer);
                answers.push(json!("reset"));
                continue;
            }
            _ => panic!("no step is called {what}"),
        };
        let sent = match C::edit(&mut writer, edit, lost) {
            Ok(None) => json!("nothing"),
            Err(kind) => json!(kind),
            Ok(Some((is_header, text))) => {
                let value: Value = serde_json::from_slice(&text).expect("JSON");
                let sent = json!([is_header, text.len(), value]);
                if !lost {
                    if what == "push" {
                        // As the text has it, since a large integer is a float there.
                        let entry = serde_json::to_vec(&step[1]).expect("JSON");
                        log.push(serde_json::from_slice(&entry).expect("JSON"));
                    }
                    if is_header {
                        groups.push(Vec::new());
                    }
                    let window = C::window(&writer).0;
                    let group = groups.last_mut().expect("a header is first");
                    group.push(Frame { text, window });
                }
                sent
            }
        };
        let (range, window) = C::window(&writer);
        assert_eq!(range.end, log.len() as u64);
        assert!(window.len() as u64 <= range.end - range.start);
        for (entry, pushed) in window.iter().zip(&log[log.len() - window.len()..]) {
            assert_eq!(entry.to_string(), pushed.to_string());
        }
        answers.push(json!([sent, [range.start, range.end], window]));
    }
    answers.push(follow::<C>(&groups, &log, None::<fn() -> usize>));
    let kept = script[4].as_array().expect("counts");
    let mut kept = kept.iter().map(|it| it.as_u64().expect("a count")).cycle();
    let kept = || kept.next().expect("a count") as usize;
    answers.push(follow::<C>(&groups, &log, Some(kept)));
    for groups in script[5].as_array().expect("strangers") {
        let mut reader = C::reader();
        for group in groups.as_array().expect("groups") {
            let texts = texts(group);
            let read = C::group(&mut reader, &texts);
            let read = read.into_iter().zip(texts).map(|(it, text)| match it {
                Ok(it) => shown(&it),
                Err(kind) => refusal(text, kind),
            });
            let read: Value = read.collect();
            let range = C::range(&reader);
            answers.push(json!([read, [range.start, range.end]]));
        }
    }
    answers
}

fn texts(it: &Value) -> Vec<&[u8]> {
    let texts = it.as_array().expect("texts").iter();
    texts
        .map(|it| it.as_str().expect("a text").as_bytes())
        .collect()
}

fn stream<C: Codec>(script: &Value) -> Vec<Value> {
    let entries = script[1].as_array().expect("entries");
    let sent = C::encode(entries);
    let sent_texts: Vec<_> = sent.iter().flatten().map(|it| &it[..]).collect();
    let read = C::decode(&sent_texts);
    let taken = entries.iter().zip(&sent).filter(|it| it.1.is_ok());
    assert_eq!(read.len(), sent_texts.len());
    for (read, (entry, _)) in read.into_iter().zip(taken) {
        let entry: Value =
            serde_json::from_slice(&serde_json::to_vec(entry).expect("JSON")).expect("JSON");
        assert_eq!(
            read.expect("a reader takes what its writer sent")
                .to_string(),
            entry.to_string()
        );
    }
    let sent = sent.iter().map(|it| match it {
        Ok(it) => {
            let value: Value = serde_json::from_slice(it).expect("JSON");
            json!([it.len(), value])
        }
        Err(kind) => json!(kind),
    });
    let texts = texts(&script[2]);
    let read = C::decode(&texts);
    let read = read.into_iter().zip(texts).map(|(it, text)| match it {
        Ok(it) => json!([it]),
        Err(kind) => refusal(text, kind),
    });
    sent.chain(read).collect()
}

impl Codec for Port {
    type Writer = rattle_json::window::Encoder;
    type Reader = rattle_json::window::Decoder;

    fn writer(ops: bool, checkpoint_records: Option<NonZeroUsize>) -> Self::Writer {
        let mut config = rattle_json::window::Config::default();
        config.ops = ops;
        config.checkpoint_records = checkpoint_records;
        rattle_json::window::Encoder::new(config)
    }

    fn edit(writer: &mut Self::Writer, edit: Edit<'_>, lost: bool) -> Sent {
        let frame = match edit {
            Edit::Push(it) => writer.push(it).map(Some),
            Edit::Pop(count) => writer.pop(count),
            Edit::Restate => writer.restate().map(Some),
        };
        let Some(frame) = frame.map_err(kind)? else {
            return Ok(None);
        };
        let sent = (frame.is_header(), frame.text().to_vec());
        if !lost {
            frame.commit();
        }
        Ok(Some(sent))
    }

    fn reset(writer: &mut Self::Writer) {
        writer.reset();
    }

    fn window(writer: &Self::Writer) -> (Range<u64>, Vec<Value>) {
        let range = writer.range();
        let window: Vec<_> = writer.window().collect();
        for (at, (index, _)) in window.iter().rev().enumerate() {
            assert_eq!(*index, range.end - 1 - at as u64);
        }
        let values = window.into_iter().map(|(_, it)| own(Some(it)));
        (range, values.map(|it| it.expect("a value")).collect())
    }

    fn reader() -> Self::Reader {
        rattle_json::window::Decoder::new(1 << 26, u64::MAX)
    }

    fn group(reader: &mut Self::Reader, texts: &[&[u8]]) -> Vec<Result<Change, &'static str>> {
        let mut changes = Vec::new();
        for (index, text) in texts.iter().enumerate() {
            let read = if index == 0 {
                reader.header(text)
            } else {
                reader.op(text)
            };
            let read = read.map_err(kind).map(|it| Change {
                popped: it.popped,
                skipped: it.skipped,
                pushed: it
                    .pushed
                    .map(|(index, it)| (index, own(Some(it)).expect("a value")))
                    .collect(),
            });
            let is_refused = read.is_err();
            changes.push(read);
            if is_refused {
                // The rest of its group is refused too.
                let rest = reader.op(br#"{"pop":0}"#).map(|_| ());
                assert_eq!(rest, Err(rattle_json::Error::MissingHeader));
                break;
            }
        }
        changes
    }

    fn range(reader: &Self::Reader) -> Range<u64> {
        reader.range()
    }

    fn encode(entries: &[Value]) -> Vec<Result<Vec<u8>, &'static str>> {
        let mut writer = rattle_json::stream::Encoder::new();
        let mut encode = |it| Ok(writer.encode(it).map_err(kind)?.to_vec());
        entries.iter().map(&mut encode).collect()
    }

    fn decode(texts: &[&[u8]]) -> Vec<Result<Value, &'static str>> {
        let mut reader = rattle_json::stream::Decoder::new(1 << 26);
        let read = texts.iter().enumerate().map(|(index, text)| {
            let it = reader.decode(text).map_err(kind)?;
            assert_eq!(it.index, index as u64);
            Ok(own(Some(it.value)).expect("a value"))
        });
        read.collect()
    }
}
