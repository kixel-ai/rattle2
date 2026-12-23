mod codec;
mod flate;
mod record;
mod scripts;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

/// `wire` or `model`, and then a number to compare that many random inputs. Or `record`, to print inputs and what the real
/// crates answer, for the tests that can't download them.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let number = |it: &str| -> u64 { it.parse().expect("a count, or `record`") };
    match arguments[..] {
        ["wire", "record"] => record::wire(),
        ["model", "record"] => {
            record::scripts(scripts::MODEL, 60, &mut Pcg64Mcg::seed_from_u64(10));
        }
        ["wire", count] => {
            scripts::fuzz(scripts::WIRE, number(count));
            scripts::fuzz_announces(number(count) / 8);
            codec::fuzz(number(count));
        }
        ["model", count] => {
            scripts::fuzz(scripts::MODEL, number(count));
            flate::fuzz(number(count) / 32);
        }
        _ => panic!("`wire` or `model`, and a count or `record`"),
    }
}
