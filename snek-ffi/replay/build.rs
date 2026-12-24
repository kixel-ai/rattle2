//! Has `snek-ffi` write the bindings of three crates.

use std::path::Path;
use std::{env, fs};

const CRATES: [&str; 3] = ["boundary", "moq_wire", "slab"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = env::var("OUT_DIR")?;
    println!("cargo::rerun-if-env-changed=MIR2RS_PLANTED");
    for name in CRATES {
        let folder = Path::new("../../rattle").join(name);
        println!(
            "cargo::rerun-if-changed={}",
            folder.join("snek.toml").display()
        );
        println!("cargo::rerun-if-changed={}", folder.join("mir").display());
        for (path, text) in snek_ffi::files(&snek_ffi::read(&folder)?)? {
            let path = Path::new(&out).join(name).join(path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, text)?;
        }
    }
    Ok(())
}
