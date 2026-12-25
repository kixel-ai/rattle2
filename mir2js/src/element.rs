//! What a `Vec` that JavaScript has can be of, and how that is called there.

use crate::config::OfVec;
use crate::emit::array_type;
use crate::form::Leaf;
use rattle_ir::export::{
    ExportSchema, ExportedField, ExportedType, ExportedTypeId, Structure, differs,
};
use rattle_ir::interface::Interface;
use rattle_ir::surface::{STRING, Surface};
use rattle_ir::syntax::Format;
use rattle_ir::typed::written::id_of;
use rattle_ir::types::{Id, Result, Type, Types};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The witnesses that a generic function gets for its `T: Copy`, after `T`.
const COPY: [&str; 2] = [
    "core::ops::impl-Drop-for-T",
    "core::clone::impl-Clone-for-T",
];

/// The type of an element, as far as its name says it.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    /// A number or a `bool`.
    Scalar(String),
    String,
    /// A struct or an enum, by its path.
    Named(String),
    Vec(Box<Shape>),
    Option(Box<Shape>),
    Result(Box<[Shape; 2]>),
    Tuple(Vec<Shape>),
    Array(Box<Shape>, u64),
}

impl Shape {
    /// It refuses a type without a rule, such as a reference.
    fn read(types: &Types, surface: &Surface, id: Id) -> Result<Shape> {
        let own = types.get(id);
        let ids = match own {
            Type::Named(_, ids) => &ids[..],
            Type::Array(element, _) => std::slice::from_ref(element),
            _ => &[],
        };
        let part = |surface: &Surface, at: usize| {
            let id = *ids.get(at).ok_or_else(|| differs(surface))?;
            Shape::read(types, surface, id)
        };
        Ok(match (surface, own) {
            (Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_), _) => {
                Shape::Scalar(types.name(id))
            }
            (Surface::String, _) => Shape::String,
            (Surface::Named { .. }, Type::Named(path, _)) if ids.is_empty() => {
                Shape::Named(path.clone())
            }
            (Surface::Vec(it), _) => Shape::Vec(Box::new(part(it, 0)?)),
            (Surface::Option(it), _) => Shape::Option(Box::new(part(it, 0)?)),
            (Surface::Result(ok, err), _) => Shape::Result(Box::new([part(ok, 0)?, part(err, 1)?])),
            (Surface::Tuple(fields), _) if fields.len() == ids.len() => {
                let fields = fields.iter().enumerate();
                Shape::Tuple(fields.map(|(at, it)| part(it, at)).collect::<Result<_>>()?)
            }
            (Surface::Array { element, len }, _) => Shape::Array(Box::new(part(element, 0)?), *len),
            _ => {
                return Err(format!(
                    "no package can have the functions of a `Vec<{}>`",
                    surface.rust()
                ));
            }
        })
    }

    fn parts(&self) -> &[Shape] {
        match self {
            Shape::Scalar(_) | Shape::String | Shape::Named(_) => &[],
            Shape::Vec(it) | Shape::Option(it) | Shape::Array(it, _) => std::slice::from_ref(it),
            Shape::Result(both) => &both[..],
            Shape::Tuple(fields) => fields,
        }
    }

    /// Its name in the type of a `Vec`. Two types have the same one only if they are the same, in all packages.
    fn ty(&self) -> String {
        let parts: Vec<String> = self.parts().iter().map(Shape::ty).collect();
        let parts = parts.join(", ");
        match self {
            Shape::Scalar(name) => name.clone(),
            Shape::String => STRING.into(),
            Shape::Named(path) => path.clone(),
            Shape::Vec(_) => format!("Vec<{parts}>"),
            Shape::Option(_) => format!("Option<{parts}>"),
            Shape::Result(_) => format!("Result<{parts}>"),
            Shape::Tuple(_) => format!("({parts})"),
            Shape::Array(_, len) => format!("[{parts}; {len}]"),
        }
    }

    fn paths<'a>(&'a self, all: &mut BTreeSet<&'a str>) {
        if let Shape::Named(path) = self {
            all.insert(path);
        }
        self.parts().iter().for_each(|it| it.paths(all));
    }

    /// Its name in those of functions, in a package that has all of these structs and enums. How many parts one has is in there,
    /// so two types have the same one only if they are the same.
    fn js_name(&self, paths: &BTreeSet<&str>) -> String {
        let start = match self {
            Shape::Scalar(name) => return name.clone(),
            Shape::String => return "RattleString".into(),
            Shape::Named(path) => {
                let same = paths.iter().filter(|it| last(it) == last(path)).count();
                return match same {
                    1 => last(path).into(),
                    _ => path.replace("::", "_"),
                };
            }
            Shape::Vec(_) => "Vec".to_string(),
            Shape::Option(_) => "Option".into(),
            Shape::Result(_) => "Result".into(),
            Shape::Tuple(fields) => format!("Tuple{}", fields.len()),
            Shape::Array(_, len) => format!("Array{len}"),
        };
        let parts = self.parts().iter().map(|it| it.js_name(paths));
        [start]
            .into_iter()
            .chain(parts)
            .collect::<Vec<_>>()
            .join("_")
    }

    fn is_copy(&self, interface: &Interface) -> Result<bool> {
        match self {
            Shape::Scalar(_) => Ok(true),
            Shape::String | Shape::Vec(_) => Ok(false),
            Shape::Named(path) => {
                let shape = interface.types.get(path);
                let shape = shape.ok_or_else(|| format!("{path} isn't in the interface"))?;
                Ok(shape.derives.iter().any(|it| it == "Copy"))
            }
            _ => {
                for it in self.parts() {
                    if !it.is_copy(interface)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
        }
    }
}

fn last(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// What a `Vec` can be of.
pub struct Element {
    id: Id,
    pub surface: Surface,
    /// Its name in the type of a `Vec`.
    pub ty: String,
    /// Its name in `mir/calls.txt`.
    pub name: String,
    /// Its name in the names of the functions for it.
    pub js_name: String,
    is_copy: bool,
    /// What a slot has of it, if it takes one.
    leaf: Option<Leaf>,
}

/// The elements whose `Vec`s JavaScript can use, since a package exports the functions for it.
#[derive(Default)]
pub struct Elements {
    /// The name of each in the type of a `Vec`.
    pub names: HashMap<Id, String>,
    /// Those that the library has.
    library: Vec<Id>,
    /// Those that this package has to have, by their names in the type of a `Vec`: any other one that an export has a `Vec` of.
    /// Another package may have the same functions for the same one.
    own: BTreeMap<String, (Id, Surface, Shape)>,
}

impl Elements {
    /// `library` has the elements that the library has functions for.
    pub fn new(library: &[Element]) -> Elements {
        Elements {
            library: library.iter().map(|it| it.id).collect(),
            ..Elements::default()
        }
    }

    /// Adds the element of each `Vec` that a caller has for a value of this type. This package has the functions for one if the
    /// library hasn't.
    pub fn find(&mut self, types: &Types, schema: &ExportSchema, of: ExportedTypeId) -> Result<()> {
        let own = schema.ty(of);
        match own.structure.as_ref().map_err(Clone::clone)? {
            Structure::Vec(element) => {
                let element = schema.ty(*element);
                let shape = Shape::read(types, &element.written, element.ty)?;
                let ty = shape.ty();
                self.names.insert(element.ty, ty.clone());
                if !self.library.contains(&element.ty) {
                    let own = (element.ty, element.written.clone(), shape);
                    self.own.entry(ty).or_insert(own);
                }
            }
            Structure::Reference(target) if is_held(schema, *target) => {
                self.find(types, schema, *target)?;
            }
            _ => {
                for it in variants(own).into_iter().flatten().flatten() {
                    self.find(types, schema, it)?;
                }
            }
        }
        Ok(())
    }

    /// Those that this package has to have, but for the ones with these names. What a `Vec` of one gives can have a `Vec` of
    /// another one, which is a part of the first.
    pub fn others(
        &self,
        types: &Types,
        interface: &Interface,
        done: &BTreeSet<String>,
    ) -> Result<Vec<Element>> {
        let mut paths = BTreeSet::new();
        self.own.values().for_each(|it| it.2.paths(&mut paths));
        let others = self.own.iter().filter(|(ty, _)| !done.contains(*ty));
        others
            .map(|(ty, (id, surface, shape))| {
                Ok(Element {
                    id: *id,
                    surface: surface.clone(),
                    ty: ty.clone(),
                    name: call_name(surface),
                    js_name: shape.js_name(&paths),
                    is_copy: shape.is_copy(interface)?,
                    leaf: Leaf::of(types.get(*id)),
                })
            })
            .collect()
    }
}

/// Whether a caller has a value of its own for this type, and not each of its parts.
pub fn is_held(schema: &ExportSchema, of: ExportedTypeId) -> bool {
    let own = &schema.ty(of).structure;
    matches!(own, Ok(Structure::Vec(_) | Structure::String))
}

/// The types of the fields in each variant of a type whose fields a caller has one by one, which only the language's own are.
pub fn variants(of: &ExportedType) -> Option<Vec<Vec<ExportedTypeId>>> {
    let all = |fields: &[ExportedField]| fields.iter().map(|it| it.of).collect();
    match (&of.written, &of.structure) {
        (Surface::Tuple(_), Ok(Structure::Struct(fields))) => Some(vec![all(fields)]),
        (Surface::Option(_) | Surface::Result(..), Ok(Structure::Enum(variants))) => {
            Some(variants.iter().map(|it| all(&it.fields)).collect())
        }
        _ => None,
    }
}

/// The name of a type as a line of `mir/calls.txt` has it.
fn call_name(surface: &Surface) -> String {
    match surface {
        // The source may say `Self`, or have a lifetime, which is no part of a name.
        Surface::Named { name, .. } => name.clone(),
        it => it.rust(),
    }
}

impl Element {
    /// The element that the library's `snek.toml` names: a number or a `String`.
    pub fn read(types: &mut Types, text: &str, is_copy: bool) -> Result<Element> {
        let surface = match text {
            STRING => Surface::String,
            "f32" => Surface::Float(Format::F32),
            "f64" => Surface::Float(Format::F64),
            name => Surface::Scalar(name.into()),
        };
        let id = id_of(types, &surface)?;
        let shape = Shape::read(types, &surface, id)?;
        Ok(Element {
            id,
            ty: shape.ty(),
            name: call_name(&surface),
            js_name: shape.js_name(&BTreeSet::new()),
            surface,
            is_copy,
            leaf: Leaf::of(types.get(id)),
        })
    }

    /// The functions that a `Vec` of these has.
    pub fn functions<'v>(&self, of: &'v OfVec) -> impl Iterator<Item = &'v String> {
        let more = if self.is_copy { &of.copy } else { &of.other };
        of.any.iter().chain(more)
    }

    /// The generic arguments of a function for it.
    pub fn arguments(&self, types: &mut Types, path: &str) -> Result<Vec<Id>> {
        let own = types.program.functions.get(path);
        let own = own.ok_or_else(|| format!("the function {path} isn't in the input"))?;
        let count = own.generics.parameters;
        let mut arguments = vec![self.id];
        if count == 1 {
            return Ok(arguments);
        }
        // `Copy` has no functions of its own, but what drops and clones a value that has it.
        if count != 1 + COPY.len() || !self.is_copy {
            return Err(format!("{path} asks more of an element than `Copy`"));
        }
        for it in COPY {
            let witness = Type::Witness(it.into(), vec![self.id]);
            arguments.push(types.intern(witness));
        }
        Ok(arguments)
    }

    /// The functions between a `Vec` of these and a typed array, if there is one for them.
    pub fn conversions(&self) -> String {
        let (own, name) = (&self.ty, &self.js_name);
        let Some(array) = self.leaf.and_then(array_type) else {
            return String::new();
        };
        let (ty, borrowed) = (format!("rs.Vec<{own:?}>"), format!("rs.VecRef<{own:?}>"));
        let (given, nan, own_nan) = match self.leaf {
            Some(Leaf::Float(_)) => (
                "rs.withoutNan(array)",
                " It throws for a NaN, whose bits JavaScript may change.",
                ", and nothing there looks for a NaN",
            ),
            _ => ("array", "", ""),
        };
        format!(
            "/** A `Vec` with a copy of the array.{nan} */\n\
             export const Vec_{name}_from_js = (array: {array}): {ty} => rs.fromTyped({array}, {given});\n\n\
             /** The array itself as a `Vec`, without a copy. Nothing else may use the array from then on.{nan} */\n\
             export const Vec_{name}_from_js_owned = (array: {array}): {ty} => rs.fromTypedOwned({array}, {given});\n\n\
             /** A copy of the `Vec`. */\n\
             export const Vec_{name}_to_js = (items: {borrowed}): {array} => rs.toTyped({array}, items);\n\n\
             /** What the `Vec` has now, without a copy. It is valid until the `Vec` changes. Writing there changes the `Vec`{own_nan}. */\n\
             export const Vec_{name}_view_js = (items: {borrowed}): {array} => rs.viewTyped({array}, items);\n\n"
        )
    }
}
