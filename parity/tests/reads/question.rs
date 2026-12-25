//! Asks both, and compares what they say.

use crate::checkout;
use crate::plan::Crate;
use snek::manifest::Manifest;
use snek::sources::{self, LACKS_IMAGE, Listed, Program};
use snek::{Digest, modules};
use std::collections::{BTreeMap, BTreeSet};

/// What `rattle/snek_reads/src/replay.rt` reads.
#[derive(Default)]
struct Bytes(Vec<u8>);

impl Bytes {
    fn number(&mut self, it: usize) {
        let it = u16::try_from(it).expect("a small number");
        self.0.extend(it.to_le_bytes());
    }

    fn text(&mut self, it: &str) {
        self.number(it.len());
        self.0.extend(it.as_bytes());
    }

    fn long(&mut self, it: &[u8]) {
        let length = u32::try_from(it.len()).expect("less than 4 GB");
        self.0.extend(length.to_le_bytes());
        self.0.extend(it);
    }

    fn texts<'a>(&mut self, them: impl ExactSizeIterator<Item = &'a String>) {
        self.number(them.len());
        for it in them {
            self.text(it);
        }
    }

    /// What Git prints of these.
    fn printed(&mut self, paths: &BTreeSet<String>) {
        let printed: String = paths.iter().map(|it| format!("{it}\0")).collect();
        self.long(printed.as_bytes());
    }

    fn ask(&self) -> Vec<u8> {
        snek_reads::replay(&self.0)
    }
}

/// Whether the crate declares foreign code, and what only its program has.
pub struct Said {
    pub is_foreign: bool,
    pub of_program: BTreeSet<String>,
}

/// What the crate in this folder of the checkout with these files is.
pub fn crate_of(folder: &str, files: &BTreeMap<String, Vec<u8>>) -> Said {
    let sources = files.iter().filter(|it| it.0.starts_with("src/"));
    let sources = sources.map(|it| (it.0.clone(), it.1.clone())).collect();
    let said = Said {
        is_foreign: files
            .iter()
            .any(|it| it.0.starts_with("src/") && modules::declares_foreign(it.1)),
        of_program: modules::of_program(&sources),
    };

    let mut asked = Bytes(vec![0]);
    asked.text(folder);
    asked.number(files.len());
    let mut answer = Bytes::default();
    answer.text(folder);
    answer.0.push(said.is_foreign.into());
    answer.number(files.len());
    for (path, text) in files {
        let digest = Digest::of(text);
        asked.text(path);
        // The text of any other file tells nothing.
        asked.long(if path.starts_with("src/") { text } else { b"" });
        asked.0.extend(digest.as_bytes());
        answer.text(path);
        answer.0.extend(digest.as_bytes());
        answer.0.push(said.of_program.contains(path).into());
    }
    answer.number(0);
    assert_eq!(asked.ask(), answer.0, "{folder}: {files:?}");
    said
}

/// Whether the last of these is left out.
pub fn is_left_out(crates: &[Crate], has_image: bool) -> bool {
    let mut asked = Bytes(vec![1]);
    asked.number(crates.len());
    for it in crates {
        asked.text(&it.folder);
        asked.texts(it.files.keys());
        asked.0.push(it.is_foreign.into());
    }
    asked.0.push(has_image.into());
    let is = sources::lacks_image(crates, has_image);
    let mut answer = Bytes(vec![is.into()]);
    if is {
        answer.text(crates.last().expect("a program").name());
        answer.text(LACKS_IMAGE);
    }
    assert_eq!(asked.ask(), answer.0, "{crates:?}");
    is
}

/// How many of the files that Git lists an image comes from, and how many of its paths have none.
pub fn image(listed: &BTreeSet<String>, paths: &[String]) -> (usize, usize) {
    let mut asked = Bytes(vec![2]);
    asked.printed(listed);
    asked.texts(paths.iter());
    let named: Vec<_> = paths.iter().map(String::as_str).collect();
    let (files, missing) = sources::of_image(listed, &named);
    let mut answer = Bytes::default();
    for them in [&files, &missing] {
        answer.number(them.len());
        them.iter().for_each(|it| answer.text(it));
    }
    assert_eq!(asked.ask(), answer.0, "{listed:?} {paths:?}");
    (files.len(), missing.len())
}

/// The `sources.sha256` of every crate, as if the text of each file were its path. It has `None` for files that make no manifest.
///
/// Both are told what only the program of a crate has, and which of its files Git lists.
pub fn sources(
    root: &str,
    entries: &BTreeMap<String, String>,
    listed: &BTreeSet<String>,
    of_programs: &BTreeMap<String, BTreeSet<String>>,
) -> Option<BTreeMap<String, String>> {
    let mut asked = Bytes(vec![3]);
    asked.long(root.as_bytes());
    asked.number(entries.len());
    for (folder, text) in entries {
        asked.text(folder);
        asked.long(text.as_bytes());
    }
    asked.printed(listed);
    asked.number(of_programs.values().map(BTreeSet::len).sum());
    for (at, folder) in entries.keys().enumerate() {
        for path in of_programs.get(folder).into_iter().flatten() {
            asked.number(at);
            asked.text(path);
        }
    }
    let answer = asked.ask();

    let Some(manifest) = made(root, entries) else {
        assert_eq!(answer, [0], "{root} {entries:?}");
        return None;
    };
    let texts: BTreeMap<_, _> = entries
        .keys()
        .map(|it| (it.clone(), text_of(&manifest, it, listed, of_programs)))
        .collect();
    let mut expected = String::from("\u{1}");
    texts
        .values()
        .for_each(|it| expected.push_str(&format!("{it}\0")));
    let answer = String::from_utf8(answer).expect("ASCII");
    assert_eq!(answer, expected, "{entries:?} {listed:?}");
    Some(texts)
}

fn made(root: &str, entries: &BTreeMap<String, String>) -> Option<Manifest> {
    let entries = entries.iter();
    let entries = entries.map(|it| Some((it.0.clone(), toml::from_str(it.1).ok()?)));
    let entries = entries.collect::<Option<Vec<_>>>()?;
    Manifest::new(toml::from_str(root).ok()?, entries).ok()
}

fn text_of(
    manifest: &Manifest,
    folder: &str,
    listed: &BTreeSet<String>,
    of_programs: &BTreeMap<String, BTreeSet<String>>,
) -> String {
    let own_cases = format!("rattle/{folder}/cases.py");
    let program = Program {
        folder,
        chain: &manifest.chain(folder).expect("its chain"),
        // Those of a crate inside of its folder aren't its own.
        has_cases: listed.contains(&own_cases),
        of_programs,
    };
    let files = listed.iter().map(|it| Listed::new(manifest, it.clone()));
    let files: Vec<_> = files.filter(|it| program.comes_from(it)).collect();
    let files = files
        .iter()
        .map(|it| (it.path.as_str(), Digest::of(it.path.as_bytes())));
    sources::text(sources::settings(manifest, folder), files)
}

/// Whether the text declares foreign code.
pub fn is_foreign(text: &[u8]) -> bool {
    let mut asked = Bytes(vec![4]);
    asked.long(text);
    let is = modules::declares_foreign(text);
    assert_eq!(asked.ask(), [u8::from(is)], "{text:?}");
    is
}

/// The files that Git knows or would add below these paths of the checkout, which are there.
pub fn listed(paths: &[String]) -> BTreeSet<String> {
    let root = checkout::root();
    let listed = std::process::Command::new("git")
        .args(["--literal-pathspecs", "ls-files", "-coz"])
        .args(["--exclude-standard", "--"])
        .args(paths)
        .current_dir(&root)
        .output()
        .expect("git");
    assert!(listed.status.success(), "{listed:?}");
    let listed = String::from_utf8(listed.stdout).expect("UTF-8");
    let files = listed.split_terminator('\0');
    let files = files.filter(|it| root.join(it).symlink_metadata().is_ok());
    files.map(str::to_owned).collect()
}
