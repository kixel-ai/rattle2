//! moq-net's own codecs and state, with what `wire-port` does.

use moq_net::fuzz::{Announced, decode_announces, record};
use moq_net::open;

fn main() {
    parity_size::answer(|first, rest| {
        match first {
            0 => drop(record("lite", rest)),
            1 => drop(record("ietf", rest)),
            2 => return Some(open::clock::run(rest)),
            3 => return Some(open::ledger::run(rest)),
            4 => return Some(open::paths::run(rest)),
            5 => return Some(open::times::run(rest)),
            6 => return Some(open::codes::run(rest)),
            7 => return Some(open::objects::run(rest)),
            8 => return Some(open::options::run(rest)),
            9 => return Some(open::ranges::run(rest)),
            10 => return Some(open::requests::run(rest)),
            11 => return Some(open::adverts::run(rest)),
            12 => return Some(open::sessions::run(rest)),
            _ => {
                let ends = |it: &Announced| matches!(it, Announced::End(_)).into();
                return Some(decode_announces(rest, true).iter().map(ends).collect());
            }
        }
        None
    });
}
