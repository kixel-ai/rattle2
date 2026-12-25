//! What a type is, both as the values that locals hold and as what memory has of it, up to what its pointers lead to.
//!
//! A type without size is nothing, and a struct with one field that has a size is that field. All others with the same fields
//! are one shape. As a value a struct is its fields one after another. An enum is the number of its variant, and then parts that
//! its variants share, so it has no more of a kind than the variant with the most.

use rattle_ir::layout::Width;
use rattle_ir::syntax::{Format, Int};
use rattle_ir::typed::vars;
use rattle_ir::types::{Id, Result, Type, Types};
use std::collections::HashMap;
use std::rc::Rc;
use wasm_encoder::{StorageType, ValType};

/// The number of a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShapeId(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Leaf {
    Bool,
    /// Of up to 64 bits. A `usize` is a `u64`.
    Int(Int),
    Float(Format),
    /// An enum without fields, as the number of its variant.
    Tag(Id),
}

impl Leaf {
    pub fn of(ty: &Type) -> Option<Leaf> {
        Some(match ty {
            Type::Bool => Leaf::Bool,
            Type::Usize => Leaf::Int(Int::U64),
            Type::Isize => Leaf::Int(Int::I64),
            Type::Int(int) if int.bits() <= 64 => Leaf::Int(*int),
            Type::Float(format) | Type::MaybeNan(format) => Leaf::Float(*format),
            _ => return None,
        })
    }

    pub fn value(self) -> ValType {
        match self {
            Leaf::Bool | Leaf::Tag(_) => ValType::I32,
            Leaf::Int(int) if int.bits() == 64 => ValType::I64,
            Leaf::Int(_) => ValType::I32,
            Leaf::Float(Format::F32) => ValType::F32,
            Leaf::Float(Format::F64) => ValType::F64,
        }
    }

    pub fn storage(self) -> StorageType {
        match self {
            Leaf::Bool => StorageType::I8,
            // No enum here has more variants than a byte tells apart, or `Shapes` refuses it.
            Leaf::Tag(_) => StorageType::I8,
            Leaf::Int(int) if int.bits() == 8 => StorageType::I8,
            Leaf::Int(int) if int.bits() == 16 => StorageType::I16,
            _ => StorageType::Val(self.value()),
        }
    }

    pub fn is_signed(self) -> bool {
        matches!(self, Leaf::Int(int) if int.is_signed())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Leaf(Leaf),
    Pointer,
    /// A vector of 128 bits.
    Simd(Leaf),
    Array(u64, ShapeId),
    /// The fields of a struct, or of each variant of an enum.
    Fields {
        is_enum: bool,
        variants: Vec<Vec<ShapeId>>,
    },
}

/// What kind of local holds a part of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Plain(ValType),
    Pointer,
    /// A copy of an array, which nothing changes.
    Array,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub class: Class,
    /// The pointers that it can hold, by their numbers in the value, or those in the elements of the arrays that it can hold.
    pub pointers: Vec<usize>,
    /// The elements of those arrays, how many each has, and the first pointer of one.
    pub arrays: Vec<(ShapeId, u64, usize)>,
}

/// A field that has a size, by where it is in a value.
#[derive(Clone, Debug)]
pub struct Member {
    pub shape: ShapeId,
    pub parts: Vec<usize>,
    pub pointer: usize,
}

#[derive(Debug)]
pub struct Info {
    pub shape: Shape,
    pub pointers: usize,
    pub parts: Vec<Part>,
    /// By variant, and then in order.
    pub members: Vec<Vec<Member>>,
    /// Whether each pointer has a part of its own. A copy of such a value can have it lead to the same memory in another form.
    pub is_loose: Vec<bool>,
    /// For people.
    pub name: String,
}

/// What a block has over and over from where a pointer leads.
#[derive(Clone, Debug)]
pub enum Unit {
    /// What a pointer itself is: the memory it leads to, and which heap that is on.
    Reference,
    Cell {
        shape: ShapeId,
        bytes: u64,
        name: Rc<str>,
    },
    /// Of WebAssembly's garbage collector.
    Collected,
    /// In the module's linear memory.
    Linear,
}

impl Unit {
    fn key(&self) -> (u8, u32, u64) {
        match self {
            Unit::Reference => (0, 0, 0),
            Unit::Cell { shape, bytes, .. } => (1, shape.0, *bytes),
            Unit::Collected => (2, 0, 0),
            Unit::Linear => (3, 0, 0),
        }
    }
}

impl PartialEq for Unit {
    fn eq(&self, other: &Unit) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Unit {}

impl std::hash::Hash for Unit {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

impl vars::Unit for Unit {
    /// One that counts is an array and an index, and another one to a struct just that struct.
    const COUNTS_TELL: bool = true;

    fn slots(&self) -> u64 {
        1
    }

    fn starts(&self, other: &Unit) -> bool {
        self == other
    }

    fn shown(&self) -> String {
        match self {
            Unit::Reference => "a pointer".into(),
            Unit::Cell { name, .. } => name.to_string(),
            Unit::Collected => "the garbage collector's heap".into(),
            Unit::Linear => "linear memory".into(),
        }
    }
}

/// Where a field is in the shape of its type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Nothing,
    /// It is all that has a size.
    Whole,
    Member(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub ty: Id,
    pub at: At,
    /// Its first pointer.
    pub pointer: usize,
}

/// What a pointer in a type leads to, if the type says so, and whether it leads to several.
pub type Held = Option<(Id, bool)>;

#[derive(Debug)]
pub struct Form {
    /// `None` without a size.
    pub shape: Option<ShapeId>,
    pub pointers: usize,
    pub holds: Vec<Held>,
    pub fields: Vec<Vec<Field>>,
    pub is_enum: bool,
    /// Whether a program can read one that nothing was stored to.
    pub is_uninit: bool,
}

/// The library's types that own or lend memory, how many of their arguments their pointers lead to, and whether to several.
const HOLDERS: [(&str, usize, bool); 6] = [
    ("core::slice::RefSlice", 1, true),
    ("core::slice::MutSlice", 1, true),
    ("alloc::vec::Header", 1, true),
    ("alloc::vec::block::Slots", 1, true),
    ("alloc::boxed::Box", 1, false),
    // The keys, and the values.
    ("std::collections::btree_map::block::Block", 2, true),
];

/// Those that lead to an [`INNER`] of their argument.
const COUNTED: [&str; 3] = [
    "std::sync::arc::Arc",
    "std::sync::arc::counts::Counts",
    "std::sync::arc::counts::Observer",
];

/// What an `Arc` leads to: its counts, and then its value.
const INNER: &str = "std::sync::arc::ArcInner";

#[derive(Default)]
pub struct Shapes {
    ids: HashMap<Shape, ShapeId>,
    all: Vec<Rc<Info>>,
    forms: HashMap<Id, Rc<Form>>,
}

impl Shapes {
    pub fn info(&self, id: ShapeId) -> &Rc<Info> {
        &self.all[id.0 as usize]
    }

    /// How many elements a pointer to one of these leads to, and of what shape. That of an array leads to its first element.
    pub fn element(&self, id: ShapeId) -> (u64, ShapeId) {
        match self.info(id).shape {
            Shape::Array(count, inner) => {
                let (more, inner) = self.element(inner);
                (count * more, inner)
            }
            _ => (1, id),
        }
    }

    pub fn intern(&mut self, shape: Shape, name: String) -> ShapeId {
        if let Some(&id) = self.ids.get(&shape) {
            return id;
        }
        let id = ShapeId(self.all.len() as u32);
        let info = self.make(shape.clone(), name);
        self.ids.insert(shape, id);
        self.all.push(Rc::new(info));
        id
    }

    fn make(&self, shape: Shape, name: String) -> Info {
        let one = |class, pointers| Part {
            class,
            pointers,
            arrays: Vec::new(),
        };
        let (mut pointers, mut parts, mut members) = (0, Vec::new(), Vec::new());
        match &shape {
            Shape::Leaf(leaf) => parts.push(one(Class::Plain(leaf.value()), Vec::new())),
            Shape::Simd(_) => parts.push(one(Class::Plain(ValType::V128), Vec::new())),
            Shape::Pointer => {
                pointers = 1;
                parts.push(one(Class::Pointer, vec![0]));
            }
            Shape::Array(count, element) => {
                pointers = self.info(*element).pointers;
                parts.push(Part {
                    class: Class::Array,
                    pointers: (0..pointers).collect(),
                    arrays: vec![(*element, *count, 0)],
                });
            }
            Shape::Fields { is_enum, variants } => {
                if *is_enum {
                    parts.push(one(Class::Plain(ValType::I32), Vec::new()));
                }
                let first = parts.len();
                for shapes in variants {
                    let mut own = Vec::new();
                    // The parts that this variant has taken.
                    let mut taken = vec![false; parts.len()];
                    for &shape in shapes {
                        let info = self.info(shape);
                        let mut at = Vec::new();
                        for part in &info.parts {
                            let is_free = |it: &usize| {
                                *is_enum && !taken[*it] && parts[*it].class == part.class
                            };
                            let found = (first..parts.len()).find(is_free);
                            let place = found.unwrap_or_else(|| {
                                parts.push(one(part.class, Vec::new()));
                                taken.push(false);
                                parts.len() - 1
                            });
                            taken[place] = true;
                            let more = part.pointers.iter().map(|it| it + pointers);
                            parts[place].pointers.extend(more);
                            let more = part.arrays.iter();
                            let more =
                                more.map(|&(it, count, first)| (it, count, first + pointers));
                            parts[place].arrays.extend(more);
                            at.push(place);
                        }
                        own.push(Member {
                            shape,
                            parts: at,
                            pointer: pointers,
                        });
                        pointers += info.pointers;
                    }
                    members.push(own);
                }
            }
        }
        let mut is_loose = vec![false; pointers];
        for part in &parts {
            if let (Class::Pointer, [one]) = (part.class, &part.pointers[..]) {
                is_loose[*one] = true;
            }
        }
        Info {
            shape,
            pointers,
            parts,
            members,
            is_loose,
            name,
        }
    }

    pub fn form(&mut self, types: &mut Types, id: Id) -> Result<Rc<Form>> {
        if let Some(it) = self.forms.get(&id) {
            return Ok(it.clone());
        }
        // This refuses a type without a layout, or whose layout never ends.
        types.layout(id, Width::Bits64)?;
        let form = Rc::new(self.form_of(types, id)?);
        self.forms.insert(id, form.clone());
        Ok(form)
    }

    fn form_of(&mut self, types: &mut Types, id: Id) -> Result<Form> {
        let own = types.get(id).clone();
        let mut form = Form {
            shape: None,
            pointers: 0,
            holds: Vec::new(),
            fields: Vec::new(),
            is_enum: false,
            is_uninit: false,
        };
        if let Some(leaf) = Leaf::of(&own) {
            form.shape = Some(self.intern(Shape::Leaf(leaf), types.name(id)));
            return Ok(form);
        }
        match own {
            Type::Unit => {}
            Type::RawPointer | Type::NonNull => {
                form.shape = Some(self.intern(Shape::Pointer, "a pointer".into()));
                form.pointers = 1;
                form.holds = vec![None];
            }
            // The low bits, and the high ones.
            Type::Int(_) => {
                let half = Shape::Leaf(Leaf::Int(Int::U64));
                let half = self.intern(half, "u64".into());
                let both = Shape::Fields {
                    is_enum: false,
                    variants: vec![vec![half, half]],
                };
                form.shape = Some(self.intern(both, types.name(id)));
            }
            Type::MaybeUninit(inner) => {
                let inner = self.form(types, inner)?;
                form.shape = inner.shape;
                form.pointers = inner.pointers;
                form.holds = inner.holds.clone();
                form.is_uninit = true;
            }
            // One of more than 128 bits is several of those.
            Type::Simd(lane, count) => {
                let leaf = Leaf::of(types.get(lane)).filter(|it| *it != Leaf::Bool);
                let size = types.layout(id, Width::Bits64)?.size;
                let leaf = leaf.filter(|_| matches!(size, 16 | 32 | 64) && count > 1);
                let name = types.name(id);
                let leaf = leaf.ok_or_else(|| format!("no translation for the type {name}"))?;
                let one = self.intern(
                    Shape::Simd(leaf),
                    format!("a vector of {}", types.name(lane)),
                );
                form.shape = Some(match size {
                    16 => one,
                    _ => {
                        let variants = vec![vec![one; size as usize / 16]];
                        let is_enum = false;
                        self.intern(Shape::Fields { is_enum, variants }, name)
                    }
                });
            }
            Type::Array(element, count) => {
                let inner = self.form(types, element)?;
                if let (Some(shape), true) = (inner.shape, count > 0) {
                    if count > 1 << 24 {
                        return Err(format!("no translation for so large a {}", types.name(id)));
                    }
                    form.shape = Some(self.intern(Shape::Array(count, shape), types.name(id)));
                    form.pointers = inner.pointers;
                    form.holds = inner.holds.clone();
                }
            }
            Type::Named(path, arguments) => {
                self.named(types, id, (&path, &arguments), &mut form)?;
            }
            _ => return Err(format!("no translation for the type {}", types.name(id))),
        }
        Ok(form)
    }

    fn named(
        &mut self,
        types: &mut Types,
        id: Id,
        (path, arguments): (&str, &[Id]),
        form: &mut Form,
    ) -> Result<()> {
        let variants = types.variants(path, arguments)?;
        form.is_enum = variants.len() != 1;
        let mut shapes = Vec::new();
        for types_of in variants {
            let (mut own, mut fields) = (Vec::new(), Vec::new());
            for ty in types_of {
                let inner = self.form(types, ty)?;
                let at = match inner.shape {
                    None => At::Nothing,
                    Some(shape) => {
                        own.push(shape);
                        form.is_uninit = inner.is_uninit;
                        At::Member(own.len() - 1)
                    }
                };
                fields.push(Field {
                    ty,
                    at,
                    pointer: form.pointers,
                });
                form.pointers += inner.pointers;
                form.holds.extend(&inner.holds);
            }
            form.fields.push(fields);
            shapes.push(own);
        }
        let count: usize = shapes.iter().map(Vec::len).sum();
        form.is_uninit &= count == 1 && !form.is_enum;
        form.shape = match (form.is_enum, &shapes[..]) {
            // No program has a value of one without variants.
            (true, []) => None,
            (true, _) if shapes.len() > 256 => {
                return Err(format!(
                    "no translation for {}, an enum of more than 256 variants",
                    types.name(id)
                ));
            }
            (true, _) if count == 0 => {
                Some(self.intern(Shape::Leaf(Leaf::Tag(id)), types.name(id)))
            }
            (false, [own]) if own.is_empty() => None,
            (false, [own]) if own.len() == 1 => {
                for it in form.fields.iter_mut().flatten() {
                    if it.at != At::Nothing {
                        it.at = At::Whole;
                    }
                }
                Some(own[0])
            }
            (is_enum, _) => {
                let shape = Shape::Fields {
                    is_enum,
                    variants: shapes,
                };
                Some(self.intern(shape, types.name(id)))
            }
        };
        if let Some((_, count, is_counted)) = HOLDERS.iter().find(|it| it.0 == path) {
            for (held, &ty) in form.holds.iter_mut().zip(arguments).take(*count) {
                *held = Some((ty, *is_counted));
            }
        }
        if COUNTED.contains(&path) && types.program.definitions.contains_key(INNER) {
            let inner = Type::Named(INNER.into(), arguments.to_vec());
            form.holds[0] = Some((types.intern(inner), false));
        }
        Ok(())
    }
}
