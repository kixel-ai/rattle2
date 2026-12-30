//! The case of a seed.

use crate::model::{
    Api, Arg, Call, Callee, Case, Class, Field, Function, Gives, Items, Misuse, NUMBERS, Named, Op,
    Param, Refused, Shape, State, Ty, Value, Wrap,
};
use crate::rng::Rng;
use crate::source::TEXTS;

/// Names that Rust allows and some other language has a meaning for, or its generated code a use.
const NAMES: [&str; 32] = [
    "a", "b", "len", "value", "class", "default", "func", "new", "delete", "obj", "val", "items",
    "tag", "error", "ok", "some", "data", "is", "int", "end", "init", "name", "status", "out",
    "args", "it", "this", "from", "package", "result", "kind", "copy",
];

/// How much a seed makes.
#[derive(Clone, Copy)]
pub struct Size {
    pub functions: usize,
    /// How many calls there are beside one of each function.
    pub calls: usize,
}

struct Maker {
    rng: Rng,
    api: Api,
}

/// Every seed gives the same case for good, as long as this is the same.
pub fn case(seed: u64, size: Size) -> Case {
    let mut it = Maker {
        rng: Rng::new(seed),
        api: Api::default(),
    };
    it.api.has_wide_sizes = it.rng.one_in(2);
    it.types();
    let script = it.script(size);
    Case {
        api: it.api,
        script,
    }
}

impl Maker {
    /// Different ones, in an order that depends on the seed.
    fn names(&mut self, count: usize) -> Vec<String> {
        let mut all = NAMES.to_vec();
        (0..count)
            .map(|_| all.swap_remove(self.rng.below(all.len())).to_string())
            .collect()
    }

    fn number(&mut self) -> Ty {
        // Bytes are lists of their own kind everywhere.
        if self.rng.one_in(5) {
            Ty::Number("u8")
        } else {
            Ty::Number(self.rng.pick(&NUMBERS))
        }
    }

    /// One that crosses as a copy.
    fn plain(&mut self, depth: usize) -> Ty {
        let named: Vec<usize> = (0..self.api.types.len())
            .filter(|&it| self.api.types[it].is_copy)
            .collect();
        match self.rng.below(12) {
            0 => Ty::Bool,
            1 => Ty::Float(self.rng.pick(&["f32", "f64"])),
            2..=4 if !named.is_empty() => Ty::Named(self.rng.pick(&named)),
            5 | 6 if depth > 0 => {
                let it = self.plain(0);
                Ty::Option(Box::new(it))
            }
            7 if depth > 0 => {
                let count = self.rng.within(2, 3);
                Ty::Tuple((0..count).map(|_| self.plain(0)).collect())
            }
            _ => self.number(),
        }
    }

    /// One that has memory of its own.
    fn owned(&mut self) -> Ty {
        let named: Vec<usize> = (0..self.api.types.len())
            .filter(|&it| !self.api.types[it].is_copy)
            .collect();
        match self.rng.below(8) {
            0 | 1 => Ty::String,
            2 | 3 if !named.is_empty() => Ty::Named(self.rng.pick(&named)),
            4 => Ty::Option(Box::new(Ty::String)),
            5 => Ty::Vec(Box::new(Ty::String)),
            6 => {
                let it = self.plain(0);
                self.vec(it)
            }
            _ => {
                let it = self.number();
                self.vec(it)
            }
        }
    }

    /// Whether it takes no memory, as an enum of one name.
    fn has_no_size(&self, ty: &Ty) -> bool {
        match ty {
            Ty::Named(i) => match &self.api.types[*i].shape {
                Shape::Struct(all) => all.iter().all(|it| self.has_no_size(&it.ty)),
                Shape::Enum(all) => {
                    all.len() == 1 && all[0].1.iter().all(|it| self.has_no_size(&it.ty))
                }
            },
            Ty::Tuple(all) => all.iter().all(|it| self.has_no_size(it)),
            Ty::Unit => true,
            _ => false,
        }
    }

    /// `snek ffi` has no list of numbers of 128 bits, nor of what has no size.
    fn vec(&self, of: Ty) -> Ty {
        Ty::Vec(Box::new(match of {
            it if self.has_no_size(&it) => Ty::Bool,
            Ty::Number("u128") => Ty::Number("u64"),
            Ty::Number("i128") => Ty::Number("i64"),
            it => it,
        }))
    }

    fn fields(&mut self, count: usize, is_plain: bool) -> Vec<Field> {
        let names = self.names(count);
        let all = names.into_iter().enumerate().map(|(n, name)| {
            // An owned type has at least one part with memory.
            let ty = if !is_plain && (n == 0 || self.rng.one_in(2)) {
                self.owned()
            } else {
                self.plain(1)
            };
            Field { name, ty }
        });
        all.collect()
    }

    fn variants(&mut self, is_plain: bool) -> Shape {
        let count = self.rng.within(2, 4);
        let all = (0..count).map(|n| {
            let name = ["None", "Line", "Text", "Other"][n].to_string();
            if n == 0 {
                return (name, Vec::new());
            }
            let count = self.rng.within(1, 3);
            let mut fields = self.fields(count, is_plain);
            if self.rng.one_in(2) {
                fields.iter_mut().for_each(|it| it.name.clear());
            }
            (name, fields)
        });
        Shape::Enum(all.collect())
    }

    fn types(&mut self) {
        for n in 0..self.rng.within(1, 2) {
            let count = self.rng.within(1, 5);
            let all = (0..count)
                .map(|it| (format!("K{it}"), Vec::new()))
                .collect();
            self.define(format!("Bare{n}"), Shape::Enum(all), true);
        }
        for n in 0..self.rng.within(2, 3) {
            let count = self.rng.within(1, 5);
            let shape = Shape::Struct(self.fields(count, true));
            self.define(format!("Plain{n}"), shape, true);
        }
        for n in 0..self.rng.within(1, 2) {
            let shape = self.variants(true);
            self.define(format!("Data{n}"), shape, true);
        }
        for n in 0..self.rng.within(1, 2) {
            let count = self.rng.within(1, 4);
            let shape = Shape::Struct(self.fields(count, false));
            self.define(format!("Owned{n}"), shape, false);
        }
        let shape = self.variants(false);
        self.define("Either".into(), shape, false);
        self.api.handles.push(Items::Number("u8"));
        let other = self.rng.pick(&[
            Items::Text,
            Items::Number("u16"),
            Items::Number("u32"),
            Items::Number("u64"),
            Items::Number("u8"),
        ]);
        self.api.handles.push(other);
    }

    fn define(&mut self, name: String, shape: Shape, is_copy: bool) {
        let named = Named {
            name,
            shape,
            is_copy,
            derives: Vec::new(),
        };
        let mut can = true;
        // A float has no `Eq`, and neither has what was made without one.
        for it in named.fields() {
            let api = &self.api;
            api.visit(&it.ty, &mut |it| match it {
                Ty::Float(_) => can = false,
                Ty::Named(i) if !api.types[*i].derives.contains(&"Hash") => can = false,
                _ => {}
            });
        }
        let derives: &[&'static str] = match self.rng.below(3) {
            0 if can => &["PartialEq", "Eq"],
            1 if can => &["PartialEq", "Eq", "Hash"],
            _ => &[],
        };
        self.api.types.push(Named {
            derives: derives.to_vec(),
            ..named
        });
    }

    /// One that a reference can lead to. `snek ffi` wants a `&[T]` for a `&Vec<T>`, and a number by value. The package of a crate has no
    /// type without a size that is only behind a reference.
    fn lent(&mut self, is_mut: bool) -> Ty {
        let count = self.api.types.len();
        let named = self.rng.below(count);
        match self.rng.below(4) {
            0 if is_mut => Ty::String,
            1 if is_mut => {
                let it = self.number();
                self.vec(it)
            }
            _ if self.has_no_size(&Ty::Named(named)) => Ty::Object(Class::Handle(0)),
            _ => Ty::Named(named),
        }
    }

    fn param(&mut self) -> Param {
        let class = Class::Handle(self.rng.below(2));
        match self.rng.below(24) {
            0..=5 => Param::Own(self.plain(1)),
            6..=8 => Param::Own(self.owned()),
            9 => Param::Own(Ty::Object(class)),
            10 => Param::Own(Ty::Option(Box::new(Ty::Object(class)))),
            11 => Param::Ref(Ty::Object(class)),
            12 => Param::Mut(Ty::Object(class)),
            13 | 20 => Param::Ref(self.lent(false)),
            14 => Param::Str,
            15 => Param::OptionStr,
            16 => Param::Slice(self.number()),
            17 | 18 => Param::Slice(Ty::Number("u8")),
            19 => Param::OptionSlice(Ty::Number("u8")),
            21 | 22 => Param::Mut(self.lent(true)),
            _ => Param::Bytes,
        }
    }

    fn function(&mut self) -> Function {
        let count = self.rng.within(0, 6);
        let names = self.names(count);
        let params: Vec<(String, Param)> =
            names.into_iter().map(|name| (name, self.param())).collect();
        // One that is moved in and out again.
        let is_moved = |it: &Param| match it {
            // A script has to know whether it gets a handle.
            Param::Own(Ty::Option(it)) => !matches!(**it, Ty::Object(_)),
            it => matches!(it, Param::Own(_)),
        };
        let moved: Vec<usize> = (0..count).filter(|&it| is_moved(&params[it].1)).collect();
        let echo = (!moved.is_empty() && self.rng.one_in(2)).then(|| self.rng.pick(&moved));
        let ok = match echo.map(|it| &params[it].1) {
            Some(Param::Own(it)) => it.clone(),
            _ => match self.rng.below(9) {
                0 => Ty::Unit,
                1..=3 => self.owned(),
                4 => Ty::Object(Class::Handle(self.rng.below(2))),
                _ => self.plain(1),
            },
        };
        let holds = |it: &Ty| matches!(it, Ty::Object(_));
        let is_optional = matches!(&ok, Ty::Option(_));
        let wrap = match self.rng.below(6) {
            _ if holds(&ok) => Wrap::Whole,
            0 if !is_optional && ok != Ty::Unit => Wrap::Option,
            1 | 2 => Wrap::Result,
            3 if ok != Ty::Unit => Wrap::Pair,
            _ => Wrap::Whole,
        };
        let err = match self.rng.below(4) {
            _ if wrap != Wrap::Result => Ty::Unit,
            0 => self.owned(),
            1 => Ty::Unit,
            _ => self.plain(0),
        };
        Function {
            params,
            wrap,
            ok,
            err,
            echo,
        }
    }

    // ---- Values

    fn number_value(&mut self, of: &str) -> Value {
        let (bits, is_signed) = self.api.used_bits(of);
        let it = self.rng.edge(bits);
        Value::Number(match is_signed {
            false => it.to_string(),
            true => (it.cast_signed() << (128 - bits) >> (128 - bits)).to_string(),
        })
    }

    fn value(&mut self, ty: &Ty) -> Value {
        match ty {
            Ty::Unit | Ty::Object(_) => Value::Unit,
            Ty::Bool => Value::Bool(self.rng.one_in(2)),
            Ty::Number(it) => self.number_value(it),
            Ty::Float("f32") => {
                let all = [
                    0.0f32,
                    -0.0,
                    1.5,
                    f32::MIN_POSITIVE / 2.0,
                    f32::MAX,
                    f32::NEG_INFINITY,
                    0.1,
                ];
                Value::Number(self.rng.pick(&all).to_bits().to_string())
            }
            Ty::Float(_) => {
                let all = [
                    0.0f64,
                    -0.0,
                    1.5,
                    f64::MIN_POSITIVE / 2.0,
                    f64::MAX,
                    f64::INFINITY,
                    0.1,
                ];
                Value::Number(self.rng.pick(&all).to_bits().to_string())
            }
            Ty::String => Value::Text(self.rng.pick(&TEXTS).into()),
            Ty::Option(it) => match self.rng.one_in(3) {
                true => Value::None,
                false => Value::Some(Box::new(self.value(it))),
            },
            Ty::Tuple(all) => Value::All(all.iter().map(|it| self.value(it)).collect()),
            Ty::Vec(it) => self.list(it),
            Ty::Named(i) => {
                let shape = self.api.types[*i].shape.clone();
                match shape {
                    Shape::Struct(all) => {
                        Value::All(all.iter().map(|it| self.value(&it.ty)).collect())
                    }
                    Shape::Enum(all) => {
                        let n = self.rng.below(all.len());
                        Value::Variant(n, all[n].1.iter().map(|it| self.value(&it.ty)).collect())
                    }
                }
            }
        }
    }

    fn list(&mut self, item: &Ty) -> Value {
        let count = self.rng.pick(&[0, 1, 2, 3, 5, 17]);
        Value::All((0..count).map(|_| self.value(item)).collect())
    }

    /// `None` if no object is there for it.
    fn arg(&mut self, state: &State, param: &Param) -> Option<Arg> {
        if let Some(class) = param.class() {
            if matches!(param, Param::Own(Ty::Option(_))) && self.rng.one_in(3) {
                return Some(Arg::Value(Value::None));
            }
            let all = if matches!(param, Param::Ref(_)) {
                state.alive(class)
            } else {
                state.free(class)
            };
            return (!all.is_empty()).then(|| Arg::Object(self.rng.pick(&all)));
        }
        let is_none = self.rng.one_in(3);
        Some(Arg::Value(match param {
            Param::OptionStr | Param::OptionSlice(_) if is_none => Value::None,
            Param::Str | Param::OptionStr => self.value(&Ty::String),
            Param::Slice(it) | Param::OptionSlice(it) => self.list(it),
            Param::Bytes => self.list(&Ty::Number("u8")),
            Param::Own(it) | Param::Ref(it) | Param::Mut(it) => self.value(it),
        }))
    }

    fn args(&mut self, state: &State, callee: Callee) -> Option<Vec<Arg>> {
        let params = self.api.signature(callee).params;
        params.iter().map(|(_, it)| self.arg(state, it)).collect()
    }

    // ---- Calls

    /// The methods of a type, which every handle has as far as its list allows.
    fn methods(&self, class: Class) -> Vec<Callee> {
        let mut all = vec![];
        match class {
            Class::Handle(i) => {
                all.extend([
                    Callee::Len(i),
                    Callee::Push(i),
                    Callee::Items(i),
                    Callee::Find(i),
                    Callee::Fork(i),
                ]);
                all.extend([Callee::Append(i), Callee::Finish(i)]);
                if matches!(self.api.handles[i], Items::Number(_)) {
                    all.push(Callee::Reader(i));
                }
            }
            Class::Reader(i) => all.extend([Callee::Next(i), Callee::Rest(i), Callee::Sum(i)]),
            Class::Cell => all.push(Callee::CellAdd),
        }
        all
    }

    fn any(&mut self) -> Callee {
        let handle = self.rng.below(2);
        let class = match self.rng.below(8) {
            0 => return Callee::New(handle),
            1 => return Callee::CellNew,
            2 => Class::Cell,
            3 | 4 if matches!(self.api.handles[handle], Items::Number(_)) => Class::Reader(handle),
            _ => Class::Handle(handle),
        };
        let all = self.methods(class);
        self.rng.pick(&all)
    }

    /// A call that is wrong for this reason, of a function that takes nothing else that is no plain value.
    fn refused(
        &mut self,
        state: &State,
        misuse: Misuse,
        callee: Callee,
        at: usize,
        object: Option<usize>,
    ) -> Option<Refused> {
        let params = self.api.signature(callee).params;
        let mut args = Vec::new();
        for (n, (_, param)) in params.iter().enumerate() {
            args.push(match object {
                Some(it) if n == at => Arg::Object(it),
                _ if n == at && misuse != Misuse::Out => Arg::Value(Value::Unit),
                _ => match self.arg(state, param)? {
                    Arg::Object(_) => return None,
                    it => it,
                },
            });
        }
        Some(Refused {
            misuse,
            call: Call { callee, args },
            at,
        })
    }

    /// What a program may try with an object that a call just took.
    fn after(&mut self, state: &State, misuse: Misuse, id: usize, class: Class) -> Vec<Refused> {
        let mut all = self.methods(class);
        all.retain(|it| !matches!(it, Callee::Append(_)));
        let count = self.rng.below(3);
        (0..count)
            .filter_map(|_| {
                let callee = self.rng.pick(&all);
                self.refused(state, misuse, callee, 0, Some(id))
            })
            .collect()
    }

    fn wrong(&mut self, state: &State) -> Option<Refused> {
        match self.rng.below(6) {
            0 | 1 => {
                let all = state.borrowed();
                let (id, class) = *all.get(self.rng.below(all.len().max(1)))?;
                let Class::Handle(i) = class else { return None };
                let callee = self.rng.pick(&[Callee::Push(i), Callee::Finish(i)]);
                self.refused(state, Misuse::Borrowed, callee, 0, Some(id))
            }
            2 | 3 => {
                let all = state.stale();
                let (id, class) = *all.get(self.rng.below(all.len().max(1)))?;
                let Class::Handle(i) = class else { return None };
                self.refused(state, Misuse::Outlived, Callee::New(i), 0, Some(id))
            }
            4 => {
                let i = self.rng.below(2);
                let callee = self.rng.pick(&[
                    Callee::Len(i),
                    Callee::Push(i),
                    Callee::Finish(i),
                    Callee::CellAdd,
                ]);
                self.refused(state, Misuse::Null, callee, 0, None)
            }
            _ => {
                let mut tags = Vec::new();
                for (i, it) in self.api.functions.iter().enumerate() {
                    for (at, (_, param)) in it.params.iter().enumerate() {
                        if matches!(param, Param::Own(Ty::Named(own)) if self.api.types[*own].is_bare())
                        {
                            tags.push((Callee::Free(i), at));
                        }
                    }
                }
                if tags.is_empty() || self.rng.one_in(2) {
                    let callee = Callee::New(self.rng.below(2));
                    return self.refused(state, Misuse::Out, callee, 0, None);
                }
                let (callee, at) = self.rng.pick(&tags);
                self.refused(state, Misuse::Tag, callee, at, None)
            }
        }
    }

    fn script(&mut self, size: Size) -> Vec<Op> {
        let (mut state, mut script) = (State::default(), Vec::new());
        // There is something for each function to take.
        let mut wanted: Vec<Callee> = [
            Callee::New(0),
            Callee::New(0),
            Callee::New(1),
            Callee::New(1),
            Callee::CellNew,
        ]
        .into();
        for i in 0..size.functions {
            let it = self.function();
            self.api.functions.push(it);
            wanted.push(Callee::Free(i));
        }
        let mut left = size.calls;
        wanted.reverse();
        let mut tries = 0;
        while (!wanted.is_empty() || left > 0) && tries < 40 * (size.functions + size.calls) {
            tries += 1;
            let is_new = wanted
                .last()
                .is_some_and(|it| matches!(it, Callee::New(_) | Callee::CellNew));
            let op = match self.rng.below(12) {
                _ if is_new => self.call(&state, wanted.last().copied(), script.len()),
                0 | 1 if left > 0 => self.wrong(&state).map(Op::Refused),
                2 if left > 0 => self.end(&state),
                3..=8 if left > 0 => self.call(&state, None, script.len()),
                _ if wanted.is_empty() => continue,
                _ => self.call(&state, wanted.last().copied(), script.len()),
            };
            let Some(op) = op else {
                // Another handle may be what it lacks.
                let new = Callee::New(self.rng.below(2));
                if let Some(it) = self
                    .call(&state, Some(new), script.len())
                    .filter(|it| state.apply(&self.api, it).is_some())
                {
                    script.push(it);
                }
                continue;
            };
            // It may take one handle twice.
            let mut next = state.clone();
            if next.apply(&self.api, &op).is_none() {
                continue;
            }
            state = next;
            match &op {
                Op::Call { call, .. } if Some(&call.callee) == wanted.last() => drop(wanted.pop()),
                _ => left = left.saturating_sub(1),
            }
            script.push(op);
        }
        script
    }

    fn call(&mut self, state: &State, callee: Option<Callee>, id: usize) -> Option<Op> {
        let callee = match callee {
            Some(it) => it,
            None => self.any(),
        };
        let args = self.args(state, callee)?;
        let signature = self.api.signature(callee);
        let mut then = Vec::new();
        for ((_, param), arg) in signature.params.iter().zip(&args) {
            if let (Param::Own(ty), Arg::Object(it), Some(class)) = (param, arg, param.class())
                && matches!(ty, Ty::Object(_))
            {
                then.extend(self.after(state, Misuse::Moved, *it, class));
            }
        }
        debug_assert!(
            !matches!(signature.ok, Gives::Value(Ty::Object(Class::Reader(_))))
                || matches!(callee, Callee::Reader(_))
        );
        Some(Op::Call {
            id,
            call: Call { callee, args },
            then,
        })
    }

    fn end(&mut self, state: &State) -> Option<Op> {
        let all: Vec<(usize, Class)> = [
            Class::Handle(0),
            Class::Handle(1),
            Class::Reader(0),
            Class::Reader(1),
            Class::Cell,
        ]
        .into_iter()
        .flat_map(|class| state.free(class).into_iter().map(move |it| (it, class)))
        .collect();
        let (id, class) = *all.get(self.rng.below(all.len().max(1)))?;
        let then = self.after(state, Misuse::Freed, id, class);
        Some(Op::Drop { id, then })
    }
}
