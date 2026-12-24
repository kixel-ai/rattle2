mod inputs;
#[path = "../../../json/tests/steps/mod.rs"]
mod steps;
mod window;
#[path = "../../words.rs"]
mod words;

use std::sync::atomic::{AtomicU64, Ordering};

use moq_json::snapshot;
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use serde_json::{Value, json};
use steps::{Codec, Port, Sent, hash, run};
use words::Work;

/// Compares that many random scripts, or records scripts and a hash of what moq-json answers, for the tests that can't download
/// it. With `scripts COUNT`, writes that many random scripts with the port's answers, for `compare.ts`.
fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if let [mode, count] = &arguments[..]
        && mode == "scripts"
    {
        return write_scripts(count.parse().expect("COUNT"));
    }
    let (name, work) = words::asked();
    if name == "moq_json_window" {
        return window::work(work);
    }
    match work {
        Work::Record => record(),
        Work::Compare(count) => {
            many_frames();
            zeros();
            fuzz(count);
        }
    }
}

fn write_scripts(count: u64) {
    for seed in 0..count {
        // Every other one has the numbers that JavaScript doesn't.
        let script = inputs::script(seed % 2 == 0, &mut Pcg64Mcg::seed_from_u64(seed));
        println!("{}", json!([script, run::<Port>(&script)]));
        let script = inputs::window(seed % 2 == 0, &mut Pcg64Mcg::seed_from_u64(seed));
        println!("{}", json!([script, steps::window::run::<Port>(&script)]));
    }
}

struct Moq {
    encoder: snapshot::Encoder<Value>,
    decoder: snapshot::Decoder<Value>,
}

fn kind(error: moq_json::Error) -> &'static str {
    match error {
        moq_json::Error::Json(_) => "json",
        moq_json::Error::DuplicateKey => "duplicate",
        moq_json::Error::MissingSnapshot => "missing",
        moq_json::Error::Net(moq_net::Error::Stream(moq_net::StreamError::FrameTooLarge)) => {
            "large"
        }
        _ => "another",
    }
}

impl Codec for Moq {
    fn new(max_group_bytes: u64, deltas: bool) -> Self {
        let config = snapshot::Config::default()
            .with_deltas(deltas)
            .with_max_group_bytes(max_group_bytes);
        Self {
            encoder: snapshot::Encoder::new(config),
            decoder: snapshot::Decoder::new(Default::default()),
        }
    }

    fn write(&mut self, value: Option<&Value>, lost: bool) -> Sent {
        let frame = match value {
            Some(value) => self.encoder.update(value),
            None => self.encoder.snapshot(),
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

    fn reset(&mut self) {
        self.encoder.reset();
    }

    fn written(&self) -> Option<Value> {
        self.encoder.value().cloned()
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
        self.decoder.value().cloned()
    }
}

fn compare(script: &Value) -> Vec<Value> {
    alike(script, run::<Moq>(script), run::<Port>(script))
}

/// The answers, if both have the same.
fn alike(script: &Value, moq: Vec<Value>, port: Vec<Value>) -> Vec<Value> {
    assert_eq!(moq.len(), port.len());
    // As text, since `Value` has 0.0 and -0.0 equal.
    for (index, (moq, port)) in moq.iter().zip(&port).enumerate() {
        assert_eq!(
            moq.to_string(),
            port.to_string(),
            "moq's answer to step {index}, and ours: {script}"
        );
    }
    moq
}

/// What the scripts have the port's reader merge, against the crate `json-patch`.
fn merges(script: &Value, answers: &[Value]) -> u64 {
    let mut count = 0;
    let steps = script[2].as_array().expect("steps");
    for (index, (step, answer)) in steps.iter().zip(answers).enumerate() {
        if step[0] == "delta" && answer[0] == "read" {
            let mut value = answers[index - 1][2].clone();
            json_patch::merge(
                &mut value,
                &serde_json::from_str(step[1].as_str().expect("text")).expect("JSON"),
            );
            assert_eq!(
                value.to_string(),
                answer[2].to_string(),
                "json-patch's merge, and ours: {script}"
            );
            count += 1;
        }
    }
    count
}

/// Past the most frames of a group.
fn many_frames() {
    let steps: Vec<_> = (0..600)
        .map(|it| json!(["write", {"n": it, "same": "a"}]))
        .collect();
    let answers = compare(&json!([u32::MAX, true, steps]));
    let snapshots: Vec<_> = (0..600).filter(|it| answers[*it][0][0] == true).collect();
    assert_eq!(snapshots, [0, 256, 512]);
}

/// moq-json has 0.0 and -0.0 equal, so its reader may keep the other one. We send the change.
fn zeros() {
    let script = json!([u32::MAX, true, [["write", {"a": -0.0}], ["write", {"a": 0.0}], ["write", -0.0], ["write", 0.0]]]);
    let answers = |of: Vec<Value>| of.iter().map(|it| it[0].to_string()).collect::<Vec<_>>();
    println!("moq: {:?}", answers(run::<Moq>(&script)));
    println!("port: {:?}", answers(run::<Port>(&script)));
}

const THREADS: u64 = 8;

/// What a script can have, and how to see it in an answer.
const WORDS: [&str; 9] = [
    "[[true,",
    "[[false,",
    "[\"nothing\"",
    "[\"large\"",
    "[\"json\"",
    "[\"duplicate\"",
    "[\"missing\"",
    "[\"read\"",
    "[\"reset\"",
];

/// Runs `one` for each seed, on some threads.
fn each(count: u64, one: impl Fn(&mut Pcg64Mcg) + Sync) {
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let one = &one;
            scope.spawn(move || {
                for seed in (thread..count).step_by(THREADS as usize) {
                    one(&mut Pcg64Mcg::seed_from_u64(seed));
                }
            });
        }
    });
}

fn fuzz(count: u64) {
    let seen = WORDS.map(|_| AtomicU64::new(0));
    let merged = AtomicU64::new(0);
    each(count, |random| {
        let script = inputs::script(false, random);
        let answers = compare(&script);
        merged.fetch_add(merges(&script, &answers), Ordering::Relaxed);
        for answer in answers {
            let answer = answer.to_string();
            for (word, seen) in WORDS.iter().zip(&seen) {
                seen.fetch_add(answer.starts_with(word).into(), Ordering::Relaxed);
            }
        }
    });
    let seen: Vec<_> = WORDS.iter().zip(&seen).collect();
    println!(
        "the same answers as moq-json to {count} random scripts, with steps of each kind: {seen:?}"
    );
    println!("and the same as json-patch for {merged:?} patches");
}

fn record() {
    print_scripts(200_000, |random| {
        let script = inputs::script(false, random);
        let answers = compare(&script);
        (script, answers)
    });
}

/// Prints random scripts of about this many bytes, each after the hash of its answers.
fn print_scripts(most: usize, one: impl Fn(&mut Pcg64Mcg) -> (Value, Vec<Value>)) {
    let mut size = 0;
    for seed in 1 << 32.. {
        let (script, answers) = one(&mut Pcg64Mcg::seed_from_u64(seed));
        let text = script.to_string();
        if text.len() < 600 {
            println!("{} {text}", hash(&answers));
            size += text.len();
        }
        if size > most {
            break;
        }
    }
}
