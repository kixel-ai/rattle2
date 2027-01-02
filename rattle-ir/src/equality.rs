//! Equality and hashing of an opaque handle. Only Rust can call a translated
//! comparison. The numeric projections are also the entire foreign contract.

use crate::interface::{Equality, Interface, Shape};
use crate::types::{Id, Result, Type, Types};

pub enum Comparison<'a> {
    None,
    Numbers(Numeric),
    Translated(&'a Equality),
}

impl<'a> Comparison<'a> {
    pub fn of(
        interface: &'a Interface,
        types: &mut Types<'_>,
        id: Id,
        translate: bool,
    ) -> Result<Self> {
        let Type::Named(path, _) = types.get(id) else {
            return Ok(Self::None);
        };
        let Some(shape) = interface.types.get(path) else {
            return Ok(Self::None);
        };
        if translate && let Some(method) = &shape.equality {
            for name in ["PartialEq", "Eq"] {
                if (name == "PartialEq" || method.is_eq)
                    && !derives(shape, name)
                    && !shape.implements.iter().any(|it| it == name)
                {
                    return Err(format!(
                        "{} names a comparison for {path} without {name}",
                        method.method_path
                    ));
                }
            }
        }
        if derives(shape, "Copy") && derives(shape, "Eq") {
            let mut found = Numeric {
                fields: Vec::new(),
                hash: true,
            };
            if found.collect(interface, types, id, &mut Vec::new(), &mut Vec::new())? {
                return Ok(Self::Numbers(found));
            }
        }
        Ok(match &shape.equality {
            Some(method) if translate => Self::Translated(method),
            _ => Self::None,
        })
    }

    pub fn partial_eq(&self) -> bool {
        !matches!(self, Self::None)
    }
    pub fn eq(&self) -> bool {
        match self {
            Self::None => false,
            Self::Numbers(_) => true,
            Self::Translated(method) => method.is_eq,
        }
    }
    pub fn hash(&self) -> bool {
        matches!(self, Self::Numbers(it) if it.hash)
    }
}

/// Fields compared individually without reading padding. A custom hash anywhere
/// in the structure prevents Rust from hashing those fields itself.
pub struct Numeric {
    pub fields: Vec<Vec<usize>>,
    pub hash: bool,
}

impl Numeric {
    fn collect(
        &mut self,
        interface: &Interface,
        types: &mut Types<'_>,
        id: Id,
        place: &mut Vec<usize>,
        parents: &mut Vec<Id>,
    ) -> Result<bool> {
        let scalar =
            |ty: &Type| matches!(ty, Type::Bool | Type::Int(_) | Type::Usize | Type::Isize);
        let ty = types.get(id);
        if scalar(ty) || matches!(ty, Type::Array(inner, _) if scalar(types.get(*inner))) {
            self.fields.push(place.clone());
            return Ok(true);
        }
        let Type::Named(path, arguments) = ty.clone() else {
            return Ok(false);
        };
        let Some(shape) = interface.types.get(&path) else {
            return Ok(false);
        };
        if !derives(shape, "PartialEq") {
            return Ok(false);
        }
        if types.nests_too_deeply(id) || parents.contains(&id) {
            return Err(format!("recursive numeric comparison of {path}"));
        }
        let variants = types.variants(&path, &arguments)?;
        let [fields] = &variants[..] else {
            return Ok(false);
        };
        if types.program.definitions[&path].repr.tag.is_some() {
            return Ok(false);
        }
        self.hash &= !shape.has_own("Hash");
        parents.push(id);
        for (index, &field) in fields.iter().enumerate() {
            place.push(index);
            if !self.collect(interface, types, field, place, parents)? {
                return Ok(false);
            }
            place.pop();
        }
        parents.pop();
        Ok(true)
    }
}

fn derives(shape: &Shape, name: &str) -> bool {
    shape.derives.iter().any(|it| it == name)
}
