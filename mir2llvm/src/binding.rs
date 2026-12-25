//! The functions that cross between a library and C, and what is taken as given of C.

use rattle_ir::interface::{Interface, declared};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// The names in C of what a crate exports, and of what it only declares, each by its path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Binding {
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

/// In the place of a name: the function that an import's first argument leads to, as C passes a callback. Its type is on the list of
/// what only C knows.
pub const CALLED: &str = "*";

/// The file in a crate's folder with the contracts that its imports are trusted to keep.
pub const AXIOMS: &str = "imports.axioms";

/// The start of a file with what [`Binding::axioms`] gives.
const HEAD: &str = "the proof holds only if C keeps these contracts and none of these functions unwinds, and nothing here is proven of C\n";
/// What a line starts with that says why, which nothing compares.
const WHY: &str = "    // Why: ";

/// The bits of each number in the array that C has a value as, and how many there are.
pub(crate) fn numbers(text: &str) -> Result<(u32, u64)> {
    let inner = text.strip_prefix("[u").and_then(|it| it.strip_suffix(']'));
    let (bits, count) = inner.and_then(|it| it.split_once("; ")).unwrap_or_default();
    match (bits, count.parse()) {
        ("8" | "16" | "32" | "64", Ok(count @ 1..)) => Ok((bits.parse().unwrap_or(8), count)),
        _ => Err(format!(
            "`{text}` is no array of numbers, such as `[u64; 2]`"
        )),
    }
}

impl Binding {
    /// Refuses a name that C can't have, or has already, and a path of the wrong kind.
    pub(crate) fn check(&self, interface: Option<&Interface>) -> Result<()> {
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

    /// The path and C's name of each import, by the path that MIR has for it.
    pub(crate) fn symbols(&self) -> BTreeMap<String, (&str, &str)> {
        let imports = self.imports.iter();
        imports
            .map(|(path, name)| (declared(path), (path.as_str(), name.as_str())))
            .collect()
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
            if import.is_total {
                text += "    // Each call of it ends.\n";
            }
            for line in &import.source {
                let _ = writeln!(text, "    {line}");
            }
        }
        Ok(text)
    }

    /// Compares that file of the crate with the contracts of the MIR, and looks for a reason for each.
    pub fn check_axioms(&self, interface: &Interface, committed: &str) -> Result<()> {
        let expected = self.axioms(interface)?;
        let own: Vec<&str> = committed
            .lines()
            .filter(|it| !it.starts_with(WHY))
            .collect();
        if own != expected.lines().collect::<Vec<_>>() {
            return Err(format!(
                "the proof takes other contracts as given than the file has. Read each that is new, say in a line `{}` why C keeps it, and test it. These are all:\n{expected}",
                WHY.trim()
            ));
        }
        let mut lines = committed.lines();
        while let Some(line) = lines.next() {
            if line.starts_with("axiom ") && !lines.next().is_some_and(|it| it.starts_with(WHY)) {
                return Err(format!("no line `{}` comes after `{line}`", WHY.trim()));
            }
        }
        Ok(())
    }
}
