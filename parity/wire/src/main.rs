mod codec;

fn main() {
    let count: u64 = std::env::args().nth(1).map_or(100_000, |it| it.parse().expect("a count"));
    codec::fuzz(count);
}
