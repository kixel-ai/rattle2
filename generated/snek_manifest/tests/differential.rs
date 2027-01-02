#![cfg(not(miri))]
#[path = "../../../snek/src/repo/settings.rs"]
mod settings;
#[path = "differential/snapshot.rs"]
mod snapshot;

use rust_manifest::{Digest, Entry, Root};
use snapshot::Snapshot;
use snek::manifest::Manifest;
use std::path::Path;
use std::process::Command;

fn drive(op: u8, text: &str) -> Vec<u8> {
    snek_manifest::replay(&[&[op], text.as_bytes()].concat())
}

fn compare(actual: &[u8], expected: &[u8], name: &str) {
    let index = actual
        .iter()
        .zip(expected)
        .take_while(|(a, b)| a == b)
        .count();
    assert_eq!(
        actual.get(index),
        expected.get(index),
        "{name} at byte {index}, lengths {} and {}",
        actual.len(),
        expected.len()
    );
}

fn request(root: &str, entries: &[(&str, &str)]) -> String {
    let mut text = root.to_owned();
    for (folder, source) in entries {
        text.push('\0');
        text.push_str(folder);
        text.push('\0');
        text.push_str(source);
    }
    text
}

fn manifest(root: &str, entries: &[(&str, &str)]) -> Result<Manifest, snek::manifest::Error> {
    Manifest::new(
        toml::from_str(root).unwrap(),
        entries
            .iter()
            .map(|(folder, source)| (folder.to_string(), toml::from_str(source).unwrap()))
            .collect(),
    )
}

fn graph(root: &str, entries: &[(&str, &str)]) {
    let manifest = manifest(root, entries).unwrap();
    compare_graph(&manifest, &drive(b'g', &request(root, entries)), false);
}

fn compare_graph(manifest: &Manifest, actual: &[u8], resolved: bool) {
    let mut expected = vec![1];
    let mut ends = Vec::new();
    if resolved {
        manifest.model_only().snapshot(&mut expected);
    }
    for folder in manifest.crates() {
        if resolved {
            let chain = manifest.chain(folder).unwrap();
            for item in &chain {
                manifest.is_model_only(item).snapshot(&mut expected);
                manifest.is_brought(item).snapshot(&mut expected);
            }
            chain.snapshot(&mut expected);
        }
        folder.snapshot(&mut expected);
        let chain = manifest.declared(folder).unwrap();
        chain.snapshot(&mut expected);
        manifest
            .library_declared(folder)
            .unwrap()
            .snapshot(&mut expected);
        settings::settings(manifest, &chain, folder, Digest::of(b"stdlib")).snapshot(&mut expected);
        ends.push((folder, expected.len()));
    }
    if ends.is_empty() {
        compare(actual, &expected, "empty closure");
        return;
    }
    let mut start = 0;
    for (folder, end) in ends {
        compare(
            &actual[start..end.min(actual.len())],
            &expected[start..end],
            folder,
        );
        start = end;
    }
    assert_eq!(actual.len(), expected.len());
}

#[test]
fn manifests() {
    let root = Path::new("../..");
    let files = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "-zco",
            "--exclude-standard",
            "--",
            "snek.toml",
            "*/snek.toml",
        ])
        .output()
        .unwrap();
    assert!(files.status.success());
    let names = std::str::from_utf8(&files.stdout).unwrap();
    // The quest-paths fixture models a second repository with its own root,
    // crate names and dependency graph.
    let mut repository = Vec::new();
    let mut fixture = Vec::new();
    for name in names.split_terminator('\0') {
        if !root.join(name).try_exists().unwrap() {
            continue;
        }
        if let Some(relative) = name.strip_prefix("scripts/fixtures/quest_paths/") {
            fixture.push(relative.to_owned());
        } else {
            repository.push(name.to_owned());
        }
    }
    corpus(root, &repository);
    corpus(&root.join("scripts/fixtures/quest_paths"), &fixture);
}

fn corpus(root: &Path, paths: &[String]) {
    let source = std::fs::read_to_string(root.join("snek.toml")).unwrap();
    let parsed: Root = toml::from_str(&source).unwrap();
    compare(&drive(b'r', &source), &parsed.expected(), "root");
    let patterns = rust_manifest::CratePattern::parse_all(&parsed.crates).unwrap();
    let discovered =
        rust_manifest::discover_tree(paths.iter(), &patterns, &parsed.skipped).unwrap();
    compare(
        &drive(b't', &format!("{source}\0{}", paths.join("\0"))),
        &discovered.expected(),
        "discovered tree",
    );
    let mut all = Vec::new();
    for name in paths {
        if name == "snek.toml" {
            continue;
        }
        let path = root.join(name);
        let text = std::fs::read_to_string(&path).unwrap();
        if path.ends_with("scripts/fixtures/quest_paths/rattle/doorbell/snek.toml") {
            // The path generator consumes a subset of TOML. The production
            // schema rejects this fixture's synthetic oracle key.
            invalid::schema(b'e', &text, "unknown", "port", "unknown field `port`");
            continue;
        }
        let entry: Entry = toml::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        compare(&drive(b'e', &text), &entry.expected(), name);
        all.push((name.strip_suffix("/snek.toml").unwrap(), text));
    }
    let entries: Vec<_> = all
        .iter()
        .map(|(name, text)| (*name, text.as_str()))
        .collect();
    assert!(!entries.is_empty());
    eprintln!("{} manifests in {}", paths.len(), root.display());
    if root.ends_with("scripts/fixtures/quest_paths") {
        // This root omits the compiler pin needed to build a graph.
        invalid::schema(b'g', &source, "missing", "rattle", "missing field `rattle`");
    } else {
        graph(&source, &entries);
    }
}

#[test]
#[should_panic(expected = "planted at byte")]
fn planted_hosted_difference_is_detected() {
    let mut rust: Entry = toml::from_str("hosted = true").unwrap();
    rust.hosted = false;
    compare(&drive(b'e', "hosted = true"), &rust.expected(), "planted");
}

#[path = "differential/invalid.rs"]
mod invalid;
