//! What the translated parser costs, beside `kodecs-h264`, for `just rs-bench kodecs_h264`.

use std::fmt;
use std::hint::black_box;
use swole::bench;

const MAX_BYTES: usize = 1 << 24;

#[derive(Clone, Copy)]
enum By {
    Kodecs,
    Port,
}

#[derive(Clone, Copy)]
struct Case {
    /// The stream, of kodecs' tests.
    name: &'static str,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = match self.by {
            By::Kodecs => "kodecs",
            By::Port => "port",
        };
        write!(f, "{}/{by}", self.name)
    }
}

/// One with much data for each slice, one with many small slices, one with fields, and one with scaling lists and an HRD.
fn cases() -> Vec<Case> {
    [
        "closed_gop_64x64_40f",
        "main_poc0_64x64_pattern_5f",
        "high422_interlaced_64x64_6f",
        "kyrion_1080i_headers",
    ]
    .into_iter()
    .flat_map(|name| [By::Kodecs, By::Port].map(|by| Case { name, by }))
    .collect()
}

fn stream(case: Case) -> (By, Vec<u8>) {
    let path = format!(
        "../../.tmp/kodecs-syntax/kodecs-h264/tests/data/{}.h264",
        case.name
    );
    let bytes = std::fs::read(path).expect("`fetch.sh` downloads them");
    let units = [By::Kodecs, By::Port].map(|by| parse(by, &bytes));
    assert!(units[0] == units[1] && units[0] > 2);
    (case.by, bytes)
}

/// Every unit of the stream, by the parser that both have.
fn parse(by: By, mut bytes: &[u8]) -> usize {
    let mut units = 0;
    match by {
        By::Kodecs => {
            let mut parser = kodecs::Parser::new(MAX_BYTES);
            while let Some(unit) = parser.next(&mut bytes).expect("a valid stream") {
                black_box(&unit);
                units += 1;
            }
        }
        By::Port => {
            let mut parser = kodecs_h264::Parser::new(MAX_BYTES);
            while let (Ok(Some(unit)), rest) = parser.next(bytes) {
                black_box(&unit);
                units += 1;
                bytes = rest;
            }
        }
    }
    units
}

#[bench(args = cases(), setup = stream)]
fn units((by, bytes): &(By, Vec<u8>)) -> usize {
    parse(*by, black_box(bytes))
}

fn main() {
    swole::main();
}
