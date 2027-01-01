//! What the tests of a target say of its crates.

use super::Error;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

#[cfg(test)]
mod test;

/// `loom` switches stacks, which AddressSanitizer takes for an overflow on ARM64 Linux and macOS. These are models without our
/// code, and the surrounding crate tests still run.
pub fn skip_reason(
    target: &str,
    name: &str,
    test: &str,
    is_arm_linux: bool,
) -> Option<&'static str> {
    if is_arm_linux && (target, name, test) == ("asan", "fanout", "wakes") {
        Some("loom's stack switching is an AddressSanitizer false positive on ARM64 Linux")
    } else if !is_arm_linux
        && cfg!(all(target_os = "macos", target_arch = "aarch64"))
        && matches!(
            (target, name, test),
            ("asan", "fanout", "wakes") | ("asan", "lock_free", "swaps")
        )
    {
        Some(
            "loom's stack switching reports a stack-buffer-overflow under ARM64 macOS AddressSanitizer",
        )
    } else {
        None
    }
}

pub fn is_skipped(target: &str, name: &str, test: &str, is_arm_linux: bool) -> bool {
    skip_reason(target, name, test, is_arm_linux).is_some()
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

/// Whether rustdoc may find a test in this Rust: it takes for one any indented text in a comment, and any fenced text that isn't said
/// to be something else. In doubt there is one, as rustdoc then looks itself.
pub fn has_example(text: &str) -> bool {
    // The kind of comment, and the character and length of the fence that is open in it.
    let mut open: Option<(&str, char, usize)> = None;
    for line in text.lines() {
        let line = line.trim_start();
        let Some((kind, comment)) = line.split_at_checked(3) else {
            open = None;
            continue;
        };
        if !matches!(kind, "///" | "//!") {
            open = None;
            continue;
        }
        let fence = fence(comment);
        if let Some((_, mark, length)) = open.filter(|it| it.0 == kind) {
            let is_end = fence.is_some_and(|it| it.0 == mark && it.1 >= length && it.2.is_empty());
            if is_end {
                open = None;
            }
            continue;
        }
        open = None;
        if comment.starts_with("     ") || comment.starts_with('\t') {
            return true;
        }
        if let Some((mark, length, language)) = fence {
            if is_rust(language) {
                return true;
            }
            open = Some((kind, mark, length));
        }
    }
    false
}

/// The character and length of the fence that a line of a comment is, and what it says after that.
fn fence(comment: &str) -> Option<(char, usize, &str)> {
    let text = comment.trim();
    let mark = text.chars().next().filter(|it| matches!(it, '`' | '~'))?;
    let rest = text.trim_start_matches(mark);
    let length = text.len().saturating_sub(rest.len());
    // Text with a backtick after it is code within a line.
    let is_fence = length >= 3 && !(mark == '`' && rest.contains('`'));
    is_fence.then(|| (mark, length, rest.trim()))
}

/// Whether rustdoc may compile what is fenced with this. It compiles what has no word that it doesn't know, or one that is only
/// for Rust.
fn is_rust(language: &str) -> bool {
    // Its classes and remarks, which say nothing of the language.
    if language.contains(['{', '(']) {
        return true;
    }
    let words = || language.split([',', ' ', '\t']).filter(|it| !it.is_empty());
    if words().any(|it| it == "ignore") {
        return false;
    }
    let is_known = |it: &str| {
        let is_error = it
            .strip_prefix('E')
            .is_some_and(|it| it.len() == 4 && it.bytes().all(|it| it.is_ascii_digit()));
        // `ignore-` is only for some targets.
        is_error
            || it.starts_with("edition")
            || it.starts_with("ignore-")
            || matches!(
                it,
                "rust"
                    | "should_panic"
                    | "no_run"
                    | "compile_fail"
                    | "test_harness"
                    | "standalone_crate"
            )
    };
    words().next().is_none() || words().any(is_known)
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
        if is_only_built || has_run {
            passed.push(name.clone());
        } else {
            problems.push(format!("{name} has no test that ran"));
        }
    }
    (passed, problems)
}

/// Whether the target refused this crate for the intended reason.
pub fn is_refusal(name: &str, output: &str) -> bool {
    match name {
        "boundary" => {
            output.contains("mir2rs requires 64-bit atomics to have the alignment of u64")
        }
        "wire_simd" => {
            output.contains("mir2rs refuses wasm32 +simd128 on this rustc")
                && output.contains("https://github.com/kixel-ai/snek/issues/887")
        }
        "mir2rs_portability" => {
            output.contains("mir2rs requires SSE2 on 32-bit x86 to avoid x87 double rounding")
        }
        _ => output.contains(&format!(
            "Rattle proved `{name}` only for x86_64-linux, which is 64-bit little-endian"
        )),
    }
}
