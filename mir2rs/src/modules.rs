//! Which module of the library each of its items is in. That of a single crate has only its root.

use crate::emit::Emitter;
use crate::surface::{Callback, Surface};
use crate::view::view_name;
use rattle_ir::surface::Naming;
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

pub use rattle_lower::library::LibraryModules;
use rattle_lower::library::{crate_of, short};
use rattle_lower::safe::Named;

pub struct Modules<'t> {
    pub all: &'t LibraryModules,
    /// The one that the emitter writes in.
    pub at: usize,
    /// What each public type is called, by its path.
    names: HashMap<&'t str, &'t str>,
    pub texts: Vec<String>,
    /// Rust's closures, with the module of each. It has a function that calls the closure, once MIR does.
    pub externals: Vec<(usize, Callback)>,
    pub callers: BTreeMap<usize, String>,
}

impl<'t> Modules<'t> {
    pub fn new(all: &'t LibraryModules, named: &'t [Named]) -> Self {
        Modules {
            all,
            at: 0,
            names: named
                .iter()
                .map(|it| (it.path.as_str(), it.name.as_str()))
                .collect(),
            texts: vec![String::new(); all.len()],
            externals: Vec::new(),
            callers: BTreeMap::new(),
        }
    }

    /// Whether a crate is the one that the emitter writes, or another of the library's.
    pub fn is_own(&self, name: &str) -> bool {
        self.all.iter().any(|it| it.of == name)
    }

    /// The visibility of what only other modules of the library need.
    pub fn inside(&self) -> &'static str {
        match self.all {
            LibraryModules::Root(_) => "",
            _ => "pub(crate) ",
        }
    }

    /// What says in an error which module it is about.
    pub fn of(&self, module: usize) -> String {
        let name = self.all.name(module);
        name.map_or(String::new(), |it| format!(" of the module `{it}`"))
    }

    /// The Rust path of a module.
    pub fn path(&self, module: usize) -> String {
        let name = self.all.name(module);
        name.map_or("crate::api".into(), |it| format!("crate::api::{it}"))
    }

    /// The module of the crate that declares the item at this path, if the library lists it.
    pub fn home(&self, path: &str) -> Option<usize> {
        self.all.iter().position(|it| it.of == crate_of(path))
    }

    /// What the public type at this path is called in its module. The safe boundary has each that a surface names.
    pub fn name(&self, path: &str) -> Result<&'t str> {
        let name = self.names.get(path).copied();
        name.ok_or_else(|| format!("the safe boundary has no type {path}"))
    }

    /// The public type at this path.
    pub fn named(&self, path: &str) -> Result<String> {
        Ok(self.beside(self.name(path)?, path))
    }

    /// What has this name in the module of the item at this path. Only a named library can refer to a sibling module.
    pub fn beside(&self, name: &str, path: &str) -> String {
        if let LibraryModules::Named(modules) = self.all
            && let Some(at) = self.home(path)
            && at != self.at
        {
            format!("super::{}::{name}", modules[at].name)
        } else {
            name.to_owned()
        }
    }

    pub fn rust(&self, surface: &Surface) -> Result<String> {
        self.written(|named| surface.rust_with(named))
    }

    /// The Rust type of a pointer to a closure.
    pub fn callback(&self, callback: &Callback) -> Result<String> {
        self.written(|named| callback.rust_with(named))
    }

    /// The public type at this path, or its view, whichever a surface has by this name of the source.
    fn type_or_view(&self, name: &str, path: &str) -> Result<String> {
        let own = short(path);
        if name == own {
            return self.named(path);
        }
        if name == view_name(&own) {
            return Ok(self.beside(&view_name(self.name(path)?), path));
        }
        Err(format!("the source calls {path} `{name}`"))
    }

    /// What this writes with the names of the types, if it has each.
    fn written(&self, write: impl Fn(Naming) -> String) -> Result<String> {
        let missing = Cell::new(None);
        let text = write(&|name, path| {
            self.type_or_view(name, path).unwrap_or_else(|error| {
                missing.set(Some(error));
                String::new()
            })
        });
        missing.into_inner().map_or(Ok(text), Err)
    }

    pub fn index(&self, module: &Option<String>) -> Result<usize> {
        (0..self.all.len())
            .find(|&at| self.all.name(at) == module.as_deref())
            .ok_or_else(|| format!("unknown module {module:?}"))
    }

    /// The number of a closure's type.
    pub fn external(&mut self, callback: &Callback) -> usize {
        let known = self.externals.iter().position(|it| it.1 == *callback);
        known.unwrap_or_else(|| {
            self.externals.push((self.at, callback.clone()));
            self.externals.len() - 1
        })
    }
}

impl Emitter<'_, '_> {
    /// The library's text, once all of its modules are written.
    pub fn modules_text(&mut self) -> String {
        let mut texts = std::mem::take(&mut self.modules.texts);
        for (index, text) in &self.modules.callers {
            texts[self.modules.externals[*index].0] += text;
        }
        let mut library = String::new();
        for (at, (module, text)) in self.modules.all.iter().zip(texts).enumerate() {
            let Some(name) = self.modules.all.name(at) else {
                library += &text;
                continue;
            };
            let _ = write!(
                library,
                "/// The crate `{}`.\npub mod {name} {{\nuse crate::mir::{{self, *}};\nuse crate::rt;\n\n{}\n}}\n\n",
                module.of,
                text.trim_end()
            );
        }
        library
    }
}
