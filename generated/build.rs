//! Has `mir2rs` write the crate from the `snek.toml` whose program it is.

fn main() -> std::process::ExitCode {
    mir2rs::build()
}
