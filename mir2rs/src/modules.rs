//! Which module of the library each of its items is in. That of a single crate has only its root.

use crate::emit::Emitter;
use crate::surface::{Callback, Surface};
use crate::types::Id;
use std::collections::BTreeMap;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// A crate of the library, and what safe Rust can call of it.
#[derive(Clone, Debug)]
pub struct Module {
    /// None for the library's root, where a crate is alone.
    pub name: Option<String>,
    /// The crate, as MIR names it.
    pub of: String,
    pub exports: Vec<String>,
}

/// A public type of a crate, once something has used it.
pub struct Wrapped {
    pub name: String,
    pub id: Id,
    pub module: usize,
}

pub struct Modules<'t> {
    pub all: &'t [Module],
    /// The one that the emitter writes in.
    pub at: usize,
    pub texts: Vec<String>,
    pub wrapped: Vec<Wrapped>,
    /// The types that a module has from another one.
    imports: Vec<(usize, Id)>,
    /// Rust's closures, with the module of each. It has a function that calls the closure, once MIR does.
    pub externals: Vec<(usize, Callback)>,
    pub callers: BTreeMap<usize, String>,
}

impl<'t> Modules<'t> {
    pub fn new(all: &'t [Module]) -> Self {
        Modules {
            all,
            at: 0,
            texts: vec![String::new(); all.len()],
            wrapped: Vec::new(),
            imports: Vec::new(),
            externals: Vec::new(),
            callers: BTreeMap::new(),
        }
    }

    /// Whether a crate is the one that the emitter writes, or another of the library's.
    pub fn is_own(&self, name: &str) -> bool {
        self.all.iter().any(|it| it.of == name)
    }

    /// The name of the module that the emitter writes in.
    pub fn name(&self) -> Option<String> {
        self.all.get(self.at)?.name.clone()
    }

    /// The visibility of what only other modules of the library need.
    pub fn inside(&self) -> &'static str {
        match self.all {
            [Module { name: None, .. }] => "",
            _ => "pub(crate) ",
        }
    }

    /// What says in an error which module it is about.
    pub fn of(&self, module: usize) -> String {
        let name = self.all.get(module).and_then(|it| it.name.as_ref());
        name.map_or(String::new(), |it| format!(" of the module `{it}`"))
    }

    /// The Rust path of a module.
    pub fn path(&self, module: usize) -> String {
        let name = self.all.get(module).and_then(|it| it.name.as_ref());
        name.map_or("crate::api".into(), |it| format!("crate::api::{it}"))
    }

    /// The module of the crate that declares the item at this path, if the library lists it.
    pub fn home(&self, path: &str) -> Option<usize> {
        self.all.iter().position(|it| it.of == crate_of(path))
    }

    fn name_of(&self, module: usize) -> &str {
        let name = self.all.get(module).and_then(|it| it.name.as_deref());
        name.unwrap_or("the crate")
    }

    /// What the module that the emitter writes in calls a type.
    pub fn named(&self, name: &str, path: Option<&str>) -> String {
        let home = path.and_then(|it| self.home(it));
        match home.filter(|it| *it != self.at) {
            Some(home) => format!("super::{}::{name}", self.name_of(home)),
            None => name.to_string(),
        }
    }

    pub fn rust(&self, surface: &Surface) -> String {
        surface.rust_with(&|name, path| self.named(name, path))
    }

    /// The Rust type of a pointer to a closure.
    pub fn callback(&self, callback: &Callback) -> String {
        callback.rust_with(&|name, path| self.named(name, path))
    }

    /// Notes that this module uses the type at a path. It is in the module of its crate, or else in the first that uses it.
    pub fn wrap(&mut self, name: &str, id: Id, path: &str) {
        let known = self.wrapped.iter().find(|it| it.id == id);
        let module = match known.map(|it| it.module) {
            Some(it) => it,
            None => {
                let module = self.home(path).unwrap_or(self.at);
                self.wrapped.push(Wrapped {
                    name: name.to_string(),
                    id,
                    module,
                });
                module
            }
        };
        if module != self.at && !self.imports.contains(&(self.at, id)) {
            self.imports.push((self.at, id));
        }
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
    pub fn modules_text(&mut self) -> Result<String> {
        self.check_imports()?;
        let mut texts = std::mem::take(&mut self.modules.texts);
        for (index, text) in &self.modules.callers {
            texts[self.modules.externals[*index].0] += text;
        }
        let mut library = String::new();
        for (module, text) in self.modules.all.iter().zip(texts) {
            let Some(name) = &module.name else {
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
        Ok(library)
    }

    /// Checks that no module has a type which nothing but the order of the manifest gives it.
    fn check_imports(&self) -> Result<()> {
        let all = &self.modules;
        for &(at, id) in &all.imports {
            let path = self.path_of(id)?;
            if all.home(&path).is_none() {
                let first = all.wrapped.iter().find(|it| it.id == id);
                let names = [first.map_or(at, |it| it.module), at];
                plant!(
                    return Err(twice(&path, names.map(|it| all.name_of(it)))),
                    "library-twice" => drop(names)
                );
            }
        }
        Ok(())
    }
}

/// Why two modules can't both have an item of a crate that the library doesn't list.
pub fn twice(path: &str, modules: [&str; 2]) -> String {
    let ([one, two], of) = (modules, crate_of(path));
    format!(
        "the modules `{one}` and `{two}` would each define {path}. List its crate `{of}` too, whose module then has it"
    )
}

/// The crate of an item, as its path starts.
pub fn crate_of(path: &str) -> &str {
    path.split("::").next().unwrap_or_default()
}
