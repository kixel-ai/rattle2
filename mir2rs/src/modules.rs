//! Which module of the library each of its items is in. That of a single crate has only its root.

use crate::emit::Emitter;
use crate::surface::Callback;
use crate::types::Id;
use std::collections::{BTreeMap, BTreeSet};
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

    /// Notes that this module uses a type of the crate `of`. It is in the module of that crate, or else in the first that uses it.
    pub fn wrap(&mut self, name: &str, id: Id, of: &str) {
        let known = self.wrapped.iter().find(|it| it.id == id);
        let module = match known.map(|it| it.module) {
            Some(it) => it,
            None => {
                let own = self.all.iter().position(|it| it.of == of);
                let module = own.unwrap_or(self.at);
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
        let uses = self.uses()?;
        let mut texts = std::mem::take(&mut self.modules.texts);
        for (index, text) in &self.modules.callers {
            texts[self.modules.externals[*index].0] += text;
        }
        let mut library = String::new();
        for ((module, uses), text) in self.modules.all.iter().zip(uses).zip(texts) {
            let Some(name) = &module.name else {
                library += &text;
                continue;
            };
            let _ = write!(
                library,
                "/// The crate `{}`.\npub mod {name} {{\nuse crate::mir::{{self, *}};\nuse crate::rt;\n{uses}\n{}\n}}\n\n",
                module.of,
                text.trim_end()
            );
        }
        Ok(library)
    }

    /// What each module takes from the others.
    fn uses(&mut self) -> Result<Vec<String>> {
        let mut uses = vec![String::new(); self.modules.all.len()];
        let mut names: Vec<BTreeSet<String>> = Vec::new();
        for module in self.modules.all {
            // A function's name can't hide a type's, but nobody could tell the two apart in another language.
            let functions = module.exports.iter();
            let functions = functions.filter(|it| self.interface.functions[*it].owner.is_none());
            names.push(functions.map(|it| crate::emit::short(it)).collect());
        }
        for (at, id) in std::mem::take(&mut self.modules.imports) {
            let path = self.path_of(id)?;
            let name = crate::emit::short(&path);
            let all = &self.modules;
            let home = all.wrapped.iter().find(|it| it.id == id);
            let home = &all.all[home.map_or(0, |it| it.module)];
            let own = &all.all[at];
            if !path.starts_with(&format!("{}::", home.of)) {
                let of = path.split("::").next().unwrap_or_default();
                let names = [home, own].map(|it| it.name.clone().unwrap_or_default());
                plant!(
                    return Err(format!(
                        "the modules `{}` and `{}` would each define {path}. List its crate `{of}` too, whose module then has it",
                        names[0], names[1]
                    )),
                    "library-twice" => {}
                );
            }
            let mut others = all.wrapped.iter().filter(|it| it.module == at);
            if let Some(other) = others.find(|it| it.name == name).map(|it| it.id) {
                return Err(self.one_name(other, id, at)?);
            }
            if !names[at].insert(name.clone()) {
                let of = self.modules.of(at);
                return Err(format!("two items{of} are called {name}, of which one is {path}"));
            }
            let conversions = match self.is_value(id) {
                true => format!("{name}, {name}__from_mir, {name}__into_mir"),
                false => name,
            };
            let from = home.name.clone().unwrap_or_default();
            let _ = writeln!(uses[at], "use super::{from}::{{{conversions}}};");
        }
        Ok(uses)
    }
}
