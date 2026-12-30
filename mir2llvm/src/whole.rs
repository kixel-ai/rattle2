//! Links modules and the runtime to one, so that LLVM sees into every call between them before it makes the code.
//!
//! Then it could also see that nothing needs a block of memory, and take the allocation as one that worked. `fallible_allocations` lets
//! a program count on the error of a size that no system has, so LLVM may not know C's allocator as such: see [`OPAQUE`].

use crate::tools::{self, Image, run_within, save};
use crate::{Options, RUNTIME, Target};
use mir2llvm_ir::AttributeSet;
use snek_manifest::Digest;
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
    options: &Options,
    image: Image,
    output: &Path,
) -> Result<Command, String> {
    save(source.to_path_buf(), RUNTIME)?;
    let (target, is_sanitized) = (options.target, options.is_sanitized);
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
    options: &Options,
    image: Image,
    limit: Duration,
) -> Result<String, String> {
    let flags = [
        u8::from(options.is_sanitized),
        u8::from(image == Image::Executable),
    ];
    let clang = tools::clang_identity(options.target, limit)?;
    let own: [&[u8]; 7] = [
        RUNTIME.as_bytes(),
        RUNTIME_CACHE_VERSION,
        options.target.triple().as_bytes(),
        options.cpu.as_bytes(),
        options.features.as_bytes(),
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
    options: &Options,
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
        Command::new("llvm-link").args(parts).arg("-o").arg(&whole),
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
    target: Target,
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
        let mut command = Command::new("llvm-lto2");
        command
            .arg("run")
            .arg(format!("-O{level}"))
            .arg(format!("--thinlto-threads={jobs}"));
        let mut response = String::new();
        for part in parts {
            let symbols = run_within(
                Command::new("llvm-lto2").arg("dump-symtab").arg(part),
                limit,
            )?;
            for line in symbols.lines() {
                let Some((flags, symbol)) = line.split_once(' ') else {
                    continue;
                };
                if flags.starts_with(['D', 'H']) {
                    response.push_str("-r\n");
                    // An undefined reference must not become the prevailing
                    // definition supplied by another module.
                    let resolution = if flags.contains('U') { "x" } else { "px" };
                    response.push_str(&format!("{},{symbol},{resolution}\n", part.display()));
                }
            }
            response.push_str(&format!("{}\n", part.display()));
        }
        let prefix = output.with_extension("lto");
        let response_path = output.with_extension("lto.rsp");
        save(response_path.clone(), &response)?;
        let prefix_name = prefix
            .file_name()
            .ok_or_else(|| format!("{} has no file name", prefix.display()))?
            .to_owned();
        if let Some(parent) = prefix.parent() {
            for entry in
                std::fs::read_dir(parent).map_err(|it| format!("{}: {it}", parent.display()))?
            {
                let path = entry.map_err(|it| it.to_string())?.path();
                if path != response_path
                    && path.file_name().is_some_and(|name| {
                        name.to_string_lossy()
                            .starts_with(prefix_name.to_string_lossy().as_ref())
                    })
                {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        run_within(
            command
                .arg(format!("@{}", response_path.display()))
                .arg("-o")
                .arg(&prefix),
            limit,
        )?;
        let _ = std::fs::remove_file(&response_path);
        let mut generated: Vec<_> = std::fs::read_dir(prefix.parent().unwrap_or(Path::new(".")))
            .map_err(|it| it.to_string())?
            .filter_map(|entry| entry.ok().map(|it| it.path()))
            .filter(|path| {
                path.file_name().is_some_and(|name| {
                    name.to_string_lossy()
                        .starts_with(prefix_name.to_string_lossy().as_ref())
                })
            })
            .collect();
        generated.sort();
        if generated.is_empty() {
            return Err(format!(
                "{}: llvm-lto2 did not produce an object with prefix {}",
                output.display(),
                prefix.display()
            ));
        }
        let mut objects = Vec::with_capacity(generated.len());
        for (index, path) in generated.into_iter().enumerate() {
            let destination = if index == 0 {
                output.to_owned()
            } else {
                output.with_file_name(format!(
                    "{}.{}",
                    output.file_name().unwrap_or_default().to_string_lossy(),
                    index
                ))
            };
            std::fs::rename(&path, &destination).map_err(|error| {
                format!(
                    "{}: can't move llvm-lto2 output {}: {error}",
                    output.display(),
                    path.display()
                )
            })?;
            objects.push(destination);
        }
        Ok(objects)
    } else {
        let mut command = Command::new("ld.lld");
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
}

#[cfg(test)]
mod test;
