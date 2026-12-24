//! Runs a script of what a writer and its reader do, for moq-json and `rattle-json` to answer alike.
//!
//! A script is an array: the most bytes of a group, whether there are deltas, and steps. Each of those is an array too, whose
//! first element says what it does:
//!
//! - `"write"` has the writer send a value, and its reader read the frame.
//! - `"lose"` does the same, but the frame is dropped.
//! - `"restate"` sends the last value again.
//! - `"reset"` ends the writer's group.
//! - `"snapshot"` and `"delta"` have another reader read a text, which a stranger may have sent.

pub mod window;

use serde_json::{Value, json};

/// A frame, which is a snapshot or not, with its text. An error is a word for its kind.
pub type Sent = Result<Option<(bool, Vec<u8>)>, &'static str>;

pub trait Codec {
    fn new(max_group_bytes: u64, deltas: bool) -> Self;

    /// Sends a value, or the last one again. The frame is dropped if it is `lost`.
    fn write(&mut self, value: Option<&Value>, lost: bool) -> Sent;
    fn reset(&mut self);
    /// The last value that was sent.
    fn written(&self) -> Option<Value>;

    fn read(&mut self, is_snapshot: bool, text: &[u8]) -> Result<(), &'static str>;
    /// The reader's value.
    fn value(&self) -> Option<Value>;
}

/// What the codec answers to each step, with the writer's value and that of the other reader.
pub fn run<C: Codec>(script: &Value) -> Vec<Value> {
    let new = || {
        C::new(
            script[0].as_u64().expect("a size"),
            script[1].as_bool().expect("a boolean"),
        )
    };
    let (mut codec, mut other) = (new(), new());
    let steps = script[2].as_array().expect("steps");
    steps
        .iter()
        .map(|step| {
            let what = step[0].as_str().expect("a name");
            let answer = match what {
                "write" | "lose" | "restate" => {
                    let value = (what != "restate").then_some(&step[1]);
                    let lost = what == "lose";
                    match codec.write(value, lost) {
                        Ok(None) => json!("nothing"),
                        Err(kind) => json!(kind),
                        Ok(Some((is_snapshot, text))) => {
                            if !lost {
                                let read = codec.read(is_snapshot, &text);
                                read.expect("a reader takes what its writer sent");
                                assert_eq!(codec.value(), codec.written());
                            }
                            let value: Value = serde_json::from_slice(&text).expect("JSON");
                            json!([is_snapshot, text.len(), value])
                        }
                    }
                }
                "reset" => {
                    codec.reset();
                    json!("reset")
                }
                "snapshot" | "delta" => {
                    let text = step[1].as_str().expect("text");
                    match other.read(what == "snapshot", text.as_bytes()) {
                        Ok(()) => json!("read"),
                        // They find the first mistake of a text with several in another order.
                        Err(_) if serde_json::from_str::<Value>(text).is_err() => json!("json"),
                        Err(kind) => json!(kind),
                    }
                }
                _ => panic!("no step is called {what}"),
            };
            json!([answer, codec.written(), other.value()])
        })
        .collect()
}

/// A number for the answers.
pub fn hash(answers: &[Value]) -> u64 {
    let text = answers.iter().map(Value::to_string);
    text.flat_map(String::into_bytes).fold(1, |hash: u64, it| {
        hash.wrapping_mul(31).wrapping_add(it.into())
    })
}

/// The port.
pub struct Port {
    encoder: rattle_json::Encoder,
    decoder: rattle_json::Decoder,
}

fn kind(error: rattle_json::Error) -> &'static str {
    match error {
        rattle_json::Error::Json(_)
        | rattle_json::Error::TooDeep
        | rattle_json::Error::NotAFrame
        | rattle_json::Error::TooFar
        | rattle_json::Error::Backwards
        | rattle_json::Error::TooFew => "json",
        rattle_json::Error::DuplicateKey => "duplicate",
        rattle_json::Error::TooLarge => "large",
        rattle_json::Error::MissingSnapshot => "missing",
        _ => "another",
    }
}

fn own(value: Option<rattle_json::Value<'_>>) -> Option<Value> {
    value.map(|it| {
        let decoded: Value = it.decode().expect("a value of any type");
        assert_eq!(decoded, serde_json::to_value(it).expect("a value"));
        decoded
    })
}

impl Codec for Port {
    fn new(max_group_bytes: u64, deltas: bool) -> Self {
        let mut config = rattle_json::Config::default();
        config.max_group_bytes = max_group_bytes;
        config.deltas = deltas;
        Self {
            encoder: rattle_json::Encoder::new(config),
            decoder: rattle_json::Decoder::new(1 << 26),
        }
    }

    fn write(&mut self, value: Option<&Value>, lost: bool) -> Sent {
        let frame = match value {
            Some(value) => self.encoder.update(value),
            None => self.encoder.restate(),
        };
        let Some(frame) = frame.map_err(kind)? else {
            return Ok(None);
        };
        let sent = (frame.is_snapshot(), frame.text().to_vec());
        if !lost {
            frame.commit();
        }
        Ok(Some(sent))
    }

    fn reset(&mut self) {
        self.encoder.reset();
    }

    fn written(&self) -> Option<Value> {
        own(self.encoder.value())
    }

    fn read(&mut self, is_snapshot: bool, text: &[u8]) -> Result<(), &'static str> {
        let read = if is_snapshot {
            self.decoder.snapshot(text)
        } else {
            self.decoder.delta(text)
        };
        read.map_err(kind)
    }

    fn value(&self) -> Option<Value> {
        own(self.decoder.value())
    }
}
