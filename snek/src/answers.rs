//! What `rattle/print.sh` prints of a proven program, and what the interpreter gives for it.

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
    /// Each function that the interpreter runs, and the name of the file with what that gives.
    pub fn ran(&self) -> impl Iterator<Item = (&String, String)> {
        let answers = self.interpreted.iter();
        let answers = answers.map(|it| (it, format!("{}.txt", short(it))));
        answers.chain(self.calls.iter().map(|it| (it, "calls.txt".to_owned())))
    }

    /// Whether what the interpreter does decides any of its files. It gives `calls.txt` too. One that is only shown has its MIR
    /// beside those answers.
    pub fn is_run(&self) -> bool {
        !self.shown.is_empty() || self.ran().next().is_some()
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

/// The function that a line of `calls.txt` calls.
fn called(line: &str) -> Option<&str> {
    let (name, _) = line.strip_prefix("{\"call\":\"")?.split_once('"')?;
    Some(name)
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
