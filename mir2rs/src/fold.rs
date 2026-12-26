//! Writes the types and functions that are the same but for names only once.
//!
//! A generic function has an instance for each of its arguments, and most of them differ only in what their types and
//! callees are called. Two items are one if their text is the same, and if each name in the one is of the same item as
//! the name in its place in the other. LLVM merges some of these functions itself, but late, and none whose types only
//! have other names.

use crate::map::Map;
use crate::types::Result;
use std::collections::{BTreeSet, HashMap};

/// Around each name that may change, in what the emitter writes. No text of a program has it, since a string's bytes are
/// escaped.
const MARK: char = '\u{1}';

/// Around the number of a statement, before each line that is from it. [`fold`] takes them out.
const STATEMENT: char = '\u{2}';

/// Around the name of a function that the library calls, and around what it gives it.
const CALL: char = '\u{3}';

/// For each line of an item, the number of its statement.
type Statements = Vec<Option<usize>>;

/// What a line starts with that is from the statement with this number.
pub fn statement(number: usize) -> String {
    format!("{STATEMENT}{number}{STATEMENT}")
}

/// The text without those numbers, and the number of each line.
fn numbered(text: &str) -> (String, Statements) {
    let (mut out, mut numbers) = (String::new(), Vec::new());
    for line in text.split_inclusive('\n') {
        let split = line.strip_prefix(STATEMENT);
        let split = split.and_then(|it| it.split_once(STATEMENT));
        let (number, line) = split.map_or((None, line), |it| (it.0.parse().ok(), it.1));
        numbers.push(number);
        out += line;
    }
    (out, numbers)
}

/// Before a name whose address is all that is asked for, and never that of a copy for AVX2.
const PLAIN: &str = "crate::mir::";

/// The address of the function with this name, which is the same wherever this is.
pub fn pointer(name: &str) -> String {
    format!("{PLAIN}{name} as *const () as *mut u8")
}

/// A name that [`Folded::text`] replaces.
pub fn name(plain: &str) -> String {
    format!("{MARK}{plain}{MARK}")
}

/// The library's call of one of the functions, for which [`Folded::library`] picks a copy if there are two.
pub fn call(name: &str, arguments: &str) -> String {
    format!("{CALL}{name}{CALL}{arguments}{CALL}")
}

/// A type or a function.
pub struct Item {
    /// What [`name`] made of its name, or `None` if it has to keep its own.
    pub name: Option<String>,
    /// Which of the program's it is.
    pub doc: String,
    /// The path of the function that it is in MIR, if it is one.
    pub path: Option<String>,
    pub kind: Kind,
    pub text: String,
}

/// What an item is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Function {
        /// Whether it does what AVX2 or FMA has instructions for, and not only what it calls.
        has_vectors: bool,
    },
    /// A type or a static.
    Other,
}

/// The items that are left.
pub struct Folded {
    /// The new name for each.
    names: HashMap<String, String>,
    pub items: String,
    pub map: Map,
    /// The functions, by their new names.
    functions: HashMap<String, Function>,
}

/// A function that is left.
struct Function {
    text: String,
    /// The paths and the statements of all that it stands for.
    of: Vec<(String, Statements)>,
    docs: String,
    /// The names in it.
    others: Vec<String>,
    /// Whether it has vectors, or calls what reaches some.
    reaches_vectors: bool,
}

/// What every function of the second copy has, or a caller into which it is inlined.
const AVX2: &str = "#[target_feature(enable = \"avx2,fma\")]\n";
pub const INLINE_ALWAYS: &str = "#[inline(always)]\n";

/// The build for which there are two sets, as in `simd.rs`.
macro_rules! two_sets {
    () => {
        r#"all(target_arch = "x86_64", target_feature = "sse2", not(target_feature = "avx2"), not(mir2rs_scalar))"#
    };
}

/// By which the library calls a function that has a copy, and the start of the module with the copies.
const PICK: &str = concat!(
    "\
/// Calls a function, or its copy for AVX2 and FMA if there is one and the CPU has both. It asks the same of its caller as the
/// function does.
#[cfg(",
    two_sets!(),
    ")]
macro_rules! pick {
    ($function:ident($($argument:expr),*)) => {
        // The copy also asks that the CPU has both.
        if $crate::simd::choice::has_avx2() { $crate::mir::avx2::$function($($argument),*) } else { $crate::mir::$function($($argument),*) }
    };
}
#[cfg(not(",
    two_sets!(),
    "))]
macro_rules! pick {
    ($function:ident($($argument:expr),*)) => { $crate::mir::$function($($argument),*) };
}
pub(crate) use pick;

/// What reaches a vector, once more, with all that it calls. Only a CPU with AVX2 and FMA can run it.
#[cfg(",
    two_sets!(),
    ")]
pub mod avx2 {
use super::*;

// SAFETY: only the functions here use it, which nobody may call where the CPU lacks AVX2.
const SET: simd::Avx2 = unsafe { simd::Avx2::new() };

"
);

/// The text between the names, and the names.
fn split(text: &str) -> (Vec<&str>, Vec<&str>) {
    let mut parts = (Vec::new(), Vec::new());
    for (index, part) in text.split(MARK).enumerate() {
        match index % 2 {
            0 => parts.0.push(part),
            _ => parts.1.push(part),
        }
    }
    parts
}

/// The names in a text but for those of which it only has the address.
fn reached(text: &str) -> Vec<&str> {
    let (between, names) = split(text);
    let own = names.into_iter().zip(between);
    own.filter(|(_, before)| !before.ends_with(PLAIN))
        .map(|(name, _)| name)
        .collect()
}

pub fn fold(mut items: Vec<Item>) -> Result<Folded> {
    let mut statements = Vec::new();
    for item in &mut items {
        let (text, own) = numbered(&item.text);
        item.text = text;
        statements.push(own);
    }
    let mut found = HashMap::new();
    for (index, item) in items.iter().enumerate() {
        if let Some(name) = &item.name {
            found.insert(name.trim_matches(MARK), index);
        }
    }
    // What each is without its names, and which items these are.
    let mut texts = HashMap::new();
    let mut shapes = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let (text, names) = split(&item.text);
        // One that keeps its name is only ever itself.
        let own = item.name.is_none().then_some(index);
        let next = texts.len();
        let text = *texts.entry((text, own)).or_insert(next);
        let names: Result<Vec<usize>> = names
            .iter()
            .map(|it| {
                found
                    .get(it)
                    .copied()
                    .ok_or(format!("nothing is called {it}"))
            })
            .collect();
        shapes.push((text, names?));
    }

    // All start as one class. Each round splits those that have another text, or names of what a round before split, so
    // what no round splits does the same.
    let mut classes = vec![0; items.len()];
    let mut count = 1;
    loop {
        let mut numbers = HashMap::new();
        let mut next = Vec::new();
        for (text, names) in &shapes {
            let names: Vec<usize> = names.iter().map(|&it| classes[it]).collect();
            let number = numbers.len();
            next.push(*numbers.entry((*text, names)).or_insert(number));
        }
        classes = next;
        if numbers.len() == count {
            break;
        }
        count = numbers.len();
    }

    // A class has the name of its first, and says what all of them are.
    let mut members: Vec<Vec<(&Item, &Statements)>> = vec![Vec::new(); count];
    for ((item, own), &class) in items.iter().zip(&statements).zip(&classes) {
        members[class].push((item, own));
    }
    let mut folded = Folded {
        names: HashMap::new(),
        items: String::new(),
        map: Map::default(),
        functions: HashMap::new(),
    };
    let mut reaches: Vec<bool> = members
        .iter()
        .map(|it| {
            it.iter()
                .any(|(item, _)| item.kind == Kind::Function { has_vectors: true })
        })
        .collect();
    loop {
        let mut has_changed = false;
        for (item, &class) in items.iter().zip(&classes) {
            let names = reached(&item.text);
            if !reaches[class] && names.iter().any(|it| reaches[classes[found[it]]]) {
                reaches[class] = true;
                has_changed = true;
            }
        }
        if !has_changed {
            break;
        }
    }
    for class in &members {
        for (item, _) in class {
            if let (Some(own), Some(first)) = (&item.name, &class[0].0.name) {
                let [own, first] = [own, first].map(|it| it.trim_matches(MARK).to_string());
                folded.names.insert(own, first);
            }
        }
    }
    let mut line = 1;
    for (class, &reaches_vectors) in members.iter().zip(&reaches) {
        let docs: String = class.iter().map(|it| it.0.doc.as_str()).collect();
        let text = folded.text(&class[0].0.text)?;
        for (item, statements) in class {
            if let Some(path) = &item.path {
                folded
                    .map
                    .add(path, line + docs.lines().count(), statements);
            }
        }
        if let (Kind::Function { .. }, Some(name)) = (class[0].0.kind, &class[0].0.name) {
            let own = class
                .iter()
                .filter_map(|(item, statements)| Some((item.path.clone()?, (*statements).clone())));
            let mut others = Vec::new();
            for it in reached(&class[0].0.text) {
                others.push(folded.text(&self::name(it))?);
            }
            let function = Function {
                reaches_vectors,
                text: text.clone(),
                of: own.collect(),
                docs: docs.clone(),
                others,
            };
            folded.functions.insert(folded.text(name)?, function);
        }
        let text = format!("{docs}{text}\n");
        line += text.lines().count();
        folded.items += &text;
    }
    Ok(folded)
}

impl Folded {
    /// The text of the library with the names that are left.
    ///
    /// With `avx2`, each function that it calls and that reaches a vector gets a second copy for AVX2 and FMA in the items, with
    /// all that it calls. If both copies shared what reaches no vector, LLVM would inline less of it into either.
    pub fn library(&mut self, text: &str, avx2: bool) -> Result<String> {
        let (mut out, mut entries) = (String::new(), BTreeSet::new());
        let mut parts = text.split(CALL);
        out += parts.next().unwrap_or_default();
        while let (Some(name), Some(arguments), Some(rest)) =
            (parts.next(), parts.next(), parts.next())
        {
            let new = self.text(name)?;
            if avx2 && self.functions[&new].reaches_vectors {
                out += &format!("mir::pick!({name}({arguments}))");
                entries.insert(new);
            } else {
                out += &format!("mir::{name}({arguments})");
            }
            out += rest;
        }
        if avx2 {
            self.copy_for_avx2(entries)?;
        }
        self.text(&out)
    }

    fn copy_for_avx2(&mut self, entries: BTreeSet<String>) -> Result<()> {
        if entries.is_empty() {
            return Err(
                "no export that could use AVX2 or FMA, so `avx2 = true` does nothing".into(),
            );
        }
        let mut chosen = entries.clone();
        let mut left: Vec<String> = entries.iter().cloned().collect();
        while let Some(it) = left.pop() {
            for other in &self.functions[&it].others {
                // The others are types, of which both copies have the same.
                if self.functions.contains_key(other) && chosen.insert(other.clone()) {
                    left.push(other.clone());
                }
            }
        }
        self.items += PICK;
        let mut line = self.items.lines().count() + 1;
        for name in &chosen {
            let Function { text, of, docs, .. } = &self.functions[name];
            // rustc takes no `inline(always)` beside a `target_feature`. A function with it is compiled as a part of its
            // callers, which have the features. With a mere `inline` beside them, LLVM leaves loops over vectors in calls, which
            // took up to 58% more instructions in `rs bench h264_transform`. One compiled apart would be slow and still right, since Rust passes vectors in
            // memory. Only what the library calls is compiled by itself.
            let plain = text.strip_prefix(INLINE_ALWAYS);
            let (attributes, text) = match plain {
                Some(it) if entries.contains(name) => (AVX2, it),
                Some(it) => (INLINE_ALWAYS, it),
                None => (AVX2, text.as_str()),
            };
            // How many lines are before the function's own, as `statements` counts them.
            let start = docs.lines().count() + 1 - usize::from(plain.is_some());
            for (path, statements) in of {
                self.map.add(path, line + start, statements);
            }
            let text = format!("{docs}{attributes}{text}\n");
            line += text.lines().count();
            self.items += &text;
        }
        self.items += "}\n";
        Ok(())
    }

    /// The text with the names that are left.
    pub fn text(&self, text: &str) -> Result<String> {
        let mut out = String::new();
        for (index, part) in text.split(MARK).enumerate() {
            out += match index % 2 {
                0 => part,
                _ => self
                    .names
                    .get(part)
                    .ok_or(format!("nothing is called {part}"))?,
            };
        }
        Ok(out)
    }
}
