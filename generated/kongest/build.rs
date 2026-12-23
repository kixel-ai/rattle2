//! Has `mir2rs` write the crate from its `mir2rs.toml`.

fn main() -> std::process::ExitCode {
    mir2rs::build()
}
