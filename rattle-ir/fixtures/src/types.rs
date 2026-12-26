//! Types as a source writes them, in the paths and the lifetimes that the compiler would give them.

use crate::syntax::{self, Argument, Length, Syntax, Trait};
use crate::{Result, Types};
use rattle_ir::interface::{
    Access, Bound, DYN, MUT_DYN, MUT_SLICE, OPTION, RESULT, SLICE, STR, STRING, Type, VEC,
};
use rattle_ir::syntax::Format;

/// Where the public types of an interface are.
#[derive(Default)]
pub struct Paths(Types);

impl Paths {
    pub fn add(&mut self, path: &str, lifetimes: usize) {
        self.0.insert(path.to_owned(), lifetimes);
    }

    /// Reads one type. Each name in it that isn't of Rattle's library is at the next of these paths. Without one, it is the public
    /// type of that name, or else the path that is written.
    pub fn read(&self, text: &str, paths: &[&str]) -> Result<Type> {
        Reader::new(self).read(text, paths)
    }

    fn find(&self, name: &str) -> String {
        let last = |it: &&String| it.rsplit("::").next() == Some(name);
        let mut found = self.0.keys().filter(last);
        match (found.next(), found.next()) {
            (Some(it), None) => it.clone(),
            _ => name.to_owned(),
        }
    }
}

/// Reads the types of one item, whose lifetimes without a name each have a number.
pub struct Reader<'p> {
    paths: &'p Paths,
    pub generics: Vec<String>,
    /// What `Self` is.
    pub owner: Option<Type>,
    elided: usize,
    /// The one that a result has if it names none.
    given: Option<String>,
    /// How many a closure takes so far, inside one.
    bound: Option<usize>,
}

impl<'p> Reader<'p> {
    pub fn new(paths: &'p Paths) -> Self {
        Reader {
            paths,
            generics: Vec::new(),
            owner: None,
            elided: 0,
            given: None,
            bound: None,
        }
    }

    pub fn read(&mut self, text: &str, paths: &[&str]) -> Result<Type> {
        // All that `mirtext` has of a private field.
        if ["a raw pointer", "an address"].contains(&text) {
            return Ok(Type::Other(text.to_owned()));
        }
        let mut left = paths.iter().filter(|it| ![VEC, STRING].contains(it));
        let ty = syntax::parse(text).and_then(|it| self.ty(&it, &mut left));
        let ty = ty.map_err(|it| format!("`{text}`: {it}"))?;
        match left.next() {
            None => Ok(ty),
            Some(it) => Err(format!("`{text}` doesn't name {it}")),
        }
    }

    pub fn receiver(&mut self, text: &str) -> Result<Type> {
        let owner = self.owner.clone().ok_or("no type is its owner")?;
        let (access, name) = match text.strip_prefix('&') {
            None if text == "self" => return Ok(owner),
            None => {
                let (_, ty) = text.split_once(": ").ok_or("no such receiver")?;
                return self.read(ty, &[]);
            }
            Some(rest) => match rest.split_once(' ') {
                Some((name, rest)) if name.starts_with('\'') => (rest, Some(name.to_owned())),
                _ => (rest, None),
            },
        };
        let access = match access {
            "self" => Access::Shared,
            "mut self" => Access::Unique,
            "pin mut self" => Access::Pinned,
            _ => return Err(format!("no receiver is `{text}`")),
        };
        Ok(Type::Reference {
            access,
            lifetime: self.lifetime(name.as_deref()),
            target: Box::new(owner),
        })
    }

    /// From here on, a lifetime without a name is the receiver's, or the only one before it.
    pub fn starts_result(&mut self, receiver: Option<&Type>) {
        self.given = match receiver {
            Some(Type::Reference { lifetime, .. }) => Some(lifetime.clone()),
            _ if self.elided == 1 => Some("'_0".to_owned()),
            _ => None,
        };
    }

    fn lifetime(&mut self, name: Option<&str>) -> String {
        if let Some(name) = name.filter(|it| *it != "'_") {
            return name.to_owned();
        }
        if let Some(bound) = &mut self.bound {
            *bound += 1;
            return format!("'^0.{}", *bound - 1);
        }
        if let Some(it) = &self.given {
            return it.clone();
        }
        self.elided += 1;
        format!("'_{}", self.elided - 1)
    }

    fn boxed<'t>(
        &mut self,
        ty: &Syntax,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Box<Type>> {
        Ok(Box::new(self.ty(ty, paths)?))
    }

    fn ty<'t>(
        &mut self,
        ty: &Syntax,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Type> {
        Ok(match ty {
            Syntax::Never => Type::Never,
            Syntax::Tuple(all) if all.is_empty() => Type::Unit,
            Syntax::Tuple(all) => {
                let all = all.iter().map(|it| self.ty(it, paths));
                Type::Tuple(all.collect::<Result<_>>()?)
            }
            Syntax::Array(element, len) => {
                let element = self.boxed(element, paths)?;
                let len = match len {
                    Length::Number(it) => Type::Number(*it),
                    Length::Parameter(it) => Type::Parameter(it.clone()),
                };
                Type::Array(element, Box::new(len))
            }
            Syntax::Pointer { is_mut, target } => Type::Pointer {
                is_mutable: *is_mut,
                target: self.boxed(target, paths)?,
            },
            Syntax::Function => Type::Other("a function pointer".into()),
            Syntax::Reference {
                lifetime,
                is_mut,
                target,
            } => {
                let lifetime = self.lifetime(lifetime.as_deref());
                self.reference(lifetime, *is_mut, target, paths)?
            }
            Syntax::Dyn(all) => {
                let all = all.iter().map(|it| self.bound(it, paths));
                Type::Dyn(all.collect::<Result<_>>()?)
            }
            Syntax::Path(it) => self.named(it, paths)?,
            Syntax::Slice(_) => return Err("a slice is behind no reference".into()),
        })
    }

    fn reference<'t>(
        &mut self,
        lifetime: String,
        is_mut: bool,
        target: &Syntax,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Type> {
        // The library has a type for each of these.
        let (path, arguments) = match target {
            Syntax::Slice(element) => {
                let path = if is_mut { MUT_SLICE } else { SLICE };
                (path, vec![self.ty(element, paths)?])
            }
            Syntax::Dyn(_) => {
                let path = if is_mut { MUT_DYN } else { DYN };
                (path, vec![self.ty(target, paths)?])
            }
            Syntax::Path(it) if it.name == "str" && it.arguments.is_empty() => (STR, Vec::new()),
            _ => {
                let access = if is_mut {
                    Access::Unique
                } else {
                    Access::Shared
                };
                let target = self.boxed(target, paths)?;
                return Ok(Type::Reference {
                    access,
                    lifetime,
                    target,
                });
            }
        };
        Ok(Type::Named {
            arguments,
            lifetimes: vec![lifetime],
            path: path.to_owned(),
        })
    }

    /// Its lifetimes and its types.
    fn arguments<'t>(
        &mut self,
        path: &syntax::Path,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<(Vec<String>, Vec<Type>)> {
        let (mut lifetimes, mut types) = (Vec::new(), Vec::new());
        for it in &path.arguments {
            match it {
                Argument::Lifetime(it) => lifetimes.push(self.lifetime(Some(it))),
                Argument::Type(it) => types.push(self.ty(it, paths)?),
            }
        }
        Ok((lifetimes, types))
    }

    fn named<'t>(
        &mut self,
        written: &syntax::Path,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Type> {
        let text = written.name.clone();
        let scalar = [
            "bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
            "i128", "isize",
        ];
        let is_plain = ["f32", "f64", "Self", "String"].contains(&text.as_str())
            || scalar.contains(&text.as_str())
            || self.generics.contains(&text);
        if is_plain && !written.arguments.is_empty() {
            return Err(format!("`{text}` has no arguments"));
        }
        let library = match text.as_str() {
            "f32" => return Ok(Type::Float(Format::F32)),
            "f64" => return Ok(Type::Float(Format::F64)),
            "Self" => {
                // It can have a path too, which says nothing more.
                paths.next();
                return self.owner.clone().ok_or("no type is its `Self`".into());
            }
            it if scalar.contains(&it) => return Ok(Type::Scalar(text)),
            it if self.generics.iter().any(|own| own == it) => return Ok(Type::Parameter(text)),
            "Vec" => VEC,
            "String" => STRING,
            "Option" => OPTION,
            "Result" => RESULT,
            "Box" => "alloc::boxed::Box",
            "NonNull" => "core::ptr::NonNull",
            "PhantomData" => "core::marker::PhantomData",
            // The public one, which the compiler's own is only within.
            "MaybeUninit" => "core::mem::maybe_uninit::MaybeUninit",
            "MaybeNan" => {
                let (_, types) = self.arguments(written, paths)?;
                return match <[Type; 1]>::try_from(types) {
                    Ok([Type::Float(it)]) => Ok(Type::MaybeNan(it)),
                    _ => Err(format!("`{text}` has other arguments")),
                };
            }
            // The traits of a `public_impl`.
            "From" | "TryFrom" => &text,
            _ => "",
        };
        // The path of a type comes before those of its arguments.
        let path = match library {
            "" => match paths.next() {
                Some(it) => it.to_string(),
                None => self.paths.find(&text),
            },
            it => it.to_owned(),
        };
        let (mut lifetimes, mut arguments) = self.arguments(written, paths)?;
        if [VEC, "alloc::boxed::Box"].contains(&path.as_str()) {
            arguments.push(Type::Named {
                arguments: Vec::new(),
                lifetimes: Vec::new(),
                path: "alloc::alloc::Global".into(),
            });
        }
        let declared = self.paths.0.get(&path).copied().unwrap_or(0);
        while lifetimes.len() < declared {
            lifetimes.push(self.lifetime(None));
        }
        Ok(Type::Named {
            arguments,
            lifetimes,
            path,
        })
    }

    fn bound<'t>(
        &mut self,
        it: &Trait,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Bound> {
        let name = it.path.rsplit("::").next().unwrap_or(&it.path);
        let module = match name {
            "Fn" | "FnMut" | "FnOnce" | "Drop" => "core::ops",
            _ => "core::marker",
        };
        let mut bound = Bound {
            arguments: Vec::new(),
            bindings: Vec::new(),
            path: format!("{module}::{name}"),
        };
        if let Some(own) = &it.closure {
            let outer = self.bound.replace(0);
            let takes = own.takes.iter().map(|it| self.ty(it, paths));
            let takes = takes.collect::<Result<Vec<_>>>()?;
            // What it gives has the only one that it takes.
            let given = self.given.take();
            if self.bound == Some(1) {
                self.given = Some("'^0.0".into());
                self.bound = None;
            }
            let gives = match &own.gives {
                None => Type::Unit,
                Some(it) => self.ty(it, paths)?,
            };
            (self.bound, self.given) = (outer, given);
            bound.arguments.push(match takes[..] {
                [] => Type::Unit,
                _ => Type::Tuple(takes),
            });
            bound.bindings.push((1, gives));
        }
        Ok(bound)
    }
}
