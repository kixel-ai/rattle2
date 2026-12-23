//! Prints the calls that `rattle/parity` runs on our stand-ins.

fn main() {
    for call in parity::calls() {
        println!("{call}");
    }
}
