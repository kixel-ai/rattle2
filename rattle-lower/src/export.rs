//! What a program exports, for every backend: its public functions, their types as the source writes them, and what it takes from C.
//!
//! It says what is there and refuses nothing itself. A backend whose callers prove nothing asks [`ExportSchema::check_safe`] about
//! each function. One whose callers do, such as C's, exports a function with a `requires` too.
//!
//! Only tests check this. Rattle's proof ends at the MIR.

use crate::binding::Binding;
use crate::mono::effects::{EffectFlags, EffectTable};
use crate::mono::{MonoFuncId, MonoProgram, MonoTypeId};
use rattle_ir::arms::Instance;
use rattle_ir::interface::{
    self, Access, DYN, Interface, MUT_DYN, MUT_SLICE, SLICE, STR, STRING, Shape, Signature, VEC,
};
use rattle_ir::surface::Surface;
use rattle_ir::syntax::Format;
use rattle_ir::types::{Id, Result, Type, Types};
use rattle_ir::written::{check, id_of, intern, whole};
use snek_manifest::Aliases;
use std::collections::{BTreeSet, HashMap};

const BOX: &str = "alloc::boxed::Box";

/// Why a caller that proves nothing can't have a type.
const LINEAR: &str = "it is linear, and a caller can forget a value. Give it `Copy` or `Drop`";

/// A crate that exports something. A library of several gives each a name of its own.
#[derive(Clone, Copy, Debug)]
pub struct Module<'p> {
    pub name: Option<&'p str>,
    /// The crate whose items it has, which is the first part of their paths.
    pub of: &'p str,
    pub interface: &'p Interface,
}

/// A function that is exported, by its number in the [`ExportSchema`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExportId(usize);

/// A type as some signature writes it, by its number in the [`ExportSchema`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExportedTypeId(usize);

impl ExportId {
    pub fn index(self) -> usize {
        self.0
    }
}

impl ExportedTypeId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// See [the module](self).
#[derive(Clone, Debug, Default)]
pub struct ExportSchema<'p> {
    pub modules: Vec<Module<'p>>,
    pub binding: Option<&'p Binding>,
    /// What bindings call the modules, from the crates' manifests.
    pub aliases: Aliases,
    /// The crates that something else stands in for.
    pub stand_ins: Vec<&'p str>,
    has_own_heap: bool,
    /// Types and conversions selected by the opt-in safe library boundary, in first-use order.
    pub named: Vec<crate::safe::Named<'p>>,
    pub conversions: Vec<crate::safe::Conversion<'p>>,
    /// Whether rustc checks its callers, so that a signature or a field can have what [only Rust](Surface::read_for_rust) has.
    pub(crate) for_rust: bool,
    functions: Vec<ExportedFunction<'p>>,
    types: Vec<ExportedType<'p>>,
    /// The number of each type, by its source and its number in the program. `Self` is another type in each `impl`, and a
    /// reference doesn't say in MIR what it leads to.
    known: HashMap<(String, Id), ExportedTypeId>,
}

#[derive(Clone, Debug)]
pub struct ExportedFunction<'p> {
    pub module: Option<String>,
    pub owner: Option<Surface>,
    pub path: String,
    pub arguments: Vec<MonoTypeId>,
    /// `None` until the program is [lowered](crate::mono::lower).
    pub function: Option<MonoFuncId>,
    /// Its name in C, if it has one.
    pub symbol: Option<&'p str>,
    /// What the source says of it. There is none for a program without an interface.
    pub signature: Option<&'p Signature>,
    /// With the receiver as the first, if it has one.
    pub parameters: Vec<ExportedValue<'p>>,
    pub result: ExportedValue<'p>,
}

/// A parameter or a result.
#[derive(Clone, Debug)]
pub struct ExportedValue<'p> {
    /// What can cross a callback boundary even if the program never calls the closure.
    pub callback_parts: Vec<ExportedTypeId>,
    /// `self` for a receiver, and `_` for one without a name.
    pub name: &'p str,
    pub ty: MonoTypeId,
    pub crossing: Crossing,
    /// As the source writes it, or why no other language can have that.
    pub written: Result<Surface>,
    /// What it is made of, or why no other language can have that.
    pub described: Result<ExportedTypeId>,
}

/// How a value goes to the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crossing {
    /// A copy of it, which leaves nothing to do.
    Plain,
    /// It moves, and whoever has it then has to drop it or give it back.
    Handle,
    /// The address of a value that the caller keeps.
    Borrow { is_mut: bool },
    /// The address of elements that the caller keeps, and how many there are.
    Slice { is_mut: bool },
    /// Code of the caller's, for the time of the call.
    Callback,
}

/// See [`ExportedTypeId`].
#[derive(Clone, Debug)]
pub struct ExportedType<'p> {
    pub ty: MonoTypeId,
    pub written: Surface,
    /// What the crate says of its own type.
    pub shape: Option<&'p Shape>,
    pub structure: Result<Structure>,
    /// Whether dropping one waits for nothing and calls nothing that isn't the program's. `None` if the program that was lowered
    /// drops none, or if there is nothing to drop.
    pub only_frees: Option<bool>,
}

impl ExportedType<'_> {
    /// Whether nothing would drop a value that a caller forgets.
    pub fn is_linear(&self) -> bool {
        self.shape.is_some_and(Shape::is_linear)
    }
}

/// What a type is made of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Structure {
    Unit,
    Boolean,
    Character,
    Integer {
        bits: u32,
        is_signed: bool,
    },
    Float(Format),
    MaybeNan(Format),
    /// An integer that isn't zero. Only a schema for Rust has one.
    NonZero {
        bits: u32,
        is_signed: bool,
    },
    /// `&str`.
    Text,
    String,
    Slice(ExportedTypeId),
    Vec(ExportedTypeId),
    Array(ExportedTypeId, u64),
    Reference(ExportedTypeId),
    /// A tuple is a struct whose fields have no names.
    Struct(Vec<ExportedField>),
    /// `Option` and `Result` too.
    Enum(Vec<ExportedVariant>),
    /// Its fields are of no type that a signature can have, so only its crate makes one and looks into it.
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedVariant {
    pub name: String,
    pub discriminant: i64,
    pub docs: Vec<String>,
    pub fields: Vec<ExportedField>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportedField {
    /// `None` if it has a number.
    pub name: Option<String>,
    pub of: ExportedTypeId,
}

/// Which side knows what is in a type of a crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exposure {
    /// Both.
    Shared,
    /// Only C, and the program just has its address.
    Opaque,
    /// Only the program, and C just has its address.
    Handle,
    /// Only the program, and C has the one address that it is.
    Pointer,
    /// Only the program, and C copies it, as an address, a length, the address of what lent it and an epoch.
    Borrow,
    /// Only the program, and C copies it, as so many numbers.
    Value,
}

/// The type of a signature in the source, if the one of its MIR is another.
pub fn differs(surface: &Surface) -> String {
    format!(
        "`{}` in the source is another type in its MIR",
        surface.rust()
    )
}

impl<'p> ExportSchema<'p> {
    /// Whether the lowered program delegates all allocation to Rattle's heap.
    pub fn has_own_heap(&self) -> bool {
        self.has_own_heap
    }

    pub(crate) fn derive_heap(&mut self, types: &Types) {
        self.has_own_heap = types.has_own_heap();
    }

    pub fn new(
        modules: Vec<Module<'p>>,
        binding: Option<&'p Binding>,
        stand_ins: impl IntoIterator<Item = &'p String>,
    ) -> Self {
        ExportSchema {
            modules,
            binding,
            stand_ins: stand_ins.into_iter().map(String::as_str).collect(),
            ..ExportSchema::default()
        }
    }

    pub fn functions(&self) -> impl Iterator<Item = (ExportId, &ExportedFunction<'p>)> + Clone {
        let all = self.functions.iter().enumerate();
        all.map(|(at, it)| (ExportId(at), it))
    }

    pub fn function(&self, id: ExportId) -> &ExportedFunction<'p> {
        &self.functions[id.0]
    }

    pub fn types(&self) -> impl Iterator<Item = (ExportedTypeId, &ExportedType<'p>)> {
        let all = self.types.iter().enumerate();
        all.map(|(at, it)| (ExportedTypeId(at), it))
    }

    pub fn ty(&self, id: ExportedTypeId) -> &ExportedType<'p> {
        &self.types[id.0]
    }

    // ---- What the crates say of their items

    /// The module that has the function or the type at this path: that of the crate which declares it. If no module is of that
    /// crate, these are all whose interfaces have the item, and only a manifest can say which of several it is.
    pub fn homes(&self, path: &str) -> Vec<&Module<'p>> {
        let of = path.split("::").next().unwrap_or_default();
        if let Some(it) = self.modules.iter().find(|it| it.of == of) {
            return vec![it];
        }
        let has = |it: &&Module| {
            it.interface.functions.contains_key(path) || it.interface.types.contains_key(path)
        };
        self.modules.iter().filter(has).collect()
    }

    /// What the interfaces say of an item. Each that has it says the same.
    fn first<T>(&self, find: impl Fn(&'p Interface) -> Option<&'p T>) -> Option<&'p T> {
        self.modules.iter().find_map(|it| find(it.interface))
    }

    pub fn signature(&self, path: &str) -> Option<&'p Signature> {
        self.first(|it| it.functions.get(path))
    }

    /// What the contract is of a function that a crate only declares.
    pub fn import(&self, path: &str) -> Option<&'p Signature> {
        self.first(|it| it.imports.get(path))
    }

    pub fn shape(&self, path: &str) -> Option<&'p Shape> {
        self.first(|it| it.types.get(path))
    }

    pub fn exposure(&self, path: &str) -> Exposure {
        match self.binding {
            Some(it) if it.opaque.contains(path) => Exposure::Opaque,
            Some(it) if it.handles.contains(path) => Exposure::Handle,
            Some(it) if it.pointers.contains(path) => Exposure::Pointer,
            Some(it) if it.borrows.contains(path) => Exposure::Borrow,
            Some(it) if it.values.contains_key(path) => Exposure::Value,
            _ => Exposure::Shared,
        }
    }

    // ---- Filling it, before the program is lowered

    /// Adds a function.
    pub fn add(&mut self, types: &mut Types, path: &str, arguments: &[Id]) -> Result<ExportId> {
        self.add_in(types, path, arguments, None)
    }

    pub(crate) fn add_in(
        &mut self,
        types: &mut Types,
        path: &str,
        arguments: &[Id],
        library: Option<usize>,
    ) -> Result<ExportId> {
        let (ids, result) = types.signature(path, arguments)?;
        let signature = self.signature(path);
        let nothing = "nothing says what the source has here";
        let mut values = Vec::new();
        if let Some(it) = signature {
            let owner = it.owner.as_ref().map(|it| &it.ty);
            let read = |ty: &interface::Type| match (library, self.for_rust) {
                (Some(_), true) => Surface::read_for_rust(ty, owner),
                _ => whole(ty, |it| Surface::read(it, owner)),
            };
            if let Some(it) = &it.receiver {
                values.push(("self", Some(it), Surface::read(it, owner)));
            }
            for it in &it.parameters {
                values.push((it.name.as_str(), Some(&it.ty), read(&it.ty)));
            }
            if values.len() != ids.len() {
                return Err(format!("{path} has {} parameters in its MIR", ids.len()));
            }
            values.push(("_", Some(&it.result), read(&it.result)));
        } else {
            values.resize(ids.len() + 1, ("_", None, Err(nothing.into())));
        }
        let mut own = Vec::new();
        for ((name, ty, written), id) in values.into_iter().zip(ids.into_iter().chain([result])) {
            let mut callback_parts = Vec::new();
            if library.is_some()
                && let Ok(Surface::Callback(callback)) = &written
            {
                for surface in callback.parameters.iter().chain([&*callback.result]) {
                    let part = id_of(types, surface)?;
                    callback_parts.push(self.describe(types, surface, part)?);
                }
            }
            own.push(ExportedValue {
                callback_parts,
                name,
                ty: id,
                crossing: match (&written, ty) {
                    (Ok(it), _) => self.crossing(it),
                    (Err(_), Some(it)) => self.crossing_unread(it),
                    (Err(_), None) => Crossing::Plain,
                },
                described: match &written {
                    Ok(it) => self.describe(types, it, id),
                    Err(error) => Err(error.clone()),
                },
                written,
            });
        }
        let result = own.pop().ok_or("a function has no result")?;
        let symbol = self.binding.and_then(|it| it.exports.get(path));
        let owner = match library.and(signature).and_then(|it| it.owner.as_ref()) {
            Some(it) => Some(Surface::read(&it.ty, None)?),
            None => None,
        };
        self.functions.push(ExportedFunction {
            module: library.and_then(|at| self.modules[at].name.map(str::to_owned)),
            owner,
            path: path.into(),
            arguments: arguments.into(),
            function: None,
            symbol: symbol.map(String::as_str),
            signature,
            parameters: own,
            result,
        });
        Ok(ExportId(self.functions.len() - 1))
    }

    fn crossing(&self, surface: &Surface) -> Crossing {
        match *surface {
            Surface::Reference { is_mut, .. } => Crossing::Borrow { is_mut },
            Surface::Slice { is_mut, .. } => Crossing::Slice { is_mut },
            Surface::Str { .. } => Crossing::Slice { is_mut: false },
            Surface::Callback(_) => Crossing::Callback,
            _ if self.is_owned(surface) => Crossing::Handle,
            _ => Crossing::Plain,
        }
    }

    /// Whether a value has something that somebody has to drop or to give back.
    fn is_owned(&self, surface: &Surface) -> bool {
        match surface {
            Surface::Reference { .. }
            | Surface::Slice { .. }
            | Surface::Str { .. }
            | Surface::Callback(_) => false,
            Surface::Vec(_) | Surface::String => true,
            Surface::Named { path, .. } => self.is_owned_at(path),
            _ => surface.parts().into_iter().any(|it| self.is_owned(it)),
        }
    }

    fn is_owned_at(&self, path: &str) -> bool {
        let own = |it: &Shape| it.drop.is_some() || it.is_linear();
        match self.exposure(path) {
            Exposure::Opaque | Exposure::Handle | Exposure::Pointer => true,
            // C copies one as it likes.
            Exposure::Borrow | Exposure::Value => false,
            Exposure::Shared => self.shape(path).is_some_and(own),
        }
    }

    /// [`Self::crossing`] of a type that only C may have.
    fn crossing_unread(&self, ty: &interface::Type) -> Crossing {
        use interface::Type as Of;
        match ty {
            Of::Reference { access, .. } => Crossing::Borrow {
                is_mut: *access != Access::Shared,
            },
            Of::Named { path, .. } => match path.as_str() {
                SLICE | STR => Crossing::Slice { is_mut: false },
                MUT_SLICE => Crossing::Slice { is_mut: true },
                DYN | MUT_DYN => Crossing::Callback,
                _ if self.is_owned_unread(ty) => Crossing::Handle,
                _ => Crossing::Plain,
            },
            _ if self.is_owned_unread(ty) => Crossing::Handle,
            _ => Crossing::Plain,
        }
    }

    fn is_owned_unread(&self, ty: &interface::Type) -> bool {
        use interface::Type as Of;
        let has_own = match ty {
            Of::Reference { .. } | Of::Pointer { .. } => return false,
            Of::Named { path, .. } => match path.as_str() {
                VEC | STRING | BOX => true,
                path => self.is_owned_at(path),
            },
            // Whatever that is, it may have to be dropped.
            Of::Parameter(_) => true,
            _ => false,
        };
        has_own || ty.parts().into_iter().any(|it| self.is_owned_unread(it))
    }

    /// The number of a type, which it describes if nothing did.
    pub(crate) fn describe(
        &mut self,
        types: &mut Types,
        surface: &Surface,
        id: Id,
    ) -> Result<ExportedTypeId> {
        let key = (format!("{surface:?}"), id);
        if let Some(&it) = self.known.get(&key) {
            return match &self.types[it.0].structure {
                Ok(_) => Ok(it),
                Err(error) => Err(error.clone()),
            };
        }
        let number = ExportedTypeId(self.types.len());
        self.known.insert(key, number);
        let shape = match types.get(id) {
            Type::Named(path, _) => self.shape(path),
            _ => None,
        };
        self.types.push(ExportedType {
            ty: id,
            written: surface.clone(),
            shape,
            structure: Ok(Structure::Hidden),
            only_frees: None,
        });
        let structure = self.structure(types, surface, id);
        self.types[number.0].structure = structure.clone();
        structure.map(|_| number)
    }

    fn structure(&mut self, types: &mut Types, surface: &Surface, id: Id) -> Result<Structure> {
        let own = types.get(id).clone();
        let arguments = match &own {
            Type::Named(_, arguments) => arguments.clone(),
            _ => Vec::new(),
        };
        let argument = |at: usize| arguments.get(at).copied().ok_or_else(|| differs(surface));
        let integer = |bits, is_signed| Structure::Integer { bits, is_signed };
        let non_zero = |bits, is_signed| Structure::NonZero { bits, is_signed };
        Ok(match (surface, &own) {
            (Surface::Unit, _) => Structure::Unit,
            (Surface::Scalar(name), _) if name == "char" => Structure::Character,
            (Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_), own) => match own {
                Type::Bool => Structure::Boolean,
                Type::Usize => integer(64, false),
                Type::Isize => integer(64, true),
                Type::Int(it) => integer(it.bits(), it.is_signed()),
                Type::Float(it) => Structure::Float(*it),
                Type::MaybeNan(it) => Structure::MaybeNan(*it),
                _ => return Err(differs(surface)),
            },
            (Surface::NonZero(_), _) => match types.get(argument(0)?) {
                Type::Usize => non_zero(64, false),
                Type::Isize => non_zero(64, true),
                Type::Int(it) => non_zero(it.bits(), it.is_signed()),
                _ => return Err(differs(surface)),
            },
            (Surface::Range(it), _) => {
                let fields = ["start", "end"].map(|name| (Some(name.into()), (**it).clone()));
                Structure::Struct(self.fields(types, id, 0, fields.into())?)
            }
            (Surface::Str { .. }, _) => Structure::Text,
            (Surface::String, _) => Structure::String,
            (Surface::Slice { element, .. }, _) => {
                Structure::Slice(self.describe(types, element, argument(0)?)?)
            }
            (Surface::Vec(element), _) => {
                Structure::Vec(self.describe(types, element, argument(0)?)?)
            }
            (Surface::Array { element, len }, &Type::Array(own, _)) => {
                Structure::Array(self.describe(types, element, own)?, *len)
            }
            (Surface::Reference { target, .. }, _) => {
                let own = id_of(types, target)?;
                Structure::Reference(self.describe(types, target, own)?)
            }
            (Surface::Tuple(surfaces), _) => {
                let fields = surfaces.iter().map(|it| (None, it.clone())).collect();
                Structure::Struct(self.fields(types, id, 0, fields)?)
            }
            (Surface::Option(some), _) => {
                self.either(types, id, [("None", None), ("Some", Some(some))])?
            }
            (Surface::Result(ok, err), _) => {
                self.either(types, id, [("Ok", Some(ok)), ("Err", Some(err))])?
            }
            (Surface::Named { .. }, Type::Named(path, _)) => match self.shape(path) {
                Some(it) => self.named(types, id, path, it)?,
                None => Structure::Hidden,
            },
            (Surface::Callback(_), _) => {
                return Err(format!(
                    "no translation for `{}`, whose caller's code is a call through a `dyn`",
                    surface.rust()
                ));
            }
            _ => return Err(differs(surface)),
        })
    }

    /// The structure of an `Option` or a `Result`.
    fn either(
        &mut self,
        types: &mut Types,
        id: Id,
        variants: [(&str, Option<&Surface>); 2],
    ) -> Result<Structure> {
        let mut all = Vec::new();
        for (at, (name, surface)) in variants.into_iter().enumerate() {
            let fields = surface.into_iter().map(|it| (None, it.clone())).collect();
            all.push(ExportedVariant {
                name: name.into(),
                discriminant: at as i64,
                docs: Vec::new(),
                fields: match surface {
                    Some(_) => self.fields(types, id, at, fields)?,
                    None => Vec::new(),
                },
            });
        }
        Ok(Structure::Enum(all))
    }

    fn named(
        &mut self,
        types: &mut Types,
        id: Id,
        path: &str,
        shape: &'p Shape,
    ) -> Result<Structure> {
        let Some(variants) = &shape.variants else {
            return Ok(match self.source(types, id, 0, &shape.fields) {
                Ok(it) => Structure::Struct(it),
                Err(_) => Structure::Hidden,
            });
        };
        let definition = types.program.definitions.get(path);
        let numbers = definition.map(|it| it.repr.discriminants.clone());
        let numbers = numbers.unwrap_or_default();
        let mut all = Vec::new();
        for (at, it) in variants.iter().enumerate() {
            all.push(ExportedVariant {
                name: it.name.clone(),
                discriminant: *numbers.get(at).unwrap_or(&(at as i64)),
                docs: it.docs.clone(),
                fields: self.source(types, id, at, &it.fields)?,
            });
        }
        Ok(Structure::Enum(all))
    }

    /// The fields of a variant as the source writes them.
    fn source(
        &mut self,
        types: &mut Types,
        id: Id,
        variant: usize,
        fields: &[interface::Field],
    ) -> Result<Vec<ExportedField>> {
        let mut all = Vec::new();
        for it in fields {
            let is_number = it.name.bytes().all(|it| it.is_ascii_digit());
            let name = (!is_number).then(|| it.name.clone());
            let surface = match self.for_rust {
                true => Surface::read_for_rust(&it.ty, None)?,
                false => Surface::read(&it.ty, None)?,
            };
            all.push((name, surface));
        }
        self.fields(types, id, variant, all)
    }

    fn fields(
        &mut self,
        types: &mut Types,
        id: Id,
        variant: usize,
        fields: Vec<(Option<String>, Surface)>,
    ) -> Result<Vec<ExportedField>> {
        let Type::Named(path, arguments) = types.get(id).clone() else {
            return Err("its MIR has other fields".into());
        };
        let variants = types.variants(&path, &arguments)?;
        let own = variants.into_iter().nth(variant);
        let own = own.filter(|it| it.len() == fields.len());
        let mut all = Vec::new();
        for (ty, (name, surface)) in own
            .ok_or("its MIR has other fields")?
            .into_iter()
            .zip(fields)
        {
            all.push(ExportedField {
                name,
                of: self.describe(types, &surface, ty)?,
            });
        }
        Ok(all)
    }

    // ---- What other threads can do with a value

    /// Whether several threads can have a reference to one. It is as Rust has it, and `false` if nothing here says.
    pub fn is_sync(&self, id: ExportedTypeId) -> bool {
        self.is_marked(id, true)
    }

    /// Whether another thread can have one.
    pub fn is_send(&self, id: ExportedTypeId) -> bool {
        self.is_marked(id, false)
    }

    /// It ends, as only a type of a crate can have itself as a part, and its crate says how that is.
    fn is_marked(&self, id: ExportedTypeId, is_sync: bool) -> bool {
        let own = self.ty(id);
        if let Some(it) = own.shape {
            return if is_sync { it.is_sync } else { it.is_send };
        }
        let all = |fields: &[ExportedField]| fields.iter().all(|it| self.is_marked(it.of, is_sync));
        match &own.structure {
            Ok(Structure::Slice(it) | Structure::Reference(it)) => {
                let is_mut = matches!(
                    own.written,
                    Surface::Slice { is_mut: true, .. } | Surface::Reference { is_mut: true, .. }
                );
                // Another thread that has a `&` shares what it leads to.
                self.is_marked(*it, is_sync || !is_mut)
            }
            Ok(Structure::Vec(it) | Structure::Array(it, _)) => self.is_marked(*it, is_sync),
            Ok(Structure::Struct(fields)) => all(fields),
            Ok(Structure::Enum(variants)) => variants.iter().all(|it| all(&it.fields)),
            Ok(
                Structure::Unit
                | Structure::Boolean
                | Structure::Character
                | Structure::Integer { .. }
                | Structure::Float(_)
                | Structure::MaybeNan(_)
                | Structure::NonZero { .. }
                | Structure::Text
                | Structure::String,
            ) => true,
            Ok(Structure::Hidden) | Err(_) => false,
        }
    }

    /// What to lower for these exports.
    pub(crate) fn instances(&self) -> Vec<Instance> {
        let all = self.functions.iter();
        all.map(|it| (it.path.clone(), it.arguments.clone()))
            .collect()
    }

    /// Has the program know each type without arguments that a signature here names, also behind an address, of which MIR says
    /// nothing.
    pub(crate) fn name_types(&self, types: &mut Types) {
        let imports = self.binding.iter().flat_map(|it| it.imports.keys());
        let imports = imports.filter_map(|it| self.import(it));
        let all = self.functions.iter().filter_map(|it| it.signature);
        let mut open: Vec<&interface::Type> = Vec::new();
        for it in all.chain(imports) {
            open.extend(&it.receiver);
            open.extend(it.parameters.iter().map(|it| &it.ty));
            open.push(&it.result);
        }
        let mut paths = BTreeSet::new();
        let mut targets = Vec::new();
        while let Some(it) = open.pop() {
            open.extend(it.parts());
            if let interface::Type::Reference { target, .. } = it {
                targets.push(&**target);
            }
            if let interface::Type::Named {
                path, arguments, ..
            } = it
                && arguments.is_empty()
            {
                paths.insert(path);
            }
        }
        if let Some(it) = self.binding {
            paths.extend(it.opaque.iter().chain(&it.handles).chain(&it.pointers));
            paths.extend(it.borrows.iter().chain(it.values.keys()));
        }
        for it in paths {
            types.intern(Type::Named(it.clone(), Vec::new()));
        }
        // MIR has just an address for a reference, and may never name what a function only passes on.
        for it in targets {
            intern(types, it);
        }
    }

    /// Adds what only the lowered program says.
    pub(crate) fn settle(&mut self, program: &MonoProgram, effects: &EffectTable) {
        for it in &mut self.functions {
            it.function = program.function(&it.path, &it.arguments).ok();
        }
        for it in &mut self.types {
            let own = it.shape.and_then(|it| it.drop.as_deref());
            let own = own.and_then(|it| program.function(it, &[]).ok());
            let foreign = EffectFlags::MAY_BLOCK | EffectFlags::MAY_CALLBACK;
            it.only_frees = own.map(|it| !effects[it].intersects(foreign));
        }
    }

    // ---- For callers that prove nothing

    /// Refuses what a caller would have to prove, and each type that such a caller can't have. Only a backend whose own callers prove
    /// nothing asks this.
    pub fn check_safe(&self, id: ExportId) -> Result<()> {
        self.check_boundary(id, false)
    }

    /// Rust libraries also provide closure trampolines, and can keep private representations opaque.
    pub(crate) fn check_boundary(&self, id: ExportId, library: bool) -> Result<()> {
        let own = self.function(id);
        let Some(signature) = own.signature else {
            return Err("it isn't a public function of the crate".into());
        };
        check(signature, !own.arguments.is_empty())?;
        let mut open = Vec::new();
        for it in own.parameters.iter().chain([&own.result]) {
            if library && it.crossing == Crossing::Callback {
                for &part in &it.callback_parts {
                    open.push((part, false));
                }
                continue;
            }
            open.push((it.described.clone()?, false));
        }
        let mut seen = BTreeSet::new();
        while let Some((id, is_private)) = open.pop() {
            if !seen.insert((id, is_private)) {
                continue;
            }
            let it = self.ty(id);
            if it.is_linear() {
                return Err(format!(
                    "no translation for its `{}`: {LINEAR}",
                    it.written.rust()
                ));
            }
            match it.structure.clone()? {
                // Its crate would say if it is linear. The interface has no private types, which only a private field can have,
                // and whoever has that field drops what is in it.
                Structure::Hidden if it.shape.is_none() && !is_private => {
                    return Err(format!(
                        "no translation for its `{}`: nothing says what it is",
                        it.written.rust()
                    ));
                }
                Structure::Slice(it)
                | Structure::Vec(it)
                | Structure::Array(it, _)
                | Structure::Reference(it) => open.push((it, is_private)),
                Structure::Struct(fields) => {
                    // An opaque library type owns all its fields, even those public in Rattle.
                    // Its caller can only drop or pass on the whole value.
                    if library
                        && matches!(it.written, Surface::Named { .. })
                        && matches!(*self.named_type(it.ty)?.kind, crate::safe::Kind::Opaque(_))
                    {
                        continue;
                    }
                    let source = it.shape.map_or(&[][..], |it| &it.fields);
                    open.extend(fields.iter().enumerate().map(|(at, field)| {
                        let is_hidden = source.get(at).is_some_and(|it| !it.is_public);
                        (field.of, is_private || is_hidden)
                    }));
                }
                Structure::Enum(variants) => {
                    let fields = variants.iter().flat_map(|it| &it.fields);
                    open.extend(fields.map(|it| (it.of, is_private)));
                }
                _ => {}
            }
        }
        Ok(())
    }
}
