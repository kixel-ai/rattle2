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
pub(super) const VECTORS: [(u32, u32); 5] = [(4, 8), (8, 8), (16, 8), (4, 16), (8, 16)];

/// Each LHS shape probed for every vector in [`VECTORS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Constant splat LHS (`splat (i8 -128)` / `splat (i16 -32768)`).
    Const,
    /// Variable scalar LHS truncated from `i32` and splatted to every lane.
    Scalar,
    /// Variable vector LHS (`<lanes x i{bits}> %lhs`).
    Vector,
}

impl Kind {
    pub(super) const ALL: [Self; 3] = [Self::Const, Self::Scalar, Self::Vector];

    pub(super) fn name(self, lanes: u32, bits: u32) -> String {
        match self {
            Self::Const => format!("shift_{lanes}_{bits}"),
            Self::Scalar => format!("shift_var_{lanes}_{bits}"),
            Self::Vector => format!("shift_vec_{lanes}_{bits}"),
        }
    }

    pub(super) fn label(self, lanes: u32, bits: u32) -> String {
        let ty = format!("<{lanes} x i{bits}>");
        match self {
            Self::Const => format!("`{ty}` (const)"),
            Self::Scalar => format!("`{ty}` (scalar var)"),
            Self::Vector => format!("`{ty}` (vector var)"),
        }
    }

    fn signature(self) -> &'static str {
        match self {
            Self::Const => "(v128, i32) -> ()",
            Self::Scalar => "(i32, v128, i32) -> ()",
            Self::Vector => "(v128, v128, i32) -> ()",
        }
    }
}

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

/// Functions for each of [`VECTORS`] across constant splat, variable scalar splat, and variable vector LHS.
pub(super) fn module() -> String {
    let mut text = String::from("target triple = \"wasm32-unknown-unknown\"\n");
    for (lanes, bits) in VECTORS {
        let (ty, least, mask) = (
            format!("<{lanes} x i{bits}>"),
            -1i32 << (bits - 1),
            bits - 1,
        );
        let _ = write!(
            text,
            "define void @{}({ty} %by, ptr %out) {{\n  %amount = and {ty} %by, splat (i{bits} {mask})\n  \
             %r = lshr {ty} splat (i{bits} {least}), %amount\n  store {ty} %r, ptr %out\n  ret void\n}}\n",
            Kind::Const.name(lanes, bits),
        );
        let _ = write!(
            text,
            "define void @{}(i32 %x, {ty} %by, ptr %out) {{\n  %t = trunc i32 %x to i{bits}\n  \
             %ins = insertelement {ty} poison, i{bits} %t, i32 0\n  \
             %lhs = shufflevector {ty} %ins, {ty} poison, <{lanes} x i32> zeroinitializer\n  \
             %amount = and {ty} %by, splat (i{bits} {mask})\n  \
             %r = lshr {ty} %lhs, %amount\n  store {ty} %r, ptr %out\n  ret void\n}}\n",
            Kind::Scalar.name(lanes, bits),
        );
        let _ = write!(
            text,
            "define void @{}({ty} %lhs, {ty} %by, ptr %out) {{\n  %amount = and {ty} %by, splat (i{bits} {mask})\n  \
             %r = lshr {ty} %lhs, %amount\n  store {ty} %r, ptr %out\n  ret void\n}}\n",
            Kind::Vector.name(lanes, bits),
        );
    }
    text
}

/// The probe functions in this assembly of [`module`] that shift wrongly: abstract-interprets the straight-line
/// wasm stack and locals by the bits that may be set in each `i32` (handling both `-O3` and `-O0` local traffic),
/// and flags any `i32.shr_u` whose LHS can have bits set above its narrow lane width (negative `i32.const`,
/// unmasked `i32` parameter, `extract_lane_s` without a mask, or `i32.extend*_s`).
///
/// An error says that a function is missing, truncated, lacks the expected vector store, or uses an unrecognized
/// instruction sequence; the caller fails closed and refuses `simd128`.
pub(super) fn wrong(assembly: &str) -> Result<Vec<String>> {
    let mut all = Vec::new();
    let mut first_error = None;
    for (lanes, bits) in VECTORS {
        for kind in Kind::ALL {
            match check_body(assembly, kind, lanes, bits) {
                Ok(true) => {}
                Ok(false) => all.push(kind.label(lanes, bits)),
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
            }
        }
    }
    if !all.is_empty() {
        return Ok(all);
    }
    if let Some(error) = first_error {
        return Err(error);
    }
    Ok(all)
}

pub(super) fn check_body(assembly: &str, kind: Kind, lanes: u32, bits: u32) -> Result<bool> {
    #[derive(Clone, Copy)]
    enum Value {
        Word(u32),
        Vector,
    }
    use Value::{Vector, Word};

    let name = kind.name(lanes, bits);
    let ty = format!("<{lanes} x i{bits}>");
    let label = format!("{name}:");
    let mut lines = assembly
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty());
    lines
        .find(|line| *line == label)
        .ok_or_else(|| format!("its assembly stores no {ty} in `{name}`"))?;

    let functype = lines
        .next()
        .ok_or_else(|| format!("its assembly truncated `{name}`"))?;
    let mut sig = functype.split_whitespace();
    let expected_sig = kind.signature();
    if sig.next() != Some(".functype")
        || sig.next() != Some(name.as_str())
        || sig.collect::<Vec<_>>().join(" ") != expected_sig
    {
        return Err(format!(
            "its assembly has an unexpected signature in `{name}`: `{functype}`"
        ));
    }

    let mut locals = match kind {
        Kind::Const => vec![Vector, Word(u32::MAX)],
        Kind::Scalar => vec![Word(u32::MAX), Vector, Word(u32::MAX)],
        Kind::Vector => vec![Vector, Vector, Word(u32::MAX)],
    };
    let mut stack = Vec::new();
    let mask = (1u32 << bits) - 1;
    let legal_lanes = 128 / bits;
    let lane = match bits {
        8 => "i8x16.",
        16 => "i16x8.",
        _ => unreachable!(),
    };
    let store = match (lanes, bits) {
        (4, 8) => "v128.store32_lane",
        (8, 8) | (4, 16) => "v128.store64_lane",
        (16, 8) | (8, 16) => "v128.store",
        _ => unreachable!(),
    };

    let mut shifts = 0u32;
    let mut bad_shift = false;
    let mut extracted = false;
    let mut stored = false;
    let mut returned = false;
    let mut body_started = false;
    let unexpected = |detail: &str| format!("its assembly has {detail} in `{name}`");

    for line in lines {
        let mut words = line.split_whitespace();
        let Some(op) = words.next() else {
            continue;
        };
        let index = words.clone().next().and_then(|it| it.parse::<usize>().ok());
        match op {
            "end_function" => {
                if !stored {
                    return Err(format!("its assembly stores no {ty} in `{name}`"));
                }
                if !extracted || (shifts != lanes && shifts != legal_lanes) || !stack.is_empty() {
                    return Err(unexpected("an unexpected shift lowering"));
                }
                return Ok(!bad_shift);
            }
            _ if returned => return Err(unexpected(&format!("`{op}` after `return`"))),
            "return" if stored => returned = true,
            _ if stored => return Err(unexpected(&format!("`{op}` after `{store}`"))),
            ".local" if !body_started => {
                for local_ty in words {
                    locals.push(match local_ty.trim_end_matches(',') {
                        "v128" => Vector,
                        "i32" => Word(u32::MAX),
                        other => return Err(unexpected(&format!("unsupported local `{other}`"))),
                    });
                }
            }
            _ => {
                body_started = true;
                match op {
                    "local.get" => {
                        let idx = index.ok_or_else(|| unexpected("missing `local.get` index"))?;
                        let value = *locals.get(idx).ok_or_else(|| {
                            unexpected(&format!("out-of-range `local.get {idx}`"))
                        })?;
                        stack.push(value);
                    }
                    "local.set" | "local.tee" => {
                        let idx =
                            index.ok_or_else(|| unexpected(&format!("missing `{op}` index")))?;
                        let value = stack
                            .pop()
                            .ok_or_else(|| unexpected(&format!("stack underflow at `{op}`")))?;
                        let slot = locals
                            .get_mut(idx)
                            .ok_or_else(|| unexpected(&format!("out-of-range `{op} {idx}`")))?;
                        *slot = value;
                        if op == "local.tee" {
                            stack.push(value);
                        }
                    }
                    "i32.const" => {
                        let literal = words
                            .next()
                            .and_then(|it| it.parse::<i32>().ok())
                            .ok_or_else(|| unexpected("invalid `i32.const`"))?;
                        stack.push(Word(literal as u32));
                    }
                    "v128.const" => stack.push(Vector),
                    "v128.and" | "i8x16.shuffle" => {
                        let (Some(Vector), Some(Vector)) = (stack.pop(), stack.pop()) else {
                            return Err(unexpected(&format!("type mismatch at `{op}`")));
                        };
                        stack.push(Vector);
                    }
                    "i32.extend8_s" | "i32.extend16_s" => {
                        let Some(Word(_)) = stack.pop() else {
                            return Err(unexpected(&format!("type mismatch at `{op}`")));
                        };
                        stack.push(Word(u32::MAX));
                    }
                    "i32.and" | "i32.shr_u" => {
                        let (Some(Word(rhs)), Some(Word(lhs))) = (stack.pop(), stack.pop()) else {
                            return Err(unexpected(&format!("type mismatch at `{op}`")));
                        };
                        if op == "i32.and" {
                            stack.push(Word(lhs & rhs));
                        } else {
                            if lhs > mask {
                                bad_shift = true;
                            }
                            shifts += 1;
                            stack.push(Word(mask));
                        }
                    }
                    op if op == store => {
                        let (Some(Vector), Some(Word(_))) = (stack.pop(), stack.pop()) else {
                            return Err(unexpected(&format!("type mismatch at `{store}`")));
                        };
                        stored = true;
                    }
                    _ => match op.strip_prefix(lane) {
                        Some("extract_lane_u")
                            if index.is_some_and(|i| i < legal_lanes as usize) =>
                        {
                            let Some(Vector) = stack.pop() else {
                                return Err(unexpected(&format!("type mismatch at `{op}`")));
                            };
                            extracted = true;
                            stack.push(Word(mask));
                        }
                        Some("extract_lane_s")
                            if index.is_some_and(|i| i < legal_lanes as usize) =>
                        {
                            let Some(Vector) = stack.pop() else {
                                return Err(unexpected(&format!("type mismatch at `{op}`")));
                            };
                            extracted = true;
                            stack.push(Word(u32::MAX));
                        }
                        Some("splat") => {
                            let Some(Word(_)) = stack.pop() else {
                                return Err(unexpected(&format!("type mismatch at `{op}`")));
                            };
                            stack.push(Vector);
                        }
                        Some("replace_lane") if index.is_some_and(|i| i < legal_lanes as usize) => {
                            let (Some(Word(_)), Some(Vector)) = (stack.pop(), stack.pop()) else {
                                return Err(unexpected(&format!("type mismatch at `{op}`")));
                            };
                            stack.push(Vector);
                        }
                        _ => return Err(unexpected(&format!("unexpected instruction `{op}`"))),
                    },
                }
            }
        }
    }
    Err(format!("its assembly stores no {ty} in `{name}`"))
}
