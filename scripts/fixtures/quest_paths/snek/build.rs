#[path = "build/translator.rs"]
mod translator;

const BUNDLED: &[&str] = &[
    "rattle/history",
    // Only a file.
    "rattle/steps.py",
];

fn main() {
    println!("{BUNDLED:?} {:?}", translator::TRANSLATOR_CRATES);
}
