//! Generate declarations and the dispatch table together. A backend supplies the
//! types in its handles and implements the operations at the leaves of the table.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod test;

pub struct Function<'a> {
    pub export: &'a str,
    pub call: &'a str,
    pub parameters: Vec<Parameter>,
    pub result: usize,
    /// Whether it gives a promise of that, and takes an `AbortSignal` after its parameters.
    pub is_async: bool,
}

pub enum Parameter {
    Value(usize, Access),
    Nullable(usize, Access),
    /// Bytes that a caller lends as a value of this type.
    Region(usize, Access),
}

/// What a call does with a handle or the bytes that it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// The caller has it no more.
    Take,
    Read,
    Change,
}

pub enum Type<'a> {
    Unit,
    Bool,
    /// A number with a fixed width of at most 64 bits. A list of these is this array.
    Number(TypedArray),
    /// An `isize`, or an `usize` without a sign. It is a `bigint` in every package, whatever its width in memory is, so a list has
    /// no typed array.
    Word(bool),
    /// An integer of 128 bits, and whether it has a sign.
    Wide(bool),
    Reference(usize),
    /// A fixed-size array of numbers, which is JavaScript's own copy. Only the binding checks the length.
    Array(TypedArray),
    Hidden,
    /// Nothing that the API takes or gives is of this type, so it has no declaration.
    Undeclared,
    /// Its fields if others see them, and whether others make one.
    Struct(Variant<'a>, bool),
    Enum(Vec<Variant<'a>>, bool),
    List {
        element: usize,
        text: bool,
        can_make: bool,
        can_split: bool,
    },
}

impl Type<'_> {
    /// An integer, which is a word if its width is that of an address.
    pub fn integer(bits: u32, is_signed: bool, is_word: bool) -> Result<Self, String> {
        Ok(match (bits, is_signed) {
            _ if is_word => Type::Word(is_signed),
            (8, true) => Type::Number(TypedArray::Int8),
            (8, false) => Type::Number(TypedArray::Uint8),
            (16, true) => Type::Number(TypedArray::Int16),
            (16, false) => Type::Number(TypedArray::Uint16),
            (32, true) => Type::Number(TypedArray::Int32),
            (32, false) => Type::Number(TypedArray::Uint32),
            (64, true) => Type::Number(TypedArray::BigInt64),
            (64, false) => Type::Number(TypedArray::BigUint64),
            (128, _) => Type::Wide(is_signed),
            _ => return Err(format!("unsupported {bits}-bit integer")),
        })
    }
}

/// JavaScript's arrays of numbers with a fixed width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedArray {
    Int8,
    Uint8,
    Int16,
    Uint16,
    Int32,
    Uint32,
    BigInt64,
    BigUint64,
    Float32,
    Float64,
}

impl TypedArray {
    pub const ALL: [TypedArray; 10] = [
        TypedArray::Int8,
        TypedArray::Uint8,
        TypedArray::Int16,
        TypedArray::Uint16,
        TypedArray::Int32,
        TypedArray::Uint32,
        TypedArray::BigInt64,
        TypedArray::BigUint64,
        TypedArray::Float32,
        TypedArray::Float64,
    ];

    pub fn name(self) -> &'static str {
        match self {
            TypedArray::Int8 => "Int8Array",
            TypedArray::Uint8 => "Uint8Array",
            TypedArray::Int16 => "Int16Array",
            TypedArray::Uint16 => "Uint16Array",
            TypedArray::Int32 => "Int32Array",
            TypedArray::Uint32 => "Uint32Array",
            TypedArray::BigInt64 => "BigInt64Array",
            TypedArray::BigUint64 => "BigUint64Array",
            TypedArray::Float32 => "Float32Array",
            TypedArray::Float64 => "Float64Array",
        }
    }

    /// The type of one element.
    fn element(self) -> &'static str {
        match self {
            TypedArray::Int8 | TypedArray::Int16 | TypedArray::Int32 => "number",
            TypedArray::Uint8 | TypedArray::Uint16 | TypedArray::Uint32 => "U53",
            TypedArray::BigInt64 => "I64",
            TypedArray::BigUint64 => "U64",
            TypedArray::Float32 | TypedArray::Float64 => "number",
        }
    }
}

pub struct Variant<'a> {
    pub tag: &'a str,
    pub fields: Vec<(Option<&'a str>, usize)>,
}

/// What both bindings import beside their own part, as `shared.mjs`.
pub const SHARED: &str = include_str!("shared.mjs");

/// This JavaScript without indentation, blank lines, and the comments that have lines of their own, for a package that a browser loads.
/// What is left has the names and line breaks of its source. It refuses a line whose text could go on in the next one, where the
/// indentation may mean something.
///
/// # Errors
///
/// If a template literal, a string, a regex or a comment after code spans lines, or code follows a comment that does.
pub fn stripped(source: &str) -> Result<String, String> {
    let mut code = String::with_capacity(source.len());
    let mut in_comment = false;
    let mut state = LineState::default();
    for (at, line) in source.lines().enumerate() {
        let refuse = |why: &str| Err(format!("line {}: {why}: {line}", at + 1));
        let line = line.trim();
        if in_comment {
            match line.find("*/") {
                None => continue,
                Some(end) if end + 2 == line.len() => {
                    in_comment = false;
                    continue;
                }
                Some(_) => return refuse("code after a comment of several lines"),
            }
        }
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(after) = line.strip_prefix("/*") {
            match after.find("*/") {
                None => {
                    in_comment = true;
                    continue;
                }
                Some(end) if end + 2 == after.len() => continue,
                // Code after a comment, such as one for a bundler, stays with it.
                Some(_) => {}
            }
        }
        if let Err(why) = state.check_line(line) {
            return refuse(why);
        }
        code.push_str(line);
        code.push('\n');
    }
    match in_comment {
        true => Err("a comment without an end".into()),
        false => Ok(code),
    }
}

/// Lexical context carried across code lines so a continuation line starting with `/` (division) is not misread as a regex.
struct LineState {
    parens: Vec<bool>,
    regex_allowed: bool,
    last_word_is_control: bool,
    after_dot: bool,
}

impl Default for LineState {
    fn default() -> Self {
        Self {
            parens: Vec::new(),
            regex_allowed: true,
            last_word_is_control: false,
            after_dot: false,
        }
    }
}

impl LineState {
    /// Verifies that no string, template literal, regex literal, or block comment remains open at the end of `line`.
    fn check_line(&mut self, line: &str) -> Result<(), &'static str> {
        let bytes = line.as_bytes();
        let mut i = 0;
        let mut in_template = false;
        let mut templates: Vec<usize> = Vec::new();

        while let Some(&b) = bytes.get(i) {
            if in_template {
                match b {
                    b'\\' => {
                        if i + 1 >= bytes.len() {
                            return Err("a string of several lines");
                        }
                        i += 2;
                    }
                    b'`' => {
                        i += 1;
                        in_template = false;
                        self.regex_allowed = false;
                        self.last_word_is_control = false;
                        self.after_dot = false;
                    }
                    b'$' if bytes.get(i + 1) == Some(&b'{') => {
                        i += 2;
                        in_template = false;
                        templates.push(0);
                        self.regex_allowed = true;
                        self.last_word_is_control = false;
                        self.after_dot = false;
                    }
                    _ => i += 1,
                }
                continue;
            }

            match b {
                b' ' | b'\t' | b'\r' => i += 1,
                b'\'' | b'"' => {
                    i = scan_quoted(bytes, i + 1, b)?;
                    self.regex_allowed = false;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'`' => {
                    i += 1;
                    in_template = true;
                    self.after_dot = false;
                }
                b'/' if bytes.get(i + 1) == Some(&b'/') => break,
                b'/' if bytes.get(i + 1) == Some(&b'*') => {
                    i = scan_block_comment(bytes, i + 2)?;
                }
                b'/' => {
                    if self.regex_allowed {
                        i = scan_regex(bytes, i + 1)?;
                        self.regex_allowed = false;
                    } else {
                        i += 1;
                        self.regex_allowed = true;
                    }
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'\\' => {
                    if i + 1 >= bytes.len() {
                        return Err("a string of several lines");
                    }
                    i += 1;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'(' => {
                    self.parens.push(self.last_word_is_control);
                    i += 1;
                    self.regex_allowed = true;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b')' => {
                    i += 1;
                    self.regex_allowed = self.parens.pop().unwrap_or(false);
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'{' => {
                    if let Some(depth) = templates.last_mut() {
                        *depth += 1;
                    }
                    i += 1;
                    self.regex_allowed = true;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'}' => {
                    i += 1;
                    if let Some(depth) = templates.last_mut() {
                        if *depth == 0 {
                            templates.pop();
                            in_template = true;
                            continue;
                        }
                        *depth -= 1;
                    }
                    self.regex_allowed = true;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b']' => {
                    i += 1;
                    self.regex_allowed = false;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'+' if bytes.get(i + 1) == Some(&b'+') => {
                    i += 2;
                    self.regex_allowed = false;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'-' if bytes.get(i + 1) == Some(&b'-') => {
                    i += 2;
                    self.regex_allowed = false;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b'.' => {
                    i += 1;
                    if bytes.get(i).is_some_and(u8::is_ascii_digit) {
                        i = scan_number(bytes, i);
                        self.regex_allowed = false;
                        self.after_dot = false;
                    } else {
                        self.after_dot = true;
                    }
                    self.last_word_is_control = false;
                }
                b if b.is_ascii_digit() => {
                    i = scan_number(bytes, i + 1);
                    self.regex_allowed = false;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
                b if is_ident_start(b) => {
                    let start = i;
                    i += 1;
                    while bytes.get(i).is_some_and(|&c| is_ident_continue(c)) {
                        i += 1;
                    }
                    let word = bytes.get(start..i).unwrap_or(&[]);
                    self.regex_allowed = !self.after_dot && is_regex_prefix_keyword(word);
                    self.last_word_is_control =
                        !self.after_dot && matches!(word, b"if" | b"while" | b"for" | b"with");
                    self.after_dot = false;
                }
                _ => {
                    i += 1;
                    self.regex_allowed = true;
                    self.last_word_is_control = false;
                    self.after_dot = false;
                }
            }
        }

        if in_template || !templates.is_empty() {
            return Err("a string of several lines");
        }
        Ok(())
    }
}

fn scan_quoted(bytes: &[u8], mut i: usize, quote: u8) -> Result<usize, &'static str> {
    while let Some(&b) = bytes.get(i) {
        if b == b'\\' {
            if i + 1 >= bytes.len() {
                return Err("a string of several lines");
            }
            i += 2;
        } else if b == quote {
            return Ok(i + 1);
        } else {
            i += 1;
        }
    }
    Err("a string of several lines")
}

fn scan_block_comment(bytes: &[u8], mut i: usize) -> Result<usize, &'static str> {
    while let Some(&b) = bytes.get(i) {
        if b == b'*' && bytes.get(i + 1) == Some(&b'/') {
            return Ok(i + 2);
        }
        i += 1;
    }
    Err("a comment of several lines after code")
}

fn scan_regex(bytes: &[u8], mut i: usize) -> Result<usize, &'static str> {
    let mut in_class = false;
    while let Some(&b) = bytes.get(i) {
        if b == b'\\' {
            if i + 1 >= bytes.len() {
                return Err("a regex of several lines");
            }
            i += 2;
        } else if b == b'[' && !in_class {
            in_class = true;
            i += 1;
        } else if b == b']' && in_class {
            in_class = false;
            i += 1;
        } else if b == b'/' && !in_class {
            i += 1;
            while bytes.get(i).is_some_and(u8::is_ascii_alphabetic) {
                i += 1;
            }
            return Ok(i);
        } else {
            i += 1;
        }
    }
    Err("a regex of several lines")
}

fn scan_number(bytes: &[u8], mut i: usize) -> usize {
    while let Some(&b) = bytes.get(i) {
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'.' {
            i += 1;
        } else {
            break;
        }
    }
    i
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$' || b >= 0x80
}

fn is_ident_continue(b: u8) -> bool {
    is_ident_start(b) || b.is_ascii_digit()
}

fn is_regex_prefix_keyword(word: &[u8]) -> bool {
    matches!(
        word,
        b"return"
            | b"throw"
            | b"case"
            | b"delete"
            | b"void"
            | b"typeof"
            | b"yield"
            | b"await"
            | b"in"
            | b"instanceof"
            | b"new"
            | b"else"
            | b"do"
            | b"default"
    )
}

/// The end of the declarations of every package, by which a program loads the API whatever it is made of.
pub const LOAD: &str = "
/** Loads the code beside this file. */
export declare function load(): Promise<Api>;
";

const PRELUDE: &str = r#"
export type U53 = number & { readonly __u53: unique symbol };
export type U64 = bigint & { readonly __u64: unique symbol };
export type I64 = bigint & { readonly __i64: unique symbol };
export type U128 = bigint & { readonly __u128: unique symbol };
export type I128 = bigint & { readonly __i128: unique symbol };
export interface Owned { [Symbol.dispose](): void }
/** Offsets and lengths count bytes. In snek js, lent usize and isize slices use four little-endian bytes per element. */
export interface Region {
  readonly at: U53;
  readonly length: U53;
  write(bytes: Uint8Array, offset?: number): void;
  readBytes(): Uint8Array;
  fill<T>(run: (bytes: Uint8Array) => T): T;
}
export type NumericArray = Int8Array | Uint8Array | Int16Array | Uint16Array | Int32Array | Uint32Array | BigInt64Array | BigUint64Array | Float32Array | Float64Array;
export type Field = Owned | null | boolean | number | bigint | NumericArray;
"#;

const API: &str = r#"
export interface Api {
  region(offset: number, length: number): Region;
  reserve(length: number): Region;
  copy(bytes: Uint8Array): Region;
  end(): void;
  split(value: Owned): { readonly tag: string; readonly fields: Field[] };
  duplicate<T extends Owned>(value: T): T;
  copyOut(value: Owned): Field[] | NumericArray;
  copyBytes(value: Owned): Uint8Array;
  copyInto(value: Owned, bytes: Uint8Array): void;
"#;

#[derive(Serialize)]
#[serde(untagged)]
enum Entry {
    Namespace(BTreeMap<String, Entry>),
    Method(
        &'static str,
        usize,
        #[serde(skip)] Vec<String>,
        #[serde(skip)] Vec<String>,
    ),
}

/// A method stores the operation and its function or type number. Its signatures
/// are used only when printing the declarations, including enum overloads. The last
/// says what TypeScript has one type for: what Rust calls each number, array and region of it, and what becomes of a handle.
#[derive(Default, Serialize)]
#[serde(transparent)]
pub struct Bindings {
    entries: BTreeMap<String, Entry>,
    /// The interface that a value of each type has, by its name.
    #[serde(skip)]
    types: BTreeMap<String, String>,
}

impl Bindings {
    fn add(
        &mut self,
        path: &[&str],
        op: &'static str,
        index: usize,
        signatures: Vec<String>,
        exact: Vec<String>,
    ) -> Result<(), String> {
        let Some((method, parents)) = path.split_last() else {
            return Err("empty TypeScript path".into());
        };
        let collision = || format!("duplicate TypeScript path {}", path.join("."));
        let mut entries = &mut self.entries;
        for &part in parents {
            let entry = entries
                .entry(part.into())
                .or_insert_with(|| Entry::Namespace(BTreeMap::new()));
            let Entry::Namespace(next) = entry else {
                return Err(collision());
            };
            entries = next;
        }
        if let Some(existing) = entries.get(*method) {
            if let Entry::Method(old_op, _, old_signatures, old_exact) = existing
                && op != "call"
                && *old_op == op
                && *old_signatures == signatures
                && *old_exact == exact
            {
                return Ok(());
            }
            return Err(collision());
        }
        entries.insert(
            (*method).into(),
            Entry::Method(op, index, signatures, exact),
        );
        Ok(())
    }

    /// Each declaration that is of this package alone, by its name: a type, or a method of the `Api` with the names above it. The
    /// runtime refuses a number or a length that its type in Rust can't have, and a handle that a call took, so a method says those too.
    pub fn declared(&self) -> BTreeMap<String, String> {
        fn walk(
            all: &mut BTreeMap<String, String>,
            above: &str,
            entries: &BTreeMap<String, Entry>,
        ) {
            for (name, entry) in entries {
                let name = format!("{above}.{name}");
                match entry {
                    Entry::Namespace(children) => walk(all, &name, children),
                    Entry::Method(_, _, signatures, exact) => {
                        let mut it = signatures.join("; ");
                        if !exact.is_empty() {
                            it.push_str(&format!(" // {}", exact.join(", ")));
                        }
                        all.insert(name, it);
                    }
                }
            }
        }
        let mut all = self.types.clone();
        walk(&mut all, "Api", &self.entries);
        all
    }
}

fn declare(out: &mut String, entries: &BTreeMap<String, Entry>, indent: &str) {
    for (name, entry) in entries {
        match entry {
            Entry::Namespace(children) => {
                out.push_str(&format!("{indent}readonly {name}: {{\n"));
                declare(out, children, &format!("{indent}  "));
                out.push_str(&format!("{indent}}};\n"));
            }
            Entry::Method(_, _, signatures, _) => {
                for signature in signatures {
                    out.push_str(&format!("{indent}{name:?}{signature};\n"));
                }
            }
        }
    }
}

fn identifier(name: &str) -> String {
    let mut out = name.replace(|c: char| !c.is_ascii_alphanumeric(), "_");
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

// Only a path outside the type arguments names the owner. A tuple or slice
// can contain arbitrary paths without belonging to any of their crates.
fn parts(full: &str) -> (&str, &str) {
    if full.starts_with('(') {
        return ("types", "Tuple");
    }
    if full.starts_with('[') {
        return ("types", "Slice");
    }
    let outer = full.split('<').next().unwrap_or(full);
    match outer.split_once("::") {
        Some((root, rest)) => (root, rest.rsplit("::").next().unwrap_or(rest)),
        None => ("types", outer),
    }
}

/// Tells an array from a slice, which only its length does.
fn with_arrays(full: &str) -> String {
    let mut out = String::new();
    let mut open = Vec::new();
    for it in full.chars() {
        match it {
            '[' => open.push(out.len()),
            ';' => {
                if let Some(&at) = open.last() {
                    out.replace_range(at..=at, "Array_");
                }
            }
            ']' => {
                open.pop();
            }
            _ => {}
        }
        out.push(it);
    }
    out
}

fn qualified(full: &str) -> String {
    let path = with_arrays(full)
        .replace("()", "unit")
        .replace('(', "Tuple_")
        .replace('[', "Slice_")
        .replace('&', "Ref_");
    let words = path
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    identifier(&words)
}

fn is_branded(ty: &Type<'_>) -> bool {
    matches!(
        ty,
        Type::Struct(..) | Type::Enum(..) | Type::List { .. } | Type::Hidden
    )
}

fn root(name: &str) -> Result<String, String> {
    let name = identifier(name);
    if matches!(
        name.as_str(),
        "region"
            | "reserve"
            | "copy"
            | "end"
            | "call"
            | "make"
            | "split"
            | "duplicate"
            | "copyIn"
            | "copyOut"
            | "copyBytes"
            | "copyInto"
            | "view"
            | "withView"
            | "borrowBytes"
            | "copyText"
            | "__proto__"
    ) {
        return Err(format!("TypeScript namespace conflicts with Api.{name}"));
    }
    Ok(name)
}

/// The types, and what Rust and the declarations call each.
struct Names<'a, 'b> {
    types: &'a [Type<'b>],
    rust: &'a [String],
    names: Vec<String>,
}

impl Names<'_, '_> {
    fn output(&self, i: usize) -> Result<&str, String> {
        let name = self
            .names
            .get(i)
            .ok_or_else(|| format!("missing type {i}"))?;
        match self.types[i] {
            Type::Undeclared => Err(format!("type {i} has no declaration")),
            Type::Reference(of) => self.output(of),
            _ => Ok(name),
        }
    }

    /// A caller has no branded number of its own, and the binding checks each.
    fn input(&self, i: usize) -> Result<&str, String> {
        Ok(match self.types.get(i) {
            Some(Type::Number(TypedArray::BigInt64 | TypedArray::BigUint64)) => "bigint",
            Some(Type::Word(_) | Type::Wide(_)) => "bigint",
            Some(Type::Number(_)) => "number",
            _ => self.output(i)?,
        })
    }

    /// What Rust calls a number or an array of them, of which TypeScript only has the kind.
    fn number(&self, name: &str, i: usize) -> Option<String> {
        match self.types.get(i)? {
            Type::Number(_) | Type::Word(_) | Type::Wide(_) | Type::Array(_) => {
                Some(format!("{name}: {}", self.rust[i]))
            }
            Type::Reference(of) => self.number(name, *of),
            _ => None,
        }
    }

    /// What TypeScript doesn't say of a parameter.
    fn parameter(&self, name: &str, it: &Parameter) -> Option<String> {
        let (of, access) = match it {
            Parameter::Value(of, access) if is_branded(self.types.get(*of)?) => {
                return Some(match access {
                    Access::Take => format!("{name}: moved"),
                    Access::Read => format!("{name}: &"),
                    Access::Change => format!("{name}: &mut"),
                });
            }
            Parameter::Value(of, _) => return self.number(name, *of),
            Parameter::Nullable(of, access) if is_branded(self.types.get(*of)?) => {
                return Some(match access {
                    Access::Take => format!("{name}: moved | null"),
                    Access::Read => format!("{name}: & | null"),
                    Access::Change => format!("{name}: &mut | null"),
                });
            }
            Parameter::Nullable(of, _) => return self.number(name, *of),
            Parameter::Region(of, access) => (self.rust.get(*of)?, access),
        };
        let is_changed = if *access == Access::Change {
            "&mut "
        } else {
            ""
        };
        Some(format!("{name}: {is_changed}{of}"))
    }

    fn numbers(&self, all: &[&Variant<'_>]) -> Vec<String> {
        let mut out = Vec::new();
        for v in all {
            for (at, &(name, of)) in v.fields.iter().enumerate() {
                let name = name.map_or_else(|| format!("_{at}"), String::from);
                let above = if v.tag.is_empty() { "" } else { "." };
                out.extend(self.number(&format!("{}{above}{name}", v.tag), of));
            }
        }
        out
    }

    fn fields(&self, v: &Variant<'_>, is_input: bool) -> Result<String, String> {
        let mut out = String::from("{");
        for (at, &(name, of)) in v.fields.iter().enumerate() {
            let name = name.map_or_else(|| format!("_{at}"), String::from);
            let ty = match is_input {
                true => self.input(of)?,
                false => self.output(of)?,
            };
            out.push_str(&format!(" readonly {name:?}: {ty};"));
        }
        out.push_str(" }");
        Ok(out)
    }
}

/// The type and function numbers in the table index the supplied slices in order. The declarations have no such number and are sorted, so
/// packages with the same types and functions have the same text. Each backend adds how it is loaded to the end.
pub fn generate<'a>(
    names: &[String],
    types: &[Type<'_>],
    functions: impl IntoIterator<Item = Function<'a>>,
) -> Result<(String, Bindings), String> {
    if types.len() != names.len() {
        return Err("each TypeScript type needs a name".into());
    }
    let mut out = String::from(PRELUDE);
    let mut bindings = Bindings::default();
    let mut used: BTreeSet<String> = [
        "Api",
        "Field",
        "Owned",
        "Region",
        "RegionPool",
        "U53",
        "U64",
        "I64",
        "U128",
        "I128",
        "Iterable",
        "NumericArray",
        "BufferSource",
        "Promise",
        "AbortSignal",
    ]
    .into_iter()
    .chain(TypedArray::ALL.map(TypedArray::name))
    .map(String::from)
    .collect();
    let mut method_owners = BTreeMap::new();
    let mut all = Names {
        types,
        rust: names,
        names: Vec::new(),
    };
    for (i, (ty, full)) in types.iter().zip(names).enumerate() {
        let scalar = match ty {
            Type::Unit => "null",
            Type::Bool => "boolean",
            Type::Number(it) => it.element(),
            Type::Word(false) => "U64",
            Type::Word(true) => "I64",
            Type::Wide(false) => "U128",
            Type::Wide(true) => "I128",
            Type::Array(it) => it.name(),
            Type::Reference(_) | Type::Undeclared => "never",
            _ => "",
        };
        if !scalar.is_empty() {
            all.names.push(scalar.into());
            continue;
        }

        // Fully qualify every branded type. This makes names independent of
        // what other exports a later release adds.
        let name = qualified(full);
        if !used.insert(name.clone()) {
            return Err(format!(
                "duplicate TypeScript name {name} for {full} at {i}"
            ));
        }
        all.names.push(name);
    }
    for (i, (ty, full)) in types.iter().zip(names).enumerate() {
        if !is_branded(ty) {
            continue;
        }
        let name = &all.names[i];
        let (namespace, base) = parts(full);
        let owner = if full.contains(['<', '(', '[']) {
            name.as_str()
        } else {
            base
        };
        let namespace = root(namespace)?;
        if full.contains("::") && !full.contains(['<', '(', '[']) {
            method_owners.insert(full.clone(), owner.to_owned());
        }
        bindings.types.insert(
            name.clone(),
            format!(
                "export interface {name} extends Owned {{ readonly __brand: unique symbol }}\n"
            ),
        );
        let make = [namespace.as_str(), owner, "make"];
        let split = [namespace.as_str(), owner, "split"];
        match ty {
            Type::Struct(v, can_make) => {
                if *can_make {
                    let fields = all.fields(v, true)?;
                    bindings.add(
                        &make,
                        "struct",
                        i,
                        vec![format!("(fields: {fields}): {name}")],
                        all.numbers(&[v]),
                    )?;
                }
                let fields = all.fields(v, false)?;
                bindings.add(
                    &split,
                    "split",
                    i,
                    vec![format!(
                        "(value: {name}): {{ readonly tag: \"\"; readonly fields: {fields} }}"
                    )],
                    all.numbers(&[v]),
                )?;
            }
            Type::Enum(variants, can_make) => {
                let numbers = all.numbers(&variants.iter().collect::<Vec<_>>());
                let mut makes = Vec::new();
                let mut results = Vec::new();
                for v in variants {
                    let tag = v.tag;
                    makes.push(format!(
                        "(tag: {tag:?}, fields: {}): {name}",
                        all.fields(v, true)?
                    ));
                    results.push(format!(
                        "{{ readonly tag: {tag:?}; readonly fields: {} }}",
                        all.fields(v, false)?
                    ));
                }
                if results.is_empty() {
                    return Err(format!("empty enum {full}"));
                }
                if *can_make {
                    bindings.add(&make, "enum", i, makes, numbers.clone())?;
                }
                bindings.add(
                    &split,
                    "split",
                    i,
                    vec![format!("(value: {name}): {}", results.join(" | "))],
                    numbers,
                )?;
            }
            Type::List {
                element,
                text,
                can_make,
                can_split,
            } => {
                let of_numbers = all.number("element", *element).filter(|_| !text);
                let element_number: Vec<String> = of_numbers.into_iter().collect();
                if *can_make {
                    let items = if *text {
                        "string".into()
                    } else {
                        format!("Iterable<{}>", all.input(*element)?)
                    };
                    bindings.add(
                        &make,
                        if *text { "encode" } else { "copyIn" },
                        i,
                        vec![format!("(values: {items}): {name}")],
                        element_number.clone(),
                    )?;
                }
                if *can_split {
                    let bytes = matches!(types[*element], Type::Number(TypedArray::Uint8));
                    let items = match types[*element] {
                        _ if *text => "string".into(),
                        Type::Number(it) => it.name().into(),
                        _ => format!("{}[]", all.output(*element)?),
                    };
                    bindings.add(
                        &split,
                        if *text { "decode" } else { "copyOut" },
                        i,
                        vec![format!("(value: {name}): {items}")],
                        element_number,
                    )?;
                    if *text || bytes {
                        let bytes = [namespace.as_str(), owner, "bytes"];
                        let text = format!("(value: {name}): Uint8Array");
                        bindings.add(&bytes, "copyBytes", i, vec![text], vec![])?;
                    }
                }
            }
            _ => {}
        }
    }
    for (i, function) in functions.into_iter().enumerate() {
        let namespace = root(
            function
                .export
                .split_once("::")
                .ok_or("export without crate")?
                .0,
        )?;
        let params = function
            .parameters
            .iter()
            .enumerate()
            .map(|(at, p)| {
                let ty = match p {
                    Parameter::Value(of, _) => all.input(*of)?.to_owned(),
                    Parameter::Nullable(of, _) => format!("{} | null", all.input(*of)?),
                    Parameter::Region(..) => "Region".to_owned(),
                };
                Ok::<_, String>(format!("arg{at}: {ty}"))
            })
            .chain(function.is_async.then(|| Ok("signal?: AbortSignal".into())))
            .collect::<Result<Vec<_>, _>>()?
            .join(", ");
        let result = all.output(function.result)?;
        let exact = (function.parameters.iter().enumerate())
            .filter_map(|(at, it)| all.parameter(&format!("arg{at}"), it))
            .chain(all.number("result", function.result))
            .collect();
        let signature = match function.is_async {
            true => format!("({params}): Promise<{result}>"),
            false => format!("({params}): {result}"),
        };
        let mut path = vec![namespace];
        if let Some((owner, method)) = function.call.split_once("::") {
            let (module, _) = function
                .export
                .rsplit_once("::impl-")
                .ok_or("method without owner")?;
            let full = format!("{module}::{owner}");
            path.push(
                method_owners
                    .get(&full)
                    .cloned()
                    .unwrap_or_else(|| identifier(owner)),
            );
            path.push(identifier(method));
        } else {
            path.push(identifier(function.call));
        }
        let path: Vec<_> = path.iter().map(String::as_str).collect();
        bindings.add(&path, "call", i, vec![signature], exact)?;
    }
    // By the text and not by the name, which sorts `A_B` before `A`.
    let declared: BTreeSet<&String> = bindings.types.values().collect();
    out.extend(declared.into_iter().map(String::as_str));
    out.push_str(API);
    declare(&mut out, &bindings.entries, "  ");
    out.push_str("}\n");
    Ok((out, bindings))
}
