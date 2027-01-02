//! Links modules and the runtime to one, so that LLVM sees into every call between them before it makes the code.
//!
//! Then it could also see that nothing needs a block of memory, and take the allocation as one that worked. `fallible_allocations` lets
//! a program count on the error of a size that no system has, so LLVM may not know C's allocator as such: see [`OPAQUE`].

use crate::tools::{self, Image, run_within, save};
use crate::{NativeOptions, NativeTarget, RUNTIME};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The functions of C's allocator that LLVM takes to be nothing but calls to the system. `clang` marks each call of these in the runtime as
/// `nobuiltin`, which it stays where LLVM inlines it. LLVM inlines such a function only into one with the same attributes, so ours have
/// them too.
pub(crate) const OPAQUE: [&str; 4] = ["malloc", "calloc", "realloc", "free"];

/// Writes the runtime here, and gives what compiles it to IR, as text for [`settle`].
pub(crate) fn runtime(
    source: &Path,
    options: &NativeOptions,
    image: Image,
    output: &Path,
) -> Result<Command, String> {
    save(source.to_path_buf(), RUNTIME)?;
    let (target, is_sanitized) = (options.target(), options.is_sanitized);
    Ok(tools::compile_runtime(
        source,
        target,
        is_sanitized,
        image,
        &OPAQUE,
        output,
    ))
}

/// Has the runtime be for the same processor as a module of ours that names none. `clang` takes a newer one for most targets, and LLVM
/// inlines no function into one for less.
pub(crate) fn settle(runtime: &Path) -> Result<(), String> {
    let place = |it: std::io::Error| format!("{}: {it}", runtime.display());
    let text = std::fs::read_to_string(runtime).map_err(place)?;
    check_opaque(&text)?;
    std::fs::write(runtime, without_processor(&text)?).map_err(place)
}

/// Refuses a runtime in which LLVM knows an allocator. `clang` ignores the options for that beside some others, and says nothing.
fn check_opaque(text: &str) -> Result<(), String> {
    match ["allockind", "\"alloc-family\""]
        .into_iter()
        .find(|it| text.contains(it))
    {
        None => Ok(()),
        Some(it) => Err(format!(
            "the runtime has `{it}`, with which LLVM could take an allocation that fails as one that worked"
        )),
    }
}

fn without_processor(text: &str) -> Result<String, String> {
    let mut plain = String::new();
    for line in text.lines() {
        let mut line = line.to_string();
        if line.starts_with("attributes #") {
            for name in ["target-cpu", "target-features", "tune-cpu"] {
                let start = format!(" \"{name}\"=\"");
                if let Some((before, rest)) = line.split_once(&start) {
                    let (_, after) = rest.split_once('"').ok_or("an attribute has no end")?;
                    line = format!("{before}{after}");
                }
            }
        }
        plain += &line;
        plain.push('\n');
    }
    Ok(plain)
}

/// Links these to one module in this folder, in which only these names stay public, and optimizes it as a whole. Level 0 only drops
/// what nothing uses.
pub(crate) fn link<'t>(
    parts: &[PathBuf],
    public: impl Iterator<Item = &'t str>,
    level: u32,
    folder: &Path,
    limit: Duration,
) -> Result<PathBuf, String> {
    let (whole, only) = (folder.join("whole.bc"), folder.join("only.bc"));
    // It refuses two public functions of one name.
    run_within(
        tools::command("llvm-link")
            .args(parts)
            .arg("-o")
            .arg(&whole),
        limit,
    )?;
    let passes = match level {
        0 => "internalize,globaldce".to_string(),
        _ => format!("internalize,default<O{level}>,globaldce"),
    };
    let mut opt = tools::passes(&passes, &whole, &only);
    let public: Vec<&str> = public.collect();
    opt.arg(format!("-internalize-public-api-list={}", public.join(",")));
    run_within(&mut opt, limit)?;
    Ok(only)
}

/// Runs LLVM's ThinLTO linker on bitcode modules and emits one relocatable
/// object. The linker performs the cross-module summaries and parallel
/// backend code generation. This is deliberately separate from [`link`],
/// whose full-module optimization is used for a single hosted unit and
/// libraries.
pub(crate) fn thinlto(
    parts: &[PathBuf],
    target: NativeTarget,
    jobs: usize,
    level: u32,
    output: &Path,
    limit: Duration,
) -> Result<Vec<PathBuf>, String> {
    if parts.is_empty() {
        return Err("ThinLTO needs at least one bitcode module".into());
    }
    if target.is_apple() || target.is_windows() {
        // ld64.lld does not implement `-r`, and the COFF linker has no
        // relocatable ThinLTO output mode. llvm-lto2 emits the native object
        // directly after resolving all symbols from the input summaries.
        return resolved(parts, jobs, level, output, limit);
    }
    let mut command = tools::command("ld.lld");
    command
        .arg("-r")
        .arg(format!("--thinlto-jobs={jobs}"))
        .arg(format!("--lto-O{level}"))
        .args(parts)
        .arg("-o")
        .arg(output)
        // `llc` emits PIC objects and hosted links are PIE on ELF. Keep
        // the ThinLTO backend on the same relocation model as the
        // independent path.
        .arg("-plugin-opt=-relocation-model=pic");
    run_within(&mut command, limit).map(|_| vec![output.to_owned()])
}

/// A symbol of a bitcode module, as `llvm-lto2 dump-symtab` says it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Bitcode {
    name: String,
    is_undefined: bool,
    is_weak: bool,
}

/// Reads what `llvm-lto2 dump-symtab` prints: a line for each symbol, with eight letters or dashes before its name, among some others.
fn symbols(dumped: &str) -> Vec<Bitcode> {
    let mut all = Vec::new();
    for line in dumped.lines() {
        let Some((flags, name)) = line.split_at_checked(9) else {
            continue;
        };
        let Some(flags) = flags.strip_suffix(' ') else {
            continue;
        };
        let is_visible = flags.starts_with(['D', 'H', 'P']);
        let is_flag = |it: char| it == '-' || it.is_ascii_uppercase();
        if !is_visible || !flags.chars().all(is_flag) || name.is_empty() {
            continue;
        }
        all.push(Bitcode {
            name: name.to_owned(),
            is_undefined: flags.contains('U'),
            // A common symbol gives way to a definition too.
            is_weak: flags.contains(['W', 'C']),
        });
    }
    all
}

/// Says of each symbol of each module what a linker would: just one definition prevails, which is the first strong one, or the first
/// if all are weak. Two strong ones are an error, as they are to a linker.
fn resolutions(parts: &[(String, Vec<Bitcode>)]) -> Result<Vec<String>, String> {
    let mut homes: BTreeMap<&str, (usize, bool)> = BTreeMap::new();
    for (part, (_, symbols)) in parts.iter().enumerate() {
        for it in symbols.iter().filter(|it| !it.is_undefined) {
            match homes.get(it.name.as_str()) {
                Some((home, false)) if !it.is_weak => {
                    return Err(format!(
                        "{} and {} both define {}",
                        parts[*home].0, parts[part].0, it.name
                    ));
                }
                Some((_, was_weak)) if it.is_weak || !*was_weak => {}
                _ => {
                    homes.insert(&it.name, (part, it.is_weak));
                }
            }
        }
    }
    let mut all = Vec::new();
    for (part, (file, symbols)) in parts.iter().enumerate() {
        for it in symbols {
            // `llvm-lto2` splits at each comma, and has no way to write one.
            if it.name.contains([',', '\n']) || file.contains(',') {
                return Err(format!("llvm-lto2 can't be told of {} in {file}", it.name));
            }
            let is_home = homes.get(it.name.as_str()).is_some_and(|it| it.0 == part);
            let resolution = if is_home && !it.is_undefined {
                "px"
            } else {
                "x"
            };
            all.push(format!("{file},{},{resolution}", it.name));
        }
    }
    Ok(all)
}

/// A word of a response file, which LLVM's tools read as GNU's do on each host but Windows.
fn quoted_word(word: &str) -> String {
    let word = word.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{word}\"")
}

/// Does what [`thinlto`] says with `llvm-lto2`, which has to be told how each symbol resolves. It runs in the modules' folder and gets
/// only their names, so that it never has to read a path with a comma.
fn resolved(
    parts: &[PathBuf],
    jobs: usize,
    level: u32,
    output: &Path,
    limit: Duration,
) -> Result<Vec<PathBuf>, String> {
    let absolute = |it: &Path| std::path::absolute(it).map_err(|it| it.to_string());
    let output = absolute(output)?;
    let folder = output.parent().ok_or("the root is no object")?;
    let mut names = Vec::with_capacity(parts.len());
    for part in parts {
        let part = absolute(part)?;
        let name = part.file_name().and_then(|it| it.to_str());
        let name = name.filter(|_| part.parent() == Some(folder));
        let name = name.ok_or_else(|| format!("{} isn't beside its object", part.display()))?;
        names.push(name.to_owned());
    }
    let workers = jobs.min(names.len()).max(1);
    let read: Vec<(String, Vec<Bitcode>)> = if workers <= 1 {
        let mut read = Vec::with_capacity(names.len());
        for name in names {
            let mut command = tools::command("llvm-lto2");
            command.current_dir(folder).args(["dump-symtab", &name]);
            read.push((name, symbols(&run_within(&mut command, limit)?)));
        }
        read
    } else {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        let next = AtomicUsize::new(0);
        let has_failed = AtomicBool::new(false);
        let done: Mutex<BTreeMap<usize, Result<(String, Vec<Bitcode>), String>>> =
            Mutex::new(BTreeMap::new());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                let names = &names;
                let next = &next;
                let has_failed = &has_failed;
                let done = &done;
                scope.spawn(move || {
                    while !has_failed.load(Ordering::Relaxed) {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(name) = names.get(index) else {
                            return;
                        };
                        let mut command = tools::command("llvm-lto2");
                        command.current_dir(folder).args(["dump-symtab", name]);
                        let result = run_within(&mut command, limit)
                            .map(|out| (name.clone(), symbols(&out)));
                        has_failed.fetch_or(result.is_err(), Ordering::Relaxed);
                        done.lock()
                            .unwrap_or_else(|it| it.into_inner())
                            .insert(index, result);
                    }
                });
            }
        });
        let done = done.into_inner().unwrap_or_else(|it| it.into_inner());
        done.into_values().collect::<Result<_, _>>()?
    };
    let mut response = String::new();
    for it in resolutions(&read)? {
        response += &format!("-r\n{}\n", quoted_word(&it));
    }
    for (name, _) in &read {
        response += &format!("{}\n", quoted_word(name));
    }
    // It adds a dot and a number to the name for each object, and an older run may have left more of them.
    let prefix = output.with_extension("lto");
    let prefix = prefix.file_name().and_then(|it| it.to_str());
    let prefix = prefix.ok_or_else(|| format!("{} has no name", output.display()))?;
    let made = || -> Result<Vec<(usize, PathBuf)>, String> {
        let entries = std::fs::read_dir(folder);
        let entries = entries.map_err(|it| format!("{}: {it}", folder.display()))?;
        let mut all = Vec::new();
        for entry in entries {
            let path = entry.map_err(|it| it.to_string())?.path();
            let name = path.file_name().and_then(|it| it.to_str());
            let number = name.and_then(|it| it.strip_prefix(prefix)?.strip_prefix('.'));
            if let Some(number) = number.and_then(|it| it.parse().ok()) {
                all.push((number, path));
            }
        }
        all.sort();
        Ok(all)
    };
    for (_, path) in made()? {
        std::fs::remove_file(&path).map_err(|it| format!("{}: {it}", path.display()))?;
    }
    let list = save(output.with_extension("rsp"), &response)?;
    let list = list.file_name().unwrap_or_default().to_string_lossy();
    let mut command = tools::command("llvm-lto2");
    command
        .current_dir(folder)
        .arg("run")
        .arg(format!("-O{level}"))
        .arg(format!("--thinlto-threads={jobs}"))
        .arg(format!("@{list}"))
        .args(["-o", prefix]);
    run_within(&mut command, limit)?;
    let mut objects = Vec::new();
    for (index, (_, path)) in made()?.into_iter().enumerate() {
        let to = match index {
            0 => output.clone(),
            _ => PathBuf::from(format!("{}.{index}", output.display())),
        };
        std::fs::rename(&path, &to)
            .map_err(|it| format!("{} to {}: {it}", path.display(), to.display()))?;
        objects.push(to);
    }
    match objects.is_empty() {
        true => Err(format!("llvm-lto2 made no {}", output.display())),
        false => Ok(objects),
    }
}

#[cfg(test)]
mod test;
