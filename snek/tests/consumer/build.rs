//! Has `snek` write the Rust of this crate's proven MIR, unless the package has it already, as each published one does. Then this
//! only checks that it is of the same MIR, `snek.toml` and translator.

use std::{env, fs, io::ErrorKind, path::Path, process::Command};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(rattle_packaged)");
    println!("cargo::rerun-if-changed=snek.toml");
    println!("cargo::rerun-if-changed=mir/rpkg.sha256");
    let here = env::var("CARGO_MANIFEST_DIR").unwrap();
    let here = Path::new(&here);
    let name = here.file_name().unwrap().to_str().unwrap();
    if here.join("src/generated/lib.rs").exists() {
        println!("cargo::rerun-if-changed=src/generated");
        println!("cargo::rustc-cfg=rattle_packaged");
        if let Err(why) = check(here) {
            panic!(
                "src/generated is stale: {why}. Run `snek rs materialize {name}` or delete src/generated"
            );
        }
        return;
    }
    // Another `snek` may write other Rust.
    let folders = env::var_os("PATH").unwrap_or_default();
    let mut found = env::split_paths(&folders).map(|it| it.join("snek"));
    if let Some(snek) = found.find(|it| it.is_file()) {
        println!("cargo::rerun-if-changed={}", snek.display());
    }
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("generated");
    let mut snek = Command::new("snek");
    snek.args(["rs", "emit", name, "--out"]).arg(out);
    if matches!(env::var("OPT_LEVEL").unwrap().as_str(), "s" | "z") {
        snek.arg("--size");
    }
    match snek.status() {
        Ok(status) if status.success() => {}
        Ok(status) => panic!(
            "`snek rs emit` failed with {status}: if this host lacks the MIR, run `snek fetch {name}`"
        ),
        Err(error) => panic!(
            "can't run `snek`, which a Git checkout needs and the crate on crates.io doesn't: {error}. Install it from https://github.com/kixel-ai/rattle2"
        ),
    }
}

/// That `src/generated` is of what is beside it, and of the `snek` on `PATH` if there is one.
fn check(here: &Path) -> Result<(), String> {
    let read = |path: &str| {
        fs::read_to_string(here.join(path)).map_err(|error| format!("can't read {path}: {error}"))
    };
    let root = read("src/generated/lib.rs")?;
    let header = |key: &str| {
        let mut lines = root.lines().take_while(|it| it.starts_with("// "));
        lines
            .find_map(|it| {
                it.strip_prefix("// ")?
                    .strip_prefix(key)?
                    .strip_prefix(": ")
            })
            .ok_or_else(|| format!("its lib.rs has no {key}"))
    };
    let hashes = read("mir/rpkg.sha256")?;
    let mir = hashes.lines().find_map(|it| it.strip_suffix("  rpkg.json"));
    let mir = mir.ok_or("mir/rpkg.sha256 has no hash of rpkg.json")?;
    if header("snek-rpkg-sha256")? != mir {
        return Err("mir/rpkg.sha256 has the hash of another MIR".into());
    }
    if read("snek.toml")? != read("src/generated/snek.toml")? {
        return Err("snek.toml has changed since".into());
    }
    let translator = header("snek-translator-sha256")?;
    // Cargo adds this file to each package. Whoever builds that can't write the Rust again, and may have any `snek`.
    if here.join("Cargo.toml.orig").exists() {
        return Ok(());
    }
    println!("cargo::rerun-if-env-changed=PATH");
    let done = match Command::new("snek")
        .args(["rs", "translator-digest"])
        .output()
    {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("can't run the `snek` on PATH: {error}")),
        Ok(it) => it,
    };
    let said = String::from_utf8_lossy(&done.stdout);
    let mut lines = said.lines();
    let (Some(digest), Some(path), true) = (lines.next(), lines.next(), done.status.success())
    else {
        let error = String::from_utf8_lossy(&done.stderr);
        return Err(format!(
            "the `snek` on PATH doesn't say which translator it has: {} {error}",
            done.status
        ));
    };
    println!("cargo::rerun-if-changed={path}");
    if digest != translator {
        return Err(format!("{path} has another translator"));
    }
    Ok(())
}
