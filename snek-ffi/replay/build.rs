//! Has `snek-ffi` write the bindings of three proven crates, and of one written by hand.

mod refused;

use snek_ffi::Library;
use std::path::Path;
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = env::var("OUT_DIR")?;
    println!("cargo::rerun-if-env-changed=MIR2RS_PLANTED");
    let has = |feature: &str| env::var_os(format!("CARGO_FEATURE_{feature}")).is_some();
    let mut crates = vec!["boundary"];
    crates.extend(has("MOQ_WIRE").then_some("moq_wire"));
    crates.extend(has("SLAB").then_some("slab"));
    for name in crates {
        let folder = Path::new("../../rattle").join(name);
        println!(
            "cargo::rerun-if-changed={}",
            folder.join("snek.toml").display()
        );
        println!("cargo::rerun-if-changed={}", folder.join("mir").display());
        let library = match name {
            "boundary" => refused::boundary(&folder, None)?,
            _ => snek_ffi::read(&folder)?,
        };
        write(&library, &Path::new(&out).join(name))?;
    }
    println!("cargo::rerun-if-changed=lent.json");
    let library = Library {
        name: "lent".into(),
        api: serde_json::from_str(&fs::read_to_string("lent.json")?)?,
    };
    write(&library, &Path::new(&out).join("lent"))
}

fn write(library: &Library, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let files = snek_ffi::files(library)?.into_iter();
    for (path, text) in files.chain(snek_ffi::cpp::files(library)?) {
        let path = out.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
    }
    Ok(())
}
