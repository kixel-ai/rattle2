//! What `rattle/print.sh` prints of a proven program: the MIR to translate and its interface.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(test)]
mod test;

/// What of a program is printed, and run in the interpreter. The `[rs]` of a `snek.toml` has these lists.
#[derive(Debug, Clone, Default)]
pub struct Wanted {
    /// The functions whose MIR is there only to read.
    pub shown: Vec<String>,
    /// Those that safe Rust can call.
    pub exports: Vec<String>,
    /// Those that the interpreter runs.
    pub interpreted: Vec<String>,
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
