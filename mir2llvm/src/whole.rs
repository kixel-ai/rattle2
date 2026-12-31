//! Links modules and the runtime to one, so that LLVM sees into every call between them before it makes the code.
//!
//! Then it could also see that nothing needs a block of memory, and take the allocation as one that worked. `fallible_allocations` lets
//! a program count on the error of a size that no system has, so LLVM may not know C's allocator as such: see [`OPAQUE`].

use crate::tools::{self, Image, run_within, save};
use crate::{NativeOptions, NativeTarget, RUNTIME};
use mir2llvm_ir::AttributeSet;
use snek_manifest::Digest;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The functions of C's allocator that LLVM takes to be nothing but calls to the system. `clang` marks each call of these in the runtime as
/// `nobuiltin`, which it stays where LLVM inlines it. LLVM inlines such a function only into one with the same attributes, so ours have
/// them too.
pub(crate) const OPAQUE: [&str; 4] = ["malloc", "calloc", "realloc", "free"];
const RUNTIME_CACHE_VERSION: &[u8] =
    b"mir2llvm-runtime-v3; clang=c23,-O2,-Wall,-Wextra,-Werror,-nostdlibinc,-fPIC; settle=attributes-balanced-source-v1";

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

/// Returns the content key for a runtime artifact. It includes the compiler
/// identity so an LLVM upgrade cannot reuse an older bitcode module.
pub(crate) fn runtime_key(
    options: &NativeOptions,
    image: Image,
    limit: Duration,
) -> Result<String, String> {
    let flags = [
        u8::from(options.is_sanitized),
        u8::from(image == Image::Executable),
    ];
    let target = options.target();
    let processor = options.machine.processor();
    let features = processor.features();
    let clang = tools::clang_identity(target.into(), limit)?;
    let own: [&[u8]; 7] = [
        RUNTIME.as_bytes(),
        RUNTIME_CACHE_VERSION,
        target.triple().as_bytes(),
        processor.name().as_bytes(),
        features.as_bytes(),
        &flags,
        clang.as_bytes(),
    ];
    let parts = own.into_iter().chain(OPAQUE.map(str::as_bytes));
    Ok(Digest::of_parts(parts).to_string())
}

fn file_hash(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(Digest::of(&bytes).to_string())
}

/// Builds the runtime's bitcode beside its checked textual form. The stamp
/// binds the key and both output hashes, and each output is published by a
/// same-directory rename after both checks succeed.
pub(crate) fn runtime_bitcode(
    source: &Path,
    options: &NativeOptions,
    image: Image,
    key: &str,
    text_output: &Path,
    bitcode_output: &Path,
    limit: Duration,
) -> Result<(), String> {
    let parent = bitcode_output
        .parent()
        .ok_or_else(|| format!("{} has no parent", bitcode_output.display()))?;
    std::fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    if let Some(parent) = source.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let stamp = bitcode_output.with_extension("bc.stamp");
    if let (Ok(stamp_text), true, true) = (
        std::fs::read_to_string(&stamp),
        text_output.is_file(),
        bitcode_output.is_file(),
    ) {
        let text = std::fs::read_to_string(text_output)
            .map_err(|error| format!("{}: {error}", text_output.display()))?;
        check_opaque(&text)?;
        let expected = format!(
            "{key}\n{}\n{}\n",
            file_hash(text_output)?,
            file_hash(bitcode_output)?
        );
        if stamp_text == expected {
            return Ok(());
        }
    }
    let token = format!(
        "{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos()
    );
    // Keep the real suffix on staged inputs. Clang uses it to select the
    // language, and a name such as `runtime.c.tmp-123` is treated as a linker
    // input under `-Werror`.
    let temporary_source = temporary_path(source, &token);
    let temporary_text = temporary_path(text_output, &token);
    let temporary_bitcode = temporary_path(bitcode_output, &token);
    let temporary_stamp = temporary_path(&stamp, &token);
    let result = (|| {
        tools::run_within(
            &mut runtime(&temporary_source, options, image, &temporary_text)?,
            limit,
        )?;
        settle(&temporary_text)?;
        tools::run_within(
            &mut tools::bitcode(&temporary_text, &temporary_bitcode),
            limit,
        )?;
        let expected = format!(
            "{key}\n{}\n{}\n",
            file_hash(&temporary_text)?,
            file_hash(&temporary_bitcode)?
        );
        std::fs::rename(&temporary_text, text_output)
            .map_err(|error| format!("{}: {error}", text_output.display()))?;
        std::fs::rename(&temporary_bitcode, bitcode_output)
            .map_err(|error| format!("{}: {error}", bitcode_output.display()))?;
        std::fs::rename(&temporary_source, source)
            .map_err(|error| format!("{}: {error}", source.display()))?;
        std::fs::write(&temporary_stamp, expected)
            .map_err(|error| format!("{}: {error}", temporary_stamp.display()))?;
        std::fs::rename(&temporary_stamp, &stamp)
            .map_err(|error| format!("{}: {error}", stamp.display()))?;
        Ok(())
    })();
    for path in [
        &temporary_source,
        &temporary_text,
        &temporary_bitcode,
        &temporary_stamp,
    ] {
        let _ = std::fs::remove_file(path);
    }
    result
}

fn temporary_path(path: &Path, token: &str) -> PathBuf {
    let Some(name) = path.file_name().and_then(|it| it.to_str()) else {
        return path.with_file_name(format!(".tmp-{token}"));
    };
    match (
        path.file_stem().and_then(|it| it.to_str()),
        path.extension().and_then(|it| it.to_str()),
    ) {
        (Some(stem), Some(extension)) => {
            path.with_file_name(format!("{stem}.tmp-{token}.{extension}"))
        }
        _ => path.with_file_name(format!("{name}.tmp-{token}")),
    }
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
        if line.starts_with("source_filename = ") {
            // Clang records the staged absolute path. A fixed witness keeps
            // cache bytes and verifier diagnostics independent of the
            // temporary worktree and publication token.
            plain.push_str("source_filename = \"runtime.c\"");
        } else if line.starts_with("attributes #") {
            let (id, attributes) = AttributeSet::parse_line(line)?;
            plain.push_str(&attributes.without_processor().render_line(id));
        } else {
            plain.push_str(line);
        }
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
    let mut read = Vec::new();
    for part in parts {
        let part = absolute(part)?;
        let name = part.file_name().and_then(|it| it.to_str());
        let name = name.filter(|_| part.parent() == Some(folder));
        let name = name.ok_or_else(|| format!("{} isn't beside its object", part.display()))?;
        let mut command = tools::command("llvm-lto2");
        command.current_dir(folder).args(["dump-symtab", name]);
        read.push((name.to_owned(), symbols(&run_within(&mut command, limit)?)));
    }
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
