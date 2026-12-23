//! Which file each `mod name;` stands for.

use crate::view::Source;
use crate::{files, layout};
use ra_ap_syntax::ast::{self, AstNode, HasAttrs, HasName};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Component, Path, PathBuf};

/// A `mod name;`.
pub struct Declaration {
    /// The file that it names, if that is there.
    pub file: PathBuf,
    /// Whether the modules in that file are beside it, as in a `mod.rs`, and not in a folder with its name.
    pub is_folder: bool,
    /// What to delete so that it goes.
    pub removal: Vec<Range<usize>>,
}

/// The files of a crate that are the roots of its library and programs.
pub fn roots(from: &Path, all: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let is_root = |it: &&PathBuf| {
        let is_named = it.ends_with("lib.rs") || it.ends_with("main.rs");
        let folder = it.parent();
        is_named && folder == Some(from)
            || folder == Some(&from.join("bin"))
            || it.ends_with("main.rs") && folder.and_then(Path::parent) == Some(&from.join("bin"))
    };
    all.iter().filter(is_root).cloned().collect()
}

/// All files that the roots reach, and whether each is a folder's. `declared` gives a file's declarations.
pub fn reach(
    roots: &[PathBuf],
    mut declared: impl FnMut(&Path, bool) -> Result<Vec<Declaration>, String>,
) -> Result<BTreeMap<PathBuf, bool>, String> {
    let mut found = BTreeMap::new();
    let mut next: Vec<_> = roots.iter().map(|it| (it.clone(), true)).collect();
    while let Some((file, is_folder)) = next.pop() {
        if found.contains_key(&file) {
            continue;
        }
        let below = declared(&file, is_folder)?;
        next.extend(below.into_iter().map(|it| (it.file, it.is_folder)));
        found.insert(file, is_folder);
    }
    Ok(found)
}

/// The text of a module's `#[path = ".."]`.
fn path_of(module: &ast::Module) -> Option<String> {
    module.attrs().find_map(|it| {
        let text = it.meta()?.syntax().text().to_string();
        let value = text.strip_prefix("path")?.trim_start().strip_prefix('=')?;
        Some(value.split('"').nth(1)?.to_owned())
    })
}

/// Takes each `..` from a path.
fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                plain.pop();
            }
            Component::CurDir => {}
            _ => plain.push(part),
        }
    }
    plain
}

fn name(module: &ast::Module) -> Option<String> {
    let name = module.name()?.text().to_string();
    Some(name.trim_start_matches("r#").to_owned())
}

/// The declarations in a file's text that name one of all the files.
pub fn declared(
    text: &str,
    file: &Path,
    is_folder: bool,
    all: &BTreeSet<PathBuf>,
) -> Result<Vec<Declaration>, String> {
    let source = Source::parse(text).map_err(|it| files::at(file, text, &it))?;
    let beside = file.parent().unwrap_or(Path::new(""));
    let below = if is_folder {
        beside.to_owned()
    } else {
        file.with_extension("")
    };
    let mut declarations = Vec::new();
    for view in &source.views {
        for module in view.nodes().filter_map(ast::Module::cast) {
            let Some(own) = name(&module).filter(|_| module.item_list().is_none()) else {
                continue;
            };
            let around = module.syntax().ancestors().skip(1);
            let mut around: Vec<_> = around.filter_map(ast::Module::cast).collect();
            around.reverse();
            let folders = around.iter().filter_map(|it| path_of(it).or(name(it)));
            let folder = folders.fold(below.clone(), |folder, it| folder.join(it));
            let places = match path_of(&module) {
                Some(path) if around.is_empty() => vec![(beside.join(path), true)],
                Some(path) => vec![(folder.join(path), true)],
                None => vec![
                    (folder.join(format!("{own}.rs")), false),
                    (folder.join(&own).join("mod.rs"), true),
                ],
            };
            let mut places = places
                .into_iter()
                .map(|(it, is_folder)| (plain(&it), is_folder));
            if let Some((file, is_folder)) = places.find(|it| all.contains(&it.0)) {
                declarations.push(Declaration {
                    file,
                    is_folder,
                    removal: layout::removal(&source, view, module.syntax(), false),
                });
            }
        }
    }
    Ok(declarations)
}
