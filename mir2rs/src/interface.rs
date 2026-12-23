//! What a crate's public items ask of a caller, as `mirtext interface` writes it. MIR has none of this.

use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, String>;

/// A type as the source writes it, and the paths of the crate's own types and of `Vec` in it, in the same order.
#[derive(Debug)]
pub struct Written {
    pub text: String,
    pub paths: Vec<String>,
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
#[derive(Debug)]
pub struct Owner {
    pub ty: Written,
    pub lifetimes: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Signature {
    pub is_unsafe: bool,
    pub owner: Option<Owner>,
    /// Such as `&mut self`.
    pub receiver: Option<Written>,
    pub lifetimes: Vec<String>,
    /// Parameters for types, numbers and levels.
    pub generics: Vec<String>,
    pub parameters: Vec<Written>,
    pub result: Option<Written>,
    /// The keywords of its contract, and `where`.
    pub clauses: Vec<String>,
}

/// How the source writes a variant's fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Unit,
    Tuple,
    Named,
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub name: String,
    pub form: Form,
    /// The name and the type of each.
    pub fields: Vec<(String, String)>,
    /// Its ghost fields, each of which is an invariant.
    pub ghosts: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub ty: String,
    pub is_public: bool,
}

#[derive(Debug, Default)]
pub struct Shape {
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
    /// The public fields that its invariant mentions.
    pub exposed: Vec<String>,
    /// Rattle's compiler found that it is `Send` and `Sync`, whatever its lifetimes.
    pub is_send: bool,
    pub is_sync: bool,
    /// The function that drops a value and all that it holds.
    pub drop: Option<String>,
}

/// An `impl` of a trait for a type.
#[derive(Debug)]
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
    pub types: BTreeMap<String, Shape>,
    pub impls: Vec<Impl>,
}

enum Open {
    Nothing,
    Function(String, Signature),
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

fn read(interface: &mut Interface, open: &mut Open, line: &str) -> Result<()> {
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
                Open::Type(path, it) => interface.types.insert(path, it).is_none(),
            };
        }
        (Open::Function(_, it), words) => match words {
            ["unsafe"] => it.is_unsafe = true,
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
            ["parameter", ty, paths @ ..] => it.parameters.push(Written::new(ty, paths)),
            ["result", ty, paths @ ..] => it.result = Some(Written::new(ty, paths)),
            ["clause", keyword] => it.clauses.push(keyword.to_string()),
            _ => return Err(format!("no rule for `{line}` in a function")),
        },
        (Open::Type(_, it), words) => match words {
            ["lifetime", name] => it.lifetimes.push(name.to_string()),
            ["generic", name] => it.generics.push(name.to_string()),
            ["derive", name] => it.derives.push(name.to_string()),
            ["enum"] if it.variants.is_none() => it.variants = Some(Vec::new()),
            ["variant", name, form] if let Some(variants) = &mut it.variants => {
                variants.push(Variant {
                    name: name.to_string(),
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
            // An enum's fields are as public as it is.
            ["field", name, ty, "public" | "private"]
            | ["field", name, ty, "public" | "private", "invariant"]
                if let Some(variants) = &mut it.variants =>
            {
                let variant = variants.last_mut().ok_or("a field is in no variant")?;
                variant.fields.push((name.to_string(), ty.to_string()));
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
                let is_public = *visibility == "public";
                if is_public && words.len() == 5 {
                    it.exposed.push(name.to_string());
                }
                it.fields.push(Field {
                    name: name.to_string(),
                    ty: ty.to_string(),
                    is_public,
                });
            }
            ["ghost", name] => it.ghosts.push(name.to_string()),
            ["send"] => it.is_send = true,
            ["sync"] => it.is_sync = true,
            ["drop", path] => it.drop = Some(path.to_string()),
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
