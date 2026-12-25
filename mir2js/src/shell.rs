//! What JavaScript calls where a function takes or gives a `Vec` or a `String`. Each of those is one value for it, which goes from
//! one function into the next as it is, and four variables for the function.

use crate::bounds::Known;
use crate::describe::{differs, id_of};
use crate::emit::Emitter;
use crate::form::{Leaf, Part};
use crate::vars::{Target, Var};
use rattle_ir::plant;
use rattle_ir::surface::{STRING, Surface};
use rattle_ir::syntax::Int;
use rattle_ir::types::{Id, Result, Type};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;

/// The parts that a `Vec` or a `String` has: its block, the index there, its capacity and its length.
const OWNED: usize = 4;

/// What a caller has for some of a value's parts.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Piece {
    /// This part as it is.
    Part(usize),
    /// A value of JavaScript's own, which is this part.
    Object(usize),
    /// A `Vec` or a `String`, whose parts start at this one.
    Owned(Place),
    /// A reference to one, which is two parts.
    Lent(Place),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    pub part: usize,
    /// Its class, such as `Vec`.
    pub class: String,
    /// The type of its elements, unless it is a `String`.
    pub element: Option<String>,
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

    /// Whether it is there, as a test of the variables with these names.
    fn test(&self, names: impl Fn(usize) -> String) -> String {
        let tests = self.when.iter();
        let tests = tests.map(|(part, variant)| format!("{} === {variant}", names(*part)));
        tests.collect::<Vec<_>>().join(" && ")
    }
}

/// The elements whose `Vec`s JavaScript can use, since a package exports the functions for it.
pub struct Elements {
    /// Those that the library has.
    pub library: Vec<Id>,
    /// Those that this package has to have: each struct and enum of its crate that an export has a `Vec` of.
    pub own: BTreeMap<String, (Id, Surface)>,
    /// The crate that the package is for.
    pub crate_name: String,
}

impl Elements {
    /// Refuses a `Vec` that nobody has the functions of.
    fn check(&mut self, emitter: &Emitter, id: Id, surface: &Surface) -> Result<()> {
        if plant!(self.library.contains(&id), "js-any-vec" => true) {
            return Ok(());
        }
        match emitter.types.get(id) {
            Type::Named(path, arguments)
                if arguments.is_empty() && matches!(surface, Surface::Named { .. }) =>
            {
                // Whether other packages may have them too is still to be decided.
                let of = path.split("::").next().unwrap_or_default();
                if plant!(of != self.crate_name, "js-any-crate" => false) {
                    return Err(format!(
                        "only the package of `{of}` can have the functions of a `Vec<{path}>`"
                    ));
                }
                self.own.insert(path.clone(), (id, surface.clone()));
                Ok(())
            }
            _ => Err(format!(
                "no package has the functions of a `Vec<{}>`",
                surface.rust()
            )),
        }
    }

    /// What a caller has for a value of this type, whose pointers lead to these. It is there if the parts in `when` are the
    /// numbers of those variants, and its first part is `first`.
    pub fn pieces(
        &mut self,
        emitter: &mut Emitter,
        surface: &Surface,
        id: Id,
        vars: &[Var],
        (first, when): (usize, &[(usize, usize)]),
    ) -> Result<Vec<Piece>> {
        let form = emitter.form(id)?;
        let is_held = |it: &Surface| matches!(it, Surface::Vec(_) | Surface::String);
        let mut pieces = Vec::new();
        // The variants of these, each with the types of its fields in the source.
        let variants: Vec<Vec<&Surface>> = match surface {
            Surface::Vec(_) | Surface::String => {
                if form.parts.len() != OWNED {
                    return Err(differs(surface));
                }
                let place = self.place(emitter, surface, id, first, when, "")?;
                let element = match surface {
                    Surface::Vec(it) => id_of(emitter, it)?,
                    _ => emitter.types.intern(Type::Int(Int::U8)),
                };
                lead(emitter, vars, element)?;
                return Ok(vec![Piece::Owned(place)]);
            }
            Surface::Reference { target, is_mut, .. } if is_held(target) => {
                let own = id_of(emitter, target)?;
                let is_mut = plant!(*is_mut, "js-any-reference" => false);
                let class = if is_mut { "RefMut" } else { "Ref" };
                let place = self.place(emitter, target, own, first, when, class)?;
                lead(emitter, vars, own)?;
                return Ok(vec![Piece::Lent(place)]);
            }
            Surface::Option(inner) => vec![vec![], vec![inner]],
            Surface::Result(ok, err) => vec![vec![ok], vec![err]],
            Surface::Tuple(fields) => vec![fields.iter().collect()],
            _ => {
                if let Surface::Slice { .. } | Surface::Str { .. } = surface {
                    let element = match (surface, emitter.types.get(id)) {
                        (Surface::Slice { .. }, Type::Named(_, arguments)) => {
                            *arguments.first().ok_or_else(|| differs(surface))?
                        }
                        _ => emitter.types.intern(Type::Int(Int::U8)),
                    };
                    lead(emitter, vars, element)?;
                }
                pieces.extend(form.parts.iter().enumerate().map(|(at, part)| match part {
                    Part::Leaf(Leaf::Object) => Piece::Object(first + at),
                    _ => Piece::Part(first + at),
                }));
                return Ok(pieces);
            }
        };
        if form.has_tag != (variants.len() > 1) || form.fields.len() != variants.len() {
            return Err(differs(surface));
        }
        if form.has_tag {
            pieces.push(Piece::Part(first));
        }
        for (number, (own, surfaces)) in form.fields.iter().zip(variants).enumerate() {
            if own.len() != surfaces.len() {
                return Err(differs(surface));
            }
            let mut when = when.to_vec();
            if form.has_tag {
                when.push((first, number));
            }
            for (field, surface) in own.iter().zip(surfaces) {
                let count = emitter.form(field.ty)?.pointers;
                let vars = &vars[field.pointer..field.pointer + count];
                let at = (first + field.part, &when[..]);
                pieces.extend(self.pieces(emitter, surface, field.ty, vars, at)?);
            }
        }
        Ok(pieces)
    }

    fn place(
        &mut self,
        emitter: &mut Emitter,
        surface: &Surface,
        id: Id,
        part: usize,
        when: &[(usize, usize)],
        suffix: &str,
    ) -> Result<Place> {
        let (class, element) = match (surface, emitter.types.get(id).clone()) {
            (Surface::Vec(element), Type::Named(_, arguments)) => {
                let own = *arguments.first().ok_or_else(|| differs(surface))?;
                self.check(emitter, own, element)?;
                ("Vec", Some(emitter.types.name(own)))
            }
            (Surface::String, Type::Named(path, _)) if path == STRING => ("RattleString", None),
            _ => return Err(differs(surface)),
        };
        Ok(Place {
            part,
            class: format!("{class}{suffix}"),
            element,
            when: when.to_vec(),
        })
    }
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
    let count = emitter.form(ty)?.pointers;
    let vars = (0..count).map(|_| emitter.vars.fresh()).collect();
    emitter.vars.leads_to(*var, Target { unit, vars })
}

/// Whether a caller has more for a value than its parts.
pub fn is_needed(pieces: &[Piece]) -> bool {
    pieces.iter().any(|it| !matches!(it, Piece::Part(_)))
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

impl Shell {
    /// Its text, where `inner` is the name of the function that it calls.
    pub fn write(&self, emitter: &mut Emitter, inner: &str, known: &Known) -> Result<String> {
        let (mut declared, mut takes, mut looks, mut given) =
            (Vec::new(), String::new(), String::new(), Vec::new());
        let mut vars = &self.vars[..];
        let mut held = 0;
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
                let name = name(at);
                match piece {
                    Piece::Part(part) => {
                        declared.push(format!("{name}: {}", types[*part]));
                        given.push(name);
                    }
                    Piece::Object(_) => {
                        declared.push(format!("{name}: unknown"));
                        given.push(format!("rs.object({name})"));
                    }
                    Piece::Owned(place) => {
                        declared.push(format!("{name}: {}", place.ty()));
                        let own = format!("own{held}");
                        held += 1;
                        let value = match place.when.is_empty() {
                            true => format!("rs.take({name})"),
                            false => {
                                let test = place.test(of);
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
                            let slot = plant!(at, "js-shell-order" => [0, 1, 3, 2][at]);
                            given.push(format!("rs.{read}({own}, {slot})"));
                        }
                    }
                    Piece::Lent(place) => {
                        declared.push(format!("{name}: {}", place.ty()));
                        let own = format!("own{held}");
                        held += 1;
                        let value = match place.when.is_empty() {
                            true => format!("rs.header({name})"),
                            false => format!("rs.headerIf({}, {name})", place.test(of)),
                        };
                        let _ = writeln!(looks, "\tconst {own} = {value};");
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
                Piece::Object(at) => ("unknown".into(), part(*at)),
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
                        false => (ty, format!("{} ? {value} : undefined", place.test(part))),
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
        // A value that is taken for one parameter can't also be lent for another.
        let _ = write!(
            text,
            "export function {}({}): {ty} {{\n{takes}{looks}{call}}}\n\n",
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

/// The name of a type in the names of functions, as a line of `mir/calls.txt` has it and as JavaScript does.
pub fn element_name(surface: &Surface) -> (String, String) {
    match surface {
        Surface::String => ("String".into(), "RattleString".into()),
        // The source may say `Self`, or have a lifetime, which is no part of a name.
        Surface::Named { name, .. } => (name.clone(), name.clone()),
        it => (it.rust(), it.rust()),
    }
}
