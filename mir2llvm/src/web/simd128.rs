//! Whether `llc` gets `simd128` right. LLVM 23 doesn't: where the amounts of an `lshr` of lanes of 8 or 16 bits vary and it knows the
//! lanes as scalars, it extends each with its sign, so `0x80 >> 1` is `0xc0` (<https://github.com/kixel-ai/snek/issues/873>). `opt` can
//! make such a shift of any code, so nothing in the MIR tells who is safe, and only the tool itself is asked.
//!
//! This is a test for one bug, and proves nothing of the rest of `llc`.

use crate::tools::{self, run_within, save};
use rattle_ir::types::Result;
use std::collections::HashMap;
use std::env::consts::EXE_SUFFIX;
use std::ffi::OsStr;
use std::fmt::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(60);

/// Each vector that LLVM 23 gets wrong, by its lanes and their bits. All have to be right, so a fix of one size doesn't pass.
const VECTORS: [(u32, u32); 5] = [(4, 8), (8, 8), (16, 8), (4, 16), (8, 16)];

/// That `llc` has the bug.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Simd128Bug {
    /// The first level at which it does, of `-O3` and then `-O0`.
    pub level: u32,
    why: String,
}

impl fmt::Display for Simd128Bug {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.why)
    }
}

/// An `llc` by its file, without links, and what it says of its version.
type Key = (PathBuf, String);
static ASKED: LazyLock<Mutex<HashMap<Key, Option<Simd128Bug>>>> = LazyLock::new(Mutex::default);

/// Why no module with `simd128` may go through this process's `llc`, if it has that bug. An error says that `llc` couldn't be asked, and
/// then none may either. Each `llc` is asked once, in this folder, which has to exist.
///
/// [`Built::new`](super::Built::new) refuses by this itself. Ask before you run `llc` on such a module in any other way.
pub fn simd128_bug(work: &Path) -> Result<Option<Simd128Bug>> {
    let llc = || tools::command("llc");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let file = resolve(Path::new(llc().get_program()), &path).map_err(unknown)?;
    let version = version(&llc)?;
    // Others wait for the first one's answer.
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (file, version);
    if let Some(it) = asked.get(&key) {
        return Ok(it.clone());
    }
    let found = ask(&llc, &key.1, work)?;
    asked.insert(key, found.clone());
    Ok(found)
}

/// The file that runs for this name or path, as the system looks a name up.
pub(super) fn resolve(program: &Path, path: &OsStr) -> Result<PathBuf> {
    let name = format!("{}{EXE_SUFFIX}", program.display());
    let found = match program.is_absolute() {
        true => Some(program.to_owned()),
        false => std::env::split_paths(path)
            .map(|it| it.join(&name))
            .find(|it| runs(it)),
    };
    let found = found.ok_or_else(|| format!("{name} is missing"))?;
    found
        .canonicalize()
        .map_err(|it| format!("{}: {it}", found.display()))
}

#[cfg(unix)]
fn runs(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    file.metadata()
        .is_ok_and(|it| it.is_file() && it.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn runs(file: &Path) -> bool {
    file.is_file()
}

fn unknown(why: String) -> String {
    format!("can't tell whether `llc` gets `simd128` right for wasm32: {why}")
}

pub(super) fn version(llc: &dyn Fn() -> Command) -> Result<String> {
    run_within(llc().arg("--version"), LIMIT).map_err(unknown)
}

/// The same for the `llc` that this starts, each time.
pub(super) fn ask(
    llc: &dyn Fn() -> Command,
    version: &str,
    work: &Path,
) -> Result<Option<Simd128Bug>> {
    let probe = tempfile::tempdir_in(work).map_err(|error| unknown(error.to_string()))?;
    let module = save(probe.path().join("simd128.ll"), &module()).map_err(unknown)?;
    for level in [3, 0] {
        let mut asks = llc();
        asks.arg(format!("-O{level}"));
        asks.args(["-mattr=+simd128", "-filetype=asm"]);
        asks.arg(&module).args(["-o", "-"]);
        let wrong = run_within(&mut asks, LIMIT).and_then(|it| wrong(&it));
        let wrong = wrong.map_err(unknown)?;
        if wrong.is_empty() {
            continue;
        }
        let version = version.lines().find(|it| it.contains("version"));
        let why = format!(
            "`simd128` is refused for wasm32: `llc` of {} at -O{level} miscompiles `lshr` of {} with it. Build without `simd128`, or \
             with an LLVM that has this fixed: https://github.com/kixel-ai/snek/issues/873",
            version.unwrap_or("an unknown version").trim(),
            wrong.join(", "),
        );
        return Ok(Some(Simd128Bug { level, why }));
    }
    Ok(None)
}

/// A function for each of [`VECTORS`], which shifts the least number of each lane to the right by what it gets.
fn module() -> String {
    let mut text = String::from("target triple = \"wasm32-unknown-unknown\"\n");
    for (lanes, bits) in VECTORS {
        let (ty, least) = (format!("<{lanes} x i{bits}>"), -1i32 << (bits - 1));
        let _ = write!(
            text,
            "define void @{}({ty} %by, ptr %out) {{\n  %amount = and {ty} %by, splat (i{bits} {})\n  \
             %r = lshr {ty} splat (i{bits} {least}), %amount\n  store {ty} %r, ptr %out\n  ret void\n}}\n",
            name(lanes, bits),
            bits - 1,
        );
    }
    text
}

fn name(lanes: u32, bits: u32) -> String {
    format!("shift_{lanes}_{bits}")
}

/// The vectors that this assembly of [`module`] shifts wrongly: where a function has a number that was extended with its sign, and
/// `i32.shr_u`, which would take the wrong bits in. It doesn't follow the number from the one to the other, as `-O0` has it go
/// through locals. LLVM folds a mask of it into another number at either level, so a right function has no such number.
///
/// An error says that a function isn't there as a whole, and then nothing is known of it.
pub(super) fn wrong(assembly: &str) -> Result<Vec<String>> {
    let mut all = Vec::new();
    for (lanes, bits) in VECTORS {
        let (name, ty) = (name(lanes, bits), format!("<{lanes} x i{bits}>"));
        let words = |it| str::split_whitespace(it).collect::<Vec<_>>();
        let start = format!("{name}:");
        let body: Vec<Vec<&str>> = assembly
            .lines()
            .map(words)
            .skip_while(|it| it.first() != Some(&&*start))
            .take_while(|it| it.first() != Some(&"end_function"))
            .collect();
        let has = |op: &str| {
            body.iter()
                .any(|it| it.first().is_some_and(|it| it.starts_with(op)))
        };
        if !has("v128.store") {
            return Err(format!("its assembly stores no {ty} in `{name}`"));
        }
        let is_extended = body
            .iter()
            .any(|it| matches!(it[..], ["i32.const", number, ..] if number.starts_with('-')));
        if is_extended && has("i32.shr_u") {
            all.push(format!("`{ty}`"));
        }
    }
    Ok(all)
}
