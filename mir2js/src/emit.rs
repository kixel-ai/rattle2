//! Writes a program's functions and statics as TypeScript, from its exports on, with every generic argument filled in.
//!
//! A function that doesn't say what its pointers lead to has a copy for each thing that its callers want of it, as it has
//! for each generic argument. Rattle's `allocate` is one: it takes and gives bytes, and here each caller gets a block of
//! what it stores there.

use crate::body::{Body, Kind, Value};
use crate::bounds::{self, Known};
use crate::fold::{self, Written};
use crate::form::{Form, Forms, Leaf, Part, Unit};
use crate::lines::Lines;
use crate::ops::{self, Literal};
use rattle_ir::layout::{Layout, Width};
use rattle_ir::mono::{
    CallTarget, ConstantTarget, FuncKind, HeapOp, LoweredUnit, MonoFunc, MonoFuncId, MonoSignature,
    RuntimeHook, Scope, StaticId, TypeTable,
};
use rattle_ir::syntax::{Callee, Constant, Format, Int, Projection, Statement};
use rattle_ir::typed::facts::{Facts, Sum};
use rattle_ir::typed::flow::{self, Flow};
use rattle_ir::typed::vars::{Target, Var, Vars};
use rattle_ir::types::{Environment, Id, Result, Type};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Write;
use std::rc::Rc;

/// The most slots that a new block has as a list of them all.
pub const LITERAL: u64 = 16;

/// What a call of a function takes and gives, and what all pointers in that lead to.
pub struct Scheme<'t> {
    pub signature: &'t MonoSignature,
    pub vars: Vec<Var>,
}

struct Item {
    name: String,
    instance: MonoFuncId,
    vars: Vec<Var>,
    is_export: bool,
}

/// A function for JavaScript to call.
struct Export {
    instance: MonoFuncId,
    vars: Vec<Var>,
    /// Its name there, unless something else calls it for JavaScript.
    name: Option<String>,
}

/// What the module of the library has, after which another module can take it from there.
pub struct Shared {
    /// By what each is a translation of. Another module has the same MIR, so it can take any of these for its own.
    functions: HashMap<(MonoFuncId, String), String>,
    known: HashMap<MonoFuncId, Rc<Known>>,
    /// Each with its variable and what that then led to.
    statics: HashMap<String, (String, Var, String)>,
    pub constants: String,
    pub text: String,
}

impl Shared {
    /// The names that other modules can take, in order.
    pub fn names(&self) -> BTreeSet<&str> {
        let statics = self.statics.values().map(|it| &*it.0);
        self.functions
            .values()
            .map(|it| &**it)
            .chain(statics)
            .collect()
    }
}

/// Whether the library's translation of a function goes for every module. One of Rattle's `core` is small, and knows more of its
/// callers in a module of its own.
fn is_shared(path: &str) -> bool {
    let crates = ["alloc::", "global::", "heap::", "js_std::", "std::"];
    crates.iter().any(|it| path.starts_with(it))
}

pub struct Emitter<'t> {
    pub unit: &'t LoweredUnit<'t>,
    pub types: &'t TypeTable,
    pub vars: Vars<Unit>,
    /// Whether to check what Rattle proved.
    pub is_debug: bool,
    /// Whether this is the module that others take functions from.
    pub is_library: bool,
    forms: Forms,
    /// What each function's pointers lead to, and whether that is all known. It isn't while the function calls itself.
    schemes: HashMap<MonoFuncId, (Vec<Var>, bool)>,
    /// The functions whose schemes aren't known yet, from the first call on. Some may only wait for others that they call back.
    open: Vec<MonoFuncId>,
    /// The first of those that the function at hand gets back to.
    back_to: usize,
    /// What [`Emitter::memory_of`] says of each type.
    memory: HashMap<Id, Option<Var>>,
    flows: HashMap<&'t str, Rc<Flow>>,
    functions: HashMap<(MonoFuncId, String), String>,
    /// The ranges in each function, once all exports are there.
    known: HashMap<MonoFuncId, Rc<Known>>,
    queue: VecDeque<Item>,
    statics: HashMap<String, (String, Var)>,
    limbs: HashMap<String, String>,
    exports: Vec<Export>,
    pub shared: Option<Shared>,
    /// The names that this module takes from the library's.
    pub taken: BTreeSet<String>,
    pub names: BTreeSet<String>,
    /// The statics and constants, and then the functions.
    pub constants: String,
    pub text: String,
}

/// The JavaScript typed array for these.
pub fn array_type(leaf: Leaf) -> Option<&'static str> {
    Some(match leaf {
        Leaf::Small(int) => match int {
            Int::U8 => "Uint8Array",
            Int::U16 => "Uint16Array",
            Int::U32 => "Uint32Array",
            Int::I8 => "Int8Array",
            Int::I16 => "Int16Array",
            _ => "Int32Array",
        },
        Leaf::Float(Format::F32) => "Float32Array",
        Leaf::Float(Format::F64) => "Float64Array",
        _ => return None,
    })
}

/// A `usize` as a number that JavaScript takes for an index.
pub fn index(text: &str, lines: &Lines) -> String {
    match text.parse::<u64>().is_ok() || lines.is_number(text) {
        true => text.to_string(),
        false => format!("rs.index({text})"),
    }
}

/// The name of a part of a parameter, in a function that isn't translated from its MIR.
fn parameter(local: usize, part: usize) -> String {
    match part {
        0 => format!("_{local}"),
        _ => format!("_{local}_{part}"),
    }
}

/// The end of a path as a name.
fn short(path: &str) -> String {
    let end = path.rsplit("::").next().unwrap_or(path);
    let is_word = |it: char| if it.is_ascii_alphanumeric() { it } else { '_' };
    end.chars().map(is_word).collect()
}

impl<'t> Emitter<'t> {
    pub fn new(unit: &'t LoweredUnit<'t>, is_debug: bool) -> Self {
        Emitter {
            unit,
            types: &unit.program.types,
            vars: Vars::default(),
            is_debug,
            is_library: false,
            forms: Forms::default(),
            schemes: HashMap::new(),
            open: Vec::new(),
            back_to: usize::MAX,
            memory: HashMap::new(),
            flows: HashMap::new(),
            functions: HashMap::new(),
            known: HashMap::new(),
            queue: VecDeque::new(),
            statics: HashMap::new(),
            limbs: HashMap::new(),
            exports: Vec::new(),
            shared: None,
            taken: BTreeSet::new(),
            names: BTreeSet::new(),
            constants: String::new(),
            text: String::new(),
        }
    }

    // ---- Types

    pub fn form(&mut self, ty: Id) -> Result<Rc<Form>> {
        self.forms.of(self.unit, ty)
    }

    /// The form of an array of this many, whether the program has one or not.
    pub fn array_form(&mut self, element: Id, count: u64) -> Result<Form> {
        let own = self.forms.array(self.unit, element, count)?;
        own.ok_or("no translation for so large an array".into())
    }

    pub fn layout(&self, ty: Id) -> Result<Rc<Layout>> {
        self.unit.layouts.get(ty, Width::Bits64)
    }

    pub fn unit(&mut self, ty: Id) -> Result<Option<Unit>> {
        let size = self.layout(ty)?.size;
        Ok(Unit::of(&*self.form(ty)?, size))
    }

    /// Which parts of a place in a value of this type are the length of a block. The type of a field alone doesn't say so.
    pub fn lengths(&mut self, ty: Id, projections: &[Projection]) -> Result<Vec<bool>> {
        let mut ty = ty;
        let mut lengths = self.form(ty)?.lengths.clone();
        for it in projections {
            if let Type::Array(element, _) = *self.types.get(ty) {
                if let Projection::Field(..) | Projection::Element(_) = it {
                    ty = element;
                    lengths = self.form(ty)?.lengths.clone();
                }
            } else if let Projection::Field(variant, index) = it {
                let form = self.form(ty)?;
                let field = form.fields.get(*variant).and_then(|it| it.get(*index));
                let field =
                    field.ok_or_else(|| format!("a place has no field {variant}.{index}"))?;
                ty = field.ty;
                let count = self.form(ty)?.parts.len();
                lengths = lengths[field.part..field.part + count].to_vec();
            }
        }
        Ok(lengths)
    }

    pub fn kind(&self, var: Var) -> Kind {
        match self.vars.target(var) {
            None => Kind::Unknown,
            Some(it) if it.unit.is_numbers() => Kind::Numbers,
            Some(_) => Kind::Slots,
        }
    }

    /// What the block of an array of these is.
    pub fn array_kind(&mut self, element: Id) -> Result<Kind> {
        Ok(match self.unit(element)? {
            Some(it) if it.is_numbers() => Kind::Numbers,
            _ => Kind::Slots,
        })
    }

    /// The TypeScript type of a variable, and a value that it can start with. `is_number` is whether a wide integer there is
    /// always plain.
    pub fn declared(
        &mut self,
        part: Part,
        vars: &[Var],
        is_number: bool,
    ) -> Result<(String, String)> {
        let (ty, zero) = match part {
            Part::Leaf(Leaf::Bool) => ("boolean", "false"),
            Part::Leaf(Leaf::Wide(_)) if !is_number => ("rs.Wide", "0"),
            Part::Leaf(_) | Part::Index => ("number", "0"),
            Part::Block(number) => {
                let var = vars.get(number).ok_or("a pointer leads to nothing known")?;
                (self.kind(*var).ty(), "rs.NOWHERE")
            }
            Part::Array(element, ..) => (self.array_kind(element)?.ty(), "rs.NOWHERE"),
        };
        Ok((ty.into(), zero.into()))
    }

    // ---- Functions

    /// A function that the program has, whose body something here can write.
    pub fn function_of(&self, id: MonoFuncId) -> Result<&'t MonoFunc<'t>> {
        let own = &self.unit.program[id];
        match &own.kind {
            FuncKind::Body | FuncKind::Heap(_) | FuncKind::Hook(_) => Ok(own),
            FuncKind::Refused(error) => Err(error.clone()),
            _ => Err(format!(
                "no translation for {}, which its crate only declares. The program's own definition of it may be a model",
                own.path
            )),
        }
    }

    pub fn path(&self, id: MonoFuncId) -> &'t str {
        self.unit.program[id].path
    }

    /// The types of a function's parameters, and of its result.
    pub fn signature(&self, id: MonoFuncId) -> Result<&'t MonoSignature> {
        self.function_of(id)?
            .signature
            .as_ref()
            .map_err(Clone::clone)
    }

    /// The function that a call is of.
    pub fn callee(&self, callee: &Callee, scope: &Scope) -> Result<MonoFuncId> {
        match scope.call(callee)? {
            CallTarget::Direct(it) => Ok(it),
            CallTarget::Dispatch(_) => Err("no translation for a call through a `dyn`".into()),
            CallTarget::Indirect => Err("no translation for a call through a pointer".into()),
        }
    }

    pub fn flow(&mut self, own: &MonoFunc<'t>) -> Result<Rc<Flow>> {
        if let Some(it) = self.flows.get(own.path) {
            return Ok(it.clone());
        }
        let statements = own.source.body.as_ref().map_err(Clone::clone)?;
        let it = Rc::new(flow::flow(own.source, statements)?);
        self.flows.insert(own.path, it.clone());
        Ok(it)
    }

    /// The ranges in a function that some export calls.
    pub fn known(&self, instance: MonoFuncId) -> Result<Rc<Known>> {
        let it = self.known.get(&instance).cloned();
        it.ok_or_else(|| format!("nothing is known of a call of {}", self.path(instance)))
    }

    /// What a call of this function takes and gives. Each call may want its pointers to lead to something else.
    pub fn scheme(&mut self, instance: MonoFuncId) -> Result<Scheme<'t>> {
        let signature = self.signature(instance)?;
        if !self.schemes.contains_key(&instance) {
            let mut vars = Vec::new();
            for &ty in signature.parameters.iter().chain([&signature.result]) {
                vars.extend(self.fresh_of(ty)?);
            }
            let scheme = vars.clone();
            self.schemes.insert(instance, (scheme, false));
            let own = self.open.len();
            self.open.push(instance);
            let outer = std::mem::replace(&mut self.back_to, usize::MAX);
            self.body(instance, &vars, None)
                .map_err(|error| self.within(instance, error))?;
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
        let (vars, is_known) = self.schemes[&instance].clone();
        let vars = if is_known {
            self.vars.copy(&vars)
        } else {
            let at = self.open.iter().position(|it| *it == instance);
            self.back_to = self
                .back_to
                .min(at.ok_or("an unknown function isn't open")?);
            vars
        };
        Ok(Scheme { signature, vars })
    }

    /// Where an error is. That of a function that this one calls already says so.
    fn within(&self, instance: MonoFuncId, error: String) -> String {
        let own = &self.unit.program[instance];
        match error.starts_with("in ")
            && error.contains(": ")
            && !error.starts_with("in a call")
            && !error.starts_with("in what")
        {
            true => error,
            false => format!(
                "in {}{}: {error}",
                own.path,
                self.types.names(&own.arguments)
            ),
        }
    }

    /// The name of a function whose pointers lead to these, and what it takes and gives. It adds the function to the output,
    /// unless the library has it.
    pub fn function(&mut self, instance: MonoFuncId, vars: &[Var]) -> Result<(String, Rc<Known>)> {
        if let Some(shared) = &self.shared {
            let key = (instance, self.vars.key(vars));
            let found = shared.functions.get(&key);
            if let Some(name) = found {
                self.taken.insert(name.clone());
                return Ok((name.clone(), shared.known[&instance].clone()));
            }
        }
        let known = self.known(instance)?;
        Ok((self.request(instance, vars, None)?, known))
    }

    /// Adds a function that JavaScript can call by this name, itself or through a [shell](crate::shell).
    pub fn export(&mut self, instance: MonoFuncId, name: &str) -> Result<Scheme<'t>> {
        let scheme = self.scheme(instance)?;
        // Another export may look at what this one leaves in memory.
        let mut vars = &scheme.vars[..];
        let signature = scheme.signature;
        let mut known = HashMap::new();
        for &ty in signature.parameters.iter().chain([&signature.result]) {
            let (own, rest) = vars.split_at(self.form(ty)?.pointers);
            self.lead_by_type(ty, own, &mut known)?;
            vars = rest;
        }
        if !self.names.insert(name.to_string()) {
            return Err(format!("two exports have the name {name}"));
        }
        self.exports.push(Export {
            instance,
            vars: scheme.vars.clone(),
            name: Some(name.to_string()),
        });
        Ok(scheme)
    }

    /// Has a shell stand for the last export, which JavaScript then can't call itself.
    pub fn hide(&mut self) {
        if let Some(it) = self.exports.last_mut() {
            it.name = None;
        }
    }

    /// Whether all pointers of a type and of all that those lead to say so in their types.
    fn is_typed(&mut self, ty: Id) -> bool {
        let mut seen = HashSet::from([ty]);
        let mut open = vec![ty];
        while let Some(it) = open.pop() {
            let Ok(form) = self.form(it) else {
                return false;
            };
            for held in &form.holds {
                match *held {
                    None => return false,
                    Some(it) if seen.insert(it) => open.push(it),
                    Some(_) => {}
                }
            }
        }
        true
    }

    /// The one variable for all memory that holds values of a type, unless a pointer somewhere in those can lead to anything. All
    /// functions share it, so none needs a copy for each of its callers that way.
    fn memory_of(&mut self, ty: Id) -> Result<Option<Var>> {
        if let Some(it) = self.memory.get(&ty) {
            return Ok(*it);
        }
        if !self.is_typed(ty) {
            self.memory.insert(ty, None);
            return Ok(None);
        }
        let var = self.vars.fresh_static();
        self.memory.insert(ty, Some(var));
        // A type without slots says nothing of what is there.
        if let Some(unit) = self.unit(ty)? {
            let vars = self.fresh_of(ty)?;
            self.vars.leads_to(var, Target { unit, vars })?;
        }
        Ok(Some(var))
    }

    /// The variables for the pointers of a value of this type.
    pub fn fresh_of(&mut self, ty: Id) -> Result<Vec<Var>> {
        let form = self.form(ty)?;
        let mut vars = Vec::new();
        for held in &form.holds {
            let known = match held {
                Some(it) => self.memory_of(*it)?,
                None => None,
            };
            vars.push(known.unwrap_or_else(|| self.vars.fresh()));
        }
        Ok(vars)
    }

    /// Has the pointers of a value lead to what its type says, where nothing else does. `known` has the pointers of each type that
    /// some memory holds, so that a type with a `Vec` of itself has an end.
    fn lead_by_type(
        &mut self,
        ty: Id,
        vars: &[Var],
        known: &mut HashMap<Id, Vec<Var>>,
    ) -> Result<()> {
        let form = self.form(ty)?;
        for (&var, held) in vars.iter().zip(&form.holds) {
            let Some(held) = *held else { continue };
            // One of a `dyn` has no size.
            let Ok(Some(unit)) = self.unit(held) else {
                continue;
            };
            if self.vars.target(var).is_some() {
                continue;
            }
            let is_new = !known.contains_key(&held);
            if is_new {
                let vars = self.fresh_of(held)?;
                known.insert(held, vars);
            }
            let vars = known[&held].clone();
            self.vars.leads_to(
                var,
                Target {
                    unit,
                    vars: vars.clone(),
                },
            )?;
            if is_new {
                self.lead_by_type(held, &vars, known)?;
            }
        }
        Ok(())
    }

    fn request(
        &mut self,
        instance: MonoFuncId,
        vars: &[Var],
        export: Option<&str>,
    ) -> Result<String> {
        // What this caller learns later is no matter of the function.
        let vars = self.vars.copy(vars);
        let key = (instance, self.vars.key(&vars));
        if let Some(name) = self.functions.get(&key) {
            return Ok(name.clone());
        }
        let library = if self.is_library { "std" } else { "f" };
        let name = match export {
            Some(name) => name.to_string(),
            None => format!(
                "{library}{}_{}",
                self.functions.len(),
                short(self.path(instance))
            ),
        };
        self.functions.insert(key, name.clone());
        self.queue.push_back(Item {
            name: name.clone(),
            instance,
            vars,
            is_export: export.is_some(),
        });
        Ok(name)
    }

    /// Writes all exports and all that they call, after which there can't be another export. It gives the name of each, in
    /// order, and what it takes and gives.
    pub fn finish(&mut self) -> Result<Vec<(String, Rc<Known>)>> {
        let exports = std::mem::take(&mut self.exports);
        let instances: Vec<MonoFuncId> = exports.iter().map(|it| it.instance).collect();
        // Another module can call all that the library shares, with any numbers.
        let is_library = self.is_library;
        let is_any = |path: &str| is_library && is_shared(path);
        self.known = bounds::find(self, &instances, is_any)
            .map_err(|error| format!("in the ranges of integers: {error}"))?;
        self.vars.settle();
        let mut names = Vec::new();
        for it in &exports {
            let name = self.request(it.instance, &it.vars, it.name.as_deref())?;
            names.push((name, self.known(it.instance)?));
        }
        let mut written = Vec::new();
        while let Some(item) = self.queue.pop_front() {
            let before = self.vars.key(&item.vars);
            self.body(item.instance, &item.vars, Some((&item, &mut written)))
                .map_err(|error| self.within(item.instance, error))?;
            if self.vars.key(&item.vars) != before {
                let error = "its callers don't know what one of its pointers leads to".to_string();
                return Err(self.within(item.instance, error));
            }
        }
        if !self.vars.is_settled() {
            return Err("what some memory holds changed while its functions were written".into());
        }
        for (path, (_, var, before)) in self.shared.iter().flat_map(|it| &it.statics) {
            if self.vars.key(&[*var]) != *before {
                return Err(format!(
                    "the library doesn't say what the static {path} has"
                ));
            }
        }
        let (text, same) = fold::fold(&written);
        self.text += &text;
        let own = self.functions.values_mut();
        for name in own.chain(names.iter_mut().map(|it| &mut it.0)) {
            // An export keeps its name, which is that of a function too.
            if let Some(it) = same.get(name) {
                name.clone_from(it);
            }
        }
        Ok(names)
    }

    /// Ends the library's module, and starts another one that can take functions from it.
    pub fn share(&mut self) {
        let mut functions = std::mem::take(&mut self.functions);
        functions.retain(|(it, _), _| is_shared(self.path(*it)));
        let statics = std::mem::take(&mut self.statics).into_iter();
        self.shared = Some(Shared {
            functions,
            known: std::mem::take(&mut self.known),
            statics: statics
                .map(|(path, (name, var))| (path, (name, var, self.vars.key(&[var]))))
                .collect(),
            constants: std::mem::take(&mut self.constants),
            text: std::mem::take(&mut self.text),
        });
        self.limbs.clear();
        self.names.clear();
        self.is_library = false;
    }

    /// Finds what the pointers of a function lead to, and writes it if there is an item to write.
    fn body(
        &mut self,
        instance: MonoFuncId,
        vars: &[Var],
        item: Option<(&Item, &mut Vec<Written>)>,
    ) -> Result<()> {
        let own = self.function_of(instance)?;
        let signature = self.signature(instance)?;
        if own.kind != FuncKind::Body {
            let lines = self.special(&own.kind, vars)?;
            if let Some((item, written)) = item {
                let known = self.known(instance)?;
                let mut rest = vars;
                let (mut parts, mut names) = (Vec::new(), Vec::new());
                for (local, &ty) in signature.parameters.iter().enumerate() {
                    let form = self.form(ty)?;
                    let (own, more) = rest.split_at(form.pointers);
                    rest = more;
                    for (number, &part) in form.parts.iter().enumerate() {
                        names.push(parameter(local, number));
                        parts.push((part, own));
                    }
                }
                let mut declared = Vec::new();
                for ((name, (part, vars)), range) in names.iter().zip(parts).zip(&known.parameters)
                {
                    let (ty, _) = self.declared(part, vars, range.is_plain())?;
                    declared.push(format!("{name}: {ty}"));
                }
                self.write(own, (item, written), &declared, (rest, &known), &lines)?;
            }
            return Ok(());
        }
        let scope = &own.scope;
        scope.check_terms()?;
        let mut locals = Vec::new();
        for ty in &scope.locals {
            let ty = ty.clone()?;
            self.form(ty)?;
            locals.push(ty);
        }
        let statements = own.source.body.as_ref().map_err(Clone::clone)?;

        let flow = self.flow(own)?;
        let mut leads = Vec::new();
        for &(local, _) in &flow.variables {
            leads.push(self.fresh_of(locals[local])?);
        }
        let mut given = vars;
        for &variable in &flow.parameters {
            for &var in &leads[variable] {
                let (first, rest) = given
                    .split_first()
                    .ok_or("a parameter has other pointers")?;
                self.vars.unify(var, *first)?;
                given = rest;
            }
        }
        let mut body = Body {
            path: own.path,
            scope,
            locals,
            flow: flow.clone(),
            plain: HashMap::new(),
            vars: leads,
            result: signature.result,
            result_vars: given.to_vec(),
            known: None,
            scopes: Vec::new(),
            labels: 0,
            lines: Lines::default(),
            facts: Facts::default(),
            lanes: None,
            emitter: self,
        };
        body.run(statements)?;
        let Some(item) = item else {
            return Ok(());
        };
        let known = body.emitter.known(instance)?;
        body.known = Some(known.clone());
        body.run(statements)?;
        let (mut names, mut declared) = (Vec::new(), Vec::new());
        for (index, &variable) in flow.parameters.iter().enumerate() {
            let form = body.emitter.form(body.locals[index])?;
            for (number, &part) in form.parts.iter().enumerate() {
                let is_number = known.is_number(variable, number);
                let (ty, _) = body
                    .emitter
                    .declared(part, &body.vars[variable], is_number)?;
                let name = body.variable(variable, number);
                declared.push(format!("{name}: {ty}"));
                names.push(name);
            }
        }
        let lines = body.lines.print(&names);
        self.write(own, item, &declared, (given, &known), &lines)
    }

    /// Adds a function with this body to those that are written. `gives` has what the pointers of its result lead to.
    fn write(
        &mut self,
        own: &MonoFunc,
        (item, written): (&Item, &mut Vec<Written>),
        declared: &[String],
        (gives, known): (&[Var], &Known),
        lines: &str,
    ) -> Result<()> {
        let form = self.form(own.signature.clone()?.result)?;
        let mut results = Vec::new();
        for (&part, range) in form.parts.iter().zip(&known.result) {
            let (ty, _) = self.declared(part, gives, range.is_plain())?;
            results.push(ty);
        }
        let result = match &results[..] {
            [] => "void".to_string(),
            [one] => one.clone(),
            all => format!("[{}]", all.join(", ")),
        };
        if lines.contains(rattle_ir::typed::facts::ADDRESS) {
            return Err("no translation for an address as a number".into());
        }
        written.push(Written {
            name: item.name.clone(),
            path: format!("{}{}", own.path, self.types.names(&own.arguments)),
            is_export: item.is_export,
            text: format!("({}): {result} {{\n{lines}}}\n", declared.join(", ")),
        });
        Ok(())
    }

    /// The body of a function that isn't translated from its MIR, and what its pointers lead to.
    fn special(&mut self, kind: &FuncKind, vars: &[Var]) -> Result<String> {
        let operation = match kind {
            FuncKind::Hook(RuntimeHook::HasKept) => return Ok("\treturn false;\n".into()),
            FuncKind::Hook(RuntimeHook::SkipValid) => return Ok("\treturn 0;\n".into()),
            FuncKind::Heap(it) => *it,
            it => return Err(format!("nothing writes a function that is {it:?}")),
        };
        // The first parameter is `&self`, and the result is a `Result<raw_pointer, AllocError>`. A size is before its alignment,
        // and that of the old block before the new one's.
        let own = |pointer: Var, emitter: &mut Self| -> Result<Option<(Unit, String)>> {
            emitter.vars.count(pointer);
            let Some(unit) = emitter.vars.target(pointer).map(|it| it.unit.clone()) else {
                return Ok(None);
            };
            let zeros = unit.zeros().join(", ");
            Ok(Some((unit, zeros)))
        };
        let new = |unit: &Unit, zeros: &str, size: &str| {
            let count = format!("rs.units({size}, {})", unit.bytes);
            match unit.leaf().and_then(array_type) {
                Some(array) => format!("new {array}({count})"),
                None if unit.is_numbers() => format!("rs.repeatNumbers({count}, [{zeros}])"),
                None => format!("rs.repeat({count}, [{zeros}])"),
            }
        };
        let unknown = "\tthrow rs.abort(\"memory that nothing says the type of\");\n".to_string();
        match (operation, vars) {
            (HeapOp::Allocate | HeapOp::AllocateZeroed, [_, block]) => {
                let Some((unit, zeros)) = own(*block, self)? else {
                    return Ok(unknown);
                };
                if operation == HeapOp::AllocateZeroed && unit.has_tag() {
                    return Err("no translation for an enum in memory of zeros".into());
                }
                Ok(format!(
                    "\treturn [0, {}, 0];\n",
                    new(&unit, &zeros, &parameter(1, 0))
                ))
            }
            (HeapOp::Reallocate, [_, old, block]) => {
                self.vars.unify(*old, *block)?;
                let Some((unit, zeros)) = own(*block, self)? else {
                    return Ok(unknown);
                };
                let (from, start) = (parameter(1, 0), parameter(1, 1));
                let (old, new_size) = (parameter(2, 0), parameter(3, 0));
                let slots = unit.slots;
                let count = format!(
                    "Math.min(rs.units({old}, {0}), rs.units({new_size}, {0}))",
                    unit.bytes
                );
                Ok(format!(
                    "\tconst block = {};\n\trs.copy(block, 0, {from}, {start}, {count} * {slots});\n\treturn [0, block, 0];\n",
                    new(&unit, &zeros, &new_size)
                ))
            }
            // The garbage collector frees it.
            (HeapOp::Deallocate, [_, _]) => Ok(String::new()),
            (it, _) => Err(format!(
                "no translation for the allocator's `{}` with other pointers",
                it.name()
            )),
        }
    }

    /// The text of a number of bytes as slots of what a pointer leads to.
    pub fn slots(
        &mut self,
        var: Var,
        bytes: &Sum,
        lines: &Lines,
        is_final: bool,
    ) -> Result<String> {
        if bytes.terms.is_empty() && bytes.more == 0 {
            return Ok("0".into());
        }
        let Some(unit) = self.vars.target(var).map(|it| &it.unit) else {
            return match is_final {
                true => {
                    Err("no translation for a size of memory that nothing says the type of".into())
                }
                false => Ok("0".into()),
            };
        };
        let slots = unit.slots as i64;
        let own = unit.bytes as i64;
        let mut texts = Vec::new();
        for (name, times) in &bytes.terms {
            texts.push(match (times % own, times / own * slots) {
                (0, 1) => index(name, lines),
                (0, times) => format!("{} * {times}", index(name, lines)),
                _ => format!(
                    "rs.units({} * {times}, {own}) * {slots}",
                    index(name, lines)
                ),
            });
        }
        if bytes.more % own != 0 {
            return Err("no translation for a part of a value in memory".into());
        }
        match bytes.more / own * slots {
            0 if !texts.is_empty() => {}
            it if it < 0 => texts.push(format!("({it})")),
            it => texts.push(it.to_string()),
        }
        Ok(texts.join(" + "))
    }

    // ---- Constants

    /// The name of a constant for an integer past 2^53, so that each use needn't make it again.
    pub fn limbs(&mut self, value: String) -> String {
        let next = self.limbs.len();
        let constants = &mut self.constants;
        let name = self.limbs.entry(value).or_insert_with_key(|value| {
            let name = format!("K{next}");
            let _ = writeln!(constants, "const {name}: rs.Wide = {value};");
            name
        });
        name.clone()
    }

    /// All zeros, which a program can only read where that is a value of the type.
    pub fn zero(&mut self, ty: Id) -> Result<Value> {
        let form = self.form(ty)?;
        let vars = self.fresh_of(ty)?;
        let mut parts = Vec::new();
        for &part in &form.parts {
            parts.push(match part {
                Part::Leaf(leaf) => leaf.zero().to_string(),
                Part::Block(_) | Part::Array(..) => "rs.NOWHERE".into(),
                Part::Index => "0".into(),
            });
        }
        Ok(Value::new(ty, parts, vars))
    }

    /// The text of a new block with the zeros of a type.
    pub fn zeros(&mut self, form: &Form) -> Result<String> {
        // Its layout says no more than the slots here.
        let Some(unit) = Unit::of(form, 0) else {
            return Ok("rs.NOWHERE".into());
        };
        let zeros = unit.zeros();
        let times = form.slots / zeros.len() as u64;
        if form.slots <= LITERAL {
            return Ok(format!(
                "[{}]",
                vec![zeros.join(", "); times as usize].join(", ")
            ));
        }
        Ok(
            match crate::form::uniform(&form.items).and_then(array_type) {
                Some(array) => format!("new {array}({})", form.slots),
                None if unit.is_numbers() => {
                    format!("rs.repeatNumbers({times}, [{}])", zeros.join(", "))
                }
                None => format!("rs.repeat({times}, [{}])", zeros.join(", ")),
            },
        )
    }

    pub fn scalar(&mut self, bits: u128, ty: Id) -> Result<Value> {
        let own = self.types.get(ty).clone();
        let mut vars = Vec::new();
        let parts = match (Leaf::of(&own), &own) {
            (Some(Leaf::Bool), _) if bits < 2 => vec![(bits == 1).to_string()],
            (Some(Leaf::Small(int) | Leaf::Wide(int)), _) => match ops::integer(int, bits)? {
                Literal::Number(it) => vec![it],
                Literal::Limbs(it) => vec![self.limbs(it)],
            },
            (Some(Leaf::Float(format)), ty) => {
                vec![ops::float_literal(
                    format,
                    bits,
                    matches!(ty, Type::Float(_)),
                )?]
            }
            (_, Type::RawPointer) if bits < 1 << 53 => {
                vars.push(self.vars.fresh());
                vec!["rs.NOWHERE".into(), bits.to_string()]
            }
            (_, Type::Unit | Type::MaybeUninit(_)) if bits == 0 => return self.zero(ty),
            _ => return Err(format!("{bits} isn't a {}", self.types.name(ty))),
        };
        Ok(Value::constant(ty, parts, vars))
    }

    /// The value of a witness's constant.
    pub fn constant_of(&mut self, statement: &Statement, scope: &Scope, ty: Id) -> Result<Value> {
        match scope.constant(statement)? {
            ConstantTarget::Dispatch(_) => Err("no translation for a constant of a `dyn`".into()),
            ConstantTarget::Number(number) => self.scalar(number.into(), self.types.known.usize),
            ConstantTarget::Static(id) => {
                let own = &self.unit.program[id];
                let form = self.form(ty)?;
                if form.parts.iter().any(|it| matches!(it, Part::Array(..))) {
                    return Err(format!(
                        "no translation for {}, a constant with an array",
                        own.path
                    ));
                }
                let initial = &self.unit.program.source.statics[own.path].initial;
                let (parts, vars) = self.initial(initial, &own.environment)?;
                Ok(Value::constant(ty, parts, vars))
            }
        }
    }

    /// The name of a static's block, and what is in there.
    pub fn static_of(&mut self, id: StaticId) -> Result<(String, Var)> {
        let own = &self.unit.program[id];
        let path = own.path;
        if let Some((name, var)) = self.statics.get(path) {
            return Ok((name.clone(), *var));
        }
        if let Some((name, var, _)) = self.shared.as_ref().and_then(|it| it.statics.get(path)) {
            self.taken.insert(name.clone());
            return Ok((name.clone(), *var));
        }
        let initial = &self.unit.program.source.statics[path].initial;
        let mut write = || -> Result<(String, Var)> {
            let ty = own.ty.clone()?;
            let (slots, vars) = self.initial(initial, &own.environment)?;
            let var = self.vars.fresh_static();
            let library = if self.is_library { "STD" } else { "S" };
            let name = format!("{library}{}_{}", self.statics.len(), short(path));
            let unit = self.unit(ty)?;
            let array = unit.as_ref().and_then(Unit::leaf).and_then(array_type);
            if let Some(unit) = unit {
                self.vars.leads_to(var, Target { unit, vars })?;
            }
            let list = format!("[{}]", slots.join(", "));
            let list = match array {
                None if slots.is_empty() => "rs.NOTHING".into(),
                Some(array) => format!("/* @__PURE__ */ new {array}({list})"),
                None => list,
            };
            // One without slots goes for a block of anything.
            let ty = match slots.is_empty() {
                true => String::new(),
                false => format!(": {}", self.kind(var).ty()),
            };
            let _ = writeln!(
                self.constants,
                "/** `{}` */\nconst {name}{ty} = {list};",
                path.replace("*/", "* /")
            );
            Ok((name, var))
        };
        let found = write().map_err(|error| format!("in the static {path}: {error}"))?;
        self.statics.insert(path.to_string(), found.clone());
        Ok(found)
    }

    /// Each slot of a constant, and what its pointers lead to.
    fn initial(
        &mut self,
        constant: &Constant,
        environment: &Environment,
    ) -> Result<(Vec<String>, Vec<Var>)> {
        Ok(match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                let form = self.form(ty)?;
                if form.parts.iter().any(|it| matches!(it, Part::Array(..))) {
                    return Err("no translation for an array without a value".into());
                }
                let value = self.scalar(*bits, ty)?;
                (value.parts, value.vars)
            }
            Constant::Aggregate(ty, variant, fields) => {
                let ty = self.types.resolve(*ty, environment)?;
                let form = self.form(ty)?;
                let mut values = Vec::new();
                for field in fields {
                    values.push(self.initial(field, environment)?);
                }
                if let Type::Array(..) = self.types.get(ty) {
                    let vars = self.fresh_of(ty)?;
                    let mut slots = Vec::new();
                    for (own, leads) in values {
                        slots.extend(own);
                        for (&a, b) in vars.iter().zip(leads) {
                            self.vars.unify(a, b)?;
                        }
                    }
                    if slots.len() as u64 != form.slots {
                        return Err("a constant array has another number of elements".into());
                    }
                    return Ok((slots, vars));
                }
                // An enum's other variants have zeros.
                let mut slots: Vec<String> = Vec::new();
                for item in &form.items {
                    slots.extend(
                        crate::form::zeros(std::slice::from_ref(item))
                            .iter()
                            .map(|it| it.to_string()),
                    );
                }
                let mut vars = self.fresh_of(ty)?;
                if form.has_tag {
                    slots[0] = variant.to_string();
                }
                let own = form
                    .fields
                    .get(*variant)
                    .ok_or("a constant has no such variant")?;
                if own.len() != values.len() {
                    return Err("a constant has another number of fields".into());
                }
                for (field, (own, leads)) in own.iter().zip(values) {
                    for (at, it) in own.into_iter().enumerate() {
                        slots[field.slot as usize + at] = it;
                    }
                    for (at, it) in leads.into_iter().enumerate() {
                        vars[field.pointer + at] = it;
                    }
                }
                (slots, vars)
            }
            Constant::Bytes(_, 0, bytes) => (bytes.iter().map(u8::to_string).collect(), Vec::new()),
            Constant::Bytes(..) => return Err("an array has the one variant 0".into()),
            Constant::Repeat(ty, count, element) => {
                let ty = self.types.resolve(*ty, environment)?;
                let slots = self.form(ty)?.slots;
                if slots > 1 << 16 {
                    return Err("no translation for so large a constant".into());
                }
                let (own, vars) = self.initial(element, environment)?;
                (vec![own; *count as usize].concat(), vars)
            }
            Constant::Function(..) => {
                return Err("no translation for a pointer to a function".into());
            }
            Constant::Table(_) => return Err("no translation for a `dyn`".into()),
            Constant::Static(path, 0) => {
                let own = self.unit.program.static_id(path)?;
                let (name, var) = self.static_of(own)?;
                (vec![name, "0".into()], vec![var])
            }
            Constant::Static(path, _) => {
                return Err(format!(
                    "no translation for a pointer into the static {path}"
                ));
            }
        })
    }
}
