//! What `rattle/print.sh` prints of a proven program: the MIR to translate and its interface.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(test)]
mod test;

/// What of a program is printed, and run in the interpreter. The `[rs]`, the `[c]` or the `[js]` of a `snek.toml` has these lists.
#[derive(Debug, Clone, Default)]
pub struct Wanted {
    /// The functions whose MIR is there only to read.
    pub shown: Vec<String>,
    /// Those that safe Rust can call.
    pub exports: Vec<String>,
    /// Those that the interpreter runs.
    pub interpreted: Vec<String>,
    /// The one that prints `calls.txt`, if any does.
    pub calls: Option<String>,
}

/// What the file with a function's answers is called, without the extension.
pub fn short(function: &str) -> &str {
    function.rsplit("::").next().unwrap_or(function)
}

impl Wanted {
    /// The names of the files that are printed, in order.
    pub fn files(&self) -> Vec<String> {
        let shown = (!self.shown.is_empty()).then(|| "shown.mir".to_owned());
        let fixed = ["program.mir", "interface.txt"].map(ToOwned::to_owned);
        shown.into_iter().chain(fixed).collect()
    }

    /// Each function that the interpreter runs, and the name of the file with what that gives.
    pub fn ran(&self) -> impl Iterator<Item = (&String, String)> {
        let answers = self.interpreted.iter();
        let answers = answers.map(|it| (it, format!("{}.txt", short(it))));
        answers.chain(self.calls.iter().map(|it| (it, "calls.txt".to_owned())))
    }

    /// The exports that no line of `calls.txt` calls. The interpreter's answers are calls of those that it ran.
    pub fn uncalled(&self, calls: &str) -> Vec<&str> {
        let called: BTreeSet<_> = calls.lines().filter_map(called).collect();
        let is_called =
            |it: &&String| self.interpreted.contains(it) || called.contains(&*name_in_rust(it));
        let left = self.exports.iter().filter(|it| !is_called(it));
        left.map(String::as_str).collect()
    }
}

/// The first line of `calls.txt` that isn't JSON, as one with a value that its script didn't name.
pub fn malformed(calls: &str) -> Option<&str> {
    let is_json = |it: &&str| serde_json::from_str::<serde::de::IgnoredAny>(it).is_ok();
    calls.lines().find(|it| !is_json(it))
}

/// The function that a line of `calls.txt` calls, without the types that `push<u8>` has.
fn called(line: &str) -> Option<&str> {
    let (name, _) = line.strip_prefix("{\"call\":\"")?.split_once('"')?;
    name.split('<').next()
}

/// `Reader::next` for `boundary::owned::impl-Reader-a::next`, and `cut` for `boundary::crossing::cut`.
fn name_in_rust(path: &str) -> String {
    let (module, name) = path.rsplit_once("::").unwrap_or(("", path));
    let last = module.rsplit("::").next().unwrap_or(module);
    match last.strip_prefix("impl-") {
        Some(it) => format!("{}::{name}", it.split('-').next().unwrap_or(it)),
        None => name.to_owned(),
    }
}

/// Splits what was printed into these files, or says which one isn't there in its place.
pub fn split<'a>(printed: &'a str, files: &[String]) -> Result<Vec<(String, &'a str)>, String> {
    let (mut rest, mut found) = (printed, Vec::new());
    for (index, file) in files.iter().enumerate() {
        rest = rest
            .strip_prefix(&format!("== {file}\n"))
            .ok_or_else(|| format!("no `{file}` in its place"))?;
        let end = match files.get(index.saturating_add(1)) {
            Some(next) => rest
                .find(&format!("\n== {next}\n"))
                .map(|it| it.saturating_add(1))
                .or_else(|| rest.starts_with(&format!("== {next}\n")).then_some(0))
                .ok_or_else(|| format!("no `{next}` after `{file}`"))?,
            None => rest.len(),
        };
        let (text, later) = rest.split_at_checked(end).unwrap_or((rest, ""));
        if text.starts_with("== ") || text.contains("\n== ") {
            return Err(format!("a file that nobody asked for after `{file}`"));
        }
        found.push((file.clone(), text));
        rest = later;
    }
    Ok(found)
}
