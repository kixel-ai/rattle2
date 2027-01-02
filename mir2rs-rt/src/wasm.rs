// Shared with mir2rs and copied verbatim into standalone build scripts. Keep this std-only.
pub fn check_wasm() {
    use std::env;
    println!("cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)");
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32")
        || !env::var("CARGO_CFG_TARGET_FEATURE")
            .is_ok_and(|s| s.split(',').any(|it| it == "simd128"))
    {
        return;
    }
    let rustc = std::process::Command::new(
        env::var_os("RUSTC")
            .filter(|it| !it.is_empty())
            .unwrap_or_else(|| "rustc".into()),
    );
    let target = env::var("TARGET").unwrap_or_default();
    match wasm_simd128_lshr_ok(rustc, &target) {
        Ok(true) => println!("cargo::rustc-cfg=mir2rs_wasm_simd128_lshr_ok"),
        Ok(false) => {}
        Err(error) => {
            for line in error.to_string().lines() {
                println!("cargo::warning=mir2rs wasm32 +simd128 probe failed: {line}");
            }
        }
    }
}

/// Test rustc's wasm32 SIMD lowering of narrow logical right shifts (#887).
/// A scalar build or an unknown instruction sequence gives no evidence of a fix.
pub fn wasm_simd128_lshr_ok(rustc: std::process::Command, target: &str) -> std::io::Result<bool> {
    let assembly = wasm_assembly(rustc, target, "3")?;
    Ok(wasm_safe(&assembly))
}

// At -O3 these fixed sizes vectorize with no remainder loop; 4-lane `[u8; 4]` and `[u16; 4]`
// plain shift loops stay scalar under rustc -O3, so they are omitted to avoid refusing +simd128
// permanently. Use a wide parameter so the ABI doesn't already clear its high bits. The function
// names also identify the expected stores.
const WASM_SHIFTS: [(&str, u32, usize); 6] = [
    ("probe_u8_16_const", 8, 16),
    ("probe_u8_8_const", 8, 8),
    ("probe_u16_8_const", 16, 8),
    ("probe_u8_16_var", 8, 16),
    ("probe_u8_8_var", 8, 8),
    ("probe_u16_8_var", 16, 8),
];

/// rustc keeps its temporary files beside its output, or in the current folder for `-o -`, under names
/// that depend only on the crate. Probes that share a folder would delete each other's.
fn wasm_folder() -> std::io::Result<std::path::PathBuf> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let base = std::env::var_os("OUT_DIR")
        .filter(|it| !it.is_empty())
        .map_or_else(std::env::temp_dir, Into::into);
    loop {
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = base.join(format!("mir2rs-wasm-{}-{next}", std::process::id()));
        match std::fs::create_dir(&folder) {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            done => return done.map(|()| folder),
        }
    }
}

fn wasm_assembly(
    rustc: std::process::Command,
    target: &str,
    level: &str,
) -> std::io::Result<String> {
    let folder = wasm_folder()?;
    struct Guard<'a>(&'a std::path::Path, bool);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            if self.1 {
                let _ = std::fs::remove_dir_all(self.0);
            }
        }
    }
    let mut guard = Guard(&folder, true);
    let assembly = wasm_compile(rustc, target, level, &folder.join("probe.s"));
    guard.1 = false;
    finish_wasm_assembly(assembly, std::fs::remove_dir_all(&folder))
}

fn finish_wasm_assembly(
    assembly: std::io::Result<String>,
    removed: std::io::Result<()>,
) -> std::io::Result<String> {
    match (assembly, removed) {
        (Ok(assembly), Ok(())) => Ok(assembly),
        (Err(build), Ok(())) => Err(build),
        (Ok(_), Err(cleanup)) => Err(cleanup),
        (Err(build), Err(cleanup)) => Err(std::io::Error::other(format!(
            "{build}; probe cleanup also failed: {cleanup}"
        ))),
    }
}

fn wasm_compile(
    mut rustc: std::process::Command,
    target: &str,
    level: &str,
    path: &std::path::Path,
) -> std::io::Result<String> {
    use std::io::{Error, Write};
    use std::process::Stdio;
    let mut source = String::from("#![no_std]\n");
    for (name, bits, lanes) in WASM_SHIFTS {
        let (param, value) = if name.ends_with("_var") {
            ("x: u32,", format!("(x as u{bits})"))
        } else {
            ("", format!("{}u{bits}", 1 << (bits - 1)))
        };
        let array = format!("[u{bits}; {lanes}]");
        source += &format!(
            "#[unsafe(no_mangle)] pub fn {name}({param} by: &{array}, out: &mut {array}) {{
                for i in 0..{lanes} {{ out[i] = {value} >> (by[i] & {}); }}
            }}\n",
            bits - 1
        );
    }
    let mut child = rustc
        .args([
            "--edition=2024",
            "--crate-type=lib",
            &format!("-Copt-level={level}"),
            "--target",
            target,
            "-Ctarget-feature=+simd128",
            "--emit=asm",
            "-",
            "-o",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let sent = child
        .stdin
        .take()
        .ok_or_else(|| Error::other("missing rustc stdin"))?
        .write_all(source.as_bytes());
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(Error::other(format!(
            "rustc {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    sent?;
    std::fs::read_to_string(path)
}

fn wasm_safe(assembly: &str) -> bool {
    WASM_SHIFTS
        .into_iter()
        .all(|(name, bits, lanes)| wasm_body(assembly, name, bits, lanes) == Some(true))
}

// Abstract the straight-line wasm stack and locals by the bits that may be set in each i32.
// Fail closed on unknown lowering, malformed bodies, or a shift without a zero-extended LHS.
fn wasm_body(assembly: &str, name: &str, bits: u32, lanes: usize) -> Option<bool> {
    #[derive(Clone, Copy)]
    enum Value {
        Word(u32),
        Vector,
    }
    use Value::{Vector, Word};
    let label = format!("{name}:");
    let mut lines = assembly
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty());
    lines.find(|line| *line == label)?;
    let params = if name.ends_with("_var") { 3 } else { 2 };
    let mut locals = vec![Word(u32::MAX); params];
    let mut stack = Vec::new();
    let mask = (1 << bits) - 1;
    let lane = if bits == 8 { "i8x16." } else { "i16x8." };
    let store = if lanes == 8 && bits == 8 {
        "v128.store64_lane"
    } else {
        "v128.store"
    };
    let mut shifts = 0;
    let mut stored = false;
    let mut extracted = false;
    for line in lines {
        let mut words = line.split_whitespace();
        let op = words.next()?;
        let index = words.clone().next().and_then(|it| it.parse::<usize>().ok());
        match op {
            "end_function" => {
                return Some(stored && extracted && shifts == lanes && stack.is_empty());
            }
            _ if stored => return None,
            ".functype" if words.next()? == name => continue,
            ".local" => {
                for ty in words {
                    locals.push(match ty.trim_end_matches(',') {
                        "v128" => Vector,
                        "i32" => Word(u32::MAX),
                        _ => return None,
                    });
                }
            }
            "local.get" => stack.push(*locals.get(index?)?),
            "local.set" | "local.tee" => {
                let value = stack.pop()?;
                *locals.get_mut(index?)? = value;
                if op == "local.tee" {
                    stack.push(value);
                }
            }
            "i32.const" => stack.push(Word(words.next()?.parse::<i32>().ok()? as u32)),
            "i32.and" | "i32.shr_u" => {
                let (Word(rhs), Word(lhs)) = (stack.pop()?, stack.pop()?) else {
                    return None;
                };
                if op == "i32.and" {
                    stack.push(Word(lhs & rhs));
                } else {
                    if lhs > mask {
                        return Some(false);
                    }
                    shifts += 1;
                    stack.push(Word(mask));
                }
            }
            "v128.load" | "v128.load64_zero" => {
                let Word(_) = stack.pop()? else { return None };
                stack.push(Vector);
            }
            op if op == store => {
                let (Vector, Word(_)) = (stack.pop()?, stack.pop()?) else {
                    return None;
                };
                stored = true;
            }
            _ => match op.strip_prefix(lane)? {
                "extract_lane_u" if index? < lanes => {
                    let Vector = stack.pop()? else { return None };
                    extracted = true;
                    stack.push(Word(mask));
                }
                "splat" => {
                    let Word(_) = stack.pop()? else { return None };
                    stack.push(Vector);
                }
                "replace_lane" if index? < lanes => {
                    let (Word(_), Vector) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    stack.push(Vector);
                }
                _ => return None,
            },
        }
    }
    None
}
