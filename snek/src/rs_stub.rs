use crate::store::Limits;
use anyhow::{Result, bail};
use std::path::Path;

pub fn tidy(_limits: Limits) -> Result<()> {
    Ok(())
}
pub fn cached_files(
    _folder: &Path,
    _program: &str,
    _is_for_size: bool,
) -> Result<Vec<(String, String)>> {
    bail!("Rust translation support requires the `rs` feature")
}
pub mod cache {
    use super::*;
    pub struct Cache;
    impl Cache {
        pub fn new(_folder: &Path) -> Result<Self> {
            bail!("Rust translation support requires the `rs` feature")
        }
        pub fn collect(
            self,
            _limits: Limits,
            _now: std::time::SystemTime,
            _dry_run: bool,
        ) -> Result<Collected> {
            bail!("Rust translation support requires the `rs` feature")
        }
    }
    pub struct Collected {
        pub files: u64,
        pub freed: u64,
        pub left: u64,
    }
}
