//! Interfaces and packages of crates that no compiler has seen, which the tests of the translators write by hand. No translator
//! reads this text: `mirtext` writes JSON, and [`rattle_ir::pkg`] alone reads that.
//!
//! An interface has one item after another:
//!
//! ```text
//! crate d "x86_64"
//! public_fn c::impl-T::f {
//!     on "T" "c::T"
//!     receiver "&self"
//!     parameter it "Option<&[u8]>"
//!     result "u32"
//!     clause "ensures"
//! }
//! public_type c::T {
//!     derive "Copy"
//!     field "n" "u32" public
//! }
//! public_impl c "From<u32>" for "T"
//! declared d::g {
//!     total
//!     source pub fn g(it: u32) -> u32
//! }
//! ```
//!
//! [`Paths::read`] says what a type can be.

mod syntax;
#[cfg(test)]
mod test;
mod types;

use rattle_ir::interface::{
    Declaration, Field, Form, Impl, Interface, Owner, Parameter, Shape, Signature, Type, Variance,
    Variant,
};
use rattle_ir::pkg::Package;
use std::collections::BTreeMap;
pub use types::Paths;
use types::Reader;

type Result<T> = std::result::Result<T, String>;

/// The package of a crate with this interface and this MIR.
pub fn package(name: &str, text: &str, mir: &str) -> Result<Package> {
    Ok(Package {
        program: rattle_ir::parse::parse(mir)?,
        interface: interface(name, text)?,
    })
}

/// Reads the interface of the crate with this name.
pub fn interface(name: &str, text: &str) -> Result<Interface> {
    let lines = text.lines().map(words).collect::<Result<Vec<_>>>()?;
    let mut paths = Paths::default();
    for line in &lines {
        if let [kind, path, _] = &line.words[..]
            && kind == "public_type"
        {
            let own = |it: &&Line| it.words.first().is_some_and(|it| it == "lifetime");
            let start = lines.iter().position(|it| std::ptr::eq(it, line));
            let body = lines.iter().skip(start.map_or(0, |it| it + 1));
            let body = body.take_while(|it| it.words != ["}"]);
            paths.add(path, body.filter(own).count());
        }
    }
    let mut all = Interface {
        drop_trait: "#bb6fbcc5043d0a1c".into(),
        fn_trait: "#439e1941fee4bcdf".into(),
        fn_mut_trait: "#3021f60df3e50959".into(),
        name: name.to_owned(),
        ..Interface::default()
    };
    let mut lines = lines.iter();
    while let Some(line) = lines.next() {
        let words: Vec<&str> = line.words.iter().map(String::as_str).collect();
        match words[..] {
            [] => {}
            ["crate", name, ref targets @ ..] => {
                let targets = targets.iter().map(|it| it.to_string()).collect();
                all.targets.insert(name.to_owned(), targets);
            }
            ["public_impl", module, bound, "for", ty, ref end @ ..] => {
                let Type::Named {
                    arguments, path, ..
                } = paths.read(bound, &[])?
                else {
                    return Err(format!("`{bound}` is no trait"));
                };
                let (method_path, error) = match end {
                    [method, "error", error] => (method.to_string(), Some(paths.read(error, &[])?)),
                    [method] if *method != "where" => (method.to_string(), None),
                    _ => {
                        let method = if path == "TryFrom" {
                            "try_from"
                        } else {
                            "from"
                        };
                        (format!("{module}::impl-{path}-for-{ty}::{method}"), None)
                    }
                };
                all.impls.push(Impl {
                    method_path,
                    error,
                    arguments,
                    is_bounded: *end == ["where"],
                    module: module.to_owned(),
                    trait_name: path,
                    ty: paths.read(ty, &[])?,
                });
            }
            [kind, path, "{"] => {
                let mut body = Vec::new();
                loop {
                    let line = lines.next().ok_or("the interface ends inside an item")?;
                    if line.words == ["}"] {
                        break;
                    }
                    body.push(line);
                }
                let path = path.to_owned();
                match kind {
                    "public_fn" => drop(all.functions.insert(path, signature(&paths, &body)?)),
                    "declared" => {
                        let it = signature(&paths, &body)?;
                        let declaration = Declaration {
                            is_total: it.is_total,
                            source: it.source,
                        };
                        all.declared.insert(path, declaration);
                    }
                    "public_import" => drop(all.imports.insert(path, signature(&paths, &body)?)),
                    "public_type" => {
                        let mut value = shape(&paths, &body)?;
                        value.is_derived_drop =
                            value.drop == Some(format!("{path}::impl-Drop::drop"));
                        all.types.insert(path, value);
                    }
                    _ => return Err(format!("no item is a `{kind}`")),
                }
            }
            _ => return Err(format!("no rule for `{}`", line.text)),
        }
    }
    Ok(all)
}

/// A line, where one of its words may have spaces if it is in quotes.
struct Line {
    text: String,
    words: Vec<String>,
}

fn words(line: &str) -> Result<Line> {
    let text = line.trim().to_owned();
    let mut words = Vec::new();
    // These have the rest of the line, quotes and all.
    if !is_text(&text) {
        for (index, part) in text.split('"').enumerate() {
            if index % 2 == 1 {
                words.push(part.to_owned());
            } else {
                words.extend(part.split_whitespace().map(str::to_owned));
            }
        }
        if text.matches('"').count() % 2 == 1 {
            return Err(format!("a quote has no end in `{text}`"));
        }
    }
    Ok(Line {
        text: line.to_owned(),
        words,
    })
}

fn is_text(line: &str) -> bool {
    ["doc", "source"].iter().any(|it| after(line, it).is_some())
}

/// What comes after this word, where that is all of the line.
fn after<'t>(line: &'t str, word: &str) -> Option<&'t str> {
    let text = line.trim_start().strip_prefix(word)?;
    (text.is_empty() || text.starts_with(' ')).then(|| text.strip_prefix(' ').unwrap_or(text))
}

fn signature(paths: &Paths, body: &[&Line]) -> Result<Signature> {
    let mut it = Signature {
        clauses: Vec::new(),
        docs: Vec::new(),
        generics: Vec::new(),
        is_total: false,
        is_unsafe: false,
        lifetimes: Vec::new(),
        owner: None,
        parameters: Vec::new(),
        receiver: None,
        result: Type::Unit,
        source: Vec::new(),
    };
    let mut reader = Reader::new(paths);
    for line in body {
        if let Some(text) = after(&line.text, "doc") {
            it.docs.push(text.to_owned());
            continue;
        }
        if let Some(text) = after(&line.text, "source") {
            it.source.push(text.to_owned());
            continue;
        }
        let words: Vec<&str> = line.words.iter().map(String::as_str).collect();
        match words[..] {
            [] => {}
            ["unsafe"] => it.is_unsafe = true,
            ["total"] => it.is_total = true,
            ["lifetime", name] => it.lifetimes.push(name.to_owned()),
            ["generic", name] => {
                reader.generics.push(name.to_owned());
                it.generics.push(name.to_owned());
            }
            ["on", ty, ref paths @ ..] => {
                let ty = reader.read(ty, paths)?;
                reader.owner = Some(ty.clone());
                it.owner = Some(Owner {
                    lifetimes: Vec::new(),
                    ty,
                });
            }
            ["on_lifetime", name] => {
                let owner = it.owner.as_mut().ok_or("nothing is its owner")?;
                owner.lifetimes.push(name.to_owned());
            }
            // It names its owner, whatever paths are here.
            ["receiver", ty, ..] => it.receiver = Some(reader.receiver(ty)?),
            ["parameter", name, ty, ref paths @ ..] => it.parameters.push(Parameter {
                name: name.to_owned(),
                ty: reader.read(ty, paths)?,
            }),
            ["result", ty, ref paths @ ..] => {
                reader.starts_result(it.receiver.as_ref());
                it.result = reader.read(ty, paths)?;
            }
            ["clause", keyword] => it.clauses.push(keyword.to_owned()),
            _ => return Err(format!("no rule for `{}` in a function", line.text)),
        }
    }
    Ok(it)
}

fn shape(paths: &Paths, body: &[&Line]) -> Result<Shape> {
    let mut it = Shape {
        derives: Vec::new(),
        docs: Vec::new(),
        drop: None,
        equality: None,
        is_derived_drop: false,
        is_non_exhaustive: false,
        c_order: Vec::new(),
        exposed: Vec::new(),
        fields: Vec::new(),
        generics: Vec::new(),
        ghosts: Vec::new(),
        has_owns: false,
        implements: Vec::new(),
        is_send: false,
        is_sync: false,
        lifetimes: Vec::new(),
        reprs: Vec::new(),
        variances: Vec::new(),
        variants: None,
    };
    let mut reader = Reader::new(paths);
    for line in body {
        // It is of what was there last: a field, a variant or the type.
        if let Some(text) = after(&line.text, "doc") {
            let (docs, fields) = match it.variants.as_mut().map(|all| all.last_mut()) {
                Some(Some(last)) => (&mut last.docs, &mut last.fields),
                _ => (&mut it.docs, &mut it.fields),
            };
            let docs = fields.last_mut().map_or(docs, |it| &mut it.docs);
            docs.push(text.to_owned());
            continue;
        }
        let words: Vec<&str> = line.words.iter().map(String::as_str).collect();
        match words[..] {
            [] => {}
            ["lifetime", name] => {
                it.lifetimes.push(name.to_owned());
                it.variances.push(Variance::Invariant);
            }
            ["generic", name] => {
                reader.generics.push(name.to_owned());
                it.generics.push(name.to_owned());
            }
            ["derive", name] => it.derives.push(name.to_owned()),
            ["repr", name] => it.reprs.push(name.to_owned()),
            ["implements", name] => it.implements.push(name.to_owned()),
            ["enum"] => it.variants = Some(Vec::new()),
            ["variant", name, form] => {
                let variants = it.variants.as_mut().ok_or("a struct has no variant")?;
                variants.push(Variant {
                    docs: Vec::new(),
                    fields: Vec::new(),
                    form: match form {
                        "unit" => Form::Unit,
                        "tuple" => Form::Tuple,
                        "named" => Form::Named,
                        _ => return Err(format!("no variant is `{form}`")),
                    },
                    ghosts: Vec::new(),
                    name: name.to_owned(),
                });
            }
            ["ghost", name] => {
                let variant = it.variants.as_mut().and_then(|all| all.last_mut());
                variant
                    .map_or(&mut it.ghosts, |it| &mut it.ghosts)
                    .push(name.to_owned());
            }
            ["owns"] => it.has_owns = true,
            ["field", name, ty, visibility, ref invariant @ ..] => {
                let field = Field {
                    docs: Vec::new(),
                    is_public: visibility == "public",
                    name: name.to_owned(),
                    ty: reader.read(ty, &[])?,
                };
                if *invariant == ["invariant"] {
                    it.exposed.push(name.to_owned());
                }
                let variant = it.variants.as_mut().and_then(|all| all.last_mut());
                variant
                    .map_or(&mut it.fields, |it| &mut it.fields)
                    .push(field);
            }
            ["send"] => it.is_send = true,
            ["non_exhaustive"] => it.is_non_exhaustive = true,
            ["sync"] => it.is_sync = true,
            ["drop", path] => it.drop = Some(path.to_owned()),
            _ => return Err(format!("no rule for `{}` in a type", line.text)),
        }
    }
    Ok(it)
}

/// How many lifetimes each public type has, by its path.
pub(crate) type Types = BTreeMap<String, usize>;
