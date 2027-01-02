//! From a package's own words to the [`syntax`](crate::syntax) of what we can translate.

use super::wire;
use crate::syntax::*;
use crate::words;
use std::collections::BTreeMap;

/// Why something isn't there.
enum Fault {
    /// It is MIR with no translation, which only matters if it is reached.
    Refused(String),
    /// `mirtext` never writes it.
    Damaged(String),
}

type Result<T> = std::result::Result<T, Fault>;

fn refused<T>(construct: impl std::fmt::Display) -> Result<T> {
    Err(Fault::Refused(format!("no translation for `{construct}`")))
}

fn damaged(what: impl Into<String>) -> Fault {
    Fault::Damaged(what.into())
}

pub fn program(
    items: &[wire::Item],
    provenance: super::Provenance,
) -> std::result::Result<Program, String> {
    provenance.validate()?;
    let mut program = Program {
        provenance,
        ..Program::default()
    };
    for item in items {
        let (name, done) = match item {
            wire::Item::Function(it) => {
                let own = function(it);
                (
                    it.name,
                    own.map(|own| add(&mut program.functions, it.name, own)),
                )
            }
            wire::Item::Type(it) => {
                let own = definition(it);
                let all = &mut program.definitions;
                (it.name, own.map(|own| add(all, it.name, own)))
            }
            wire::Item::Impl(it) => {
                let own = implementation(it);
                (
                    it.name,
                    own.map(|own| add(&mut program.impls, it.name, own)),
                )
            }
            wire::Item::Static(it) => {
                let own = static_item(it);
                (
                    it.name,
                    own.map(|own| add(&mut program.statics, it.name, own)),
                )
            }
            wire::Item::ThreadLocal(it) => {
                let own = thread_local(it);
                let all = &mut program.thread_locals;
                (it.name, own.map(|own| add(all, it.name, own)))
            }
            wire::Item::Missing(_) => continue,
        };
        match done {
            Ok(true) => {}
            Ok(false) => return Err(format!("{name} is there twice")),
            Err(Fault::Refused(it) | Fault::Damaged(it)) => return Err(format!("{name}: {it}")),
        }
    }
    Ok(program)
}

/// Whether there was none of this name.
fn add<T>(all: &mut BTreeMap<String, T>, name: &str, item: T) -> bool {
    all.insert(name.to_owned(), item).is_none()
}

fn ty(word: &str) -> Result<Ty> {
    match words::primitive(word) {
        Some(it) => Ok(it),
        None => refused(word),
    }
}

fn types(all: &[&str]) -> Result<Vec<Ty>> {
    all.iter().copied().map(ty).collect()
}

fn each<T, U>(all: &[T], one: impl FnMut(&T) -> Result<U>) -> Result<Vec<U>> {
    all.iter().map(one).collect()
}

fn generics(it: &wire::Generics) -> Result<Generics> {
    Ok(Generics {
        parameters: it.parameters,
        terms: each(&it.terms, term)?,
    })
}

fn term(it: &wire::Term) -> Result<Term> {
    Ok(match it {
        wire::Term::Type(it) => Term::Type(ty(it)?),
        wire::Term::FixedArray(element, len) => Term::FixedArray(ty(element)?, *len),
        wire::Term::FixedSimd(lane, count) => Term::FixedSimd(ty(lane)?, *count),
        wire::Term::Simd(lane, count) => Term::Simd(*lane, *count),
        wire::Term::MaybeUninit(it) => Term::MaybeUninit(ty(it)?),
        wire::Term::Named(name, own) => Term::Named((*name).to_owned(), own.clone()),
        wire::Term::Impl(name, own) => Term::Impl((*name).to_owned(), own.clone()),
        wire::Term::Apply(witness, own) => Term::Apply(*witness, own.clone()),
        wire::Term::Const(number) => Term::Const(*number),
        wire::Term::Array(element, len) => Term::Array(*element, *len),
        wire::Term::Part(witness, index) => Term::Part(*witness, *index),
    })
}

fn definition(it: &wire::Definition) -> Result<Definition> {
    let variants = each(&it.variants, |it| types(it))?;
    if it.discriminants.len() != variants.len() {
        return Err(damaged(format!(
            "there are {} discriminants for {} variants",
            it.discriminants.len(),
            variants.len()
        )));
    }
    for (index, order) in it.orders.iter().enumerate() {
        let count = variants.get(index).map_or(0, Vec::len);
        let mut sorted = order.clone();
        sorted.sort();
        // An empty one stands for the fields' own order.
        if !order.is_empty() && !sorted.into_iter().eq(0..count) {
            return Err(damaged("an order doesn't have each field once"));
        }
    }
    let tag = it.tag.map(|it| {
        let tag = words::int(it);
        tag.ok_or_else(|| damaged(format!("the tag `{it}` isn't an integer")))
    });
    Ok(Definition {
        generics: generics(&it.generics)?,
        variants,
        repr: Repr {
            orders: it.orders.clone(),
            discriminants: it.discriminants.clone(),
            tag: tag.transpose()?,
            align: it.align,
            valid: it.valid,
            hides_niche: it.hides_niche,
        },
    })
}

fn implementation(it: &wire::Impl) -> Result<Impl> {
    let constants = it.constants.iter().map(|it| match it {
        wire::ImplConstant::Static(name) => ImplConstant::Static((*name).to_owned()),
        wire::ImplConstant::Forwarded(parameter, name, index) => {
            ImplConstant::Forwarded(*parameter, (*name).to_owned(), *index)
        }
        wire::ImplConstant::Parameter(parameter) => ImplConstant::Parameter(*parameter),
    });
    let methods = it.methods.iter();
    Ok(Impl {
        trait_name: it.trait_name.to_owned(),
        generics: generics(&it.generics)?,
        parts: it.parts.clone(),
        constants: constants.collect(),
        methods: methods.map(|it| (it.0.to_owned(), it.1.clone())).collect(),
    })
}

fn static_item(it: &wire::Static) -> Result<Static> {
    Ok(Static {
        terms: each(&it.terms, term)?,
        ty: ty(it.ty)?,
        initial: constant(&it.initial)?,
    })
}

fn thread_local(it: &wire::ThreadLocal) -> Result<ThreadLocal> {
    Ok(ThreadLocal {
        terms: each(&it.terms, term)?,
        ty: ty(it.ty)?,
    })
}

fn constant(it: &wire::Constant) -> Result<Constant> {
    Ok(match it {
        wire::Constant::Scalar(of, bits) => Constant::Scalar(bits.0, ty(of)?),
        wire::Constant::Construct(of, variant, fields) => {
            Constant::Aggregate(ty(of)?, *variant, each(fields, constant)?)
        }
        wire::Constant::Bytes(of, variant, hex) => {
            let bytes = bytes(hex).ok_or_else(|| damaged("the bytes aren't hexadecimal"))?;
            Constant::Bytes(ty(of)?, *variant, bytes)
        }
        wire::Constant::Function(name, own) => Constant::Function((*name).to_owned(), own.clone()),
        wire::Constant::Table(witness) => Constant::Table(*witness),
        wire::Constant::Static(name, offset) => Constant::Static((*name).to_owned(), *offset),
        wire::Constant::Repeat(of, count, it) => {
            Constant::Repeat(ty(of)?, *count, Box::new(constant(it)?))
        }
    })
}

fn bytes(hex: &str) -> Option<Vec<u8>> {
    let digits = hex.bytes().map(|it| {
        let digit = char::from(it).to_digit(16)?;
        u8::try_from(digit).ok()
    });
    let digits: Vec<u8> = digits.collect::<Option<_>>()?;
    let (pairs, rest) = digits.as_chunks::<2>();
    rest.is_empty()
        .then(|| pairs.iter().map(|[high, low]| high << 4 | low).collect())
}

fn function(it: &wire::Function) -> Result<Function> {
    let mut locals = types(&it.parameters)?;
    let own = types(&it.variables).and_then(|variables| {
        locals.extend(variables);
        if it.entry.is_some() {
            return refused("a coroutine");
        }
        Sites::default().body(&it.body)
    });
    Ok(Function {
        hint: hint(&it.hint)?,
        generics: generics(&it.generics)?,
        locals,
        parameters: it.parameters.len(),
        result: ty(it.result)?,
        body: match own {
            Ok(it) => Ok(it),
            Err(Fault::Refused(it)) => Err(it),
            Err(it) => return Err(it),
        },
    })
}

fn hint(words: &[&str]) -> Result<Hint> {
    let (words, is_cold) = match words {
        [rest @ .., "cold"] => (rest, true),
        _ => (words, false),
    };
    let inline = match words {
        [] => None,
        ["inline"] => Some(Inline::Hint),
        ["inline_always"] => Some(Inline::Always),
        ["inline_never"] => Some(Inline::Never),
        _ => {
            return Err(damaged(format!(
                "no rule for the hint `{}`",
                words.join(" ")
            )));
        }
    };
    Ok(Hint { inline, is_cold })
}

impl Sites {
    fn body(&mut self, all: &[wire::Statement]) -> Result<Vec<Statement>> {
        each(all, |it| self.statement(it))
    }

    fn statement(&mut self, it: &wire::Statement) -> Result<Statement> {
        Ok(match it {
            wire::Statement::Assign(local, it) => Statement::Assign(*local, self.rvalue(it)?),
            wire::Statement::Store(to, it) => Statement::Store(place(to)?, operand(it)?),
            wire::Statement::Call(local, of, all) => {
                Statement::Call(*local, self.callee(of)?, each(all, operand)?)
            }
            wire::Statement::WithStorage(local, of, it) => {
                Statement::Storage(*local, ty(of)?, self.body(it)?)
            }
            wire::Statement::Cond(it, on_true, on_false) => {
                Statement::Cond(operand(it)?, self.body(on_true)?, self.body(on_false)?)
            }
            wire::Statement::Switch(it, arms, otherwise) => {
                let arms = each(arms, |(keys, it)| {
                    Ok((keys.iter().map(|it| it.0).collect(), self.body(it)?))
                });
                Statement::Switch(operand(it)?, arms?, self.body(otherwise)?)
            }
            wire::Statement::Block(it) => Statement::Block(self.body(it)?),
            wire::Statement::Loop(it) => Statement::Loop(self.body(it)?),
            wire::Statement::Exit(levels) => Statement::Exit(*levels),
            wire::Statement::Return(it) => Statement::Return(operand(it)?),
            wire::Statement::Bulk(local, op, all) => {
                let Some(bulk) = words::bulk(op) else {
                    return refused(op);
                };
                Statement::Bulk(*local, bulk, each(all, operand)?)
            }
            wire::Statement::ReadConstant(local, witness, name, index) => Statement::ReadConstant(
                *local,
                generic(witness)?,
                (*name).to_owned(),
                *index,
                self.constant(),
            ),
            wire::Statement::WithWitness(it) => Statement::WithWitness(Box::new(Opened {
                id: self.open(),
                table: operand(&it.table)?,
                trait_name: it.trait_name.to_owned(),
                witness: it.witness,
                terms: each(&it.terms, term)?,
                variables: (it.first, types(&it.variables)?),
                body: self.body(&it.body)?,
            })),
            wire::Statement::Label(_) => return refused("a coroutine"),
            wire::Statement::Abort(_) => Statement::Abort,
            wire::Statement::Unreachable => Statement::Unreachable,
            wire::Statement::Vector(local, it) => Statement::Vector(*local, self.vector(it)?),
        })
    }

    fn vector(&mut self, it: &wire::Vector) -> Result<Vector> {
        Ok(match it {
            wire::Vector::EachLane(it) => Vector::EachLane(self.rvalue(it)?),
            wire::Vector::AllOnesIf(it) => Vector::AllOnesIf(self.rvalue(it)?),
            wire::Vector::FromArray(it) => Vector::FromArray(operand(it)?),
            wire::Vector::ToArray(it) => Vector::ToArray(operand(it)?),
            wire::Vector::ToBitmask(it) => Vector::ToBitmask(operand(it)?),
            wire::Vector::Select(kind, mask, left, right) => {
                let kind = match *kind {
                    "top_bits" => Mask::TopBits,
                    "set_bits" => Mask::SetBits,
                    _ => return refused(format!("vector select {kind}")),
                };
                Vector::Select(kind, operand(mask)?, operand(left)?, operand(right)?)
            }
            wire::Vector::Fold(op, start, it) => match words::binary(op) {
                Some(op) => Vector::Fold(op, operand(start)?, operand(it)?),
                None => return refused(format!("vector fold {op}")),
            },
            wire::Vector::Shuffle(left, right, lanes) => {
                Vector::Shuffle(operand(left)?, operand(right)?, lanes.clone())
            }
            wire::Vector::Swizzle(table, indices) => {
                Vector::Swizzle(operand(table)?, operand(indices)?)
            }
            wire::Vector::Sha256Rounds(state, words) => {
                Vector::Sha256Rounds(operand(state)?, operand(words)?)
            }
            wire::Vector::Sha256Schedule(words) => Vector::Sha256Schedule(operand(words)?),
            wire::Vector::Other(name) => return refused(format!("vector {name}")),
        })
    }

    fn callee(&mut self, it: &wire::Callee) -> Result<Callee> {
        Ok(match it {
            wire::Callee::Function(name, own) => {
                Callee::Function((*name).to_owned(), each(own, generic)?, self.call())
            }
            wire::Callee::Method(witness, name, index, own) => Callee::Method(
                generic(witness)?,
                (*name).to_owned(),
                *index,
                each(own, generic)?,
                self.call(),
            ),
            wire::Callee::Indirect(it) => Callee::Indirect(operand(it)?, self.call()),
            wire::Callee::IndirectC(_) => return refused("indirect_c"),
        })
    }

    fn rvalue(&mut self, it: &wire::Rvalue) -> Result<Rvalue> {
        Ok(match it {
            wire::Rvalue::Operand(it) => Rvalue::Operand(operand(it)?),
            wire::Rvalue::Unary(op, of, it) => match words::unary(op) {
                Some(op) => Rvalue::Unary(op, ty(of)?, operand(it)?),
                None => return refused(op),
            },
            wire::Rvalue::Binary(op, of, left, right) => match words::binary(op) {
                Some(op) => Rvalue::Binary(op, ty(of)?, operand(left)?, operand(right)?),
                None => return refused(op),
            },
            wire::Rvalue::Cast(kind, from, to, it) => match words::cast(kind) {
                Some(kind) => Rvalue::Cast(kind, ty(from)?, ty(to)?, operand(it)?),
                None => return refused(kind),
            },
            wire::Rvalue::Construct(of, variant, fields) => {
                Rvalue::Construct(ty(of)?, *variant, each(fields, operand)?)
            }
            wire::Rvalue::Extract(it, variant, index) => {
                Rvalue::Extract(operand(it)?, *variant, *index)
            }
            wire::Rvalue::VariantOf(it) => Rvalue::VariantOf(operand(it)?),
            wire::Rvalue::Load(it) => Rvalue::Load(place(it)?),
            wire::Rvalue::AddressOf(it) => Rvalue::AddressOf(place(it)?),
            wire::Rvalue::VariantAt(it) => Rvalue::VariantAt(place(it)?),
            wire::Rvalue::SizeOf(it) => Rvalue::SizeOf(ty(it)?),
            wire::Rvalue::AlignOf(it) => Rvalue::AlignOf(ty(it)?),
            wire::Rvalue::FunctionPointer(it) => Rvalue::FunctionPointer(self.callee(it)?),
            wire::Rvalue::StaticPointer(name) => Rvalue::StaticPointer((*name).to_owned()),
            wire::Rvalue::ThreadLocalPointer(name) => {
                Rvalue::ThreadLocalPointer((*name).to_owned())
            }
            wire::Rvalue::CFunctionPointer(_) => return refused("c_function_pointer"),
            wire::Rvalue::TablePointer(witness) => Rvalue::TablePointer(*witness),
            wire::Rvalue::ConstValue(term) => Rvalue::ConstValue(*term),
            wire::Rvalue::SizeFrom(it) => Rvalue::SizeFrom(generic(it)?),
            wire::Rvalue::AlignFrom(it) => Rvalue::AlignFrom(generic(it)?),
            wire::Rvalue::IsSame(left, right) => Rvalue::IsSame(generic(left)?, generic(right)?),
            wire::Rvalue::MulAdd("strict" | "any_nan", of, a, b, c) => {
                Rvalue::MulAdd(ty(of)?, [operand(a)?, operand(b)?, operand(c)?])
            }
            wire::Rvalue::MulAdd(mode, ..) => return refused(format!("mul_add.{mode}")),
            wire::Rvalue::ChooseBits(format, it) => match ty(format)? {
                Ty::Float(format) => Rvalue::ChooseBits(format, operand(it)?),
                _ => return Err(damaged(format!("`{format}` isn't a float"))),
            },
            wire::Rvalue::Intrinsic(name, of, all) => {
                let parts: Vec<&str> = name.split('.').collect();
                match words::intrinsic(&parts) {
                    Some(it) => Rvalue::Intrinsic(it, types(of)?, each(all, operand)?),
                    None => return refused(format!("intrinsic {name}")),
                }
            }
        })
    }
}
fn operand(it: &wire::Operand) -> Result<Operand> {
    Ok(match it {
        wire::Operand::Copy(local) => Operand::Copy(*local),
        wire::Operand::Constant(of, bits) => Operand::Constant(bits.0, ty(of)?),
    })
}

fn place(it: &wire::Place) -> Result<Place> {
    let projections = each(&it.projections, |it| {
        Ok(match it {
            wire::Projection::Field(variant, index) => Projection::Field(*variant, *index),
            wire::Projection::Element(index) => Projection::Element(operand(index)?),
            wire::Projection::Further(count) => Projection::Further(operand(count)?),
            wire::Projection::Unaligned => Projection::Unaligned,
        })
    });
    Ok(Place {
        pointer: operand(&it.pointer)?,
        ty: ty(it.ty)?,
        projections: projections?,
    })
}

fn generic(it: &wire::Generic) -> Result<Generic> {
    Ok(match it {
        wire::Generic::Known(index) => Generic::Known(*index),
        wire::Generic::Table(pointer, None) => Generic::Table(operand(pointer)?),
        wire::Generic::Table(pointer, Some(index)) => Generic::TablePart(operand(pointer)?, *index),
    })
}
