//! The functions that cross between a library and C, and what is taken as given of C.

use rattle_ir::interface::Interface;
use rattle_ir::syntax::Program;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

/// The names in C of what a crate exports, and of what it only declares, each by its path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Binding {
    /// These exports use the JVM's native calling convention.
    pub jni: bool,
    /// The functions that C can call.
    pub exports: BTreeMap<String, String>,
    /// The functions of an `unsafe extern "Rattle"`, each with the C function that is one. The program that was proven has a body for
    /// each, which is a model: it shows that the contract can be kept, and Rattle's interpreter runs it. C's takes its place here. One
    /// with the name [`CALLED`] calls the function that its first argument leads to, with the others.
    pub imports: BTreeMap<String, String>,
    /// The types that only C knows what is in. What a crate has there is for the models, and code that needs the layout of one is refused:
    /// it can hold its address, and nothing more.
    pub opaque: BTreeSet<String>,
    /// The types of ours that C only has the address of, which are the reverse: only we know what is in one. C gets a `Box` of it to
    /// give back, and lends a reference.
    pub handles: BTreeSet<String>,
    /// The types of ours that are one address, and that C has as this address. It gives the value back with that, and also lends it so:
    /// for a `&` of one, C passes the address itself. Only we know what is there.
    pub pointers: BTreeSet<String>,
    /// The types of ours that C keeps as a struct of two addresses, each with a number after it: a borrow, and what lent it. C copies
    /// one as it likes and passes it by value, also for a `&` or `&mut` of one, which then leads to C's copy for the call.
    pub borrows: BTreeSet<String>,
    /// The types of ours that C copies as so many numbers, and never looks into, each with an array of such numbers as `[u64; 2]`. Only
    /// we know what is there. Its size has to be the array's.
    pub values: BTreeMap<String, String>,
}

impl From<&snek_manifest::C> for Binding {
    fn from(c: &snek_manifest::C) -> Self {
        Self {
            jni: c.jni,
            exports: c.exports.clone(),
            imports: c.imports.clone(),
            opaque: c.opaque.clone(),
            handles: c.handles.clone(),
            pointers: c.pointers.clone(),
            borrows: c.borrows.clone(),
            values: c.values.clone(),
        }
    }
}

/// A binding after all name, type and axiom checks have passed.
///
/// Backends should accept this wrapper when they rely on the binding's
/// invariants. The original [`Binding`] remains available to schema readers
/// and test fixtures that are constructing deliberately invalid inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedBinding {
    binding: Binding,
}

impl std::ops::Deref for CheckedBinding {
    type Target = Binding;

    fn deref(&self) -> &Binding {
        &self.binding
    }
}

impl CheckedBinding {
    /// Both in one library. Each was checked against its own crate, so only what they share is left.
    pub(crate) fn join(mut self, more: Self) -> Result<Self> {
        let own = &mut self.binding;
        let more = more.binding;
        if own.jni != more.jni && !own.exports.is_empty() && !more.exports.is_empty() {
            return Err("cannot mix JNI exports with ordinary C exports".into());
        }
        if own.exports.is_empty() {
            own.jni = more.jni;
        }
        for path in more.imports.keys().chain(more.exports.keys()) {
            if own.imports.contains_key(path) || own.exports.contains_key(path) {
                return Err(format!("two bindings for {path}"));
            }
        }
        own.exports.extend(more.exports);
        own.imports.extend(more.imports);
        own.check_names()?;
        own.opaque.extend(more.opaque);
        own.handles.extend(more.handles);
        own.pointers.extend(more.pointers);
        own.borrows.extend(more.borrows);
        for (path, repr) in more.values {
            if own
                .values
                .insert(path.clone(), repr.clone())
                .is_some_and(|old| old != repr)
            {
                return Err(format!("two representations for {path}"));
            }
        }
        own.check_kinds(|_| true)?;
        Ok(self)
    }
}

/// In the place of a name: the function that an import's first argument leads to, as C passes a callback. Its type is on the list of
/// what only C knows.
pub const CALLED: &str = "*";

/// The file in a crate's folder with the contracts that its imports are trusted to keep.
pub const AXIOMS: &str = "imports.axioms";

/// The start of a file with what [`Binding::axioms`] gives.
const HEAD: &str = "the proof holds only if C keeps these contracts, none of these functions unwinds, and each leaves the thread rounding to the nearest, a half to even, without FTZ or DAZ, and nothing here is proven of C\n";
/// What a line starts with that says why, which nothing compares.
const WHY: &str = "    // Why: ";

/// The bits of each number in the array that C has a value as, and how many there are.
pub fn numbers(text: &str) -> Result<(u32, u64)> {
    let inner = text.strip_prefix("[u").and_then(|it| it.strip_suffix(']'));
    let (bits, count) = inner.and_then(|it| it.split_once("; ")).unwrap_or_default();
    match (bits, count.parse()) {
        ("8" | "16" | "32" | "64", Ok(count @ 1..)) => Ok((bits.parse().unwrap_or(8), count)),
        _ => Err(format!(
            "`{text}` is no array of numbers, such as `[u64; 2]`"
        )),
    }
}

/// Compares the axioms file in this folder with the contracts of the MIR. A crate that calls nothing in C has no such file.
pub fn check_axioms(folder: &Path, binding: &Binding, interface: &Interface) -> Result<()> {
    let path = folder.join(AXIOMS);
    let is_there = path.exists();
    if binding.imports.is_empty() {
        return match is_there {
            true => Err(format!(
                "{} is of no use, as nothing is called in C",
                path.display()
            )),
            false => Ok(()),
        };
    }
    let committed = if is_there {
        rattle_ir::proof::read(&path)?
    } else {
        String::new()
    };
    binding
        .check_axioms(interface, &committed)
        .map_err(|it| format!("{}: {it}", path.display()))
}

impl Binding {
    /// Every declaration of a driver facade must be audited, even if the same edit
    /// removed both the import mapping and its entry in imports.axioms.
    pub fn check_facade(&self, interface: &Interface) -> Result<()> {
        for path in interface.imports.keys() {
            if !self.imports.contains_key(path) {
                return Err(format!("{path} is missing from [c.imports] and {AXIOMS}"));
            }
        }
        Ok(())
    }

    /// Validate every invariant needed by a backend and seal this binding.
    pub fn verify(
        self,
        folder: &Path,
        program: &Program,
        interface: &Interface,
    ) -> Result<CheckedBinding> {
        check_axioms(folder, &self, interface)?;
        self.seal(program, interface)
    }

    /// The same for imports whose axioms are in no crate's folder, as those of a host. This is the text of that file.
    pub fn verify_text(
        self,
        axioms: &str,
        program: &Program,
        interface: &Interface,
    ) -> Result<CheckedBinding> {
        self.check_axioms(interface, axioms)?;
        self.seal(program, interface)
    }

    fn seal(self, program: &Program, interface: &Interface) -> Result<CheckedBinding> {
        self.check(Some(interface))?;
        self.check_types(program, Some(interface))?;
        Ok(CheckedBinding { binding: self })
    }

    fn check_names(&self) -> Result<()> {
        if let Some(path) = self
            .exports
            .keys()
            .find(|path| self.imports.contains_key(*path))
        {
            return Err(format!("{path} is both an import and an export"));
        }
        let mut names = BTreeSet::new();
        let imports = self.imports.iter().filter(|it| it.1 != CALLED);
        for (path, name) in self.exports.iter().chain(imports) {
            let mut bytes = name.bytes();
            let is_letter = |it: u8| it == b'_' || it.is_ascii_alphabetic();
            let starts = bytes.next().is_some_and(is_letter);
            if !starts || !bytes.all(|it| is_letter(it) || it.is_ascii_digit()) {
                return Err(format!("C can't have the name `{name}` of {path}"));
            }
            if !names.insert(name) {
                return Err(format!("two functions have the name {name} in C"));
            }
        }
        Ok(())
    }

    /// Refuses a name that C can't have, or has already, and a path of the wrong kind.
    pub fn check(&self, interface: Option<&Interface>) -> Result<()> {
        self.check_names()?;
        let interface = interface.ok_or("only a crate's interface says what C can call")?;
        for (path, name) in &self.exports {
            if name.starts_with("mir2llvm_") {
                return Err(format!("the name {name} of {path} is for the runtime"));
            }
            if !interface.functions.contains_key(path) {
                return Err(format!("{path} isn't a public function"));
            }
        }
        for path in self.imports.keys() {
            if !interface.imports.contains_key(path) {
                return Err(format!(
                    "{path} isn't declared in an `unsafe extern \"Rattle\"`, so C's {} can't take its place",
                    self.imports[path]
                ));
            }
        }
        Ok(())
    }

    /// Refuses a type that the program and its crates don't have, and one that C is said to have in two ways. MIR has no type that
    /// nothing makes or looks into, as that of a callback.
    pub fn check_types(&self, program: &Program, interface: Option<&Interface>) -> Result<()> {
        self.check_kinds(|path| {
            interface.is_some_and(|all| all.types.contains_key(path))
                || program.definitions.contains_key(path)
        })
    }

    fn check_kinds(&self, known: impl Fn(&str) -> bool) -> Result<()> {
        let kinds: [(&str, Vec<&String>); 5] = [
            ("opaque", self.opaque.iter().collect()),
            ("a handle", self.handles.iter().collect()),
            ("a pointer", self.pointers.iter().collect()),
            ("a borrow", self.borrows.iter().collect()),
            ("a value", self.values.keys().collect()),
        ];
        let mut seen: HashMap<&str, &str> = HashMap::new();
        for (kind, paths) in kinds {
            for it in paths {
                if !known(it) {
                    return Err(format!(
                        "{it} can't be {kind}: this program has no such type"
                    ));
                }
                if let Some(other) = seen.insert(it, kind) {
                    return Err(format!("{it} is {other}, so it can't be {kind} too"));
                }
            }
        }
        for (it, text) in &self.values {
            numbers(text).map_err(|error| format!("{it} can't be a value: {error}"))?;
        }
        Ok(())
    }

    /// What a proof takes as given of C, and no more: the contract of each import. A file of the crate has this text, with a line for
    /// each that says why it holds.
    pub fn axioms(&self, interface: &Interface) -> Result<String> {
        self.check(Some(interface))?;
        let mut text = HEAD.to_string();
        for (path, name) in &self.imports {
            let import = &interface.imports[path];
            let _ = match name == CALLED {
                true => write!(
                    text,
                    "\naxiom {path}, of the function that its first argument leads to\n"
                ),
                false => write!(text, "\naxiom {path}, of the symbol `{name}`\n"),
            };
            add_contract(&mut text, import.is_total, &import.source);
        }
        Ok(text)
    }

    /// Compares that file of the crate with the contracts of the MIR, and looks for a reason for each.
    pub fn check_axioms(&self, interface: &Interface, committed: &str) -> Result<()> {
        check_contract_axioms(&self.axioms(interface)?, committed, "C")
    }
}

/// The lines of one axiom after its first: whether each call ends, and the declaration with its clauses.
pub(crate) fn add_contract(text: &mut String, is_total: bool, source: &[String]) {
    if is_total {
        *text += "    // Each call of it ends.\n";
    }
    for line in source {
        let _ = writeln!(text, "    {line}");
    }
}

/// Compares a crate's file of axioms with all that its translation takes as given, and looks for a reason for each. Both the
/// imports of C and the crates that Rust [stands in](crate::stand_ins) for are checked by this. `keeper` keeps the contracts.
pub(crate) fn check_contract_axioms(expected: &str, committed: &str, keeper: &str) -> Result<()> {
    let own: Vec<&str> = committed
        .lines()
        .filter(|it| !it.starts_with(WHY))
        .collect();
    if own != expected.lines().collect::<Vec<_>>() {
        return Err(format!(
            "the proof takes other contracts as given than the file has. Read each that is new, say in a line `{}` why {keeper} keeps it, and test it. These are all:\n{expected}",
            WHY.trim()
        ));
    }
    let mut lines = committed.lines();
    while let Some(line) = lines.next() {
        let why = |it: &str| it.strip_prefix(WHY).is_some_and(|it| !it.trim().is_empty());
        if line.starts_with("axiom ") && !lines.next().is_some_and(why) {
            return Err(format!("no line `{}` comes after `{line}`", WHY.trim()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod test;
