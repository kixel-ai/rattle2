//! What a crate's public items ask of a caller, as `mirtext interface` writes it. MIR has none of this.

use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, String>;

/// A type as the source writes it, and the paths of the crates' types and of `Vec` in it, in the same order.
#[derive(Debug, PartialEq)]
pub struct Written {
    pub text: String,
    pub paths: Vec<String>,
}

/// What stands in the way of a type that names one of these.
pub fn refuse_alias(aliases: &[String]) -> Result<()> {
    match aliases {
        [] => Ok(()),
        [it, ..] => Err(format!(
            "`{it}` is a type alias, and `mirtext` can't write what it stands for"
        )),
    }
}

impl Written {
    fn new(text: &str, paths: &[&str]) -> Written {
        Written {
            text: text.to_string(),
            paths: paths.iter().map(|it| it.to_string()).collect(),
        }
    }
}

/// The type whose `impl` a method is in, and that impl's lifetimes.
#[derive(Debug, PartialEq)]
pub struct Owner {
    pub ty: Written,
    pub lifetimes: Vec<String>,
}

/// A function's parameter that isn't its receiver.
#[derive(Debug, PartialEq)]
pub struct Parameter {
    /// `_` if the source gives it none.
    pub name: String,
    pub ty: Written,
}

#[derive(Debug, Default, PartialEq)]
pub struct Signature {
    pub docs: Vec<String>,
    pub is_unsafe: bool,
    /// Rattle proved that each call of it ends, whatever it gets.
    pub is_total: bool,
    /// The type aliases that `mirtext` left in its types, as it can't write what they stand for.
    pub aliases: Vec<String>,
    pub owner: Option<Owner>,
    /// Such as `&mut self`.
    pub receiver: Option<Written>,
    pub lifetimes: Vec<String>,
    /// Parameters for types, numbers and levels.
    pub generics: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub result: Option<Written>,
    /// The keywords of its contract, and `where`.
    pub clauses: Vec<String>,
    /// The lines of its declaration, which only an import has.
    pub source: Vec<String>,
}

/// How the source writes a variant's fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Unit,
    Tuple,
    Named,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: String,
    pub docs: Vec<String>,
    pub form: Form,
    pub fields: Vec<Field>,
    /// Its ghost fields, each of which is an invariant.
    pub ghosts: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub docs: Vec<String>,
    pub ty: String,
    /// An enum's fields are as public as it is, whatever this says.
    pub is_public: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Shape {
    pub docs: Vec<String>,
    /// `None` for a struct.
    pub variants: Option<Vec<Variant>>,
    /// A struct's.
    pub fields: Vec<Field>,
    /// A struct's ghost fields, each of which is an invariant.
    pub ghosts: Vec<String>,
    /// The crate says itself what the type's values are.
    pub has_owns: bool,
    pub lifetimes: Vec<String>,
    pub generics: Vec<String>,
    pub derives: Vec<String>,
    /// What its `repr` says, such as `C` or `u8`. Without one, C can't know its layout.
    pub reprs: Vec<String>,
    /// Of `Clone`, `Debug`, `PartialEq` and `Eq`, those that it has, derived or not.
    pub implements: Vec<String>,
    /// The public fields that its invariant mentions.
    pub exposed: Vec<String>,
    /// Rattle's compiler found that it is `Send` and `Sync`, whatever its lifetimes.
    pub is_send: bool,
    pub is_sync: bool,
    /// The function that drops a value and all that it holds.
    pub drop: Option<String>,
    /// The type aliases that `mirtext` left in its fields.
    pub aliases: Vec<String>,
}

/// An `impl` of a trait for a type.
#[derive(Debug, PartialEq)]
pub struct Impl {
    pub module: String,
    pub trait_text: String,
    pub type_text: String,
    /// It has a `where`, or a parameter that isn't a plain lifetime.
    pub is_bounded: bool,
}

#[derive(Debug, Default)]
pub struct Interface {
    pub name: String,
    /// What the crate's `targets` attribute names.
    pub targets: BTreeMap<String, Vec<String>>,
    pub functions: BTreeMap<String, Signature>,
    /// The functions that one of our crates only declares, in an `unsafe extern "Rattle"`. Whoever defines one is a stranger to that
    /// crate, whose proof takes the contract as given. MIR has the definition, by the path that [`declared`] gives.
    pub imports: BTreeMap<String, Signature>,
    pub types: BTreeMap<String, Shape>,
    pub impls: Vec<Impl>,
}

/// The path that MIR has for a function which some crate only declares: `raw::extern-call` for `raw::call`.
pub fn declared(path: &str) -> String {
    match path.rsplit_once("::") {
        Some((module, name)) => format!("{module}::extern-{name}"),
        None => format!("extern-{path}"),
    }
}

enum Open {
    Nothing,
    Function(String, Signature),
    Import(String, Signature),
    Type(String, Shape),
}

pub fn parse(name: &str, text: &str) -> Result<Interface> {
    let mut interface = Interface {
        name: name.to_string(),
        ..Interface::default()
    };
    let mut open = Open::Nothing;
    for (index, line) in text.lines().enumerate() {
        read(&mut interface, &mut open, line)
            .map_err(|error| format!("line {} of the interface: {error}", index + 1))?;
    }
    match open {
        Open::Nothing => Ok(interface),
        _ => Err("the interface ends inside an item".into()),
    }
}

impl Shape {
    /// The docs of what was read last: a field, a variant or the type.
    fn last_docs(&mut self) -> &mut Vec<String> {
        let fields = match &mut self.variants {
            None => &mut self.fields,
            Some(variants) => match variants.last_mut() {
                None => return &mut self.docs,
                Some(it) if it.fields.is_empty() => return &mut it.docs,
                Some(it) => &mut it.fields,
            },
        };
        match fields.last_mut() {
            Some(it) => &mut it.docs,
            None => &mut self.docs,
        }
    }
}

/// What comes after this word, where that is all of the line. Its text may have quotes.
fn text_after<'t>(line: &'t str, word: &str) -> Option<&'t str> {
    let text = line.trim_start().strip_prefix(word)?;
    (text.is_empty() || text.starts_with(' ')).then(|| text.strip_prefix(' ').unwrap_or(text))
}

fn read(interface: &mut Interface, open: &mut Open, line: &str) -> Result<()> {
    if let Some(text) = text_after(line, "doc") {
        let docs = match open {
            Open::Nothing => return Err("this doc is in no item".into()),
            Open::Function(_, it) | Open::Import(_, it) => &mut it.docs,
            Open::Type(_, it) => it.last_docs(),
        };
        docs.push(text.to_string());
        return Ok(());
    }
    if let Some(text) = text_after(line, "source") {
        let Open::Import(_, it) = open else {
            return Err("only an import has its source".into());
        };
        it.source.push(text.to_string());
        return Ok(());
    }
    let words = split(line)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut is_new = true;
    match (&mut *open, &words[..]) {
        (Open::Nothing, ["crate", name, targets @ ..]) => {
            let targets = targets.iter().map(|it| it.to_string()).collect();
            is_new = interface
                .targets
                .insert(name.to_string(), targets)
                .is_none();
        }
        (Open::Nothing, ["public_fn", path, "{"]) => {
            *open = Open::Function(path.to_string(), Signature::default());
        }
        (Open::Nothing, ["public_import", path, "{"]) => {
            *open = Open::Import(path.to_string(), Signature::default());
        }
        (Open::Nothing, ["public_type", path, "{"]) => {
            *open = Open::Type(path.to_string(), Shape::default());
        }
        (
            Open::Nothing,
            [
                "public_impl",
                module,
                trait_text,
                "for",
                type_text,
                end @ ..,
            ],
        ) if matches!(end, [] | ["where"]) => {
            interface.impls.push(Impl {
                module: module.to_string(),
                trait_text: trait_text.to_string(),
                type_text: type_text.to_string(),
                is_bounded: !end.is_empty(),
            });
        }
        (_, ["}"]) => {
            is_new = match std::mem::replace(open, Open::Nothing) {
                Open::Nothing => return Err("this `}` ends nothing".into()),
                Open::Function(path, it) => interface.functions.insert(path, it).is_none(),
                Open::Import(path, it) => interface.imports.insert(path, it).is_none(),
                Open::Type(path, it) => interface.types.insert(path, it).is_none(),
            };
        }
        (Open::Function(_, it) | Open::Import(_, it), words) => match words {
            ["unsafe"] => it.is_unsafe = true,
            ["total"] if !it.is_total => it.is_total = true,
            ["alias", name] => it.aliases.push(name.to_string()),
            ["lifetime", name] => it.lifetimes.push(name.to_string()),
            ["generic", name] => it.generics.push(name.to_string()),
            ["on", ty, path] if it.owner.is_none() => {
                it.owner = Some(Owner {
                    ty: Written::new(ty, &[path]),
                    lifetimes: Vec::new(),
                });
            }
            ["on_lifetime", name] if let Some(owner) = &mut it.owner => {
                owner.lifetimes.push(name.to_string());
            }
            ["receiver", ty, paths @ ..] if it.owner.is_some() && it.receiver.is_none() => {
                it.receiver = Some(Written::new(ty, paths));
            }
            ["parameter", name, ty, paths @ ..] => it.parameters.push(Parameter {
                name: name.to_string(),
                ty: Written::new(ty, paths),
            }),
            ["result", ty, paths @ ..] => it.result = Some(Written::new(ty, paths)),
            ["clause", keyword] => it.clauses.push(keyword.to_string()),
            _ => return Err(format!("no rule for `{line}` in a function")),
        },
        (Open::Type(_, it), words) => match words {
            ["lifetime", name] => it.lifetimes.push(name.to_string()),
            ["generic", name] => it.generics.push(name.to_string()),
            ["derive", name] => it.derives.push(name.to_string()),
            ["repr", name] => it.reprs.push(name.to_string()),
            ["implements", name] => it.implements.push(name.to_string()),
            ["enum"] if it.variants.is_none() => it.variants = Some(Vec::new()),
            ["variant", name, form] if let Some(variants) = &mut it.variants => {
                variants.push(Variant {
                    name: name.to_string(),
                    docs: Vec::new(),
                    form: match *form {
                        "unit" => Form::Unit,
                        "tuple" => Form::Tuple,
                        "named" => Form::Named,
                        _ => return Err(format!("no rule for a variant that is `{form}`")),
                    },
                    fields: Vec::new(),
                    ghosts: Vec::new(),
                });
            }
            ["ghost", name] if let Some(variants) = &mut it.variants => {
                let variant = variants.last_mut().ok_or("a ghost is in no variant")?;
                variant.ghosts.push(name.to_string());
            }
            ["owns"] => it.has_owns = true,
            ["field", name, ty, visibility @ ("public" | "private")]
            | [
                "field",
                name,
                ty,
                visibility @ ("public" | "private"),
                "invariant",
            ] => {
                let field = Field {
                    name: name.to_string(),
                    docs: Vec::new(),
                    ty: ty.to_string(),
                    is_public: *visibility == "public",
                };
                if let Some(variants) = &mut it.variants {
                    let variant = variants.last_mut().ok_or("a field is in no variant")?;
                    variant.fields.push(field);
                    return Ok(());
                }
                if field.is_public && words.len() == 5 {
                    it.exposed.push(name.to_string());
                }
                it.fields.push(field);
            }
            ["ghost", name] => it.ghosts.push(name.to_string()),
            ["send"] => it.is_send = true,
            ["sync"] => it.is_sync = true,
            ["drop", path] => it.drop = Some(path.to_string()),
            ["alias", name] => it.aliases.push(name.to_string()),
            _ => return Err(format!("no rule for `{line}` in a type")),
        },
        _ => return Err(format!("no rule for `{line}`")),
    }
    if is_new {
        Ok(())
    } else {
        Err("this item is there twice".into())
    }
}

/// The words of a line, where one in quotes may have spaces.
fn split(line: &str) -> Result<Vec<String>> {
    let mut words = Vec::new();
    for (index, part) in line.split('"').enumerate() {
        if index % 2 == 1 {
            words.push(part.to_string());
        } else {
            words.extend(part.split_whitespace().map(str::to_string));
        }
    }
    if line.matches('"').count() % 2 == 1 {
        return Err("a quote has no end".into());
    }
    Ok(words)
}
