//! What a packager and a system's loader see of a shared library: its own name, what it needs, what it exports and its pages.

use super::tools::run;
use mir2llvm::NativeTarget;
use mir2llvm::library::Built;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

/// Compares all of it with what the target asks for. The library has to call the C library for that.
pub fn check(target: NativeTarget, built: &Built, exports: &BTreeSet<String>) -> Result<()> {
    let shared = built.shared.as_path();
    let file = shared.file_name().and_then(|it| it.to_str());
    let file = file.ok_or("a library without a name")?;
    let (system, _) = target.system()[0];
    let mut needs = BTreeSet::from([system.to_string()]);
    if target.is_apple() {
        // LLVM lists the library's own name with them.
        needs.insert(format!("@rpath/{file}"));
    }
    if target == NativeTarget::LinuxX64 {
        // The one with a thread-local, which `shipped` has.
        needs.insert("ld-linux-x86-64.so.2".into());
    }
    let shown = read(shared, &["--needed-libs"])?;
    let list = shown.split_once("NeededLibraries [").map(|it| it.1);
    let list = list
        .and_then(|it| it.split_once(']'))
        .ok_or("no list of what it needs")?;
    same("needs", names(list.0.lines()), &needs)?;
    same("exports", exported(target, shared)?, exports)?;

    if target.is_apple() {
        let shown = read(shared, &["--macho-version-min"])?;
        let version = target.apple_version().1;
        if value(&shown, "Version: ") != Some(version) {
            return Err(format!("it is for another version than {version}: {shown}"));
        }
    } else if !target.is_windows() {
        let shown = read(shared, &["--dynamic-table"])?;
        if value(&shown, "Library soname: ") != Some(&format!("[{file}]")) {
            return Err(format!("it doesn't call itself {file}: {shown}"));
        }
    }
    if target.is_android() {
        pages(&read(shared, &["--program-headers", "--wide"])?)?;
    }
    if built.import.as_ref().is_some_and(|it| !it.exists()) {
        return Err("no program can link with the DLL".into());
    }
    if target.is_windows() {
        let shown = read(shared, &["--coff-tls-directory"])?;
        if !shown.contains("TLSDirectory {")
            || !shown.contains("StartAddressOfRawData: 0x")
            || !shown.contains("EndAddressOfRawData: 0x")
            || !shown.contains("AddressOfIndex: 0x")
        {
            return Err(format!(
                "the Windows DLL has no usable PE TLS directory: {shown}"
            ));
        }
    }
    Ok(())
}

fn read(file: &Path, what: &[&str]) -> Result<String> {
    let mut command = Command::new("llvm-readobj");
    run(command.arg("--elf-output-style=GNU").args(what).arg(file))
}

/// What comes after these words in the one line that has them.
fn value<'t>(shown: &'t str, words: &str) -> Option<&'t str> {
    let mut found = shown.lines().filter_map(|it| it.split_once(words));
    found.next().map(|it| it.1.trim())
}

fn names<'t>(lines: impl Iterator<Item = &'t str>) -> BTreeSet<String> {
    let all = lines.map(|it| it.trim().to_string());
    all.filter(|it| !it.is_empty()).collect()
}

fn same(what: &str, own: BTreeSet<String>, wanted: &BTreeSet<String>) -> Result<()> {
    if own == *wanted {
        return Ok(());
    }
    Err(format!("the file {what} {own:?}, and not {wanted:?}"))
}

fn exported(target: NativeTarget, shared: &Path) -> Result<BTreeSet<String>> {
    if target.is_windows() {
        let shown = read(shared, &["--coff-exports"])?;
        return Ok(names(
            shown
                .lines()
                .filter_map(|it| it.split_once("Name: "))
                .map(|it| it.1),
        ));
    }
    let mut nm = Command::new("llvm-nm");
    nm.args(["--extern-only", "--defined-only", "--format=just-symbols"]);
    if !target.is_apple() {
        nm.arg("--dynamic");
    }
    let shown = run(nm.arg(shared))?;
    // Apple's compilers put a `_` before each.
    let before = if target.is_apple() { "_" } else { "" };
    Ok(names(
        shown
            .lines()
            .map(|it| it.strip_prefix(before).unwrap_or(it)),
    ))
}

/// Android's loader maps each part with rights of its own, so on a device with pages of 16 KiB no two may share one. After it has
/// linked the library it makes a part of one read-only, which then has to end where a page does or with the part.
fn pages(headers: &str) -> Result<()> {
    const PAGE: u64 = 16 << 10;
    let number = |it: &str| {
        let digits = it
            .strip_prefix("0x")
            .ok_or(format!("{it} isn't a number"))?;
        u64::from_str_radix(digits, 16).map_err(|error| format!("{it}: {error}"))
    };
    let (mut loaded, mut fixed) = (Vec::new(), Vec::new());
    for line in headers.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [
            kind @ ("LOAD" | "GNU_RELRO"),
            offset,
            start,
            _,
            _,
            size,
            ..,
            align,
        ] = words[..]
        else {
            continue;
        };
        let (offset, start, size) = (number(offset)?, number(start)?, number(size)?);
        if kind == "GNU_RELRO" {
            fixed.push(start + size);
            continue;
        }
        if number(align)? < PAGE || offset % PAGE != start % PAGE {
            return Err(format!("a part isn't aligned to a page of 16 KiB: {line}"));
        }
        loaded.push((start, start + size));
    }
    if loaded.is_empty() || fixed.is_empty() {
        return Err(format!("the library has no parts: {headers}"));
    }
    if loaded
        .windows(2)
        .any(|it| it[0].1.div_ceil(PAGE) > it[1].0 / PAGE)
    {
        return Err(format!("two parts share a page of 16 KiB: {headers}"));
    }
    let is_end = |it: &u64| it.is_multiple_of(PAGE) || loaded.iter().any(|own| own.1 == *it);
    match fixed.iter().all(is_end) {
        true => Ok(()),
        false => Err(format!(
            "what turns read-only shares a page of 16 KiB: {headers}"
        )),
    }
}
