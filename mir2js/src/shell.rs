//! What JavaScript calls where a function takes or gives a `Vec` or a `String`. Each of those is one value for it, which goes from
//! one function into the next as it is, and four variables for the function.

use crate::bounds::Known;
use crate::element::{is_held, variants};
use crate::emit::Emitter;
use crate::layout::Layouts;
use rattle_ir::export::{ExportSchema, ExportedField, ExportedTypeId, Structure, differs};
use rattle_ir::surface::Surface;
use rattle_ir::typed::vars::{Target, Var};
use rattle_ir::types::{Id, Result};
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::Write;

/// The parts that a `Vec` or a `String` has: its block, the index there, its capacity and its length.
const OWNED: usize = 4;

/// What a caller has for some of a value's parts.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Piece {
    /// This part as it is.
    Part(usize),
    /// A `Vec` or a `String`, whose parts start at this one.
    Owned(Place),
    /// A reference to one, which is two parts.
    Lent(Place),
    /// The block of a slice or a `&str`. The index there and the count are the two parts after it.
    View(View),
}

/// A slice or a `&str`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    pub part: usize,
    /// It is a `&str`, whose bytes nobody may change.
    pub is_text: bool,
    #[serde(skip)]
    element: Id,
    /// As in a [`Place`].
    pub when: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    pub part: usize,
    /// Its class, such as `Vec`.
    pub class: String,
    /// Whether it is lent as a `&mut`.
    pub is_mut: bool,
    /// The type of its elements, unless it is a `String`.
    pub element: Option<String>,
    /// The type of the `Vec` or the `String` itself.
    #[serde(skip)]
    of: Id,
    /// The parts that have to be these numbers of variants for it to be there.
    pub when: Vec<(usize, usize)>,
}

impl Place {
    /// Its TypeScript type.
    fn ty(&self) -> String {
        let class = match &self.element {
            Some(it) => format!("rs.{}<{it:?}>", self.class),
            None => format!("rs.{}", self.class),
        };
        match self.when.is_empty() {
            true => class,
            false => format!("{class} | undefined"),
        }
    }
}

/// Whether what needs these variants is there, as a test of the variables with these names.
fn test(when: &[(usize, usize)], names: impl Fn(usize) -> String) -> String {
    let tests = when.iter();
    let tests = tests.map(|(part, variant)| format!("{} === {variant}", names(*part)));
    tests.collect::<Vec<_>>().join(" && ")
}

/// What a caller has for a value of this type, whose pointers lead to these. It is there if the parts in `when` are the numbers
/// of those variants, and its first part is `first`. `names` has that of each element in the type of a `Vec`.
pub fn pieces(
    emitter: &mut Emitter,
    names: &HashMap<Id, String>,
    of: ExportedTypeId,
    vars: &[Var],
    (first, when): (usize, &[(usize, usize)]),
) -> Result<Vec<Piece>> {
    let schema = &emitter.unit.exports;
    let own = schema.ty(of);
    let form = emitter.form(own.ty)?;
    let place = |class: &str, is_mut: bool, of: Id, element: Option<Id>| -> Result<Place> {
        let name = |it| names.get(&it).cloned();
        Ok(Place {
            part: first,
            class: class.into(),
            is_mut,
            of,
            element: match element {
                Some(it) => Some(name(it).ok_or("nothing names the element of a `Vec`")?),
                None => None,
            },
            when: when.to_vec(),
        })
    };
    let structure = own.structure.as_ref().map_err(Clone::clone)?;
    match structure {
        Structure::Vec(_) | Structure::String if form.parts.len() != OWNED => {
            return Err(differs(&own.written));
        }
        Structure::Vec(element) => {
            let element = schema.ty(*element).ty;
            lead(emitter, vars, element)?;
            return Ok(vec![Piece::Owned(place(
                "Vec",
                false,
                own.ty,
                Some(element),
            )?)]);
        }
        Structure::String => {
            lead(emitter, vars, emitter.types.known.u8)?;
            return Ok(vec![Piece::Owned(place(
                "RattleString",
                false,
                own.ty,
                None,
            )?)]);
        }
        Structure::Reference(target) if is_held(schema, *target) => {
            let target = schema.ty(*target);
            lead(emitter, vars, target.ty)?;
            let is_mut = matches!(own.written, Surface::Reference { is_mut: true, .. });
            let end = if is_mut { "RefMut" } else { "Ref" };
            let place = match target.structure {
                Ok(Structure::Vec(it)) => {
                    let element = Some(schema.ty(it).ty);
                    place(&format!("Vec{end}"), is_mut, target.ty, element)?
                }
                _ => place(&format!("RattleString{end}"), is_mut, target.ty, None)?,
            };
            return Ok(vec![Piece::Lent(place)]);
        }
        _ => {}
    }
    let Some(variants) = variants(own) else {
        let mut pieces: Vec<Piece> = (0..form.parts.len())
            .map(|at| Piece::Part(first + at))
            .collect();
        for it in views(emitter, of, vars, (first, when))? {
            let at = it.part - first;
            pieces[at] = Piece::View(it);
        }
        return Ok(pieces);
    };
    if form.has_tag != (variants.len() > 1) || form.fields.len() != variants.len() {
        return Err(differs(&own.written));
    }
    let mut pieces = Vec::new();
    if form.has_tag {
        pieces.push(Piece::Part(first));
    }
    for (number, (fields, types)) in form.fields.iter().zip(variants).enumerate() {
        if fields.len() != types.len() {
            return Err(differs(&own.written));
        }
        let mut when = when.to_vec();
        if form.has_tag {
            when.push((first, number));
        }
        for (field, of) in fields.iter().zip(types) {
            let count = emitter.form(field.ty)?.pointers;
            let vars = &vars[field.pointer..field.pointer + count];
            let at = (first + field.part, &when[..]);
            pieces.extend(self::pieces(emitter, names, of, vars, at)?);
        }
    }
    Ok(pieces)
}

/// The slices and the `&str`s in a value, also in the fields of a crate's own type, of which a caller has each part.
fn views(
    emitter: &mut Emitter,
    of: ExportedTypeId,
    vars: &[Var],
    (first, when): (usize, &[(usize, usize)]),
) -> Result<Vec<View>> {
    let schema: &ExportSchema = &emitter.unit.exports;
    let own = schema.ty(of);
    let view = |is_text: bool, element: Id| View {
        part: first,
        is_text,
        element,
        when: when.to_vec(),
    };
    let types = |fields: &[ExportedField]| fields.iter().map(|it| it.of).collect::<Vec<_>>();
    let variants = match &own.structure {
        Ok(Structure::Slice(element)) => {
            let element = schema.ty(*element).ty;
            lead(emitter, vars, element)?;
            return Ok(vec![view(false, element)]);
        }
        Ok(Structure::Text) => {
            let element = emitter.types.known.u8;
            lead(emitter, vars, element)?;
            return Ok(vec![view(true, element)]);
        }
        Ok(Structure::Struct(fields)) => vec![types(fields)],
        Ok(Structure::Enum(variants)) => variants.iter().map(|it| types(&it.fields)).collect(),
        _ => return Ok(Vec::new()),
    };
    let form = emitter.form(own.ty)?;
    if form.fields.len() != variants.len() {
        return Err(differs(&own.written));
    }
    let mut all = Vec::new();
    for (number, (fields, types)) in form.fields.iter().zip(variants).enumerate() {
        if fields.len() != types.len() {
            return Err(differs(&own.written));
        }
        let mut when = when.to_vec();
        if form.has_tag {
            when.push((first, number));
        }
        for (field, of) in fields.iter().zip(types) {
            let count = emitter.form(field.ty)?.pointers;
            let vars = &vars[field.pointer..field.pointer + count];
            all.extend(views(emitter, of, vars, (first + field.part, &when))?);
        }
    }
    Ok(all)
}

pub struct Parameter {
    pub name: String,
    /// It is a block, an index there, and a count.
    pub is_slice: bool,
    pub id: Id,
    pub pieces: Vec<Piece>,
}

/// A function that JavaScript calls, which calls the one that the MIR has.
pub struct Shell {
    pub name: String,
    /// The path of the function, with its generic arguments.
    pub path: String,
    pub docs: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub result: Id,
    pub gives: Vec<Piece>,
    /// What the pointers of its parameters and its result lead to.
    pub vars: Vec<Var>,
}

/// Says that the one pointer of a value leads to these. The function may never look there, and then doesn't say so itself.
fn lead(emitter: &mut Emitter, vars: &[Var], ty: Id) -> Result<()> {
    let [var] = vars else {
        return Err("a value has another number of pointers than its type says".into());
    };
    let Some(unit) = emitter.unit(ty)? else {
        return Ok(());
    };
    let vars = emitter.fresh_of(ty)?;
    emitter.vars.leads_to(*var, Target { unit, vars })
}

/// Whether a caller has something else for a value than its parts, or one of them by another type.
pub fn is_needed(pieces: &[Piece]) -> bool {
    pieces.iter().any(|it| match it {
        Piece::Part(_) => false,
        Piece::View(it) => it.is_text,
        Piece::Owned(_) | Piece::Lent(_) => true,
    })
}

/// The TypeScript type of a view's block, which is this for the function.
fn block_type(view: &View, ty: &str) -> Result<String> {
    match (view.is_text, ty) {
        (false, _) => Ok(ty.into()),
        (true, "rs.Numbers") => Ok("rs.ReadonlyBytes".into()),
        _ => Err(format!("a `&str` whose bytes are {ty}")),
    }
}

/// A name of the source as one that JavaScript lets a parameter have.
fn safe(name: &str) -> String {
    // Those of JavaScript that Rattle lets a program use, and those of a shell.
    const TAKEN: &str = " arguments case catch class debugger default delete eval export finally function implements import \
        instanceof interface new null package private protected public result rs switch this throw typeof undefined var void with ";
    match TAKEN.contains(&format!(" {name} ")) || name.starts_with("own") {
        true => format!("{name}_"),
        false => name.to_string(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A `&mut` of a `Vec` or a `String`.
    Mut,
    /// A `&` of one.
    Shared,
    View,
}

/// What a call borrows.
struct Borrow {
    kind: Kind,
    /// What says whether it is there, if anything does.
    test: String,
    /// The arguments of the runtime's function for its kind.
    value: String,
    /// The type of the `Vec` or the `String`, or that of a view's elements.
    of: Id,
}

/// The lines that throw if something else overlaps what a `&mut` of a `Vec` or a `String` leads to.
fn apart(borrows: &[Borrow], layouts: &mut Layouts) -> String {
    let mut text = String::new();
    for (at, one) in borrows.iter().enumerate() {
        for other in &borrows[at + 1..] {
            if one.kind != Kind::Mut && other.kind != Kind::Mut {
                continue;
            }
            let [one, other] = [one, other].map(|it| {
                let function = if it.kind == Kind::View {
                    "view"
                } else {
                    "lent"
                };
                let value = format!("rs.{function}({}, {})", it.value, layouts.name(it.of));
                match it.test.is_empty() {
                    true => value,
                    false => format!("{} ? {value} : undefined", it.test),
                }
            });
            let _ = writeln!(text, "\trs.apart({one}, {other});");
        }
    }
    text
}

impl Shell {
    /// Its text, where `inner` is the name of the function that it calls.
    pub fn write(
        &self,
        emitter: &mut Emitter,
        layouts: &mut Layouts,
        inner: &str,
        known: &Known,
    ) -> Result<String> {
        let (mut declared, mut given) = (Vec::new(), Vec::new());
        let (mut takes, mut looks) = (String::new(), String::new());
        let mut vars = &self.vars[..];
        let mut held = 0;
        let mut borrows: Vec<Borrow> = Vec::new();
        for it in &self.parameters {
            let form = emitter.form(it.id)?;
            let (own, rest) = vars.split_at(form.pointers);
            vars = rest;
            let types = self.types(emitter, it.id, own, &known.parameters[given.len()..])?;
            let base = safe(&it.name);
            let name = |at: usize| match (at, it.is_slice) {
                (0..3, true) => format!("{base}_{}", ["block", "index", "count"][at]),
                (0, _) => base.clone(),
                _ => format!("{base}_{at}"),
            };
            // The name of the piece that has a part, by which a test finds the number of a variant.
            let of = |part: usize| {
                let at = it.pieces.iter().position(|it| *it == Piece::Part(part));
                name(at.unwrap_or_default())
            };
            for (at, piece) in it.pieces.iter().enumerate() {
                let named = &name;
                let name = named(at);
                match piece {
                    Piece::Part(part) => {
                        declared.push(format!("{name}: {}", types[*part]));
                        given.push(name);
                    }
                    Piece::View(view) => {
                        let ty = block_type(view, &types[view.part])?;
                        declared.push(format!("{name}: {ty}"));
                        let [index, count] = [1, 2].map(|it| named(at + it));
                        borrows.push(Borrow {
                            kind: Kind::View,
                            test: test(&view.when, of),
                            value: format!("{name}, {index}, {count}"),
                            of: view.element,
                        });
                        given.push(match view.is_text {
                            true => format!("rs.textBlock({name})"),
                            false => name,
                        });
                    }
                    Piece::Owned(place) => {
                        declared.push(format!("{name}: {}", place.ty()));
                        let own = format!("own{held}");
                        held += 1;
                        let value = match place.when.is_empty() {
                            true => format!("rs.take({name})"),
                            false => {
                                let test = test(&place.when, of);
                                format!("rs.takeIf({test}, {name})")
                            }
                        };
                        let _ = writeln!(takes, "\tconst {own} = {value};");
                        for (at, ty) in types[place.part..place.part + OWNED].iter().enumerate() {
                            let read = match (ty.as_str(), at) {
                                ("rs.Numbers", _) => "numbersAt",
                                ("rs.Slots", _) => "slotsAt",
                                ("rs.Block", _) => "blockAt",
                                ("rs.Wide", _) => "wide",
                                (_, 1) => "num",
                                _ => "lengthAt",
                            };
                            given.push(format!("rs.{read}({own}, {at})"));
                        }
                    }
                    Piece::Lent(place) => {
                        declared.push(format!("{name}: {}", place.ty()));
                        let own = format!("own{held}");
                        held += 1;
                        let value = match place.when.is_empty() {
                            true => format!("rs.header({name})"),
                            false => format!("rs.headerIf({}, {name})", test(&place.when, of)),
                        };
                        let _ = writeln!(looks, "\tconst {own} = {value};");
                        borrows.push(Borrow {
                            kind: match place.is_mut {
                                true => Kind::Mut,
                                false => Kind::Shared,
                            },
                            // It is `undefined` unless it is there.
                            test: String::new(),
                            value: name.clone(),
                            of: place.of,
                        });
                        given.push(own);
                        given.push(match place.when.is_empty() {
                            true => format!("{name}.index"),
                            false => format!("({name}?.index ?? 0)"),
                        });
                    }
                }
            }
        }
        let types = self.types(emitter, self.result, vars, &known.result)?;
        let part = |at: usize| match types.len() {
            1 => "result".to_string(),
            _ => format!("result[{at}]"),
        };
        let (mut gives, mut results) = (Vec::new(), Vec::new());
        for it in &self.gives {
            let (ty, value) = match it {
                Piece::Part(at) => (types[*at].clone(), part(*at)),
                Piece::View(it) => (block_type(it, &types[it.part])?, part(it.part)),
                Piece::Owned(place) | Piece::Lent(place) => {
                    let ty = place.ty();
                    let class = ty.trim_end_matches(" | undefined");
                    let at = place.part;
                    let value = match it {
                        Piece::Owned(_) if types.len() == OWNED => format!("new {class}(result)"),
                        Piece::Owned(_) => {
                            let slots: Vec<String> = (at..at + OWNED).map(part).collect();
                            format!("new {class}([{}])", slots.join(", "))
                        }
                        _ => format!("new {class}({}, {})", part(at), part(at + 1)),
                    };
                    match place.when.is_empty() {
                        true => (ty, value),
                        false => (
                            ty,
                            format!("{} ? {value} : undefined", test(&place.when, part)),
                        ),
                    }
                }
            };
            gives.push(ty);
            results.push(value);
        }
        let (ty, last) = match (&gives[..], &results[..]) {
            ([], _) => ("void".to_string(), String::new()),
            ([ty], [value]) => (ty.clone(), format!("\treturn {value};\n")),
            _ => (
                format!("[{}]", gives.join(", ")),
                format!("\treturn [{}];\n", results.join(", ")),
            ),
        };
        let call = format!("{inner}({})", given.join(", "));
        let is_made = |it: &Piece| matches!(it, Piece::Owned(_) | Piece::Lent(_));
        let call = match (last.is_empty(), self.gives.iter().any(is_made)) {
            (true, _) => format!("\t{call};\n"),
            (_, false) => format!("\treturn {call};\n"),
            _ => format!("\tconst result = {call};\n{last}"),
        };
        let mut text = String::from("/**\n");
        for line in &self.docs {
            let _ = writeln!(text, " * {line}");
        }
        let _ = writeln!(text, " * `{}`\n */", self.path);
        let apart = apart(&borrows, layouts);
        // A value that is taken for one parameter can't also be lent for another.
        let _ = write!(
            text,
            "export function {}({}): {ty} {{\n{takes}{looks}{apart}{call}}}\n\n",
            self.name,
            declared.join(", ")
        );
        Ok(text)
    }

    /// The TypeScript type of each part of a value.
    fn types(
        &self,
        emitter: &mut Emitter,
        id: Id,
        vars: &[Var],
        ranges: &[crate::range::Range],
    ) -> Result<Vec<String>> {
        let form = emitter.form(id)?;
        let parts = form.parts.iter().zip(ranges);
        parts
            .map(|(&part, range)| Ok(emitter.declared(part, vars, range.is_plain())?.0))
            .collect()
    }
}
