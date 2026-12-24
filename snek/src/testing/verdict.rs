//! What the tests of a target say of its crates.

use super::Error;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

#[cfg(test)]
mod test;

/// Their tests are in other languages.
pub const BINDINGS: [&str; 1] = ["rattle2-spike"];

/// `loom` switches stacks, which AddressSanitizer takes for an overflow on ARM64 Linux, and not on a Mac. This is a model
/// without our code.
pub fn is_skipped(target: &str, name: &str, test: &str, is_arm_linux: bool) -> bool {
    is_arm_linux && (target, name, test) == ("asan", "fanout", "wakes")
}

/// Whether something failed that no test is about, such as a full disk.
pub fn is_out_of_room(output: &str) -> bool {
    [
        "No space left on device",
        "Disk quota exceeded",
        "Cannot allocate memory",
        "Too many open files",
        "Resource temporarily unavailable",
        "Input/output error",
        "Read-only file system",
        "signal: 9, SIGKILL",
        "out of memory",
    ]
    .iter()
    .any(|it| output.contains(it))
}

/// How many tests passed, as a test program says.
pub fn passed_in(output: &str) -> u64 {
    let counts = output.lines().filter_map(|line| {
        let rest = line.strip_prefix("test result: ok. ")?;
        rest.split_once(" passed")?.0.parse::<u64>().ok()
    });
    counts.fold(0, u64::saturating_add)
}

/// Whether rustdoc may find a test in this Rust: it takes any fenced or indented text in a comment for one.
pub fn has_example(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_start();
        let comment = line
            .strip_prefix("///")
            .or_else(|| line.strip_prefix("//!"));
        comment.is_some_and(|it| {
            let rest = it.trim_start_matches(' ');
            it.starts_with("     ")
                || it.starts_with('\t')
                || rest.starts_with("```")
                || rest.starts_with("~~~")
        })
    })
}

/// How the tests of some crates ended.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ended {
    /// How many passed of each crate.
    pub counts: BTreeMap<String, u64>,
    /// The crates where one failed.
    pub failed: BTreeSet<String>,
}

/// Reads the report of nextest, whose status and crates have to agree with it.
pub fn of_report(report: &str, status: i32, names: &BTreeSet<String>) -> Result<Ended, Error> {
    let wrong = |what: &str| Error(format!("nextest ended with {status}, but {what}"));
    let mut ended = Ended::default();
    if report.contains("<![CDATA[") || report.contains("<!--") {
        return Err(wrong("its report has more than plain XML"));
    }
    // In XML a `<` starts a tag wherever it is.
    for tag in report.split("<testsuite ").skip(1) {
        let tag = tag.split_once('>').map_or(tag, |it| it.0);
        let value = |name: &str| {
            let start = format!("{name}=\"");
            // No value has a quote in it.
            let found = tag.split("\" ").find_map(|it| it.strip_prefix(&start));
            let found = found.map(|it| it.trim_end_matches(['/', '"']));
            found.ok_or_else(|| wrong(&format!("its report has no `{name}` in <{tag}>")))
        };
        let count = |name| {
            let found = value(name)?.parse::<u64>();
            found.map_err(|_| wrong("its report has a count that is no number"))
        };
        let name = value("name")?;
        let name = name.split_once("::").map_or(name, |it| it.0).to_owned();
        let bad = count("errors")?.saturating_add(count("failures")?);
        let left = bad.saturating_add(count("skipped")?);
        let good = count("tests")?.saturating_sub(left);
        if bad > 0 {
            ended.failed.insert(name.clone());
        }
        let all = ended.counts.entry(name).or_default();
        *all = all.saturating_add(good);
    }
    if let Some(it) = ended.counts.keys().find(|it| !names.contains(*it)) {
        return Err(wrong(&format!(
            "its report has `{it}`, which nobody asked for"
        )));
    }
    if (status != 0) == ended.failed.is_empty() {
        let failed: Vec<_> = ended.failed.iter().cloned().collect();
        return Err(wrong(&format!("in its report {failed:?} failed")));
    }
    Ok(ended)
}

/// Those of these crates that passed, and what is wrong with those of which no test ran.
pub fn judge(
    names: &BTreeSet<String>,
    ended: &Ended,
    is_only_built: bool,
) -> (Vec<String>, Vec<String>) {
    let (mut passed, mut problems) = (vec![], vec![]);
    for name in names.iter().filter(|it| !ended.failed.contains(*it)) {
        let has_run = ended.counts.get(name).is_some_and(|it| *it > 0);
        if is_only_built || has_run || BINDINGS.contains(&name.as_str()) {
            passed.push(name.clone());
        } else {
            problems.push(format!("{name} has no test that ran"));
        }
    }
    (passed, problems)
}

/// Whether a build failed because `mir2rs` refuses this crate for a machine with 32 bits.
pub fn is_refusal(name: &str, output: &str) -> bool {
    output.contains(&format!(
        "Rattle proved `{name}` only for x86_64-linux, which has 64 bits"
    ))
}
