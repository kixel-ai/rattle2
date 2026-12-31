//! Follow the graph from the requested interfaces. A description index never
//! chooses its own MIR type, even if two types have identical byte layouts.
use super::{Description, Subject, Types};
use crate::layout::Layouts;
use mir2llvm::web::{Is, Variant};
use rattle_ir::interface::Shape;
use rattle_ir::surface::Surface;
use rattle_ir::syntax::{Format, Int};
use rattle_ir::types::{Id, Type};
use rattle_lower::export::{self, ExportSchema, ExportedField, ExportedTypeId, Structure as S};
use std::collections::{BTreeMap, HashMap, HashSet};

type Drops = BTreeMap<String, String>;

struct Graph<'p, 'd> {
    schema: ExportSchema<'p>,
    types: Types<'p>,
    layouts: Layouts,
    desc: &'d Description,
    seen: HashMap<ExportedTypeId, usize>,
    ids: HashMap<usize, Id>,
    memories: HashSet<usize>,
    drops: Drops,
}

pub(super) fn validate(subject: &Subject, desc: &Description) -> Result<Drops, String> {
    let interface = subject.interface.as_ref().ok_or("missing web interface")?;
    let mut types = Types::new(&subject.program);
    let mut schema = ExportSchema::new(
        vec![export::Module {
            name: None,
            of: &interface.name,
            interface,
        }],
        None,
        &[],
    );
    if desc.types.len() != desc.layouts.len()
        || desc.types.len() != desc.names.len()
        || desc.functions.len() != subject.exports.len()
    {
        return Err("web type, layout or function count differs from the interface".into());
    }
    for path in &subject.exports {
        schema.add(&mut types, path, &[])?;
    }
    let mut graph = Graph {
        schema,
        types,
        layouts: Layouts::new(4),
        desc,
        seen: HashMap::new(),
        ids: HashMap::new(),
        memories: HashSet::new(),
        drops: Drops::new(),
    };
    let mut roots = Vec::new();
    let mut exports = HashSet::new();
    for ((_, own), function) in graph.schema.functions().zip(&desc.functions) {
        let public = subject.aliases.apply(&own.path);
        if function.path != own.path
            || function.export != public
            || !exports.insert(public)
            || own.parameters.len() != function.parameters.len()
        {
            return Err(format!(
                "web function {} differs from requested export {}",
                function.path, own.path
            ));
        }
        for (param, written) in function.parameters.iter().zip(&own.parameters) {
            let surface = written.written.as_ref().map_err(Clone::clone)?;
            let optional = matches!(surface, Surface::Option(inner) if matches!(&**inner, Surface::Reference { .. }));
            let reference = match surface {
                Surface::Option(inner) if optional => Some(&**inner),
                _ => None,
            };
            let pair = match surface {
                Surface::Str { .. } => true,
                Surface::Slice { element, .. } => match element.as_ref() {
                    Surface::Scalar(name) => !matches!(name.as_str(), "bool" | "char"),
                    Surface::Float(_) | Surface::MaybeNan(_) => true,
                    _ => false,
                },
                _ => false,
            };
            let lent = if pair {
                match desc.types.get(param.of) {
                    Some(Is::Text(it) | Is::Slice(it)) => Some(it.memory),
                    _ => {
                        return Err(format!(
                            "web function {} references another slice type",
                            own.path
                        ));
                    }
                }
            } else {
                None
            };
            let changed = reference.map_or(
                matches!(
                    surface,
                    Surface::Reference { is_mut: true, .. } | Surface::Slice { is_mut: true, .. }
                ),
                |it| matches!(it, Surface::Reference { is_mut: true, .. }),
            );
            if param.lent != lent || param.is_changed != changed || param.optional != optional {
                return Err(format!(
                    "web function {} has another lent memory or mutability",
                    own.path
                ));
            }
            let root = if optional {
                let own = graph.schema.ty(written.described.clone()?);
                let S::Enum(variants) = own.structure.clone()? else {
                    return Err("web function has a malformed optional parameter".into());
                };
                variants
                    .iter()
                    .find(|it| it.name == "Some" && it.fields.len() == 1)
                    .map(|it| it.fields[0].of)
                    .ok_or_else(|| "web function has a malformed optional parameter".to_string())?
            } else {
                written.described.clone()?
            };
            roots.push((root, param.of));
        }
        roots.push((own.result.described.clone()?, function.result));
    }
    for (id, index) in roots {
        graph
            .visit(id, index)
            .map_err(|why| format!("web function references type {index}: {why}"))?;
    }
    if graph.ids.len() != desc.types.len() || graph.memories.len() != desc.memories.len() {
        return Err("unreferenced web type or memory".into());
    }
    for flags in [
        &desc.opaque,
        &desc.private,
        &desc.copy,
        &desc.borrowed,
        &desc.writable,
    ] {
        if flags.iter().any(|i| !graph.ids.contains_key(i)) {
            return Err("web flags reference a missing type".into());
        }
    }
    Ok(graph.drops)
}

impl Graph<'_, '_> {
    fn memory(&mut self, index: usize, element: Option<ExportedTypeId>) -> Result<(), String> {
        let mem = self
            .desc
            .memories
            .get(index)
            .ok_or("web list references missing memory")?;
        self.memories.insert(index);
        let id = if let Some(id) = element {
            self.visit(id, mem.of)?;
            self.schema.ty(id).ty
        } else {
            let byte = self.types.intern(Type::Int(Int::U8));
            if !matches!(self.desc.types.get(mem.of), Some(Is::Integer(8, false))) {
                return Err("text memory references another element".into());
            }
            self.layout(byte, mem.of, 0, None, false)?;
            byte
        };
        let size = self.layouts.of(&mut self.types, id)?.size;
        if mem.linear != (size > 0).then_some(size) {
            return Err(format!("web memory {index} stride differs from MIR"));
        }
        Ok(())
    }

    fn layout(
        &mut self,
        id: Id,
        index: usize,
        words: usize,
        drop: Option<&String>,
        owns: bool,
    ) -> Result<(), String> {
        if self.ids.insert(index, id).is_some_and(|it| it != id) {
            return Err("description references two MIR types at one index".into());
        }
        let layout = self.desc.layouts.get(index).ok_or("missing web layout")?;
        let shape = self.layouts.of(&mut self.types, id)?;
        let tagged = shape.size > 0 && shape.tags.iter().any(Option::is_some);
        if layout.size != shape.size
            || layout.align != shape.align
            || layout.word != matches!(self.types.get(id), Type::Usize | Type::Isize)
            || layout.tag != tagged.then_some(shape.tag)
            || layout.untagged != tagged.then_some(shape.untagged).flatten()
            || layout.list != list_offsets(&mut self.types, &mut self.layouts, id, words)?
            || layout.owns != owns
        {
            return Err(format!(
                "web layout {index} for {} differs from MIR",
                self.types.name(id)
            ));
        }
        match (drop, &layout.drop) {
            (None, None) => (),
            (Some(path), Some(name)) => {
                if self.drops.iter().any(|(p, n)| p != path && n == name)
                    || self
                        .drops
                        .insert(path.clone(), name.clone())
                        .is_some_and(|old| old != *name)
                {
                    return Err("web drop export belongs to a different type".into());
                }
            }
            _ => return Err("missing or unexpected web drop export".into()),
        }
        Ok(())
    }

    fn variant(
        &mut self,
        id: Id,
        n: usize,
        fields: &[ExportedField],
        variant: &Variant,
    ) -> Result<bool, String> {
        let shape = self.layouts.of(&mut self.types, id)?;
        let offsets = shape.offsets.get(n).ok_or("missing MIR variant")?;
        let tag = shape
            .tags
            .get(n)
            .copied()
            .flatten()
            .map(|tag| signed_tag(tag, shape.tag.1));
        if tag != variant.tag {
            return Err("web variant tag differs from MIR".into());
        }
        if offsets.len() != fields.len() || fields.len() != variant.members.len() {
            return Err("web field count differs from MIR".into());
        }
        let mut owns = false;
        for ((field, offset), member) in fields.iter().zip(offsets).zip(&variant.members) {
            if field.name != member.name || *offset != member.at {
                return Err("web field names or offsets differ from MIR".into());
            }
            self.visit(field.of, member.of)?;
            owns |= self.desc.layouts[member.of].owns;
        }
        Ok(owns)
    }

    fn visit(&mut self, source: ExportedTypeId, index: usize) -> Result<(), String> {
        if let Some(old) = self.seen.insert(source, index) {
            return if old == index {
                Ok(())
            } else {
                Err("one web type references two indices".into())
            };
        }
        let own = self.schema.ty(source);
        let id = own.ty;
        let shape = own.shape;
        let mut words = 0;
        let mut owns = false;
        let is = self.desc.types.get(index).ok_or("missing web type")?;
        match (own.structure.clone()?, is) {
            (S::Unit, Is::Unit)
            | (S::Boolean, Is::Boolean)
            | (S::Float(Format::F32), Is::Single)
            | (S::Float(Format::F64), Is::Double)
            | (S::MaybeNan(Format::F32), Is::MaybeSingle)
            | (S::MaybeNan(Format::F64), Is::MaybeDouble)
            | (S::Hidden, Is::Hidden) => (),
            (S::Integer { bits, is_signed }, Is::Integer(n, s))
                if bits == *n && is_signed == *s => {}
            (S::Text, Is::Text(list)) | (S::String, Is::String(list)) => {
                owns = matches!(is, Is::String(_));
                words = if owns { 3 } else { 2 };
                self.memory(list.memory, None)?;
            }
            (S::Slice(element), Is::Slice(list)) | (S::Vec(element), Is::Vec(list)) => {
                owns = matches!(is, Is::Vec(_));
                words = if owns { 3 } else { 2 };
                self.memory(list.memory, Some(element))?;
            }
            (S::Reference(element), Is::Reference(memory)) => {
                self.memory(*memory, Some(element))?
            }
            // Only its crate knows its fields, and the drop export and the layout below are all that a caller needs.
            (S::Struct(_), Is::Hidden) if shape.is_some_and(Shape::has_private) => (),
            (S::Struct(_), Is::Struct(_)) if shape.is_some_and(Shape::has_private) => {
                return Err(format!(
                    "web type {index} shows the private fields of {}",
                    self.types.name(id)
                ));
            }
            // The size that `layout` checks is of this many elements, whose own size the typed array has.
            (S::Array(element, len), Is::Array(array)) if len == array.len => {
                self.visit(element, array.of)?;
                let is_number = match &self.desc.types[array.of] {
                    Is::Integer(bits, _) => *bits <= 64,
                    it => matches!(
                        it,
                        Is::Single | Is::Double | Is::MaybeSingle | Is::MaybeDouble
                    ),
                };
                if !is_number || self.desc.layouts[array.of].word {
                    return Err(format!(
                        "web array {index} has elements that no typed array has"
                    ));
                }
            }
            (S::Struct(fields), Is::Struct(v)) => owns = self.variant(id, 0, &fields, v)?,
            (S::Enum(variants), Is::Enum(all)) if variants.len() == all.len() => {
                for (n, (v, actual)) in variants.iter().zip(all).enumerate() {
                    if v.name != actual.name {
                        return Err("web variant has another name".into());
                    }
                    owns |= self.variant(id, n, &v.fields, actual)?;
                }
            }
            _ => {
                return Err(format!(
                    "web type {index} references another kind than {}",
                    self.types.name(id)
                ));
            }
        }
        let drop = shape.and_then(|s| s.drop.as_ref());
        self.layout(
            id,
            index,
            words,
            drop,
            if shape.is_some() {
                drop.is_some()
            } else {
                owns
            },
        )
    }
}
fn signed_tag(tag: u128, bytes: u64) -> i64 {
    let bits = bytes.min(8) * 8;
    if bits == 0 {
        return 0;
    }
    let mask = (1u128 << bits) - 1;
    let value = tag & mask;
    let sign = 1u128 << (bits - 1);
    if value & sign != 0 {
        (value as i128 - (1i128 << bits)) as i64
    } else {
        value as i64
    }
}

fn list_offsets(
    types: &mut Types,
    layouts: &mut crate::layout::Layouts,
    root: rattle_ir::types::Id,
    count: usize,
) -> Result<Vec<u64>, String> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    let mut open = vec![(root, 0u64)];
    while let Some((id, at)) = open.pop() {
        let shape = layouts.of(types, id)?;
        match types.get(id).clone() {
            _ if shape.size == 0 => (),
            Type::NonNull if found.is_empty() => found.push(at),
            Type::Usize if !found.is_empty() => found.push(at),
            Type::Named(name, arguments) if types.variants(&name, &arguments)?.len() == 1 => {
                let fields = types.variants(&name, &arguments)?.remove(0);
                let offsets = shape.offsets.first().ok_or("a struct has no offsets")?;
                if fields.len() != offsets.len() {
                    return Err(format!("{} has inconsistent fields", types.name(id)));
                }
                for (field, offset) in fields.into_iter().zip(offsets).rev() {
                    open.push((field, at + *offset));
                }
            }
            _ => break,
        }
    }
    let expected_size = (count as u64).saturating_mul(4);
    if found.len() == count && layouts.of(types, root)?.size == expected_size {
        Ok(found)
    } else {
        Err(format!(
            "{} isn't a list of {count} 32-bit words",
            types.name(root)
        ))
    }
}
