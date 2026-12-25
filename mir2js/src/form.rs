//! What a type is in JavaScript: the variables that hold a value of it, and the slots that it takes in a block of memory.
//!
//! A block is a flat array, of which each slot holds one scalar. A struct is its fields one after another, and an enum is
//! the number of its variant and then the fields of every variant, each in slots of its own. So each field has one place
//! that never moves, and a store changes just what the MIR's store changes.

use rattle_ir::layout::Width;
use rattle_ir::mono::{COUNTED, INNER, LoweredUnit};
use rattle_ir::syntax::{Format, Int};
use rattle_ir::typed::vars;
use rattle_ir::types::{Id, Result, Type};
use std::collections::HashMap;
use std::rc::Rc;

/// What one slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Leaf {
    Bool,
    /// An integer of up to 32 bits.
    Small(Int),
    /// One of 64 or 128 bits. A `usize` is a `u64`.
    Wide(Int),
    Float(Format),
    /// The number of a variant of this enum, and not its discriminant.
    Tag(Id),
}

impl Leaf {
    pub fn of(ty: &Type) -> Option<Leaf> {
        Some(match ty {
            Type::Bool => Leaf::Bool,
            Type::Usize => Leaf::Wide(Int::U64),
            Type::Isize => Leaf::Wide(Int::I64),
            Type::Int(int) if int.bits() <= 32 => Leaf::Small(*int),
            Type::Int(int) => Leaf::Wide(*int),
            Type::Float(format) | Type::MaybeNan(format) => Leaf::Float(*format),
            _ => return None,
        })
    }

    /// How many bytes Rattle takes it for. Those of a tag depend on the rest of its enum.
    fn bytes(self) -> Option<u64> {
        Some(match self {
            Leaf::Bool => 1,
            Leaf::Small(int) | Leaf::Wide(int) => (int.bits() / 8).into(),
            Leaf::Float(Format::F32) => 4,
            Leaf::Float(Format::F64) => 8,
            Leaf::Tag(_) => return None,
        })
    }

    /// Whether it is always a JavaScript number.
    pub fn is_number(self) -> bool {
        matches!(self, Leaf::Small(_) | Leaf::Float(_) | Leaf::Tag(_))
    }

    /// Its zero.
    pub fn zero(self) -> &'static str {
        match self {
            Leaf::Bool => "false",
            _ => "0",
        }
    }
}

/// The slots of a type, in order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Leaf(Leaf),
    /// A block and an index, in two slots.
    Pointer,
    Repeat(u64, Vec<Item>),
}

/// One of the variables that hold a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Leaf(Leaf),
    /// The block of the pointer that has this number among the value's.
    Block(usize),
    Index,
    /// A block of this many elements of the type, which nothing changes. The number is that of its first pointer.
    Array(Id, u64, usize),
}

/// Where a field is: its first variable, its first slot, and its first pointer.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub ty: Id,
    pub part: usize,
    pub slot: u64,
    pub pointer: usize,
}

#[derive(Debug)]
pub struct Form {
    pub parts: Vec<Part>,
    /// The first slot of each part. A pointer's index follows its block.
    pub starts: Vec<u64>,
    pub items: Vec<Item>,
    pub slots: u64,
    /// How many pointers it has. Those of an array's elements all count once, as all lead to one type.
    pub pointers: usize,
    /// By variant, and then by number.
    pub fields: Vec<Vec<Field>>,
    /// The first variable and the first slot are the number of its variant.
    pub has_tag: bool,
    /// Which parts are the length of a block, or of a part of one.
    pub lengths: Vec<bool>,
    /// What each pointer leads to, where the type says so.
    pub holds: Vec<Option<Id>>,
}

/// The library's types that own or lend memory, and how many of their arguments their pointers lead to, in order. MIR's pointers
/// have no type, so a program can fill such memory and never say in the same export what is there.
const HOLDERS: [(&str, usize); 6] = [
    ("core::slice::RefSlice", 1),
    ("core::slice::MutSlice", 1),
    ("alloc::vec::Header", 1),
    ("alloc::vec::block::Slots", 1),
    ("alloc::boxed::Box", 1),
    // The keys, and the values.
    ("std::collections::btree_map::block::Block", 2),
];

/// The library's types that say how long a block of their first argument is, and the fields that do. A block has a slot or more
/// for each element, so none is longer than `range::LENGTH`, unless an element takes no slot or no byte. Of those, there can be
/// as many as a `usize` holds.
const LENGTHS: [(&str, &[usize]); 3] = [
    ("core::slice::RefSlice", &[1]),
    ("core::slice::MutSlice", &[1]),
    // The capacity and the length.
    ("alloc::vec::Header", &[1, 2]),
];

fn length_fields(unit: &LoweredUnit, path: &str, arguments: &[Id]) -> Result<&'static [usize]> {
    let found = LENGTHS.iter().find(|it| it.0 == path);
    let (Some((_, fields)), [element, ..]) = (found, arguments) else {
        return Ok(&[]);
    };
    let layout = unit.layouts.get(*element, Width::Bits64);
    let has_size = layout.is_ok_and(|it| it.size > 0);
    Ok(match has_size && has_slots(unit, *element)? {
        true => fields,
        false => &[],
    })
}

/// Whether a value takes a slot. The form says so too, but that of a type that holds a `Vec` of itself never ends.
fn has_slots(unit: &LoweredUnit, id: Id) -> Result<bool> {
    let types = &unit.program.types;
    Ok(match *types.get(id) {
        Type::Unit => false,
        Type::MaybeUninit(inner) => has_slots(unit, inner)?,
        Type::Array(element, count) | Type::Simd(element, count) => {
            count > 0 && has_slots(unit, element)?
        }
        Type::Named(..) => {
            let variants = types.variants(id)?;
            if variants.len() != 1 {
                return Ok(true);
            }
            for &ty in variants.iter().flatten() {
                if has_slots(unit, ty)? {
                    return Ok(true);
                }
            }
            false
        }
        _ => true,
    })
}

#[derive(Default)]
pub struct Forms(HashMap<Id, Rc<Form>>);

impl Form {
    /// Whether a storage of it can be variables. An array is always memory.
    pub fn is_scalars(&self) -> bool {
        !self.parts.iter().any(|it| matches!(it, Part::Array(..)))
    }
}

impl Forms {
    pub fn of(&mut self, unit: &LoweredUnit, id: Id) -> Result<Rc<Form>> {
        if let Some(it) = self.0.get(&id) {
            return Ok(it.clone());
        }
        // This refuses a type without a layout, or whose layout never ends.
        unit.layouts.get(id, Width::Bits64)?;
        let form = Rc::new(self.make(unit, id)?);
        self.0.insert(id, form.clone());
        Ok(form)
    }

    fn make(&mut self, unit: &LoweredUnit, id: Id) -> Result<Form> {
        let types = &unit.program.types;
        let own = types.get(id);
        let mut form = Form {
            parts: Vec::new(),
            starts: Vec::new(),
            items: Vec::new(),
            slots: 0,
            pointers: 0,
            fields: Vec::new(),
            has_tag: false,
            lengths: Vec::new(),
            holds: Vec::new(),
        };
        if let Some(leaf) = Leaf::of(own) {
            form.parts.push(Part::Leaf(leaf));
            form.starts.push(0);
            form.items.push(Item::Leaf(leaf));
            form.slots = 1;
            form.lengths.push(false);
            return Ok(form);
        }
        match *own {
            Type::Unit => {}
            Type::RawPointer | Type::NonNull => {
                form.parts = vec![Part::Block(0), Part::Index];
                form.starts = vec![0, 1];
                form.items.push(Item::Pointer);
                form.slots = 2;
                form.pointers = 1;
                form.lengths = vec![false; 2];
                form.holds = vec![None];
            }
            Type::MaybeUninit(inner) => {
                let inner = self.of(unit, inner)?;
                form = Form {
                    parts: inner.parts.clone(),
                    starts: inner.starts.clone(),
                    items: inner.items.clone(),
                    slots: inner.slots,
                    pointers: inner.pointers,
                    fields: Vec::new(),
                    has_tag: false,
                    lengths: inner.lengths.clone(),
                    holds: inner.holds.clone(),
                };
            }
            // A vector is an array of its lanes, in memory too.
            Type::Array(element, count) | Type::Simd(element, count) => {
                let own = self.array(unit, element, count)?;
                form =
                    own.ok_or_else(|| format!("no translation for so large a {}", types.name(id)))?;
            }
            Type::Named(ref path, ref arguments) => {
                let variants = types.variants(id)?;
                let lengths = length_fields(unit, path, arguments)?;
                if variants.len() != 1 {
                    let tag = Leaf::Tag(id);
                    form.has_tag = true;
                    form.lengths.push(false);
                    form.parts.push(Part::Leaf(tag));
                    form.starts.push(0);
                    form.items.push(Item::Leaf(tag));
                    form.slots = 1;
                }
                for types_of in variants {
                    let mut fields = Vec::new();
                    for (number, &ty) in types_of.iter().enumerate() {
                        let inner = self.of(unit, ty)?;
                        fields.push(Field {
                            ty,
                            part: form.parts.len(),
                            slot: form.slots,
                            pointer: form.pointers,
                        });
                        form.parts.extend(inner.parts.iter().map(|it| match *it {
                            Part::Block(number) => Part::Block(form.pointers + number),
                            Part::Array(ty, count, number) => {
                                Part::Array(ty, count, form.pointers + number)
                            }
                            it => it,
                        }));
                        form.starts
                            .extend(inner.starts.iter().map(|it| form.slots + it));
                        let is_length = lengths.contains(&number);
                        form.lengths
                            .extend(inner.lengths.iter().map(|it| *it || is_length));
                        form.items.extend(inner.items.iter().cloned());
                        form.slots += inner.slots;
                        form.pointers += inner.pointers;
                        form.holds.extend(&inner.holds);
                    }
                    form.fields.push(fields);
                }
                if let Some((_, count)) = HOLDERS.iter().find(|it| it.0 == *path) {
                    for (held, &ty) in form.holds.iter_mut().zip(arguments).take(*count) {
                        *held = Some(ty);
                    }
                }
                if COUNTED.contains(&&**path) && unit.program.source.definitions.contains_key(INNER)
                {
                    let inner = Type::Named(INNER.into(), arguments.clone());
                    form.holds[0] = Some(types.find(&inner)?);
                }
            }
            Type::Const(_) | Type::Witness(..) => {
                return Err(format!("{} isn't a type", types.name(id)));
            }
            _ => return Err(format!("no translation for the type {}", types.name(id))),
        }
        Ok(form)
    }

    /// The form of an array of this many, whether the program has one or not. `None` if it is too large.
    pub fn array(&mut self, unit: &LoweredUnit, element: Id, count: u64) -> Result<Option<Form>> {
        let inner = self.of(unit, element)?;
        let slots = inner.slots.checked_mul(count);
        let Some(slots) = slots.filter(|&it| it < 1 << 31) else {
            return Ok(None);
        };
        let mut form = Form {
            parts: Vec::new(),
            starts: Vec::new(),
            items: Vec::new(),
            slots,
            pointers: inner.pointers,
            fields: Vec::new(),
            has_tag: false,
            lengths: Vec::new(),
            holds: inner.holds.clone(),
        };
        if slots > 0 {
            form.parts.push(Part::Array(element, count, 0));
            form.starts.push(0);
            form.lengths.push(false);
            form.items = match count {
                1 => inner.items.clone(),
                _ => vec![Item::Repeat(count, inner.items.clone())],
            };
        }
        Ok(Some(form))
    }
}

/// What a block has over and over from where a pointer leads.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Unit {
    pub items: Rc<[Item]>,
    /// How many bytes Rattle takes one for.
    pub bytes: u64,
    pub slots: u64,
}

impl Unit {
    /// `None` for a type without slots, which says nothing of a pointer.
    pub fn of(form: &Form, size: u64) -> Option<Unit> {
        if form.slots == 0 {
            return None;
        }
        let (mut items, mut bytes) = (&form.items[..], size);
        while let [Item::Repeat(count, inner)] = items {
            items = inner;
            bytes /= count;
        }
        let slots = count(items);
        let mut unit = Unit {
            items: items.into(),
            bytes,
            slots,
        };
        // Slots of one kind are the same however a type groups them, unless some have padding between them.
        if let Some(leaf) = uniform(items)
            && let Some(own) = leaf.bytes()
            && own * slots == bytes
        {
            unit.items = [Item::Leaf(leaf)].into();
            unit.bytes = own;
            unit.slots = 1;
        }
        Some(unit)
    }

    /// The scalar of which it is made, if that is all.
    pub fn leaf(&self) -> Option<Leaf> {
        match self.items[..] {
            [Item::Leaf(leaf)] => Some(leaf),
            _ => None,
        }
    }

    /// Whether every slot holds a JavaScript number.
    pub fn is_numbers(&self) -> bool {
        all_numbers(&self.items)
    }

    /// Whether one of its slots says which variant an enum is. Memory of zeros needn't be the first one.
    pub fn has_tag(&self) -> bool {
        has_tag(&self.items)
    }

    /// The zeros that new memory has.
    pub fn zeros(&self) -> Vec<&'static str> {
        zeros(&self.items)
    }
}

impl vars::Unit for Unit {
    /// Any pointer is a block and an index.
    const COUNTS_TELL: bool = false;

    fn slots(&self) -> u64 {
        self.slots
    }

    fn starts(&self, other: &Unit) -> bool {
        starts(&self.items, &other.items)
    }

    fn shown(&self) -> String {
        fn item(it: &Item) -> String {
            match it {
                Item::Leaf(Leaf::Bool) => "bool".into(),
                Item::Leaf(Leaf::Small(int) | Leaf::Wide(int)) => int.rust().into(),
                Item::Leaf(Leaf::Float(format)) => format!("{format:?}").to_lowercase(),
                Item::Leaf(Leaf::Tag(_)) => "an enum's tag".into(),
                Item::Pointer => "pointer".into(),
                Item::Repeat(count, inner) => format!("[{}; {count}]", items(inner)),
            }
        }
        fn items(it: &[Item]) -> String {
            let mut names: Vec<String> = it.iter().take(9).map(item).collect();
            if it.len() > 8 {
                names[8] = "..".into();
            }
            match &names[..] {
                [one] => one.clone(),
                _ => format!("({})", names.join(", ")),
            }
        }
        items(&self.items)
    }
}

pub fn count(items: &[Item]) -> u64 {
    let of = |it: &Item| match it {
        Item::Leaf(_) => 1,
        Item::Pointer => 2,
        Item::Repeat(times, inner) => times * count(inner),
    };
    items.iter().map(of).sum()
}

pub fn uniform(items: &[Item]) -> Option<Leaf> {
    let of = |it: &Item| match it {
        Item::Leaf(leaf) => Some(*leaf),
        Item::Pointer => None,
        Item::Repeat(_, inner) => uniform(inner),
    };
    let first = of(items.first()?)?;
    items
        .iter()
        .all(|it| of(it) == Some(first))
        .then_some(first)
}

fn all_numbers(items: &[Item]) -> bool {
    items.iter().all(|it| match it {
        Item::Leaf(leaf) => leaf.is_number(),
        Item::Pointer => false,
        Item::Repeat(_, inner) => all_numbers(inner),
    })
}

fn has_tag(items: &[Item]) -> bool {
    items.iter().any(|it| match it {
        Item::Leaf(leaf) => matches!(leaf, Leaf::Tag(_)),
        Item::Pointer => false,
        Item::Repeat(_, inner) => has_tag(inner),
    })
}

pub fn zeros(items: &[Item]) -> Vec<&'static str> {
    let mut zeros = Vec::new();
    add_zeros(items, &mut zeros);
    zeros
}

fn add_zeros(items: &[Item], zeros: &mut Vec<&'static str>) {
    for item in items {
        match item {
            Item::Leaf(leaf) => zeros.push(leaf.zero()),
            Item::Pointer => zeros.extend(["rs.NOWHERE", "0"]),
            Item::Repeat(times, inner) => {
                for _ in 0..*times {
                    add_zeros(inner, zeros);
                }
            }
        }
    }
}

fn starts(short: &[Item], long: &[Item]) -> bool {
    match (short, long) {
        ([], _) => true,
        (_, []) => false,
        ([a, short @ ..], [b, long @ ..]) if a == b => starts(short, long),
        // An array's first element is where the array is.
        (short, [Item::Repeat(_, inner), ..]) => starts(short, inner),
        _ => false,
    }
}
