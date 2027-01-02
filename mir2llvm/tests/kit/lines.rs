//! What a symbolizer says of a library with debug information, and what the source says of the same lines.
//!
//! The library's lines come from Rattle's compiler, by way of `lines.txt`. The other side here is only the text of the `.rt` files: the
//! line from which `c_abi_first` is called has to have `raw::first(` in it, wherever that is.

use super::tools::{self, LIMIT, run, run_within};
use super::{Crate, platforms};
use mir2llvm::library::{Built, Library};
use mir2llvm::{NativeOptions, NativeTarget};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

/// The functions in C that `c_abi` calls, and how it writes that.
const CALLS: [(&str, &str); 6] = [
    ("mir2llvm_call", "raw::call("),
    ("c_abi_is_odd", "raw::is_odd("),
    ("c_abi_first", "raw::first("),
    ("c_abi_later", "raw::later("),
    ("c_abi_swapped", "raw::swapped("),
    ("c_abi_shifted", "raw::shifted("),
];

/// A function at an address: the one that is there, or one that LLVM put that into.
#[derive(Clone, Debug)]
struct Frame {
    function: String,
    file: String,
    /// `None` if the library says that it isn't known.
    line: Option<usize>,
}

/// The texts of the files that debug information names.
struct Sources<'t> {
    root: &'t Path,
    texts: BTreeMap<String, Vec<String>>,
}

impl<'t> Sources<'t> {
    fn new(root: &'t Path) -> Self {
        Sources {
            root,
            texts: BTreeMap::new(),
        }
    }

    fn lines(&mut self, file: &str) -> Result<&[String]> {
        if !self.texts.contains_key(file) {
            let text = std::fs::read_to_string(self.root.join(file));
            let text = text.map_err(|it| format!("no source is called {file}: {it}"))?;
            let lines = text.lines().map(String::from).collect();
            self.texts.insert(file.into(), lines);
        }
        Ok(&self.texts[file])
    }

    /// The numbers of the function's lines, from the one with its name to the one with its last `}`.
    fn function(&mut self, file: &str, path: &str) -> Result<(usize, usize)> {
        let lines = self.lines(file)?;
        let start = format!("fn {}(", super::end(path));
        let mut found = (0..lines.len()).filter(|it| lines[*it].contains(&start));
        let (Some(first), None) = (found.next(), found.next()) else {
            return Err(format!("{file} has not one function {path}"));
        };
        let indent = lines[first].len() - lines[first].trim_start().len();
        let end = format!("{}}}", " ".repeat(indent));
        let last = (first..lines.len()).find(|it| lines[*it] == end);
        let last = last.ok_or(format!("{file} has no end of {path}"))?;
        Ok((first + 1, last + 1))
    }

    /// Refuses a frame that can't be right. Of Rattle's own library, whose source isn't here, only the file is looked at.
    fn check(&mut self, frame: &Frame) -> Result<()> {
        let Frame {
            function,
            file,
            line,
        } = frame;
        let is_right = match line {
            Some(line) if file.starts_with("rattle/") && file.ends_with(".rt") => {
                let (first, last) = self.function(file, function)?;
                (first..=last).contains(line)
            }
            // The runtime is `mir2llvm`'s own, and the headers are clang's.
            Some(_) => ["library/", "rattle/", "mir2llvm/src/", "clang/"]
                .iter()
                .any(|it| file.starts_with(it)),
            None => !file.starts_with('/') && !file.contains(':'),
        };
        match is_right {
            true => Ok(()),
            false => Err(format!("{function} has no line {line:?} in {file}")),
        }
    }

    /// What the source calls the function's parameters. None of them is a pattern.
    fn parameters(&mut self, file: &str, path: &str) -> Result<Vec<String>> {
        let (first, last) = self.function(file, path)?;
        let text = self.lines(file)?[first - 1..last].join(" ");
        let list = text.split_once('(').map(|it| it.1).unwrap_or_default();
        let (mut names, mut depth, mut start) = (Vec::new(), 0, 0);
        for (at, it) in list.char_indices() {
            match it {
                '(' | '[' | '<' => depth += 1,
                ')' if depth == 0 => {
                    names.push(&list[start..at]);
                    break;
                }
                ')' | ']' | '>' => depth -= 1,
                ',' if depth == 0 => {
                    names.push(&list[start..at]);
                    start = at + 1;
                }
                _ => {}
            }
        }
        let name = |it: &&str| {
            let name = it.split_once(':')?.0.trim();
            Some(name.strip_prefix("mut ").unwrap_or(name).to_string())
        };
        Ok(names.iter().filter_map(name).collect())
    }

    /// The text of the line in `c_abi` that these frames lead to, and the function that has it.
    fn text(&mut self, frames: &[Frame]) -> Result<(String, String)> {
        let is_own = |it: &&Frame| it.function.starts_with("c_abi::");
        let frame = frames.iter().find(is_own);
        let frame = frame.ok_or(format!("nothing of c_abi is in {frames:?}"))?;
        let lines = self.lines(&frame.file)?;
        let text = frame.line.and_then(|it| lines.get(it - 1));
        let text = text.ok_or(format!("{} is at no line", frame.function))?;
        Ok((frame.function.clone(), text.trim().into()))
    }
}

/// The code of a library.
struct Code {
    /// What is at each instruction, the innermost first.
    frames: BTreeMap<u64, Vec<Frame>>,
    /// Each instruction that goes to a function, and the address of that.
    calls: Vec<(u64, u64)>,
}

impl Code {
    fn read(shared: &Path, folder: &Path) -> Result<Code> {
        let mut dump = Command::new("llvm-objdump");
        dump.args(["-d", "--no-show-raw-insn", "--no-leading-headers"]);
        let (mut all, mut calls) = (Vec::new(), Vec::new());
        for line in run(dump.arg(shared))?.lines() {
            let Some((address, rest)) = line.split_once(":  ") else {
                continue;
            };
            let Ok(address) = u64::from_str_radix(address.trim(), 16) else {
                continue;
            };
            let mut words = rest.split_whitespace();
            let does = words.next().unwrap_or_default();
            if does.starts_with("nop") || does == "int3" {
                // What fills the space between two functions is in neither.
                continue;
            }
            all.push(address);
            if ["b", "bl", "call", "callq", "jmp", "jmpq"].contains(&does)
                && let Some(to) = words.next().and_then(|it| it.strip_prefix("0x"))
                && let Ok(to) = u64::from_str_radix(to, 16)
            {
                calls.push((address, to));
            }
        }
        let frames = symbolize(shared, folder, &all)?;
        if calls.is_empty() {
            return Err(format!("{} calls nothing", shared.display()));
        }
        Ok(Code { frames, calls })
    }

    fn at(&self, address: u64) -> &[Frame] {
        self.frames.get(&address).map_or(&[], Vec::as_slice)
    }

    /// The instruction before the one at this address, if both are the library's.
    fn before(&self, address: u64) -> Option<u64> {
        self.frames.get(&address)?;
        self.frames.range(..address).next_back().map(|it| *it.0)
    }

    /// The places from which this function is called.
    fn callers(&self, function: &str) -> Vec<&[Frame]> {
        let is_in = |at: u64| {
            let own = self.at(at).last();
            own.is_some_and(|it| it.function == function)
        };
        // One from inside is a jump past a part of it.
        let is_there = |it: &&(u64, u64)| is_in(it.1) && !is_in(it.0);
        let all = self.calls.iter().filter(is_there);
        all.map(|it| self.at(it.0)).collect()
    }
}

/// What `llvm-symbolizer` says of these addresses. It gets only the library, so it has to find the rest by what that says.
fn symbolize(shared: &Path, folder: &Path, all: &[u64]) -> Result<BTreeMap<u64, Vec<Frame>>> {
    let list: String = all.iter().map(|it| format!("{it:#x}\n")).collect();
    let list = tools::save(folder.join("addresses.txt"), &list)?;
    let mut symbolizer = Command::new("llvm-symbolizer");
    symbolizer.arg("--output-style=JSON");
    symbolizer.arg(format!("--obj={}", shared.display()));
    symbolizer.arg(format!("@{}", list.display()));
    // Otherwise it may ask a server for symbols.
    symbolizer.env_remove("DEBUGINFOD_URLS");
    let said = run_within(&mut symbolizer, LIMIT)?;
    let said: Vec<Value> = serde_json::from_str(&said).map_err(|it| format!("{it}: {said}"))?;
    if said.len() != all.len() {
        return Err("the symbolizer left out some addresses".into());
    }
    let frame = |it: &Value| {
        let text = |key: &str| it[key].as_str().unwrap_or_default().replace('\\', "/");
        let file = text("FileName");
        Frame {
            function: text("FunctionName"),
            file: file.strip_prefix("./").unwrap_or(&file).into(),
            line: it["Line"]
                .as_u64()
                .filter(|it| *it > 0)
                .map(|it| it as usize),
        }
    };
    let frames = said.iter().map(|it| {
        let all = it["Symbol"].as_array().into_iter().flatten();
        all.map(frame).collect()
    });
    Ok(all.iter().copied().zip(frames).collect())
}

/// Compares each instruction of a library with the source, and says how many have a line.
pub fn check(root: &Path, folder: &Path, target: NativeTarget) -> Result<String> {
    let options = |level| NativeOptions {
        facts: mir2llvm::Facts::ALL,
        is_checked: level == 0,
        has_debug: true,
        ..NativeOptions::new(target)
    };
    let (mut known, mut all) = (0, 0);
    for level in [0, 3] {
        // The library lies where its symbols are, and those of no other are there.
        let own = folder.join(format!("O{level}"));
        let (built, _) = platforms::shipped(root, "ours", &own, level, &options(level))?;
        let code = Code::read(&built.shared, &own)?;
        calls(root, &code, level)?;
        is_private(root, &built)?;
        if level == 0 {
            names(root, &built)?;
        }
        for frames in code.frames.values() {
            all += 1;
            known += usize::from(frames.iter().any(|it| it.line.is_some()));
        }
    }
    let code = spike(root, &folder.join("spike"), &options(0))?;
    statements(root, &code)?;
    Ok(format!(" ({known} of {all} instructions have a line)"))
}

/// Looks at each call to C, and at each frame.
fn calls(root: &Path, code: &Code, level: u32) -> Result<()> {
    let mut sources = Sources::new(root);
    let mut seen = BTreeSet::new();
    let mut is_inlined = false;
    for (from, to) in &code.calls {
        let Some(called) = code.at(*to).last() else {
            continue;
        };
        let mut own = CALLS.iter().filter(|it| it.0 == called.function);
        let Some((name, written)) = own.next() else {
            continue;
        };
        let frames = code.at(*from);
        if frames.last().is_some_and(|it| it.function == *name) {
            // It jumps within itself.
            continue;
        }
        // Without optimizations, what stands for C's function in MIR is a function too, and the source's line is where that is called.
        let places = match frames {
            [only] if only.function.starts_with("c_abi_raw::") => code.callers(&only.function),
            _ => vec![frames],
        };
        for frames in places {
            let (function, text) = sources.text(frames)?;
            if !text.contains(written) {
                return Err(format!(
                    "{function} calls {name} at a line that has no `{written}`: {text}"
                ));
            }
            seen.insert(*name);
            is_inlined |= frames.last().is_some_and(|it| it.function != function);
        }
    }
    // Optimized, the runtime is in what calls it, and debuggers still have to say from where.
    if level > 0 {
        for frames in code.frames.values() {
            for (index, inner) in frames.iter().enumerate() {
                let own = CALLS.iter().find(|it| it.0 == inner.function);
                let (Some((name, written)), outer @ [_, ..]) = (own, &frames[index + 1..]) else {
                    continue;
                };
                let (function, text) = sources.text(outer)?;
                if !text.contains(written) {
                    return Err(format!(
                        "{function} has {name} at a line that has no `{written}`: {text}"
                    ));
                }
                seen.insert(*name);
            }
        }
    }
    if seen.len() != CALLS.len() {
        return Err(format!("only {seen:?} are called"));
    }
    if is_inlined != (level > 0) {
        return Err(format!(
            "at -O{level} a function in another is shown: {is_inlined}"
        ));
    }
    let all = code.frames.values().flatten();
    all.into_iter().try_for_each(|it| sources.check(it))
}

/// Compares what `lines.c` printed of this library with the source: the system's own way up from C through each of two functions.
pub fn check_trace(root: &Path, shared: &Path, said: &str) -> Result<()> {
    let folder = shared.parent().ok_or("a library in no folder")?;
    let code = Code::read(shared, folder)?;
    let export = export(shared, "c_abi_nth")?;
    let mut sources = Sources::new(root);
    for name in ["crowded", "nth"] {
        let mut lines = said.lines().skip_while(|it| *it != name).skip(1);
        let mut found = Vec::new();
        while let Some(it) = lines.next().and_then(|it| it.strip_prefix("frame ")) {
            let from = u64::from_str_radix(it, 16).map_err(|error| format!("{it}: {error}"))?;
            // Where the function goes on is after the call, which may be another line's.
            let call = code.before(export.wrapping_add(from));
            // The program's own functions are somewhere else.
            found.extend(call.map(|it| code.at(it)));
        }
        found
            .iter()
            .copied()
            .flatten()
            .try_for_each(|it| sources.check(it))?;
        let path = format!("c_abi::{name}");
        let mut own = found
            .iter()
            .filter(|it| it.iter().any(|it| it.function == path));
        let (Some(frames), None) = (own.next(), own.next()) else {
            return Err(format!("{path} isn't there once: {found:?}"));
        };
        let (_, text) = sources.text(frames)?;
        if !text.contains("raw::call(") {
            return Err(format!(
                "{path} calls C at a line that has no `raw::call(`: {text}"
            ));
        }
    }
    Ok(())
}

/// The address of an export, as the library's own headers have it.
fn export(shared: &Path, name: &str) -> Result<u64> {
    let mut command;
    let is_windows = shared.extension().is_some_and(|it| it == "dll");
    if is_windows {
        command = Command::new("llvm-readobj");
        command.args(["--file-headers", "--coff-exports"]);
    } else {
        command = Command::new("llvm-nm");
        command.args(["--extern-only", "--defined-only", "--format=posix"]);
    }
    let shown = run(command.arg(shared))?;
    let hex = |it: &str| u64::from_str_radix(it.trim().trim_start_matches("0x"), 16).ok();
    let found = if is_windows {
        let after = |text: &'_ str, words: &str| {
            let rest = text.split_once(words)?.1;
            hex(rest.lines().next()?)
        };
        let own = shown.split_once(&format!("Name: {name}\n")).map(|it| it.1);
        let base = after(&shown, "ImageBase: ");
        own.and_then(|it| after(it, "RVA: "))
            .zip(base)
            .map(|it| it.0 + it.1)
    } else {
        // Such as `_c_abi_nth T b64`.
        let mut all = shown
            .lines()
            .map(|it| it.split_whitespace().collect::<Vec<_>>());
        let own = all.find(|it| {
            it.first()
                .is_some_and(|it| it.trim_start_matches('_') == name)
        });
        own.and_then(|it| hex(it.get(2)?))
    };
    found.ok_or(format!("{} doesn't export {name}", shared.display()))
}

/// Compares the parameters that a debugger names with those that the source has. PDB leaves out one whose value isn't known.
fn names(root: &Path, built: &Built) -> Result<()> {
    let symbols = built.symbols.as_ref().ok_or("a library without symbols")?;
    let is_windows = symbols.extension().is_some_and(|it| it == "pdb");
    let mut dump = Command::new(if is_windows {
        "llvm-pdbutil"
    } else {
        "llvm-dwarfdump"
    });
    if is_windows {
        dump.args(["dump", "--symbols"]);
    }
    let shown = run(dump.arg(symbols))?;
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut kind, mut function) = ("", String::new());
    for line in shown.lines() {
        // Such as `    1156 | S_LOCAL [size = 20] `values``, and in DWARF the name comes some lines after `DW_TAG_`.
        let name = if is_windows {
            let words: Vec<&str> = line.split_whitespace().collect();
            let Some(own) = words.get(2).filter(|it| it.starts_with("S_")) else {
                continue;
            };
            kind = own;
            line.split('`').nth(1)
        } else if line.starts_with("0x") {
            kind = line.split_once("DW_TAG_").map_or("", |it| it.1);
            None
        } else {
            let name = line.trim().strip_prefix("DW_AT_name\t(\"");
            name.and_then(|it| it.strip_suffix("\")"))
        };
        let Some(name) = name else {
            continue;
        };
        match kind {
            "S_GPROC32" | "S_LPROC32" | "subprogram" => function = name.into(),
            "S_LOCAL" | "formal_parameter" => {
                let own = found.entry(function.clone()).or_default();
                own.push(name.into());
            }
            _ => {}
        }
    }
    let mut sources = Sources::new(root);
    let own: Vec<_> = found
        .iter()
        .filter(|it| it.0.starts_with("c_abi::"))
        .collect();
    if own.len() != 8 {
        return Err(format!(
            "not each function of c_abi has parameters: {own:?}"
        ));
    }
    for (path, own) in own {
        let mut wanted = sources.parameters("rattle/c_abi/src/lib.rt", path)?;
        if is_windows {
            wanted.retain(|it| it != "visit");
        }
        if *own != wanted {
            return Err(format!(
                "{path} has other parameters than {wanted:?}: {own:?}"
            ));
        }
    }
    Ok(())
}

/// Status token emitted by `run.sh` when [`DEBUGGER`] sees that GDB is absent on the target host.
pub const NO_DEBUGGER: &str = "no-debugger";

/// Has GDB do [`DEBUGGED`] with a program, or signals absence via `MIR2LLVM_NO_DEBUGGER` and exit 127.
pub const DEBUGGER: &str = "\
#!/usr/bin/env bash
if ! command -v gdb >/dev/null 2>&1; then
	if [ -n \"${MIR2LLVM_NO_DEBUGGER:-}\" ]; then
		: >\"$MIR2LLVM_NO_DEBUGGER\"
	else
		printf 'gdb is missing\\n' >&2
	fi
	exit 127
fi
exec gdb -nx -batch -x \"$PWD/debugger.gdb\" \"$PWD/PROGRAM\"
";

/// It stops in both functions that call back to C and shows the parameters. It goes through one by lines, and through the other to C.
pub const DEBUGGED: &str = "\
set pagination off
set debuginfod enabled off
set breakpoint pending on
set width 0
break c_abi::crowded
break c_abi::nth
break visits
disable 3
run
info args
next
next
next
enable 3
continue
info args
continue
backtrace
";

/// Compares what GDB said with the source, and with what `lines.c` passes. At the start of a function each value is still known, and
/// without optimizations it goes through all lines.
pub fn check_debugger(root: &Path, said: &str, level: u32) -> Result<()> {
    let mut sources = Sources::new(root);
    let file = "rattle/c_abi/src/lib.rt";
    let calls = [
        (
            "crowded",
            vec![
                "a = 1",
                "b = 2",
                "c = 3",
                "d = 4",
                "sample = {_0 = 5, _1 = 0, _2 = 0}",
            ],
        ),
        ("nth", vec!["index = 1"]),
    ];
    let mut rest = said;
    for (name, values) in calls {
        let path = format!("c_abi::{name}");
        let stop = format!(", {path} (");
        let (_, after) = rest
            .split_once(&stop)
            .ok_or(format!("GDB doesn't stop in {path}: {said}"))?;
        rest = after;
        let next = after.split_once(", c_abi::nth (");
        let own = next.map_or(after, |it| it.0);
        for it in &values {
            if !own.lines().any(|line| line == *it) {
                return Err(format!(
                    "GDB has other parameters than `{it}` in {path}: {own}"
                ));
            }
        }
        for it in sources.parameters(file, &path)? {
            if !own
                .lines()
                .any(|line| line.starts_with(&format!("{it} = ")))
            {
                return Err(format!("GDB doesn't name {it} in {path}: {own}"));
            }
        }
        if level > 0 {
            continue;
        }
        if name == "nth" {
            // Such as `#3  0x… in c_abi::nth (…) at rattle/c_abi/src/lib.rt:40`.
            let mut frames = own
                .lines()
                .filter(|it| it.starts_with('#') && it.contains(&path));
            let place = frames
                .next()
                .and_then(|it| it.rsplit_once(") at ")?.1.rsplit_once(':'));
            let (file, line) = place.ok_or(format!("GDB has no line of {path}: {own}"))?;
            let line: usize = line.parse().map_err(|it| format!("{line}: {it}"))?;
            let text = sources.lines(file)?.get(line - 1);
            if !text.is_some_and(|it| it.contains("raw::call(")) {
                return Err(format!(
                    "GDB sees C called at a line that has no `raw::call(`: {own}"
                ));
            }
            continue;
        }
        // It shows a line as its number and a tab, and its text if it finds the source, which isn't there.
        let step = |it: &str| it.split_once('\t')?.0.rsplit(' ').next()?.parse().ok();
        let steps: Vec<usize> = own.lines().filter_map(step).collect();
        let (first, last) = sources.function(file, &path)?;
        let is_inside = steps.iter().all(|it| (first..=last).contains(it));
        let is_onward = steps.windows(2).all(|it| it[0] < it[1]);
        if steps.len() != 4 || !is_inside || !is_onward {
            return Err(format!(
                "GDB goes from line to line in {path} by {steps:?}: {own}"
            ));
        }
    }
    Ok(())
}

/// Refuses a file that says where it was made.
fn is_private(root: &Path, built: &Built) -> Result<()> {
    let root = root.to_string_lossy();
    let places = [root.as_ref(), "/nix/store/"];
    let mut left: Vec<PathBuf> = [&built.shared, &built.archive].map(PathBuf::from).into();
    left.extend(built.import.iter().chain(&built.symbols).cloned());
    while let Some(path) = left.pop() {
        let error = |it: std::io::Error| format!("{}: {it}", path.display());
        if path.is_dir() {
            for it in std::fs::read_dir(&path).map_err(error)? {
                left.push(it.map_err(error)?.path());
            }
            continue;
        }
        let bytes = std::fs::read(&path).map_err(error)?;
        let has = |it: &&&str| bytes.windows(it.len()).any(|own| own == it.as_bytes());
        if let Some(it) = places.iter().find(has) {
            return Err(format!("{} says that it was made in {it}", path.display()));
        }
    }
    Ok(())
}

/// Functions of `spike`, which call nothing and have loops and branches in place of that.
fn spike(root: &Path, folder: &Path, options: &NativeOptions) -> Result<Code> {
    let own = Crate::read(&root.join("rattle/spike"))?;
    let exports = ["spike::sum", "spike::tally"].map(String::from);
    let library = Library {
        name: "spike",
        root,
        modules: vec![own.module(&exports, options)?],
        sources: Vec::new(),
        drivers: Default::default(),
        exports: exports.iter().map(|it| mir2llvm::symbol(it)).collect(),
        host: BTreeSet::new(),
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level: 0,
        limit: LIMIT,
    };
    let built = library.build(options, folder)?;
    Code::read(&built.shared, folder)
}

/// Without optimizations, each statement of these functions is there, and nothing else has their lines.
fn statements(root: &Path, code: &Code) -> Result<()> {
    let mut sources = Sources::new(root);
    for name in ["spike::sum", "spike::tally"] {
        let own = code.frames.values().flatten();
        let own: Vec<&Frame> = own.filter(|it| it.function == name).collect();
        let known: BTreeSet<usize> = own.iter().filter_map(|it| it.line).collect();
        let file = &own.first().ok_or(format!("{name} is nowhere"))?.file;
        let (first, last) = sources.function(file, name)?;
        let lines = sources.lines(file)?;
        for line in first..=last {
            let text = lines[line - 1].trim();
            if text.ends_with(';') && !known.contains(&line) {
                return Err(format!("nothing of {name} is at line {line}: {text}"));
            }
        }
        // The signature takes nothing by itself, and neither does what is proven.
        let is_code = |it: &&usize| {
            let text = lines[**it - 1].trim();
            text.is_empty()
                || ["//", "requires", "ensures"]
                    .iter()
                    .any(|it| text.starts_with(it))
        };
        if let Some(line) = known.iter().find(|it| !(first..=last).contains(*it)) {
            return Err(format!("{name} has no line {line} in {file}"));
        }
        if let Some(line) = known.iter().find(is_code) {
            return Err(format!("{name} has nothing at line {line} in {file}"));
        }
    }
    code.frames
        .values()
        .flatten()
        .try_for_each(|it| sources.check(it))
}
