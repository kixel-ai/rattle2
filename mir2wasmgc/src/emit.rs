//! Translates a program's functions and statics, from its exports on, with every generic argument filled in.
//!
//! A function has a copy for each thing that its callers want its pointers to lead to, where its types don't say that, and for
//! each way to be a pointer. It is found in two walks: the first finds what all pointers lead to, and the second
//! writes the code.

use crate::body::{Body, Value};
use crate::ir::{self, Expr, Function, Statement, Val, reference};
use crate::memory::{self, Code, Lead, Place, Rep};
use crate::ops;
use crate::shape::{At, Class, Form, Info, Leaf, Shape, ShapeId, Shapes, Unit};
use rattle_ir::layout::{Layout, Width};
use rattle_ir::marks;
use rattle_ir::syntax::{self, Callee, Constant, Generic, Int, Term};
use rattle_ir::types::{Environment, HEAP, Held, Id, Result, Type, Types, lookup};
use rattle_typed::facts::{Facts, Sum};
use rattle_typed::flow::{self, Flow};
use rattle_typed::vars::{Origin, Part, Target, Var, Vars};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use wasm_encoder::{Instruction as I, ValType};

/// Whether Rattle's own heap keeps a freed block of this size. It is only a hint, whose contract allows any answer.
const HAS_KEPT: &str = "heap::alloc::kept::has";
/// A number of bytes from the start that are UTF-8, which it finds with vectors. Its contract asks for no more than that, so
/// 0 is always right, and its caller then goes on without vectors.
const SKIP_VALID: &str = "core::str::utf8::automaton::skip_valid";

/// The longest array there is, so that each index that Rattle proved to be in one fits in 31 bits.
pub const LONGEST: i64 = 0x7fff_ffff;

/// The most elements that an engine takes in one constant.
pub const MOST_IN_ONE: usize = 10_000;

/// A function with its generic arguments.
pub type Instance = (String, Vec<Id>);
/// The types of a function's parameters and of its result, and all pointers in those.
pub type Scheme = (Vec<Id>, Id, Vec<Var>);

/// The first pointers of these, as many as a type has, and the rest.
pub fn first_of(vars: &[Var], count: usize) -> Result<(&[Var], &[Var])> {
    vars.split_at_checked(count).ok_or_else(|| {
        let given = vars.len();
        format!("a type has {count} pointers, and only {given} are left of its value's")
    })
}

/// The pointers of a field, by where they start and how many there are.
pub fn part_of(vars: &[Var], start: usize, count: usize) -> Result<&[Var]> {
    Ok(first_of(first_of(vars, start)?.1, count)?.0)
}

/// The number of each statement of a function, as [`marks::numbers`] counts them.
pub type Numbers = HashMap<*const syntax::Statement, usize>;

/// A field, by the struct, the variant and the number there.
pub type Field = (ShapeId, usize, usize);

struct Item {
    number: usize,
    instance: Instance,
    vars: Vec<Var>,
}

/// A constant of the module.
pub struct Global {
    pub ty: ValType,
    pub value: Expr,
}

pub struct Emitter<'t, 'p> {
    pub types: &'t mut Types<'p>,
    pub shapes: Shapes,
    pub vars: Vars<Unit>,
    pub gc: memory::Types,
    /// The fields whose addresses the program takes, by the struct, the variant and the number there.
    pub taken: HashSet<Field>,
    /// Each of them in the order in which they came, and what took it first.
    takers: Vec<(Field, Option<Rc<Origin>>)>,
    /// Whether the slices that a host gives are in linear memory.
    pub is_hybrid: bool,
    /// A JavaScript caller can write the whole linear memory.
    pub host_memory: bool,
    /// Whether to leave out what `drops` finds.
    pub is_optimized: bool,
    /// Which destructors that is.
    pub frees: HashMap<Instance, bool>,
    schemes: HashMap<Instance, (Scheme, bool)>,
    /// The functions whose schemes aren't known yet, from the first call on.
    open: Vec<Instance>,
    /// The first of those that the function at hand gets back to.
    back_to: usize,
    memory: HashMap<Id, Option<Var>>,
    flows: HashMap<String, (Rc<Flow>, Rc<Numbers>)>,
    known: HashMap<(Instance, String), usize>,
    queue: VecDeque<Item>,
    /// The pointer to each static that a program can change, of which there has to be just one.
    statics: HashMap<String, Var>,
    /// The code of the pointers to statics, by what they lead to.
    placed: HashMap<String, Vec<Expr>>,
    pub globals: Vec<Global>,
    /// What linear memory has from the start.
    pub data: Vec<u8>,
    pub functions: Vec<Function>,
    pub helpers: HashMap<String, usize>,
    /// The structs that some pointer has an array of its own to, and those of which the program compares two pointers. One of the
    /// former would have more than one such array, so it can't be the latter.
    pub alone: HashSet<ShapeId>,
    pub compared: HashSet<ShapeId>,
    /// Whether this is in a constant, which can't call anything.
    pub is_constant: bool,
    /// Whether this is the second walk, which writes the code.
    pub is_final: bool,
}

impl<'t, 'p> Emitter<'t, 'p> {
    pub fn new(types: &'t mut Types<'p>, is_hybrid: bool, is_optimized: bool) -> Self {
        Emitter {
            types,
            shapes: Shapes::default(),
            vars: Vars::default(),
            gc: memory::Types::default(),
            taken: HashSet::new(),
            takers: Vec::new(),
            is_hybrid,
            host_memory: false,
            is_optimized,
            frees: HashMap::new(),
            schemes: HashMap::new(),
            open: Vec::new(),
            back_to: usize::MAX,
            memory: HashMap::new(),
            flows: HashMap::new(),
            known: HashMap::new(),
            queue: VecDeque::new(),
            statics: HashMap::new(),
            placed: HashMap::new(),
            globals: Vec::new(),
            data: Vec::new(),
            functions: Vec::new(),
            helpers: HashMap::new(),
            alone: HashSet::new(),
            compared: HashSet::new(),
            is_constant: false,
            is_final: false,
        }
    }

    // ---- Types

    pub fn form(&mut self, ty: Id) -> Result<Rc<Form>> {
        self.shapes.form(self.types, ty)
    }

    pub fn layout(&mut self, ty: Id) -> Result<Rc<Layout>> {
        self.types.layout(ty, Width::Bits64)
    }

    /// The shape of a type that has a size.
    pub fn info(&mut self, ty: Id) -> Result<Option<(ShapeId, Rc<Info>)>> {
        let shape = self.form(ty)?.shape;
        Ok(shape.map(|it| (it, self.shapes.info(it).clone())))
    }

    /// The parts of a value.
    pub fn reps_of(&mut self, ty: Id, vars: &[Var]) -> Result<Vec<Rep>> {
        match self.form(ty)?.shape {
            Some(shape) => self.reps(shape, vars),
            None => Ok(Vec::new()),
        }
    }

    pub fn locals_of(&mut self, ty: Id, vars: &[Var]) -> Result<Vec<ValType>> {
        let reps = self.reps_of(ty, vars)?;
        Ok(reps.iter().flat_map(Rep::types).collect())
    }

    // ---- What pointers lead to

    fn pointer(&mut self, is_static: bool) -> Result<Var> {
        let (var, there, heap) = match is_static {
            true => (
                self.vars.fresh_static(),
                self.vars.fresh_static(),
                self.vars.fresh_static(),
            ),
            false => (self.vars.fresh(), self.vars.fresh(), self.vars.fresh()),
        };
        let unit = Unit::Reference;
        let vars = vec![there, heap];
        self.vars.leads_to(var, Target { unit, vars })?;
        Ok(var)
    }

    pub fn fresh(&mut self) -> Result<Var> {
        self.pointer(false)
    }

    fn inside(&self, var: Var, at: usize) -> Result<Var> {
        let own = self.vars.target(var).and_then(|it| it.vars.get(at));
        own.copied().ok_or("a pointer isn't one".into())
    }

    /// Says that a pointer leads to one of a type or more, whose pointers lead to these.
    pub fn leads_to(&mut self, var: Var, ty: Id, vars: &[Var]) -> Result<()> {
        let Some(shape) = self.form(ty)?.shape else {
            return Ok(());
        };
        let (count, element) = self.shapes.element(shape);
        let size = self.layout(ty)?.size;
        if matches!(self.shapes.info(shape).shape, Shape::Array(..)) {
            self.vars.count(var);
        }
        let unit = Unit::Cell {
            shape: element,
            bytes: size / count,
            name: self.shapes.info(element).name.as_str().into(),
        };
        let there = self.inside(var, 0)?;
        let vars = vars.to_vec();
        self.vars.leads_to(there, Target { unit, vars })
    }

    /// Whether anything says yet on which heap a pointer's memory is.
    pub fn has_heap(&self, var: Var) -> bool {
        let own = self.inside(var, 1);
        own.is_ok_and(|it| self.vars.target(it).is_some())
    }

    pub fn is_on(&mut self, var: Var, heap: Unit) -> Result<()> {
        let own = self.inside(var, 1)?;
        let vars = Vec::new();
        self.vars.leads_to(own, Target { unit: heap, vars })
    }

    /// Says that `to` is a copy of `from`. The copy can be just an object where the other one is an array and an index.
    pub fn derive(&mut self, to: Var, from: Var) -> Result<()> {
        for at in 0..2 {
            let (a, b) = (self.inside(to, at)?, self.inside(from, at)?);
            self.vars.unify(a, b)?;
        }
        self.vars.derive(to, from);
        Ok(())
    }

    /// Says that two pointers lead to the same type, but maybe on two heaps.
    pub fn same_cells(&mut self, a: Var, b: Var) -> Result<()> {
        let (a, b) = (self.inside(a, 0)?, self.inside(b, 0)?);
        self.vars.unify(a, b)
    }

    /// Says that two pointers lead into the same memory.
    pub fn same_memory(&mut self, a: Var, b: Var) -> Result<()> {
        self.same_cells(a, b)?;
        let (a, b) = (self.inside(a, 1)?, self.inside(b, 1)?);
        self.vars.unify(a, b)
    }

    pub fn unify(&mut self, left: &[Var], right: &[Var]) -> Result<()> {
        if left.len() != right.len() {
            return Err("two values of a type have other pointers".into());
        }
        for (&a, &b) in left.iter().zip(right) {
            self.vars.unify(a, b)?;
        }
        Ok(())
    }

    /// Says that a value is a copy of another one.
    pub fn share(&mut self, ty: Id, to: &[Var], from: &[Var]) -> Result<()> {
        let Some((_, info)) = self.info(ty)? else {
            return Ok(());
        };
        if to.len() != info.pointers || from.len() != info.pointers {
            return Err("two values of a type have other pointers".into());
        }
        for ((&to, &from), is_loose) in to.iter().zip(from).zip(&info.is_loose) {
            match is_loose {
                true => self.derive(to, from)?,
                false => self.vars.unify(to, from)?,
            }
        }
        Ok(())
    }

    /// Has this part of a function be where all that comes next is said of pointers.
    pub fn says(&mut self, function: &Rc<str>, part: Part) {
        let function = function.clone();
        self.vars.say(Some(Origin { function, part }.into()));
    }

    /// Remembers that the program takes the address of a field.
    pub fn take(&mut self, field: Field) {
        if self.taken.insert(field) {
            self.takers.push((field, self.vars.here().cloned()));
        }
    }

    // ---- Functions

    pub fn function_of(&self, path: &str) -> Result<&'p syntax::Function> {
        let program = self.types.program;
        program.functions.get(path).ok_or_else(|| {
            match path.starts_with('#') {
                // No crate has it, so it has only a number.
                true => "no translation for a call of foreign code".into(),
                false => format!("the function {path} isn't in the input"),
            }
        })
    }

    pub fn signature(&mut self, path: &str, arguments: &[Id]) -> Result<(Vec<Id>, Id)> {
        let function = self.function_of(path)?;
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        let mut parameters = Vec::new();
        for &ty in &function.locals[..function.parameters] {
            parameters.push(self.types.resolve(ty, &environment)?);
        }
        let result = self.types.resolve(function.result, &environment)?;
        Ok((parameters, result))
    }

    /// The function that a call is of.
    pub fn callee(&mut self, callee: &Callee, environment: &Environment) -> Result<Instance> {
        let known = |generics: &[Generic]| -> Result<Vec<Id>> {
            let one = |it: &Generic| match it {
                Generic::Known(term) => lookup(environment, *term),
                _ => Err("no translation for a `dyn`".into()),
            };
            generics.iter().map(one).collect()
        };
        match callee {
            Callee::Function(path, arguments) => Ok((path.clone(), known(arguments)?)),
            Callee::Method(Generic::Known(term), trait_name, index, more) => {
                let witness = lookup(environment, *term)?;
                self.types
                    .method(witness, trait_name, *index, &known(more)?)
            }
            Callee::Method(..) => Err("no translation for a call through a `dyn`".into()),
            Callee::Indirect(_) => Err("no translation for a call through a pointer".into()),
        }
    }

    fn flow(&mut self, path: &str) -> Result<(Rc<Flow>, Rc<Numbers>)> {
        if let Some(it) = self.flows.get(path) {
            return Ok(it.clone());
        }
        let function = self.function_of(path)?;
        let statements = function.body.as_ref().map_err(Clone::clone)?;
        let flow = flow::flow(function, statements)?;
        let it = (Rc::new(flow), Rc::new(marks::numbers(statements)));
        self.flows.insert(path.to_string(), it.clone());
        Ok(it)
    }

    /// What a call of this function takes and gives. Each call may want its pointers to lead to something else.
    pub fn scheme(&mut self, path: &str, arguments: &[Id]) -> Result<Scheme> {
        let instance = (path.to_string(), arguments.to_vec());
        if !self.schemes.contains_key(&instance) {
            if arguments.iter().any(|&it| self.types.nests_too_deeply(it)) {
                return Err(format!(
                    "no translation for {path}, which needs a copy for each of endless types"
                ));
            }
            let (parameters, result) = self.signature(path, arguments)?;
            let function: Rc<str> = path.into();
            let outer = self.vars.say(None);
            let mut vars = Vec::new();
            let parts = (0..parameters.len()).map(Part::Parameter);
            let parts = parts.chain([Part::Result]);
            for (&ty, part) in parameters.iter().chain([&result]).zip(parts) {
                self.says(&function, part);
                vars.extend(self.fresh_of(ty)?);
            }
            self.vars.say(outer);
            let scheme = (parameters, result, vars.clone());
            self.schemes.insert(instance.clone(), (scheme, false));
            let own = self.open.len();
            self.open.push(instance.clone());
            let outer = std::mem::replace(&mut self.back_to, usize::MAX);
            self.body(&instance, &vars, None)
                .map_err(|error| self.within(&instance, error))?;
            if self.back_to >= own {
                // All since then call only each other, so nothing can say more of their pointers.
                for it in self.open.drain(own..) {
                    if let Some(it) = self.schemes.get_mut(&it) {
                        it.1 = true;
                    }
                }
                self.back_to = usize::MAX;
            }
            self.back_to = self.back_to.min(outer);
        }
        let ((parameters, result, vars), is_known) = &self.schemes[&instance];
        let (parameters, result, vars) = (parameters.clone(), *result, vars.clone());
        let vars = if *is_known {
            self.vars.copy(&vars)
        } else {
            let at = self.open.iter().position(|it| *it == instance);
            let at = at.ok_or("an unknown function isn't open")?;
            self.back_to = self.back_to.min(at);
            vars
        };
        Ok((parameters, result, vars))
    }

    /// Where an error is. That of a function that this one calls already says so.
    pub fn within(&self, (path, arguments): &Instance, error: String) -> String {
        let is_known = error.starts_with("in ")
            && error.contains(": ")
            && !error.starts_with("in a call")
            && !error.starts_with("in what");
        match is_known {
            true => error,
            false => format!("in {path}{}: {error}", self.types.names(arguments)),
        }
    }

    /// The number of a function whose pointers lead to these.
    pub fn function(&mut self, instance: &Instance, vars: &[Var]) -> usize {
        // What this caller learns later is no matter of the function.
        let vars = self.vars.copy(vars);
        let key = (instance.clone(), self.vars.key(&vars));
        if let Some(&it) = self.known.get(&key) {
            return it;
        }
        let number = self.functions.len();
        self.functions.push(Function::default());
        self.known.insert(key, number);
        self.queue.push_back(Item {
            number,
            instance: instance.clone(),
            vars,
        });
        number
    }

    /// Whether all pointers of a type and of all that those lead to say so in their types.
    fn is_typed(&mut self, ty: Id) -> bool {
        let mut seen = HashSet::from([ty]);
        let mut open = vec![ty];
        while let Some(it) = open.pop() {
            let Ok(form) = self.form(it) else {
                return false;
            };
            if self.may_be_lent(it) {
                return false;
            }
            for held in &form.holds {
                match *held {
                    None => return false,
                    Some((it, _)) if seen.insert(it) => open.push(it),
                    Some(_) => {}
                }
            }
        }
        true
    }

    /// Whether a type has a slice of numbers, which can be in either memory.
    fn may_be_lent(&mut self, ty: Id) -> bool {
        if !self.is_hybrid {
            return false;
        }
        let mut open = vec![ty];
        while let Some(it) = open.pop() {
            match self.types.get(it).clone() {
                Type::Named(path, arguments) => {
                    let is_slice =
                        path == "core::slice::RefSlice" || path == "core::slice::MutSlice";
                    let first = arguments.first();
                    if is_slice && first.is_some_and(|it| Leaf::of(self.types.get(*it)).is_some()) {
                        return true;
                    }
                    let fields = self.types.variants(&path, &arguments);
                    open.extend(fields.unwrap_or_default().into_iter().flatten());
                }
                Type::Array(it, _) | Type::MaybeUninit(it) => open.push(it),
                _ => {}
            }
        }
        false
    }

    /// The one variable for all memory that holds values of a type, unless a pointer somewhere in those can lead to anything. All
    /// functions share it, so none needs a copy for each of its callers that way.
    fn memory_of_type(&mut self, ty: Id) -> Result<Option<Var>> {
        if let Some(it) = self.memory.get(&ty) {
            return Ok(*it);
        }
        if !self.is_typed(ty) || self.form(ty)?.shape.is_none() {
            self.memory.insert(ty, None);
            return Ok(None);
        }
        let var = self.pointer(true)?;
        self.memory.insert(ty, Some(var));
        self.is_on(var, Unit::Collected)?;
        // Its pointers are the program's, too.
        let vars = self.fresh_in(ty, true)?;
        self.leads_to(var, ty, &vars)?;
        Ok(Some(var))
    }

    /// The variables for the pointers of a value of this type.
    pub fn fresh_of(&mut self, ty: Id) -> Result<Vec<Var>> {
        self.fresh_in(ty, false)
    }

    fn fresh_in(&mut self, ty: Id, is_static: bool) -> Result<Vec<Var>> {
        let form = self.form(ty)?;
        let mut vars = Vec::new();
        let slices = self.lent(ty)?;
        for (held, is_lent) in form.holds.iter().zip(slices) {
            let own = self.pointer(is_static)?;
            if let Some((held, is_counted)) = *held {
                if is_counted {
                    self.vars.count(own);
                }
                if let (false, Some(known)) = (is_lent, self.memory_of_type(held)?) {
                    for at in 0..2 {
                        let (a, b) = (self.inside(own, at)?, self.inside(known, at)?);
                        self.vars.unify(a, b)?;
                    }
                }
            }
            vars.push(own);
        }
        Ok(vars)
    }

    /// Which pointers of a type are those of slices of numbers.
    pub fn lent(&mut self, ty: Id) -> Result<Vec<bool>> {
        let form = self.form(ty)?;
        if !self.is_hybrid || form.pointers == 0 {
            return Ok(vec![false; form.pointers]);
        }
        Ok(match self.types.get(ty).clone() {
            Type::Named(path, _)
                if path == "core::slice::RefSlice" || path == "core::slice::MutSlice" =>
            {
                let (held, _) = form.holds[0].ok_or("a slice holds nothing")?;
                vec![Leaf::of(self.types.get(held)).is_some()]
            }
            Type::Array(it, _) | Type::MaybeUninit(it) => self.lent(it)?,
            _ => {
                let mut all = Vec::new();
                for it in form.fields.iter().flatten() {
                    all.extend(self.lent(it.ty)?);
                }
                all.resize(form.pointers, false);
                all
            }
        })
    }

    /// Has the pointers of a value lead to what its type says, where nothing else does.
    pub fn lead_by_type(
        &mut self,
        ty: Id,
        vars: &[Var],
        known: &mut HashMap<Id, Vec<Var>>,
    ) -> Result<()> {
        let form = self.form(ty)?;
        for (&var, held) in vars.iter().zip(&form.holds) {
            let Some((held, _)) = *held else { continue };
            // One of a `dyn` has no size.
            if self.form(held).is_err() || self.cell(var).is_some() {
                continue;
            }
            let is_new = !known.contains_key(&held);
            if is_new {
                let vars = self.fresh_of(held)?;
                known.insert(held, vars);
            }
            let vars = known[&held].clone();
            self.leads_to(var, held, &vars)?;
            if is_new {
                self.lead_by_type(held, &vars, known)?;
            }
        }
        Ok(())
    }

    /// Writes all functions that others call, after which the types of memory may change no more.
    pub fn finish(&mut self) -> Result<()> {
        while let Some(item) = self.queue.pop_front() {
            let before = self.vars.keys(&item.vars);
            let count = self.takers.len();
            self.body(&item.instance, &item.vars, Some(item.number))
                .map_err(|error| self.within(&item.instance, error))?;
            let after = self.vars.keys(&item.vars);
            if let Some(at) = before.iter().zip(&after).position(|(a, b)| a != b) {
                let error = self.unknown_to_callers(&item, at)?;
                return Err(self.within(&item.instance, error));
            }
            if let Some(taker) = self.takers.get(count) {
                let error = self.unknown_address(taker);
                return Err(self.within(&item.instance, error));
            }
        }
        if let Some(it) = self.compared.iter().find(|it| self.alone.contains(it)) {
            let name = &self.shapes.info(*it).name;
            return Err(format!(
                "no translation for a comparison of pointers to {name}, one of which is to a field"
            ));
        }
        match self.vars.unsettled() {
            None => Ok(()),
            Some(var) => Err(self.changed_memory(var)),
        }
    }

    /// Who said last where a pointer leads, for the end of an error.
    fn said_by(&self, var: Var) -> String {
        let latest = self.vars.latest(var);
        latest.map_or(String::new(), |it| format!(", as {it} says"))
    }

    /// The error that writing a function said more of the pointer at this place in its signature.
    fn unknown_to_callers(&mut self, item: &Item, at: usize) -> Result<String> {
        let (parameters, _) = self.signature(&item.instance.0, &item.instance.1)?;
        let (mut end, mut whose) = (0, "its result".to_string());
        for (index, &ty) in parameters.iter().enumerate() {
            end += self.form(ty)?.pointers;
            if at < end {
                whose = format!("its parameter _{index}");
                break;
            }
        }
        let said = item.vars.get(at).map(|it| self.said_by(*it));
        Ok(format!(
            "its callers don't know what one of its pointers leads to: one of {whose}{}",
            said.unwrap_or_default()
        ))
    }

    /// The error that writing a function took the address of one more field.
    fn unknown_address(
        &self,
        ((shape, variant, number), taker): &(Field, Option<Rc<Origin>>),
    ) -> String {
        let name = &self.shapes.info(*shape).name;
        let taker = taker
            .as_ref()
            .map_or(String::new(), |it| format!(", which {it} takes"));
        format!(
            "it takes an address that nothing knew of: that of field {variant}.{number} of {name}{taker}"
        )
    }

    /// The error that a pointer of the program's own leads to something else than before.
    fn changed_memory(&self, var: Var) -> String {
        let is_it = |own: Var| {
            let inner = self.vars.target(own).map(|it| &it.vars[..]);
            let mut all = inner.unwrap_or_default().iter().chain([&own]);
            all.any(|it| self.vars.are_same(*it, var))
        };
        let types = self
            .memory
            .iter()
            .filter_map(|(ty, own)| Some((ty, (*own)?)));
        let types = types.filter(|it| is_it(it.1));
        let types = types.map(|it| format!("that of {}", self.types.name(*it.0)));
        let statics = self.statics.iter().filter(|it| is_it(*it.1));
        let statics = statics.map(|it| format!("the static {}", it.0));
        let whose = types.chain(statics).min();
        format!(
            "what some memory holds changed while its functions were written: {}{}",
            whose.as_deref().unwrap_or("a pointer in there"),
            self.said_by(var)
        )
    }

    /// Finds what the pointers of a function lead to, and writes it if it has a number.
    fn body(&mut self, instance: &Instance, vars: &[Var], number: Option<usize>) -> Result<()> {
        let (path, arguments) = instance;
        let function = self.function_of(path)?;
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        if let Some(error) = environment.iter().find_map(|it| it.as_ref().err()) {
            return Err(format!("a term has no value: {error}"));
        }
        let result = self.types.resolve(function.result, &environment)?;
        if path == HAS_KEPT || path == SKIP_VALID || path.starts_with(HEAP) {
            return self.special(instance, vars, number);
        }
        let mut locals = Vec::new();
        for &ty in &function.locals {
            let ty = self.types.resolve(ty, &environment)?;
            self.form(ty)?;
            locals.push(ty);
        }
        let statements = function.body.as_ref().map_err(Clone::clone)?;
        let (flow, numbers) = self.flow(path)?;
        let name: Rc<str> = path.as_str().into();
        let outer = self.vars.say(None);
        let mut own = Vec::new();
        for &(local, _) in &flow.variables {
            let part = match local < function.parameters {
                true => Part::Parameter(local),
                false => Part::Local(local),
            };
            self.says(&name, part);
            own.push(self.fresh_of(locals[local])?);
        }
        let mut given = vars;
        for (index, &variable) in flow.parameters.iter().enumerate() {
            let count = self.form(locals[index])?.pointers;
            let (first, rest) = first_of(given, count)?;
            // A parameter is one local, so it is what the caller gives.
            self.unify(&own[variable], first)?;
            given = rest;
        }
        let mut body = Body {
            path: name,
            numbers,
            environment,
            locals,
            flow: flow.clone(),
            plain: HashMap::new(),
            storages: HashMap::new(),
            vars: own,
            result,
            result_vars: given.to_vec(),
            is_final: false,
            code: Code::default(),
            held: HashMap::new(),
            named: HashMap::new(),
            scopes: Vec::new(),
            facts: Facts::default(),
            emitter: self,
        };
        let was_final = std::mem::replace(&mut body.emitter.is_final, false);
        let given = body.run(statements);
        body.emitter.is_final = was_final;
        given?;
        let Some(number) = number else {
            self.vars.say(outer);
            return Ok(());
        };
        body.is_final = true;
        body.emitter.is_final = true;
        let mut parameters = Vec::new();
        for (index, &variable) in flow.parameters.iter().enumerate() {
            let ty = body.locals[index];
            let vars = body.vars[variable].clone();
            parameters.extend(body.emitter.locals_of(ty, &vars)?);
            body.variable(variable)?;
        }
        let given = body.run(statements);
        body.emitter.is_final = false;
        given?;
        let mut code = std::mem::take(&mut body.code);
        let vars = body.result_vars.clone();
        self.vars.say(outer);
        let results = self.locals_of(result, &vars)?;
        if !code.statements.last().is_some_and(Statement::ends) {
            code.push(Statement::Unreachable);
        }
        self.functions[number] = Function {
            path: format!("{path}{}", self.types.names(arguments)),
            parameters,
            results,
            locals: code.locals,
            body: code.statements,
        };
        Ok(())
    }

    /// A function that isn't translated from its MIR, and what its pointers lead to.
    fn special(&mut self, instance: &Instance, vars: &[Var], number: Option<usize>) -> Result<()> {
        let path = &instance.0;
        let mut code = Code::default();
        let mut given = Vec::new();
        let (types, result) = self.signature(path, &instance.1)?;
        let mut rest = vars;
        for &ty in &types {
            let (own, more) = first_of(rest, self.form(ty)?.pointers)?;
            rest = more;
            if number.is_some() {
                let all = self.locals_of(ty, own)?;
                given.push(all.iter().map(|it| Expr::Local(code.local(*it))).collect());
            }
        }
        let parameters = code.locals.clone();
        let results = match number {
            Some(_) => self.locals_of(result, rest)?,
            None => Vec::new(),
        };
        self.special_body(path, vars, (number.is_some(), &mut code, given), &results)?;
        if let Some(number) = number {
            if !code.statements.last().is_some_and(Statement::ends) {
                code.push(Statement::Unreachable);
            }
            self.functions[number] = Function {
                path: path.clone(),
                parameters,
                results,
                locals: code.locals,
                body: code.statements,
            };
        }
        Ok(())
    }

    fn special_body(
        &mut self,
        path: &str,
        vars: &[Var],
        (is_final, code, given): (bool, &mut Code, Vec<Vec<Expr>>),
        results: &[ValType],
    ) -> Result<()> {
        if path == HAS_KEPT || path == SKIP_VALID {
            let zeros = results.iter().map(|it| ir::zero(*it)).collect();
            code.push(Statement::Return(zeros));
            return Ok(());
        }
        // The first parameter is `&self`, and the result is a `Result<raw_pointer, AllocError>`. A size is before its alignment,
        // and that of the old block before the new one's.
        let operation = path.strip_prefix(HEAP).unwrap_or(path);
        let is_new = match (operation, vars) {
            ("allocate" | "allocate_zeroed", [_, _]) => true,
            ("reallocate", [_, _, _]) => false,
            // The garbage collector frees it.
            ("deallocate", [_, _]) => {
                code.push(Statement::Return(vec![]));
                return Ok(());
            }
            _ => return Err(format!("no translation for the allocator's `{operation}`")),
        };
        let block = vars[vars.len() - 1];
        self.is_on(block, Unit::Collected)?;
        if !is_new {
            self.vars.count(block);
            self.vars.unify(vars[1], block)?;
        }
        if !is_final {
            return Ok(());
        }
        let Some((shape, bytes, inner)) = self.cell(block) else {
            // Memory that nothing says the type of.
            code.push(Statement::Unreachable);
            return Ok(());
        };
        let count = |size: &Expr| match bytes {
            1 => size.clone(),
            _ => Expr::op(I::I64DivU, [size.clone(), Expr::I64(bytes as i64)]),
        };
        let size = if is_new { &given[1][0] } else { &given[3][0] };
        let count_of_new = code.hold(ValType::I64, count(size));
        // Rattle has no allocation that long, but a program may ask for one.
        let is_long = Expr::op(I::I64GtU, [count_of_new.clone(), Expr::I64(LONGEST)]);
        let mut failed = vec![Expr::I32(1)];
        failed.extend(results[1..].iter().map(|it| ir::zero(*it)));
        code.push(Statement::If(
            is_long,
            vec![Statement::Return(failed)],
            vec![],
        ));
        let count_of_new = Expr::op(I::I32WrapI64, [count_of_new]);
        let is_leaf = matches!(
            self.shapes.info(shape).shape,
            Shape::Leaf(_) | Shape::Simd(_)
        );
        if operation == "allocate_zeroed" && !is_leaf {
            return Err("no translation for a struct in memory of zeros".into());
        }
        let made = match self.lead(block)? {
            Lead::Object(_) => {
                let zeros = self.zeros(shape, &inner)?;
                vec![self.new_object(code, shape, &inner, zeros)?]
            }
            Lead::Elements(array) => {
                let new = Expr::op(I::ArrayNewDefault(array), [count_of_new.clone()]);
                let new = code.hold(reference(array), new);
                if !is_new {
                    let old = Expr::op(I::I32WrapI64, [count(&given[2][0])]);
                    let old = code.hold(ValType::I32, old);
                    let length = code.hold(ValType::I32, count_of_new);
                    let is_less = Expr::op(I::I32LtU, [old.clone(), length.clone()]);
                    let least = Expr::op(I::Select, [old, length, is_less]);
                    // The old block is gone, so its objects go to the new one as they are.
                    let it = I::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: array,
                    };
                    let [from, start] = &given[1][..] else {
                        return Err("a block isn't an array".into());
                    };
                    let all = [
                        new.clone(),
                        Expr::I32(0),
                        from.clone(),
                        start.clone(),
                        least,
                    ];
                    memory::some(code, it, all.into());
                }
                vec![new, Expr::I32(0)]
            }
            _ => return Err("a new block is in no heap".into()),
        };
        let mut all = vec![Expr::I32(0)];
        all.extend(made);
        code.push(Statement::Return(all));
        Ok(())
    }

    // ---- Constants

    /// A value that nothing was stored to.
    pub fn nothing(&mut self, ty: Id) -> Result<Value> {
        let count = self.info(ty)?.map_or(0, |it| it.1.parts.len());
        Ok(Value {
            ty,
            vars: self.fresh_of(ty)?,
            parts: vec![Val::code(vec![Expr::Dangling(0)]); count],
            sum: None,
        })
    }

    pub fn scalar(&mut self, bits: u128, ty: Id) -> Result<Value> {
        let own = self.types.get(ty).clone();
        let mut vars = Vec::new();
        let parts = match (Leaf::of(&own), &own) {
            (Some(Leaf::Bool), _) if bits < 2 => {
                vec![Val::code(vec![Expr::I32((bits == 1).into())])]
            }
            (Some(Leaf::Int(int)), _) => {
                let (code, name) = ops::integer(int, bits)?;
                vec![Val {
                    name,
                    code: vec![code],
                }]
            }
            (Some(Leaf::Float(format)), _) => {
                vec![Val::code(vec![ops::float_literal(format, bits)?])]
            }
            (_, Type::Int(Int::U128 | Int::I128)) => [bits, bits >> 64]
                .map(|it| Val::code(vec![Expr::I64(it as u64 as i64)]))
                .into(),
            (_, Type::RawPointer) if bits < 1 << 31 => {
                vars.push(self.fresh()?);
                if bits != 0 {
                    self.vars.count(vars[0]);
                }
                vec![Val {
                    name: bits.to_string(),
                    code: vec![Expr::Dangling(bits as i64)],
                }]
            }
            (_, Type::Unit | Type::MaybeUninit(_)) if bits == 0 => return self.nothing(ty),
            _ => return Err(format!("{bits} isn't a {}", self.types.name(ty))),
        };
        Ok(Value::new(ty, vars, parts))
    }

    /// The value of a witness's constant.
    pub fn constant_of(
        &mut self,
        witness: Id,
        trait_name: &str,
        index: usize,
        ty: Id,
    ) -> Result<Value> {
        match self.types.constant(witness, trait_name, index)? {
            Held::Number(number) => {
                let usize = self.types.intern(Type::Usize);
                self.scalar(number.into(), usize)
            }
            Held::Static(path) => {
                let item = self.types.program.statics.get(&path);
                let item = item.ok_or(format!("the static {path} isn't in the input"))?;
                let environment = self.terms(&item.terms);
                let mut value = self.initial(&item.initial, &environment)?;
                value.ty = ty;
                Ok(value)
            }
        }
    }

    fn terms(&mut self, terms: &[Term]) -> Environment {
        let mut environment = Vec::new();
        self.types.add_terms(terms, &mut environment, 0);
        environment
    }

    fn static_type(&mut self, path: &str) -> Result<(&'p syntax::Static, Id)> {
        let item = self.types.program.statics.get(path);
        // An item of Rattle's runtime, such as its arguments, is in no crate, so it has only a number.
        let item = item.ok_or(format!("no translation for the static {path}"))?;
        let environment = self.terms(&item.terms);
        Ok((item, self.types.resolve(item.ty, &environment)?))
    }

    /// Whether a program can change a value of this type that others see.
    pub fn can_change(&mut self, ty: Id) -> bool {
        let (mut seen, mut open) = (HashSet::from([ty]), vec![ty]);
        while let Some(it) = open.pop() {
            let more = match self.types.get(it).clone() {
                Type::Named(path, _) if path.ends_with("::UnsafeCell") => return true,
                Type::Named(path, arguments) => {
                    let own = self.types.variants(&path, &arguments);
                    own.unwrap_or_default().concat()
                }
                Type::Array(it, _) | Type::MaybeUninit(it) => vec![it],
                _ => Vec::new(),
            };
            open.extend(more.into_iter().filter(|it| seen.insert(*it)));
        }
        false
    }

    /// The pointer to a static. One that nothing changes can be there once for each kind of pointer to it.
    pub fn static_of(&mut self, path: &str) -> Result<Var> {
        if let Some(it) = self.statics.get(path) {
            return Ok(*it);
        }
        let mut find = || -> Result<Var> {
            let (item, ty) = self.static_type(path)?;
            let can_change = self.can_change(ty);
            let vars = match self.form(ty)?.pointers {
                0 => Vec::new(),
                _ if can_change => {
                    return Err("no translation for one with a pointer that changes".into());
                }
                _ => {
                    let environment = self.terms(&item.terms);
                    self.initial(&item.initial, &environment)?.vars
                }
            };
            let var = self.pointer(can_change)?;
            if self.host_memory {
                self.is_on(var, Unit::Collected)?;
            }
            self.leads_to(var, ty, &vars)?;
            if can_change {
                self.statics.insert(path.to_string(), var);
            }
            Ok(var)
        };
        find().map_err(|error| format!("in the static {path}: {error}"))
    }

    /// The code of a pointer to a static, which is of the kind that this variable is.
    pub fn static_code(&mut self, path: &str, var: Var) -> Result<Vec<Expr>> {
        let key = format!("{path} {}", self.vars.key(&[var]));
        if let Some(it) = self.placed.get(&key) {
            return Ok(it.clone());
        }
        let outer = std::mem::replace(&mut self.is_constant, true);
        let made = self.place_static(path, var);
        self.is_constant = outer;
        let made = made.map_err(|error| format!("in the static {path}: {error}"))?;
        self.placed.insert(key, made.clone());
        Ok(made)
    }

    fn place_static(&mut self, path: &str, var: Var) -> Result<Vec<Expr>> {
        let (item, own) = self.static_type(path)?;
        let environment = self.terms(&item.terms);
        let lead = self.lead(var)?;
        let info = self.info(own)?;
        let (Some((shape, info)), false) = (info, lead == Lead::Unknown) else {
            // Nothing looks there, but it isn't null.
            return Ok(match lead {
                Lead::Elements(array) => vec![ir::zero(reference(array)), Expr::I32(1)],
                _ => vec![Expr::I32(1)],
            });
        };
        if let Lead::Linear(leaf) = lead {
            let align = memory::size(leaf) as usize;
            self.data.resize(self.data.len().next_multiple_of(align), 0);
            let at = self.data.len();
            self.bytes_of(&item.initial, &environment)?;
            return Ok(vec![Expr::I32(crate::module::DATA + at as i32)]);
        }
        let value = self.initial(&item.initial, &environment)?;
        let vars = self.cell(var).map(|it| it.2).unwrap_or_default();
        self.share(own, &vars, &value.vars)?;
        let value = self.codes(&value, &vars)?;
        let mut code = Code::default();
        let fixed = |ty| I::ArrayNewFixed {
            array_type_index: ty,
            array_size: 1,
        };
        let (ty, made) = match (lead, &info.shape) {
            (Lead::Object(ty), _) => (ty, self.new_object(&mut code, shape, &vars, value)?),
            (Lead::Elements(ty), Shape::Array(..)) => {
                (ty, value.concat().pop().ok_or("an array has no block")?)
            }
            (Lead::Elements(ty), Shape::Leaf(_) | Shape::Simd(_)) => {
                (ty, Expr::Op(fixed(ty), value.concat()))
            }
            (Lead::Elements(ty), _) => {
                let object = self.new_object(&mut code, shape, &vars, value)?;
                (ty, Expr::op(fixed(ty), [object]))
            }
            _ => return Err("a static is nowhere".into()),
        };
        if !code.statements.is_empty() {
            return Err("no translation for a constant that takes code to make".into());
        }
        let made = self.global(reference(ty), made);
        Ok(match lead {
            Lead::Elements(_) => vec![made, Expr::I32(0)],
            _ => vec![made],
        })
    }

    fn global(&mut self, ty: ValType, value: Expr) -> Expr {
        self.globals.push(Global { ty, value });
        Expr::op(I::GlobalGet(self.globals.len() as u32 - 1), [])
    }

    fn bytes_of(&mut self, constant: &Constant, environment: &Environment) -> Result<()> {
        match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                let size = self.layout(ty)?.size as usize;
                self.data.extend(&bits.to_le_bytes()[..size]);
            }
            Constant::Aggregate(_, _, fields) => {
                fields
                    .iter()
                    .try_for_each(|it| self.bytes_of(it, environment))?;
            }
            Constant::Bytes(_, _, bytes) => self.data.extend(bytes),
            Constant::Repeat(_, count, element) => {
                for _ in 0..*count {
                    self.bytes_of(element, environment)?;
                }
            }
            _ => return Err("no translation for a pointer in linear memory".into()),
        }
        Ok(())
    }

    /// The value of a constant. An array of it is an instruction that makes one, for a global.
    fn initial(&mut self, constant: &Constant, environment: &Environment) -> Result<Value> {
        let (ty, mut values, count) = match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                return self.scalar(*bits, ty);
            }
            Constant::Static(path, 0) => {
                let var = self.static_of(path)?;
                let own = self.fresh()?;
                self.derive(own, var)?;
                return Ok(Value {
                    ty: self.types.intern(Type::RawPointer),
                    vars: vec![own],
                    parts: vec![Val {
                        name: String::new(),
                        code: vec![Expr::Static(path.as_str().into())],
                    }],
                    sum: None,
                });
            }
            Constant::Static(path, _) => {
                return Err(format!(
                    "no translation for a pointer into the static {path}"
                ));
            }
            Constant::Function(..) => {
                return Err("no translation for a pointer to a function".into());
            }
            Constant::Table(_) => return Err("no translation for a `dyn`".into()),
            Constant::Aggregate(ty, variant, fields) => {
                let ty = self.types.resolve(*ty, environment)?;
                let mut values = Vec::new();
                for field in fields {
                    values.push(self.initial(field, environment)?);
                }
                if !matches!(self.types.get(ty), Type::Array(..)) {
                    let vars = self.fresh_of(ty)?;
                    return self.construct(ty, *variant, values, vars);
                }
                let count = values.len() as u64;
                (ty, values, count)
            }
            Constant::Bytes(_, 0, bytes) => {
                let byte = self.types.intern(Type::Int(Int::U8));
                let ty = Type::Array(byte, bytes.len() as u64);
                let mut values = Vec::new();
                for &it in bytes {
                    values.push(self.scalar(it.into(), byte)?);
                }
                (self.types.intern(ty), values, bytes.len() as u64)
            }
            Constant::Bytes(..) => return Err("an array has the one variant 0".into()),
            Constant::Repeat(ty, count, element) => {
                let ty = self.types.resolve(*ty, environment)?;
                (ty, vec![self.initial(element, environment)?], *count)
            }
        };
        let &Type::Array(element, _) = self.types.get(ty) else {
            return Err("a constant with elements isn't an array".into());
        };
        let vars = self.fresh_of(ty)?;
        if self.form(ty)?.shape.is_none() {
            return Ok(Value {
                ty,
                vars,
                parts: Vec::new(),
                sum: None,
            });
        }
        for it in &values {
            self.unify(&vars, &it.vars)?;
        }
        let inner = self.info(element)?.ok_or("an element has no size")?;
        if let Shape::Array(..) = inner.1.shape {
            // The elements of all of them, one after another.
            let mut all = Vec::new();
            for it in &values {
                let Some(Expr::Elements(_, own, times)) = it.parts[0].code.first() else {
                    return Err("no translation for an array without a value".into());
                };
                (0..*times).for_each(|_| all.extend(own.iter().cloned()));
            }
            if values.len() == 1 {
                all = std::iter::repeat_n(all, count as usize).flatten().collect();
            }
            let shape = self.shapes.element(inner.0).1;
            return Ok(Value {
                ty,
                vars,
                parts: vec![Val::code(vec![Expr::Elements(shape, all, 1)])],
                sum: None,
            });
        }
        let times = if values.len() == 1 { count } else { 1 };
        let all = values.drain(..).map(|it| it.parts).collect();
        Ok(Value {
            ty,
            vars,
            parts: vec![Val::code(vec![Expr::Elements(inner.0, all, times)])],
            sum: None,
        })
    }

    // ---- Values

    /// A struct or a variant with these fields, whose pointers are what `vars` says.
    pub fn construct(
        &mut self,
        ty: Id,
        variant: usize,
        values: Vec<Value>,
        vars: Vec<Var>,
    ) -> Result<Value> {
        let form = self.form(ty)?;
        let missing = || format!("{} has another number of fields", self.types.name(ty));
        let fields = form.fields.get(variant).ok_or_else(missing)?.clone();
        if fields.len() != values.len() {
            return Err(missing());
        }
        let Some((_, info)) = self.info(ty)? else {
            let parts = Vec::new();
            return Ok(Value::new(ty, vars, parts));
        };
        // A struct of just such an enum has its shape, but the value of its field.
        if form.is_enum && matches!(info.shape, Shape::Leaf(Leaf::Tag(_))) {
            let code = vec![Expr::I32(variant as i32)];
            return Ok(Value {
                ty,
                vars,
                parts: vec![Val::code(code)],
                sum: None,
            });
        }
        let mut parts = vec![Val::code(vec![Expr::Dangling(0)]); info.parts.len()];
        if form.is_enum {
            parts[0] = Val::code(vec![Expr::I32(variant as i32)]);
        }
        for (field, value) in fields.iter().zip(values) {
            let count = self.form(field.ty)?.pointers;
            let own = vars[field.pointer..field.pointer + count].to_vec();
            match field.at {
                At::Nothing => {}
                At::Whole => {
                    self.share(field.ty, &own, &value.vars)?;
                    parts = self.recast(value, &own)?.parts;
                }
                At::Member(at) => {
                    let member = &info.members[variant][at];
                    // In a part that variants share, a pointer is what all of them make of it.
                    self.share_parts((&info, &member.parts), field.ty, &own, &value.vars)?;
                    let mut value = self.recast(value, &own)?;
                    if self.is_final {
                        // A part that other variants fill too can have a block or an index more.
                        let reps = self.reps(member.shape, &own)?;
                        for ((it, rep), &part) in
                            value.parts.iter_mut().zip(&reps).zip(&member.parts)
                        {
                            let whole = self.rep(&info.parts[part], &vars)?;
                            it.code = memory::widen(std::mem::take(&mut it.code), rep, &whole)?;
                        }
                    }
                    for (it, &part) in value.parts.into_iter().zip(&member.parts) {
                        parts[part] = it;
                    }
                }
            }
        }
        Ok(Value::new(ty, vars, parts))
    }

    fn share_parts(
        &mut self,
        (whole, parts): (&Info, &[usize]),
        ty: Id,
        to: &[Var],
        from: &[Var],
    ) -> Result<()> {
        let is_shared = parts.iter().any(|&it| {
            let it = &whole.parts[it];
            it.class == Class::Pointer && it.pointers.len() > 1
        });
        match is_shared {
            true => self.unify(to, from),
            false => self.share(ty, to, from),
        }
    }

    /// The same value whose pointers are what `vars` says, after `share` of both.
    pub fn recast(&mut self, value: Value, vars: &[Var]) -> Result<Value> {
        if !self.is_final {
            return Ok(Value {
                vars: vars.to_vec(),
                ..value
            });
        }
        let codes = self.codes(&value, vars)?;
        let parts = value.parts.into_iter().zip(codes);
        Ok(Value {
            vars: vars.to_vec(),
            parts: parts.map(|(it, code)| Val { code, ..it }).collect(),
            ty: value.ty,
            sum: None,
        })
    }

    /// The code of each part of a value where its pointers are what `vars` says.
    pub fn codes(&mut self, value: &Value, vars: &[Var]) -> Result<memory::Codes> {
        let Some((_, info)) = self.info(value.ty)? else {
            return Ok(Vec::new());
        };
        let mut all = Vec::new();
        for (part, own) in info.parts.iter().zip(&value.parts) {
            let to = self.rep(part, vars)?;
            all.push(match &own.code[..] {
                [Expr::Dangling(number)] => {
                    let types = to.types().into_iter();
                    let one = |it| match it {
                        ValType::I32 if part.class == Class::Pointer => Expr::I32(*number as i32),
                        it => ir::zero(it),
                    };
                    types.map(one).collect()
                }
                [Expr::Static(path)] => {
                    let path = path.clone();
                    self.static_code(&path, vars[part.pointers[0]])?
                }
                [Expr::Elements(element, values, times)] => {
                    let block = self.elements(*element, values, *times, vars)?;
                    vec![block]
                }
                code => match (part.class, &part.pointers[..]) {
                    (Class::Pointer, [one]) => {
                        self.led(code.to_vec(), value.vars[*one], vars[*one])?
                    }
                    _ => {
                        let from = self.rep(part, &value.vars)?;
                        if from != to {
                            return Err("a part that variants share is of two kinds".into());
                        }
                        code.to_vec()
                    }
                },
            });
        }
        Ok(all)
    }

    /// The code of a pointer as another one to the same memory.
    fn led(&mut self, code: Vec<Expr>, from: Var, to: Var) -> Result<Vec<Expr>> {
        let (own, wanted) = (self.lead(from)?, self.lead(to)?);
        match (own, wanted) {
            (a, b) if a == b => Ok(code),
            (Lead::Elements(_), Lead::Object(_)) => {
                let (shape, _, vars) = self.cell(to).ok_or("a pointer leads nowhere")?;
                let mut code = code.into_iter();
                let (Some(block), Some(index)) = (code.next(), code.next()) else {
                    return Err("a pointer isn't an array and an index".into());
                };
                Ok(vec![self.object_at((shape, &vars), block, index)?])
            }
            _ => Err(format!("a pointer that is {own:?} has to be {wanted:?}")),
        }
    }

    /// A new array for a constant.
    fn elements(
        &mut self,
        element: ShapeId,
        values: &[Vec<Val>],
        times: u64,
        vars: &[Var],
    ) -> Result<Expr> {
        let array = self.array_type(element, vars)?;
        let info = self.shapes.info(element).clone();
        let reps = self.reps(element, vars)?;
        let mut all = Vec::new();
        for value in values {
            let mut own = Vec::new();
            for ((part, rep), it) in info.parts.iter().zip(&reps).zip(value) {
                own.push(match &it.code[..] {
                    [Expr::Dangling(_)] => rep.types().into_iter().map(ir::zero).collect(),
                    [Expr::Static(path)] => {
                        let path = path.clone();
                        self.static_code(&path, vars[part.pointers[0]])?
                    }
                    [Expr::Elements(inner, values, times)] => {
                        let (_, _, first) = part.arrays[0];
                        let count = self.shapes.info(*inner).pointers;
                        let vars = vars[first..first + count].to_vec();
                        vec![self.elements(*inner, values, *times, &vars)?]
                    }
                    code => code.to_vec(),
                });
            }
            if matches!(info.shape, Shape::Leaf(_) | Shape::Simd(_)) {
                all.push(own.concat().pop().ok_or("an element has no value")?);
                continue;
            }
            let mut code = Code::default();
            all.push(self.new_object(&mut code, element, vars, own)?);
            if !code.statements.is_empty() {
                return Err("no translation for a constant that takes code to make".into());
            }
        }
        if let ([Expr::I32(_) | Expr::I64(_) | Expr::F32(_) | Expr::F64(_)], 2..) =
            (&all[..], times)
        {
            all.push(Expr::I32(times as i32));
            return Ok(Expr::Op(I::ArrayNew(array), all));
        }
        let all: Vec<Expr> = std::iter::repeat_n(all, times as usize).flatten().collect();
        if all.len() > MOST_IN_ONE {
            return Err("no translation for so large a constant".into());
        }
        let it = I::ArrayNewFixed {
            array_type_index: array,
            array_size: all.len() as u32,
        };
        Ok(Expr::Op(it, all))
    }

    /// A field of a value.
    pub fn extract(&mut self, value: &Value, variant: usize, index: usize) -> Result<Value> {
        let form = self.form(value.ty)?;
        let field = form.fields.get(variant).and_then(|it| it.get(index));
        let field = *field.ok_or_else(|| format!("a value has no field {variant}.{index}"))?;
        let own = self.form(field.ty)?;
        let vars = value.vars[field.pointer..field.pointer + own.pointers].to_vec();
        let parts = match (field.at, self.info(value.ty)?) {
            (At::Nothing, _) | (_, None) => Vec::new(),
            (At::Whole, _) => value.parts.clone(),
            (At::Member(at), Some((_, info))) => {
                let member = &info.members[variant][at];
                let mut parts = Vec::new();
                let own = self.shapes.info(member.shape).clone();
                for (part, &at) in own.parts.iter().zip(&member.parts) {
                    let it = &value.parts[at];
                    let mut code = it.code.clone();
                    if !code.is_empty() {
                        let whole = self.rep(&info.parts[at], &value.vars)?;
                        let own = self.rep(part, &vars)?;
                        code = memory::narrow(code, &whole, &own)?;
                    }
                    let name = it.name.clone();
                    parts.push(Val { name, code });
                }
                parts
            }
        };
        Ok(Value {
            ty: field.ty,
            vars,
            parts,
            sum: None,
        })
    }

    // ---- Sizes

    /// How many elements a number of bytes is, of what a pointer leads to. Each name in the sum has its code.
    pub fn count_of(
        &mut self,
        var: Var,
        bytes: &Sum,
        named: &HashMap<String, Expr>,
    ) -> Result<Expr> {
        if bytes.terms.is_empty() && bytes.more == 0 {
            return Ok(Expr::I32(0));
        }
        let Some((_, own, _)) = self.cell(var) else {
            return Err("no translation for a size of memory that nothing says the type of".into());
        };
        let own = own as i64;
        let mut all: Option<Expr> = None;
        let mut add = |it: Expr| {
            all = Some(match all.take() {
                None => it,
                Some(all) => Expr::op(I::I32Add, [all, it]),
            });
        };
        for (name, times) in &bytes.terms {
            let it = named
                .get(name)
                .ok_or_else(|| format!("a number of bytes is of {name}, which has no code"))?;
            let low = |it: Expr| Expr::op(I::I32WrapI64, [it]);
            let times_of = |it: Expr, times: i64| match times {
                1 => it,
                _ => Expr::op(I::I32Mul, [it, Expr::I32(times as i32)]),
            };
            add(match times % own {
                0 => times_of(low(it.clone()), times / own),
                _ => {
                    let bytes = Expr::op(I::I64Mul, [it.clone(), Expr::I64(*times)]);
                    low(Expr::op(I::I64DivS, [bytes, Expr::I64(own)]))
                }
            });
        }
        if bytes.more % own != 0 {
            return Err("no translation for a part of a value in memory".into());
        }
        if bytes.more != 0 {
            add(Expr::I32((bytes.more / own) as i32));
        }
        all.ok_or("a size of nothing".into())
    }

    /// The place that a pointer leads to, for a value of a type.
    pub fn place_at(&mut self, code: Vec<Expr>, var: Var) -> Result<Place> {
        let lead = self.lead(var)?;
        let mut code = code.into_iter();
        let mut next = || code.next().ok_or("a pointer has no code");
        Ok(match lead {
            Lead::Unknown => Place::Nothing,
            Lead::Linear(_) => Place::Linear(next()?),
            Lead::Elements(array) => Place::Elements {
                array,
                block: next()?,
                index: next()?,
            },
            Lead::Object(_) => {
                let (shape, _, vars) = self.cell(var).ok_or("a pointer leads nowhere")?;
                self.object((shape, &vars), next()?)?
            }
        })
    }
}

#[cfg(test)]
mod test;
