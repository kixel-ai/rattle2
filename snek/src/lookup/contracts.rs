//! Reads the contracts of the functions in Rattle's own library.

use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// What starts a clause. Some also have a `*` behind.
const CLAUSES: [&str; 8] = [
    "requires",
    "ensures",
    "panics_only_if",
    "total_if",
    "decreases",
    "io",
    "ghosts",
    "where",
];

/// A function with what it asks and gives.
#[derive(Debug, Serialize)]
pub struct Contract {
    #[serde(rename = "fn")]
    pub name: String,
    /// Such as `core::slice`.
    pub module: String,
    /// The `impl` or the `trait` that it is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// All of it but its body.
    pub text: String,
    pub file: String,
    pub line: usize,
    /// The crate that has it, if that isn't one of Rattle's own library.
    #[serde(rename = "crate", skip_serializing_if = "Option::is_none")]
    pub crate_name: Option<String>,
}

/// Those of all functions in this folder that have a `requires` or an `ensures`.
pub fn read(module: &str, folder: &Path) -> Result<Vec<Contract>> {
    let mut found = Vec::new();
    let failed = || format!("can't read {}", folder.display());
    for entry in fs::read_dir(folder).with_context(failed)? {
        let path = entry.with_context(failed)?.path();
        let Some(stem) = path.file_stem().and_then(|it| it.to_str()) else {
            continue;
        };
        // Many are links, which this follows.
        if path.is_dir() {
            if stem != "tests" {
                found.append(&mut read(&format!("{module}::{stem}"), &path)?);
            }
        } else if path.extension().is_some_and(|it| it == "rt") {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("can't read {}", path.display()))?;
            let module = match stem {
                "lib" => module.to_owned(),
                _ => format!("{module}::{stem}"),
            };
            found.append(&mut of_file(&module, &path.display().to_string(), &text));
        }
    }
    Ok(found)
}

/// The same for a crate with these files, by their paths in this folder.
pub fn of_crate(
    name: &str,
    folder: &Path,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<Contract>> {
    let mut found = Vec::new();
    for (path, bytes) in files {
        let inside = path
            .strip_prefix("src/")
            .and_then(|it| it.strip_suffix(".rt"));
        let Some(inside) = inside else {
            continue;
        };
        let mut module: Vec<_> = [name].into_iter().chain(inside.split('/')).collect();
        if module.last() == Some(&"lib") {
            module.pop();
        }
        if inside.starts_with("tests/") || inside.contains("/tests/") {
            continue;
        }
        let whole = folder.join(path).display().to_string();
        let text = str::from_utf8(bytes).with_context(|| format!("{whole} isn't UTF-8"))?;
        let of_file = of_file(&module.join("::"), &whole, text).into_iter();
        found.extend(of_file.map(|it| Contract {
            crate_name: Some(name.to_owned()),
            ..it
        }));
    }
    Ok(found)
}

fn indent_of(line: &str) -> usize {
    line.len().saturating_sub(line.trim_start().len())
}

/// The name of the function that this line starts, if it starts one.
pub(super) fn function(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    let is_before = |it: &str| {
        matches!(
            it,
            "const" | "unsafe" | "extern" | "async" | "default" | "asm"
        ) || it.starts_with("pub")
            || it.starts_with('"')
            || matches!(it, "in" | "crate)" | "super)")
    };
    let first = words.find(|it| !is_before(it))?;
    let name = (first == "fn").then(|| words.next())??;
    name.split(|it: char| !(it.is_alphanumeric() || it == '_'))
        .next()
        .filter(|it| !it.is_empty())
}

fn starts_clause(line: &str) -> bool {
    let word = line.split_whitespace().next().unwrap_or_default();
    CLAUSES.contains(&word.trim_end_matches('*'))
}

/// How many braces stay open after a line.
fn braces(line: &str) -> isize {
    line.chars().fold(0_isize, |sum, it| match it {
        '{' => sum.saturating_add(1),
        '}' => sum.saturating_sub(1),
        _ => sum,
    })
}

fn of_file(module: &str, file: &str, text: &str) -> Vec<Contract> {
    let mut found = Vec::new();
    let mut lines = text.lines().enumerate().peekable();
    let mut owners: Vec<(usize, String)> = Vec::new();
    while let Some((at, line)) = lines.next() {
        let code = line.trim_start();
        if code.is_empty() || code.starts_with("//") {
            continue;
        }
        let indent = indent_of(line);
        while owners.pop_if(|it| it.0 >= indent && code != "{").is_some() {}
        let words = code.trim_start_matches("pub ");
        let words = words.trim_start_matches("unsafe ");
        if words.starts_with("impl") || words.starts_with("trait ") {
            let mut head = code.trim_end().to_owned();
            while !head.ends_with(['{', '}', ';'])
                && let Some((_, line)) = lines.next()
            {
                head.push(' ');
                head.push_str(line.trim());
            }
            let head = head.trim_end_matches('{').trim_end();
            owners.push((indent, head.to_owned()));
            continue;
        }
        let Some(name) = function(code) else { continue };
        let (mut taken, mut has_clause, mut open) = (vec![line], false, 0_isize);
        // rustfmt puts the body's brace on its own line below a contract, and else behind the signature.
        let ends = |it: &str| it.trim_end().ends_with(['{', ';', '}']);
        if !ends(line) {
            while let Some((_, line)) =
                lines.next_if(|it| open > 0 || !matches!(it.1.trim(), "{" | "{}" | "{ }"))
            {
                let is_clause = open <= 0 && starts_clause(line.trim_start());
                has_clause |= is_clause && !line.trim_start().starts_with("where");
                taken.push(line);
                open = open.saturating_add(braces(line));
                if open <= 0 && line.trim_end().ends_with(';')
                    || !is_clause && !has_clause && ends(line)
                {
                    break;
                }
            }
        }
        if has_clause {
            let text = taken.iter().map(|it| it.get(indent..).unwrap_or(it.trim()));
            found.push(Contract {
                name: name.to_owned(),
                module: module.to_owned(),
                owner: owners.last().map(|it| it.1.clone()),
                text: text.collect::<Vec<_>>().join("\n"),
                file: file.to_owned(),
                line: at.saturating_add(1),
                crate_name: None,
            });
        }
    }
    found
}
