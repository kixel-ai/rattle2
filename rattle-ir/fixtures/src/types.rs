//! Types as a source writes them, in the paths and the lifetimes that the compiler would give them.

use crate::{Result, Types};
use rattle_ir::interface::{
    Access, Bound, DYN, MUT_DYN, MUT_SLICE, OPTION, RESULT, SLICE, STR, STRING, Type, VEC,
};
use rattle_ir::syntax::Format;
use syn::{GenericArgument, PathArguments, PathSegment, ReturnType, TypeParamBound};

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
        let ty: syn::Type = syn::parse_str(text).map_err(|it| format!("`{text}`: {it}"))?;
        let mut left = paths.iter().filter(|it| ![VEC, STRING].contains(it));
        let ty = self.ty(&ty, &mut left)?;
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
        ty: &syn::Type,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Box<Type>> {
        Ok(Box::new(self.ty(ty, paths)?))
    }

    fn ty<'t>(
        &mut self,
        ty: &syn::Type,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Type> {
        Ok(match ty {
            syn::Type::Paren(it) => self.ty(&it.elem, paths)?,
            syn::Type::Never(_) => Type::Never,
            syn::Type::Tuple(it) if it.elems.is_empty() => Type::Unit,
            syn::Type::Tuple(it) => {
                let all = it.elems.iter().map(|it| self.ty(it, paths));
                Type::Tuple(all.collect::<Result<_>>()?)
            }
            syn::Type::Array(it) => {
                let element = self.boxed(&it.elem, paths)?;
                let len = match &it.len {
                    syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Int(it),
                        ..
                    }) => Type::Number(it.base10_parse().map_err(|it| it.to_string())?),
                    syn::Expr::Path(it) => match it.path.get_ident() {
                        Some(it) => Type::Parameter(it.to_string()),
                        None => return Err("no such length".into()),
                    },
                    _ => return Err("no such length".into()),
                };
                Type::Array(element, Box::new(len))
            }
            syn::Type::Ptr(it) => Type::Pointer {
                is_mutable: matches!(it.mutability, syn::PointerMutability::Mut(_)),
                target: self.boxed(&it.elem, paths)?,
            },
            syn::Type::FnPtr(_) => Type::Other("a function pointer".into()),
            syn::Type::Reference(it) => self.reference(it, paths)?,
            syn::Type::TraitObject(it) => {
                let all = it.bounds.iter().map(|it| self.bound(it, paths));
                Type::Dyn(all.collect::<Result<_>>()?)
            }
            syn::Type::Path(it) => self.named(&it.path, paths)?,
            _ => return Err("no rule for such a type".into()),
        })
    }

    fn reference<'t>(
        &mut self,
        it: &syn::TypeReference,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Type> {
        let name = it.lifetime.as_ref().map(|it| format!("'{}", it.ident));
        let lifetime = self.lifetime(name.as_deref());
        let is_mut = it.mutability.is_some();
        let mut target = &*it.elem;
        while let syn::Type::Paren(it) = target {
            target = &it.elem;
        }
        // The library has a type for each of these.
        let (path, arguments) = match target {
            syn::Type::Slice(it) => {
                let path = if is_mut { MUT_SLICE } else { SLICE };
                (path, vec![self.ty(&it.elem, paths)?])
            }
            syn::Type::TraitObject(_) => {
                let path = if is_mut { MUT_DYN } else { DYN };
                (path, vec![self.ty(target, paths)?])
            }
            syn::Type::Path(it) if it.path.is_ident("str") => (STR, Vec::new()),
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
        it: &PathSegment,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<(Vec<String>, Vec<Type>)> {
        let (mut lifetimes, mut types) = (Vec::new(), Vec::new());
        if let PathArguments::AngleBracketed(all) = &it.arguments {
            for it in &all.args {
                match it {
                    GenericArgument::Lifetime(it) => {
                        lifetimes.push(self.lifetime(Some(&format!("'{}", it.ident))));
                    }
                    GenericArgument::Type(it) => types.push(self.ty(it, paths)?),
                    _ => return Err("no rule for such an argument".into()),
                }
            }
        }
        Ok((lifetimes, types))
    }

    fn named<'t>(
        &mut self,
        path: &syn::Path,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Type> {
        let last = path.segments.last().ok_or("a type has no name")?;
        let text: Vec<String> = path
            .segments
            .iter()
            .map(|it| it.ident.to_string())
            .collect();
        let text = text.join("::");
        let scalar = [
            "bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
            "i128", "isize",
        ];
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
                let (_, types) = self.arguments(last, paths)?;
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
        let (mut lifetimes, mut arguments) = self.arguments(last, paths)?;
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
        it: &TypeParamBound,
        paths: &mut impl Iterator<Item = &'t &'t str>,
    ) -> Result<Bound> {
        let TypeParamBound::Trait(it) = it else {
            return Err("no rule for such a bound".into());
        };
        let last = it.path.segments.last().ok_or("a trait has no name")?;
        let name = last.ident.to_string();
        let module = match name.as_str() {
            "Fn" | "FnMut" | "FnOnce" | "Drop" => "core::ops",
            _ => "core::marker",
        };
        let mut bound = Bound {
            arguments: Vec::new(),
            bindings: Vec::new(),
            path: format!("{module}::{name}"),
        };
        if let PathArguments::Parenthesized(own) = &last.arguments {
            let outer = self.bound.replace(0);
            let takes = own.inputs.iter().map(|it| self.ty(&it.ty, paths));
            let takes = takes.collect::<Result<Vec<_>>>()?;
            // What it gives has the only one that it takes.
            let given = self.given.take();
            if self.bound == Some(1) {
                self.given = Some("'^0.0".into());
                self.bound = None;
            }
            let gives = match &own.output {
                ReturnType::Default => Type::Unit,
                ReturnType::Type(_, it) => self.ty(it, paths)?,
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
