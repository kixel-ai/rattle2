//! By which path another crate names a type or a function. MIR only has where its source is, whose module may be private, and then a
//! `pub use` leads to it.
//!
//! This reads no more of a source than its `mod` and `use`. A path that it gets wrong names nothing, or an item with another type, and
//! Rattle's compiler refuses either.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;
type Place = Vec<String>;

/// The modules of some crates, by where their sources are.
#[derive(Default)]
pub struct Names {
    modules: HashMap<Place, Module>,
    /// Crates that generated glue may name directly in `deps = [...]`.
    /// Transitive-only external crates are parsed into `modules` so re-exports through
    /// directly dependable crates resolve, without becoming direct roots themselves.
    roots: HashSet<String>,
    /// Crates of other repositories whose sources were not loaded.
    outside: HashSet<String>,
}

#[derive(Default)]
struct Module {
    /// The modules in it, and whether they are public.
    inside: Vec<(String, bool)>,
    uses: Vec<Use>,
}

struct Use {
    is_public: bool,
    /// What it names, or the module of which it names all.
    path: Place,
    name: Option<String>,
}

/// Where a crate's `.rt` module files are read from.
enum Source<'a> {
    Disk(PathBuf),
    Bytes(&'a BTreeMap<String, Vec<u8>>, String),
}

impl<'a> Source<'a> {
    fn child(&self, name: &str) -> Self {
        match self {
            Source::Disk(folder) => Source::Disk(folder.join(name)),
            Source::Bytes(files, dir) => Source::Bytes(files, format!("{dir}/{name}")),
        }
    }

    fn module_text(&self, name: &str) -> Result<Option<String>> {
        match self {
            Source::Disk(folder) => {
                let files = [
                    folder.join(format!("{name}.rt")),
                    folder.join(name).join("mod.rt"),
                ];
                let Some(path) = files.into_iter().find(|it| it.exists()) else {
                    return Ok(None);
                };
                std::fs::read_to_string(&path)
                    .map(Some)
                    .map_err(|it| format!("{}: {it}", path.display()))
            }
            Source::Bytes(files, dir) => {
                let candidates = [format!("{dir}/{name}.rt"), format!("{dir}/{name}/mod.rt")];
                let Some((path, bytes)) = candidates
                    .into_iter()
                    .find_map(|path| files.get(&path).map(|bytes| (path, bytes)))
                else {
                    return Ok(None);
                };
                let text = std::str::from_utf8(bytes)
                    .map_err(|it| format!("{path}: invalid UTF-8: {it}"))?;
                Ok(Some(text.to_owned()))
            }
        }
    }
}

impl Names {
    /// Reads the crate in this folder.
    pub fn add(&mut self, name: &str, folder: &Path) -> Result<()> {
        let source = folder.join("src");
        // Of one with both, the library is what others name.
        let root = source.join("lib.rt");
        if !root.exists() {
            let folder = folder.display();
            return Err(format!(
                "{folder} is no library, which its glue needs: give it a `src/lib.rt` beside its `src/main.rt`"
            ));
        }
        let text =
            std::fs::read_to_string(&root).map_err(|it| format!("{}: {it}", root.display()))?;
        self.items(
            vec![name.to_string()],
            &tokens(&text),
            &Source::Disk(source),
        )?;
        self.outside.remove(name);
        self.roots.insert(name.to_string());
        Ok(())
    }

    /// Reads a directly dependable crate from commit-verified in-memory bytes, keyed by crate-relative paths (`src/lib.rt`, ...).
    pub fn add_files(&mut self, name: &str, files: &BTreeMap<String, Vec<u8>>) -> Result<()> {
        self.add_bytes(name, files, true)
    }

    /// Reads a transitive-only crate from commit-verified in-memory bytes so re-exports through
    /// directly dependable crates resolve without letting glue depend on this crate directly.
    pub fn add_transitive_files(
        &mut self,
        name: &str,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        self.add_bytes(name, files, false)
    }

    fn add_bytes(
        &mut self,
        name: &str,
        files: &BTreeMap<String, Vec<u8>>,
        is_root: bool,
    ) -> Result<()> {
        let Some(root) = files.get("src/lib.rt") else {
            return Err(format!(
                "{name} is no library, which its glue needs: give it a `src/lib.rt` beside its `src/main.rt`"
            ));
        };
        let text = std::str::from_utf8(root)
            .map_err(|it| format!("{name}/src/lib.rt: invalid UTF-8: {it}"))?;
        let source = Source::Bytes(files, "src".to_string());
        self.items(vec![name.to_string()], &tokens(text), &source)?;
        self.outside.remove(name);
        if is_root {
            self.roots.insert(name.to_string());
        }
        Ok(())
    }

    /// Notes a crate of another repository whose sources were not loaded.
    pub fn add_outside(&mut self, name: &str) {
        self.outside.insert(name.to_string());
    }

    /// Whether what the source has at this path is of a crate of another repository whose sources were not loaded.
    pub fn is_outside(&self, path: &str) -> bool {
        self.outside
            .contains(path.split("::").next().unwrap_or_default())
    }

    fn items(&mut self, place: Place, tokens: &[String], source: &Source<'_>) -> Result<()> {
        let mut module = Module::default();
        let mut at = 0;
        let mut is_public = false;
        while let Some(token) = tokens.get(at) {
            at += 1;
            match token.as_str() {
                // `pub(crate)` is no more than private to others.
                "pub" => {
                    is_public = tokens.get(at).is_none_or(|it| it != "(");
                    continue;
                }
                "mod" => {
                    let name = tokens.get(at).ok_or("a `mod` without a name")?.clone();
                    let inner: Place = place.iter().chain([&name]).cloned().collect();
                    let below = source.child(&name);
                    module.inside.push((name.clone(), is_public));
                    match tokens.get(at + 1).map(String::as_str) {
                        Some("{") => {
                            let end = close(tokens, at + 1);
                            self.items(inner, &tokens[at + 2..end], &below)?;
                            at = end;
                        }
                        _ => {
                            // One with a `#[path]` or a `#[cfg(test)]` leads to nothing here.
                            if let Some(text) = source.module_text(&name)? {
                                self.items(inner, &self::tokens(&text), &below)?;
                            }
                        }
                    }
                }
                "use" => {
                    let rest = tokens[at..].iter().position(|it| it == ";");
                    let end = at + rest.unwrap_or(tokens.len() - at);
                    used(&tokens[at..end], Vec::new(), is_public, &mut module.uses);
                    at = end;
                }
                // Anything in braces is an item's own.
                "{" | "(" | "[" => at = close(tokens, at - 1) + 1,
                _ => {}
            }
            is_public = false;
        }
        self.modules.insert(place, module);
        Ok(())
    }

    /// The path by which another crate names what the source has at this one: the shortest, and of those the first by their letters.
    pub fn public(&self, path: &str) -> Option<String> {
        let path: Place = path.split("::").map(str::to_string).collect();
        let (name, home) = path.split_last()?;
        let mut left: VecDeque<(Place, Place)> = VecDeque::new();
        let mut seen = HashSet::new();
        let mut found: Vec<Place> = Vec::new();
        let mut roots: Vec<&Place> = self
            .modules
            .keys()
            .filter(|it| it.len() == 1 && self.roots.contains(&it[0]))
            .collect();
        roots.sort();
        left.extend(roots.into_iter().map(|it| (it.clone(), it.clone())));
        // Each public name of a module, with where its source is.
        while let Some((public, place)) = left.pop_front() {
            let Some(module) = self.modules.get(&place) else {
                continue;
            };
            if public.len() > path.len() + 2 || !seen.insert((public.clone(), place.clone())) {
                continue;
            }
            let named = |it: &str| -> Place {
                let own = public.iter().cloned();
                own.chain([it.to_string()]).collect()
            };
            if place == home {
                found.push(named(name));
            }
            for (it, _) in module.inside.iter().filter(|it| it.1) {
                let inner = place.iter().chain([it]).cloned().collect();
                left.push_back((named(it), inner));
            }
            for it in module.uses.iter().filter(|it| it.is_public) {
                let target = self.resolve(&place, &it.path, 0);
                match &it.name {
                    None => left.push_back((public.clone(), target)),
                    Some(it) if target == path => found.push(named(it)),
                    Some(it) => left.push_back((named(it), target)),
                }
            }
        }
        found.sort_by(|a, b| (a.len(), a).cmp(&(b.len(), b)));
        found.first().map(|it| it.join("::"))
    }

    /// Where the source of this is, by the path that a `use` in the module at `from` has.
    fn resolve(&self, from: &Place, path: &[String], depth: usize) -> Place {
        let mut parts = path.iter();
        let mut place = match path.first().map(String::as_str) {
            Some("crate") => {
                parts.next();
                from[..1].to_vec()
            }
            Some("self") => {
                parts.next();
                from.clone()
            }
            Some("super") => from.clone(),
            Some(it) if self.has(from, it) => from.clone(),
            _ => Vec::new(),
        };
        for it in parts {
            if it == "super" {
                place.pop();
                continue;
            }
            let module = self.modules.get(&place);
            let own = module.and_then(|all| {
                let is_it = |own: &&Use| own.name.as_ref() == Some(it) && own.path != path;
                all.uses.iter().find(is_it)
            });
            let has_inside = module.is_some_and(|all| all.inside.iter().any(|own| own.0 == *it));
            match own {
                // Nothing in a program that compiles is a circle.
                Some(own) if !has_inside && depth < 16 => {
                    place = self.resolve(&place, &own.path, depth + 1);
                }
                _ => place.push(it.clone()),
            }
        }
        place
    }

    fn has(&self, place: &Place, name: &str) -> bool {
        let module = self.modules.get(place);
        module.is_some_and(|it| it.inside.iter().any(|own| own.0 == name))
    }
}

/// What a `use` names, below what comes before it: `a::{b, c as d, e::*}`.
fn used(tokens: &[String], before: Place, is_public: bool, into: &mut Vec<Use>) {
    let mut path = before;
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        at += 1;
        match token.as_str() {
            ":" => {}
            "{" => {
                let end = close(tokens, at - 1);
                let mut start = at;
                let mut depth = 0;
                for n in at..=end {
                    match tokens.get(n).map(String::as_str) {
                        Some("{") => depth += 1,
                        Some("}") if n < end => depth -= 1,
                        Some(",") if depth > 0 => {}
                        Some("," | "}") | None => {
                            used(&tokens[start..n], path.clone(), is_public, into);
                            start = n + 1;
                        }
                        _ => {}
                    }
                }
                return;
            }
            "*" => {
                return into.push(Use {
                    is_public,
                    path,
                    name: None,
                });
            }
            "as" => {
                let name = tokens.get(at).cloned();
                return into.push(Use {
                    is_public,
                    path,
                    name,
                });
            }
            // In braces it is what comes before them.
            "self" if !path.is_empty() => {}
            it => path.push(it.to_string()),
        }
    }
    if let Some(name) = path.last().cloned() {
        into.push(Use {
            is_public,
            path,
            name: Some(name),
        });
    }
}

/// Where the bracket at this place ends.
fn close(tokens: &[String], start: usize) -> usize {
    let mut depth = 0usize;
    for (n, it) in tokens.iter().enumerate().skip(start) {
        match it.as_str() {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return n;
                }
            }
            _ => {}
        }
    }
    tokens.len()
}

/// The names and signs of a source, without comments and what is in quotes.
fn tokens(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let is_letter = |it: char| it.is_alphanumeric() || it == '_';
        let len = if let Some(it) = rest.strip_prefix("//") {
            it.find('\n').map_or(rest.len(), |it| it + 2)
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |it| it + 2)
        } else if first == '"' {
            quoted(rest)
        } else if first == '\'' {
            // A character, and otherwise the start of a lifetime.
            match rest.char_indices().nth(2) {
                Some((at, '\'')) => at + 1,
                _ if rest.starts_with("'\\") => rest[2..].find('\'').map_or(1, |it| it + 3),
                _ => 1,
            }
        } else if is_letter(first) {
            let len = rest.find(|it| !is_letter(it)).unwrap_or(rest.len());
            all.push(rest[..len].to_string());
            len
        } else {
            if !first.is_whitespace() {
                all.push(first.to_string());
            }
            first.len_utf8()
        };
        rest = rest.get(len..).unwrap_or_default();
    }
    all
}

/// How long the text in quotes is that this starts with.
fn quoted(text: &str) -> usize {
    let mut is_escaped = false;
    for (at, it) in text.char_indices().skip(1) {
        match it {
            _ if is_escaped => is_escaped = false,
            '\\' => is_escaped = true,
            '"' => return at + 1,
            _ => {}
        }
    }
    text.len()
}
