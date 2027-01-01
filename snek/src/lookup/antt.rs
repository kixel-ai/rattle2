//! Reads which names the modules of AnTT libraries have, and where each can be imported from.
//!
//! AnTT's `docs/primer-language.md` has the rules: §4.7 for sections, and §4.8 for modules.

use anyhow::{Context, Result, bail};
use rattle_ir::modules::is_for_tests;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const MARKS: [&str; 7] = [
    "instance",
    "pattern",
    "unfoldable",
    "abbrev",
    "axiom",
    "opaque",
    "pub",
];

/// Something that is `pub` in its module.
#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    /// Its signature, or all of a `data`, `record` or `ruleset`.
    pub text: String,
    /// The `mod … where` lines around it that take more than levels.
    pub sections: Vec<String>,
    pub file: PathBuf,
    pub line: usize,
    /// The crate that has it, if that isn't in a library that all proofs get.
    pub crate_name: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Signature,
    Ruleset,
    Other,
}

/// A `pub from … use` line.
#[derive(Debug)]
struct Passed {
    from: String,
    /// Each name there with the one it gets here, or nothing for `*`.
    names: Option<Vec<(String, String)>>,
}

#[derive(Debug, Default)]
struct Module {
    is_public: bool,
    items: Vec<Item>,
    passed: Vec<Passed>,
}

/// The modules of some libraries, by their whole paths.
#[derive(Debug, Default)]
pub struct Index {
    modules: BTreeMap<String, Module>,
    /// The crates that aren't in a library that all proofs get.
    crates: BTreeSet<String>,
}

/// A `mod … where` whose declarations are further in.
struct Block {
    indent: usize,
    /// The path of what it declares.
    path: String,
    is_public: bool,
    section: Option<String>,
}

/// Where a name was declared: the module, and which of its items.
type Home = (String, usize);

impl Index {
    /// Adds a library, whose root is `Lib.antt` in this folder.
    pub fn add(&mut self, library: &str, folder: &Path) -> Result<()> {
        // Each with the folder of its children, and whether all modules above it are `pub` too.
        let mut left = vec![(library.to_owned(), folder.to_owned(), true)];
        while let Some((module, below, is_public)) = left.pop() {
            // A module's file is beside the folder of its children, or in it.
            let beside = below.with_extension("antt");
            let file = match module != library && beside.is_file() {
                true => beside,
                false => below.join("Lib.antt"),
            };
            let text = fs::read_to_string(&file)
                .with_context(|| format!("can't read {} of {module}", file.display()))?;
            for (name, is_open) in self.read(&module, &file, &text, is_public) {
                let folder = below.join(&name);
                left.push((format!("{module}.{name}"), folder, is_public && is_open));
            }
        }
        Ok(())
    }

    /// Adds what others see of a crate with these files, by their paths in this folder. As in a proof, `lemmas/` is at `Lemmas` in
    /// its `specs/`, and a module is only one if its parent names it.
    pub fn add_crate(
        &mut self,
        name: &str,
        folder: &Path,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        self.crates.insert(name.to_owned());
        // By the paths of the modules below `specs`. AnTT refuses two files of one.
        let mut mounted = BTreeMap::new();
        for path in files.keys() {
            let inside = match path.split_once('/') {
                Some(("specs", it)) => it.to_owned(),
                Some(("lemmas", it)) => format!("Lemmas/{it}"),
                _ => continue,
            };
            let Some(module) = inside.strip_suffix(".antt").filter(|it| !is_for_tests(it)) else {
                continue;
            };
            let module = match module.strip_suffix("Lib") {
                Some("") => "",
                Some(it) => it.strip_suffix('/').unwrap_or(module),
                None => module,
            };
            if let Some(other) = mounted.insert(module.to_owned(), path) {
                bail!("{path} and {other} of {name} are one module");
            }
        }
        let library = format!("Rattle.{name}.specs");
        let mut left = Vec::new();
        // A crate may have no specs at all.
        if mounted.contains_key("") {
            left.push((String::new(), true));
        }
        while let Some((at, is_public)) = left.pop() {
            let module = match at.as_str() {
                "" => library.clone(),
                _ => format!("{library}.{}", at.replace('/', ".")),
            };
            let path = mounted.get(&at);
            let path = path.with_context(|| {
                format!(
                    "{} has no file for {module}, which a `mod` names",
                    folder.display()
                )
            })?;
            let file = folder.join(path);
            let bytes = files.get(*path).context("it was listed")?;
            let text = str::from_utf8(bytes);
            let text = text.with_context(|| format!("{} isn't UTF-8", file.display()))?;
            for (child, is_open) in self.read(&module, &file, text, is_public) {
                let child = match at.as_str() {
                    "" => child,
                    _ => format!("{at}/{child}"),
                };
                if !is_for_tests(&child) {
                    left.push((child, is_public && is_open));
                }
            }
        }
        Ok(())
    }

    /// The crate that has this module, if that isn't in a library that all proofs get.
    fn crate_of(&self, module: &str) -> Option<&String> {
        let name = module.strip_prefix("Rattle.")?.split('.').next()?;
        self.crates.get(name)
    }

    fn module(&mut self, path: &str, is_public: bool) -> &mut Module {
        let module = self.modules.entry(path.to_owned()).or_default();
        module.is_public = is_public;
        module
    }

    /// Reads a file, and gives the modules below it that have their own, with whether each is `pub`.
    fn read(
        &mut self,
        module: &str,
        file: &Path,
        text: &str,
        is_public: bool,
    ) -> Vec<(String, bool)> {
        self.module(module, is_public);
        let crate_name = self.crate_of(module).cloned();
        let (code, whole) = (without_comments(text), text.lines().collect::<Vec<_>>());
        let mut lines = code.iter().map(String::as_str).enumerate().peekable();
        let (mut children, mut blocks) = (Vec::new(), Vec::<Block>::new());
        let mut own_section = None;
        while let Some((at, line)) = lines.next() {
            let Some(indent) = indent_of(line) else {
                continue;
            };
            while blocks.pop_if(|it| it.indent >= indent).is_some() {}
            let mut words = line.split_whitespace().peekable();
            let mut is_marked = false;
            let mut instance = false;
            while let Some(mark) = words.next_if(|it| MARKS.contains(it)) {
                is_marked |= mark == "pub";
                instance |= mark == "instance";
            }
            let first = words.next().unwrap_or_default();
            let mut item = vec![line];
            let mut last = at;
            // A block goes on until its `where`, and all else while it is further in.
            while let Some((next, line)) = lines.next_if(|(_, it)| {
                let is_done = first == "mod" && item.iter().any(|it| ends_header(it));
                !is_done && indent_of(it).is_none_or(|it| it > indent)
            }) {
                item.push(line);
                if indent_of(line).is_some() {
                    last = next;
                }
            }
            let (path, is_open) = match blocks.last() {
                Some(it) => (it.path.clone(), it.is_public),
                None => (module.to_owned(), is_public),
            };
            if first == "mod" {
                let name = words.next().unwrap_or_default().to_owned();
                if !item.iter().any(|it| ends_header(it)) {
                    children.push((name, is_marked));
                    continue;
                }
                let head = item.join(" ");
                let head = head.split_whitespace().collect::<Vec<_>>().join(" ");
                // Keep typed implicit parameters for goal matching too. A level-only section adds no terms.
                let section = (head.contains(['(', '⦃']) || head.contains(':')).then_some(head);
                let next = lines.clone().find_map(|it| indent_of(it.1));
                if next.is_none_or(|it| it <= indent) {
                    // The whole file is that module.
                    own_section = section;
                    continue;
                }
                let (path, is_public) = match name.as_str() {
                    "_" => (path, is_open),
                    _ => (format!("{path}.{name}"), is_open && is_marked),
                };
                if name != "_" {
                    self.module(&path, is_public);
                }
                blocks.push(Block {
                    indent,
                    path,
                    is_public,
                    section,
                });
                continue;
            }
            if !is_marked {
                continue;
            }
            let owner = self.module(&path, is_open);
            if first == "from" {
                owner.passed.extend(passed(&item.join(" ")));
                continue;
            }
            let names: Vec<&str> = match first {
                // Another name for a module, which has its own.
                "use" | "open" => continue,
                "data" | "record" | "ruleset" | "instances" => words.next().into_iter().collect(),
                _ => {
                    let names = [first].into_iter().chain(words);
                    names
                        .take_while(|it| *it != ":" && !it.starts_with(['{', '(', '⦃']))
                        .collect()
                }
            };
            let text = whole.get(at..=last).unwrap_or_default();
            let sections = own_section
                .iter()
                .chain(blocks.iter().filter_map(|it| it.section.as_ref()));
            let sections: Vec<_> = sections.cloned().collect();
            owner.items.extend(names.into_iter().map(|name| Item {
                name: name.to_owned(),
                kind: match first {
                    "ruleset" => Kind::Ruleset,
                    "data" | "record" | "instances" => Kind::Other,
                    _ if instance => Kind::Other,
                    _ => Kind::Signature,
                },
                text: dedent(text, indent),
                sections: sections.clone(),
                file: file.to_owned(),
                line: at.saturating_add(1),
                crate_name: crate_name.clone(),
            }));
            if first == "data" {
                for (below, names, text) in constructors(&item) {
                    let line = at.saturating_add(below).saturating_add(1);
                    owner.items.extend(names.into_iter().map(|name| Item {
                        name,
                        kind: Kind::Signature,
                        text: text.clone(),
                        sections: sections.clone(),
                        file: file.to_owned(),
                        line,
                        crate_name: crate_name.clone(),
                    }));
                }
            }
        }
        children
    }

    /// The module that this path means in another one: a child of it, or else one by its whole path.
    fn resolve(&self, within: &str, path: &str) -> Option<String> {
        let child = format!("{within}.{path}");
        let whole = path.strip_prefix("package.").unwrap_or(path);
        [child.as_str(), whole]
            .into_iter()
            .find(|it| self.modules.contains_key(*it))
            .map(str::to_owned)
    }

    /// The names that each module has, its own and those that it passes on.
    fn tables(&self) -> BTreeMap<&str, BTreeMap<String, Home>> {
        let mut tables: BTreeMap<&str, BTreeMap<String, Home>> = BTreeMap::new();
        for (path, module) in &self.modules {
            let own = module.items.iter().enumerate();
            let own = own.map(|(index, it)| (it.name.clone(), (path.clone(), index)));
            tables.insert(path, own.collect());
        }
        let mut is_new = true;
        // One may pass on what another does, so this goes on until nothing changes.
        while is_new {
            is_new = false;
            for (path, module) in &self.modules {
                for passed in &module.passed {
                    // Such as `Prim`, which no source has.
                    let Some(from) = self.resolve(path, &passed.from) else {
                        continue;
                    };
                    let Some(there) = tables.get(from.as_str()) else {
                        continue;
                    };
                    let found: Vec<_> = match &passed.names {
                        None => there
                            .iter()
                            .map(|(name, home)| (name.clone(), home.clone()))
                            .collect(),
                        Some(names) => names
                            .iter()
                            .filter_map(|(old, new)| Some((new.clone(), there.get(old)?.clone())))
                            .collect(),
                    };
                    let here = tables.entry(path).or_default();
                    for (name, home) in found {
                        is_new |= !here.contains_key(&name);
                        here.entry(name).or_insert(home);
                    }
                }
            }
        }
        tables
    }

    /// Everything that a crate's proof can import, once, with the best module for it: its own, or else the shortest path. What a
    /// pinned library has is never imported from a crate that passes it on, unless only that one makes it public.
    pub fn importable(&self) -> Vec<(&str, &Item)> {
        let mut best: BTreeMap<Home, &str> = BTreeMap::new();
        for (path, names) in self.tables() {
            if !self.modules.get(path).is_some_and(|it| it.is_public) {
                continue;
            }
            for (name, home) in names {
                let item = self.item(&home);
                // One that has another name there would need that in its signature too.
                if item.is_none_or(|it| it.name != name) {
                    continue;
                }
                let rank = |path: &str| {
                    let parts = path.split('.').count();
                    (
                        self.crate_of(path).is_some(),
                        path != home.0,
                        parts,
                        path.len(),
                    )
                };
                let known = best.get(&home).copied();
                if known.is_none_or(|known| rank(path) < rank(known)) {
                    best.insert(home, path);
                }
            }
        }
        let mut seen = BTreeSet::new();
        best.into_iter()
            .filter_map(|(home, path)| Some((path, self.item(&home)?)))
            // A name may be declared once in each opening of a block.
            .filter(|(path, it)| seen.insert((*path, it.name.as_str())))
            .collect()
    }

    fn item(&self, home: &Home) -> Option<&Item> {
        self.modules.get(&home.0)?.items.get(home.1)
    }
}

/// The names on each line of a `data` that declares constructors, with how far below its first line that is, and all of it.
fn constructors(data: &[&str]) -> Vec<(usize, Vec<String>, String)> {
    let mut lines = data
        .iter()
        .enumerate()
        .skip_while(|it| !ends_header(it.1))
        .skip(1)
        .filter_map(|(at, line)| Some((at, *line, indent_of(line)?)))
        .peekable();
    let Some(indent) = lines.peek().map(|it| it.2) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    while let Some((at, line, _)) = lines.next() {
        let mut whole = vec![line];
        while let Some((_, line, _)) = lines.next_if(|it| it.2 > indent) {
            whole.push(line);
        }
        let names = line.split_whitespace();
        let names = names.take_while(|it| *it != ":" && !it.starts_with(['{', '(', '⦃']));
        let names = names.map(str::to_owned).collect();
        found.push((at, names, dedent(&whole, indent)));
    }
    found
}

/// How far in a line starts, if it has any code.
fn indent_of(line: &str) -> Option<usize> {
    let code = line.trim_start_matches(' ');
    (!code.trim().is_empty()).then(|| line.len().saturating_sub(code.len()))
}

fn ends_header(line: &str) -> bool {
    line.split_whitespace().next_back() == Some("where")
}

fn dedent(lines: &[&str], indent: usize) -> String {
    let lines = lines.iter().map(|it| it.get(indent..).unwrap_or_default());
    lines.collect::<Vec<_>>().join("\n").trim_end().to_owned()
}

/// `[unfoldable] pub from PATH [ARGUMENTS] use NAME [as NAME], …`, on one line. With terms for the module, those who take a
/// name from here would have to give theirs, so no plain import has it. Levels are found.
fn passed(line: &str) -> Option<Passed> {
    let (head, names) = line.split_once(" use ")?;
    let mut head = head
        .split_whitespace()
        .skip_while(|it| *it != "from")
        .skip(1);
    let from = head.next()?.to_owned();
    let arguments = head.collect::<Vec<_>>().join(" ");
    let levels = arguments
        .strip_prefix('{')
        .and_then(|it| it.strip_suffix('}'));
    if !arguments.is_empty() && levels.is_none_or(|it| it.contains('}')) {
        return None;
    }
    if names.trim() == "*" {
        return Some(Passed { from, names: None });
    }
    let names = names.split(',').filter_map(|it| {
        let mut words = it.split_whitespace();
        let old = words.next()?;
        let new = match words.next() {
            Some("as") => words.next()?,
            _ => old,
        };
        Some((old.to_owned(), new.to_owned()))
    });
    let names = Some(names.collect());
    Some(Passed { from, names })
}

/// The lines with a space for each character of a comment. A name may have `--` inside or at its end, and a comment's stands
/// alone.
pub(super) fn without_comments(text: &str) -> Vec<String> {
    let mut depth = 0_usize;
    let clean = |line: &str| {
        if depth == 0 && !line.contains("--") && !line.contains("{-") {
            return line.to_owned();
        }
        let (mut clean, mut rest) = (String::new(), line);
        while let Some(letter) = rest.chars().next() {
            let is_start = clean.chars().next_back().is_none_or(char::is_whitespace);
            let dashes = rest.trim_start_matches('-');
            let is_line = rest.starts_with("--")
                && is_start
                && dashes.chars().next().is_none_or(char::is_whitespace);
            let skip = if rest.starts_with("{-") {
                depth = depth.saturating_add(1);
                2
            } else if depth > 0 && rest.starts_with("-}") {
                depth = depth.saturating_sub(1);
                2
            } else if depth > 0 {
                letter.len_utf8()
            } else if is_line {
                break;
            } else {
                clean.push(letter);
                rest = rest.get(letter.len_utf8()..).unwrap_or_default();
                continue;
            };
            clean.push(' ');
            rest = rest.get(skip..).unwrap_or_default();
        }
        clean
    };
    text.lines().map(clean).collect()
}

/// A declaration owns its indented body. Only a module header can open a
/// nested scope of declarations. An equation may follow its type signature.
pub(super) fn declaration(source: &str, line: usize) -> Option<String> {
    let clean = without_comments(source);
    let mut lines = clean.get(..line)?.iter().peekable();
    let mut current = None;
    while let Some(text) = lines.next() {
        let Some(indent) = indent_of(text) else {
            continue;
        };
        let mut words = text
            .split_whitespace()
            .skip_while(|word| MARKS.contains(word));
        let first = words.next()?;
        let mut header = first == "mod" && ends_header(text);
        while !header
            && let Some(next) = lines.next_if(|it| indent_of(it).is_none_or(|n| n > indent))
        {
            header = first == "mod" && ends_header(next);
        }
        match first {
            "from" | "use" | "mod" | "open" => current = None,
            "ruleset" | "data" | "record" | "instances" => {
                current = words.next().filter(|it| !it.starts_with('{'))
            }
            _ if !first.starts_with(['{', '(', '⦃', '}', ')', '⦄', ']', '|', '='])
                && !matches!(first, "let" | "in" | "where" | "→") =>
            {
                current = Some(first)
            }
            _ => {}
        }
    }
    current.map(str::to_owned)
}
