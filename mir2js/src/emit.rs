//! Writes a program's functions and statics as TypeScript, from its exports on, with every generic argument filled in.
//!
//! A function that doesn't say what its pointers lead to has a copy for each thing that its callers want of it, as it has
//! for each generic argument. Rattle's `allocate` is one: it takes and gives bytes, and here each caller gets a block of
//! what it stores there.

use crate::body::{Body, Kind, Value};
use crate::bounds::{self, Instance, Known};
use crate::facts::{Facts, Sum};
use crate::flow::{self, Flow};
use crate::fold::{self, Written};
use crate::form::{Form, Forms, Leaf, Part, Unit};
use crate::lines::Lines;
use crate::ops::{self, Literal};
use crate::vars::{Target, Var, Vars};
use rattle_ir::layout::{Layout, Width};
use rattle_ir::plant;
use rattle_ir::syntax::{Callee, Constant, Format, Function, Generic, Int, Projection, Term};
use rattle_ir::types::{Environment, HEAP, Held, Id, Result, Type, Types, lookup};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Write;
use std::rc::Rc;

/// Whether Rattle's own heap keeps a freed block of this size. It is only a hint, whose contract allows any answer.
const HAS_KEPT: &str = "heap::alloc::kept::has";
/// A number of bytes from the start that are UTF-8, which it finds with vectors. Its contract asks for no more than that, so
/// 0 is always right, and its caller then goes on without vectors.
const SKIP_VALID: &str = "core::str::utf8::automaton::skip_valid";

/// The most slots that a new block has as a list of them all.
pub const LITERAL: u64 = 16;

/// The types of a function's parameters and of its result, and what all pointers in those lead to.
type Scheme = (Vec<Id>, Id, Vec<Var>);

struct Item {
    name: String,
    instance: Instance,
    vars: Vec<Var>,
    is_export: bool,
}

/// A function for JavaScript to call.
struct Export {
    instance: Instance,
    vars: Vec<Var>,
    /// Its name there, unless something else calls it for JavaScript.
    name: Option<String>,
}

/// What the module of the library has, after which another module can take it from there.
pub struct Shared {
    /// By what each is a translation of. Another module has the same MIR, so it can take any of these for its own.
    functions: HashMap<(Instance, String), String>,
    known: HashMap<Instance, Rc<Known>>,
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

pub struct Emitter<'t, 'p> {
    pub types: &'t mut Types<'p>,
    pub vars: Vars,
    /// Whether to check what Rattle proved.
    pub is_debug: bool,
    /// Whether this is the module that others take functions from.
    pub is_library: bool,
    forms: Forms,
    /// What each function's pointers lead to, and whether that is all known. It isn't while the function calls itself.
    schemes: HashMap<Instance, (Scheme, bool)>,
    /// The functions whose schemes aren't known yet, from the first call on. Some may only wait for others that they call back.
    open: Vec<Instance>,
    /// The first of those that the function at hand gets back to.
    back_to: usize,
    /// What [`Emitter::memory_of`] says of each type.
    memory: HashMap<Id, Option<Var>>,
    flows: HashMap<String, Rc<Flow>>,
    functions: HashMap<(Instance, String), String>,
    /// The ranges in each function, once all exports are there.
    known: HashMap<Instance, Rc<Known>>,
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

/// Whether a function isn't translated from its MIR.
pub fn is_special(path: &str) -> bool {
    path == HAS_KEPT || path == SKIP_VALID || path.starts_with(HEAP)
}

/// The end of a path as a name.
fn short(path: &str) -> String {
    let end = path.rsplit("::").next().unwrap_or(path);
    let is_word = |it: char| if it.is_ascii_alphanumeric() { it } else { '_' };
    end.chars().map(is_word).collect()
}

impl<'t, 'p> Emitter<'t, 'p> {
    pub fn new(types: &'t mut Types<'p>, is_debug: bool) -> Self {
        Emitter {
            types,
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
        self.forms.of(self.types, ty)
    }

    pub fn layout(&mut self, ty: Id) -> Result<Rc<Layout>> {
        self.types.layout(ty, Width::Bits64)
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
                lengths = plant!(
                    lengths[field.part..field.part + count].to_vec(),
                    "js-length-of-a-field" => vec![true; count]
                );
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
            Part::Leaf(Leaf::Object) => ("rs.Slot", "0"),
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

    pub fn function_of(&self, path: &str) -> Result<&'p Function> {
        let program = self.types.program;
        program.functions.get(path).ok_or_else(|| {
            match path.starts_with('#') {
                // No crate has it, so it has only a number.
                true => "no translation for a call of foreign code".into(),
                false => format!("the function {path} isn't in the input"),
            }
        })
    }

    /// The types of a function's parameters, and of its result.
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
            generics
                .iter()
                .map(|it| match it {
                    Generic::Known(term) => lookup(environment, *term),
                    _ => Err("no translation for a `dyn`".into()),
                })
                .collect()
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

    pub fn flow(&mut self, path: &str) -> Result<Rc<Flow>> {
        if let Some(it) = self.flows.get(path) {
            return Ok(it.clone());
        }
        let function = self.function_of(path)?;
        let statements = function.body.as_ref().map_err(Clone::clone)?;
        let it = Rc::new(flow::flow(function, statements)?);
        self.flows.insert(path.to_string(), it.clone());
        Ok(it)
    }

    /// The ranges in a function that some export calls.
    pub fn known(&self, instance: &Instance) -> Result<Rc<Known>> {
        let it = self.known.get(instance).cloned();
        it.ok_or_else(|| format!("nothing is known of a call of {}", instance.0))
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
            let mut vars = Vec::new();
            for &ty in parameters.iter().chain([&result]) {
                vars.extend(self.fresh_of(ty)?);
            }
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
            self.back_to = self
                .back_to
                .min(at.ok_or("an unknown function isn't open")?);
            vars
        };
        Ok((parameters, result, vars))
    }

    /// Where an error is. That of a function that this one calls already says so.
    fn within(&self, (path, arguments): &Instance, error: String) -> String {
        match error.starts_with("in ")
            && error.contains(": ")
            && !error.starts_with("in a call")
            && !error.starts_with("in what")
        {
            true => error,
            false => format!("in {path}{}: {error}", self.types.names(arguments)),
        }
    }

    /// The name of a function whose pointers lead to these, and what it takes and gives. It adds the function to the output,
    /// unless the library has it.
    pub fn function(&mut self, instance: &Instance, vars: &[Var]) -> Result<(String, Rc<Known>)> {
        if let Some(shared) = &self.shared {
            let key = (instance.clone(), self.vars.key(vars));
            let found = plant!(
                shared.functions.get(&key),
                // One for memory of another type, which is an array of numbers for TypeScript all the same.
                "js-other-memory" => {
                    let of = |int: Int| {
                        let is_it = |ty: &Id| *self.types.get(*ty) == Type::Int(int);
                        let memory = self.memory.iter().find(|(ty, _)| is_it(ty));
                        memory.and_then(|it| *it.1).map(|it| self.vars.key(&[it]))
                    };
                    let [Some(bytes), Some(others)] = [Int::U8, Int::I8].map(of) else {
                        return Err("no memory of bytes and of others".into());
                    };
                    let other = (key.0.clone(), key.1.replace(&bytes, &others));
                    shared.functions.get(&other).or(shared.functions.get(&key))
                }
            );
            if let Some(name) = found {
                self.taken.insert(name.clone());
                return Ok((name.clone(), shared.known[instance].clone()));
            }
        }
        let known = self.known(instance)?;
        Ok((self.request(instance, vars, None)?, known))
    }

    /// Adds a function that JavaScript can call by this name, itself or through a [shell](crate::shell).
    pub fn export(&mut self, path: &str, arguments: &[Id], name: &str) -> Result<Scheme> {
        let scheme = self.scheme(path, arguments)?;
        // Another export may look at what this one leaves in memory.
        let mut vars = &scheme.2[..];
        let mut known = HashMap::new();
        for &ty in scheme.0.iter().chain([&scheme.1]) {
            let (own, rest) = vars.split_at(self.form(ty)?.pointers);
            self.lead_by_type(ty, own, &mut known)?;
            vars = rest;
        }
        if !self.names.insert(name.to_string()) {
            return Err(format!("two exports have the name {name}"));
        }
        self.exports.push(Export {
            instance: (path.to_string(), arguments.to_vec()),
            vars: scheme.2.clone(),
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
        instance: &Instance,
        vars: &[Var],
        export: Option<&str>,
    ) -> Result<String> {
        // What this caller learns later is no matter of the function.
        let vars = self.vars.copy(vars);
        let key = (instance.clone(), self.vars.key(&vars));
        if let Some(name) = self.functions.get(&key) {
            return Ok(name.clone());
        }
        let library = if self.is_library { "std" } else { "f" };
        let name = match export {
            Some(name) => name.to_string(),
            None => format!("{library}{}_{}", self.functions.len(), short(&instance.0)),
        };
        self.functions.insert(key, name.clone());
        self.queue.push_back(Item {
            name: name.clone(),
            instance: instance.clone(),
            vars,
            is_export: export.is_some(),
        });
        Ok(name)
    }

    /// Writes all exports and all that they call, after which there can't be another export. It gives the name of each, in
    /// order, and what it takes and gives.
    pub fn finish(&mut self) -> Result<Vec<(String, Rc<Known>)>> {
        let exports = std::mem::take(&mut self.exports);
        let instances: Vec<Instance> = exports.iter().map(|it| it.instance.clone()).collect();
        // Another module can call all that the library shares, with any numbers.
        let is_library = self.is_library;
        let is_any = |path: &str| plant!(is_library && is_shared(path), "js-own-callers" => false);
        self.known = bounds::find(self, &instances, is_any)
            .map_err(|error| format!("in the ranges of integers: {error}"))?;
        self.vars.settle();
        let mut names = Vec::new();
        for it in &exports {
            let name = self.request(&it.instance, &it.vars, it.name.as_deref())?;
            names.push((name, self.known(&it.instance)?));
        }
        let mut written = Vec::new();
        while let Some(item) = self.queue.pop_front() {
            let before = self.vars.key(&item.vars);
            self.body(&item.instance, &item.vars, Some((&item, &mut written)))
                .map_err(|error| self.within(&item.instance, error))?;
            if self.vars.key(&item.vars) != before {
                let error = "its callers don't know what one of its pointers leads to".to_string();
                return Err(self.within(&item.instance, error));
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
        functions.retain(|((path, _), _), _| is_shared(path));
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
        instance: &Instance,
        vars: &[Var],
        item: Option<(&Item, &mut Vec<Written>)>,
    ) -> Result<()> {
        let (path, arguments) = instance;
        let function = self.function_of(path)?;
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        if let Some(error) = environment.iter().find_map(|it| it.as_ref().err()) {
            return Err(format!("a term has no value: {error}"));
        }
        let mut locals = Vec::new();
        for &ty in &function.locals {
            let ty = self.types.resolve(ty, &environment)?;
            self.form(ty)?;
            locals.push(ty);
        }
        let result = self.types.resolve(function.result, &environment)?;
        let statements = function.body.as_ref().map_err(Clone::clone)?;

        let flow = self.flow(path)?;
        let mut own = Vec::new();
        for &(local, _) in &flow.variables {
            own.push(self.fresh_of(locals[local])?);
        }
        let mut given = vars;
        for &variable in &flow.parameters {
            for &var in &own[variable] {
                let (first, rest) = given
                    .split_first()
                    .ok_or("a parameter has other pointers")?;
                self.vars.unify(var, *first)?;
                given = rest;
            }
        }
        let special = self.special(path, vars, &flow)?;
        let mut names = Vec::new();
        let mut declared = Vec::new();
        let mut body = Body {
            path,
            environment,
            locals,
            flow: flow.clone(),
            plain: HashMap::new(),
            vars: own,
            result,
            result_vars: given.to_vec(),
            known: None,
            scopes: Vec::new(),
            labels: 0,
            lines: Lines::default(),
            facts: Facts::default(),
            lanes: None,
            emitter: self,
        };
        if special.is_none() {
            body.run(statements)?;
        }
        let Some((item, written)) = item else {
            return Ok(());
        };
        let known = body.emitter.known(instance)?;
        body.known = Some(known.clone());
        if special.is_none() {
            body.run(statements)?;
        }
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
        let form = body.emitter.form(result)?;
        let mut results = Vec::new();
        for (&part, range) in form.parts.iter().zip(&known.result) {
            let is_number = range.is_plain();
            let (ty, _) = body.emitter.declared(part, &body.result_vars, is_number)?;
            results.push(ty);
        }
        let result = match &results[..] {
            [] => "void".to_string(),
            [one] => one.clone(),
            all => format!("[{}]", all.join(", ")),
        };
        let lines = match special {
            Some(it) => it,
            None => body.lines.print(&names),
        };
        if lines.contains(crate::body::ADDRESS) {
            return Err("no translation for an address as a number".into());
        }
        let own = body.emitter.types.names(arguments);
        written.push(Written {
            name: item.name.clone(),
            path: format!("{path}{own}"),
            is_export: item.is_export,
            text: format!("({}): {result} {{\n{lines}}}\n", declared.join(", ")),
        });
        Ok(())
    }

    /// The body of a function that isn't translated from its MIR, and what its pointers lead to.
    fn special(&mut self, path: &str, vars: &[Var], flow: &Flow) -> Result<Option<String>> {
        let name = |parameter: usize, part: usize| {
            let (local, _) = flow.variables[flow.parameters[parameter]];
            match part {
                0 => format!("_{local}"),
                _ => format!("_{local}_{part}"),
            }
        };
        if path == HAS_KEPT {
            return Ok(Some("\treturn false;\n".into()));
        }
        if path == SKIP_VALID {
            return Ok(Some("\treturn 0;\n".into()));
        }
        let Some(operation) = path.strip_prefix(HEAP) else {
            return Ok(None);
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
            ("allocate" | "allocate_zeroed", [_, block]) => {
                let Some((unit, zeros)) = own(*block, self)? else {
                    return Ok(Some(unknown));
                };
                if operation == "allocate_zeroed" && unit.has_tag() {
                    return Err("no translation for an enum in memory of zeros".into());
                }
                Ok(Some(format!(
                    "\treturn [0, {}, 0];\n",
                    new(&unit, &zeros, &name(1, 0))
                )))
            }
            ("reallocate", [_, old, block]) => {
                self.vars.unify(*old, *block)?;
                let Some((unit, zeros)) = own(*block, self)? else {
                    return Ok(Some(unknown));
                };
                let (from, start) = (name(1, 0), name(1, 1));
                let (old, new_size) = (name(2, 0), name(3, 0));
                let slots = unit.slots;
                let count = format!(
                    "Math.min(rs.units({old}, {0}), rs.units({new_size}, {0}))",
                    unit.bytes
                );
                Ok(Some(format!(
                    "\tconst block = {};\n\trs.copy(block, 0, {from}, {start}, {count} * {slots});\n\treturn [0, block, 0];\n",
                    new(&unit, &zeros, &new_size)
                )))
            }
            // The garbage collector frees it.
            ("deallocate", [_, _]) => Ok(Some(String::new())),
            _ => Err(format!("no translation for the allocator's `{operation}`")),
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
        let slots = plant!(unit.slots, "js-copy-size" => 1) as i64;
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
                let form = self.form(ty)?;
                if form.parts.iter().any(|it| matches!(it, Part::Array(..))) {
                    return Err(format!(
                        "no translation for {path}, a constant with an array"
                    ));
                }
                let (parts, vars) = self.initial(&item.initial, &environment)?;
                Ok(Value::constant(ty, parts, vars))
            }
        }
    }

    fn terms(&mut self, terms: &[Term]) -> Environment {
        let mut environment = Vec::new();
        self.types.add_terms(terms, &mut environment, 0);
        environment
    }

    /// The name of a static's block, and what is in there.
    pub fn static_of(&mut self, path: &str) -> Result<(String, Var)> {
        if let Some((name, var)) = self.statics.get(path) {
            return Ok((name.clone(), *var));
        }
        if let Some((name, var, _)) = self.shared.as_ref().and_then(|it| it.statics.get(path)) {
            self.taken.insert(name.clone());
            return Ok((name.clone(), *var));
        }
        let item = self.types.program.statics.get(path);
        // An item of Rattle's runtime, such as its arguments, is in no crate, so it has only a number.
        let item = item.ok_or(format!("no translation for the static {path}"))?;
        let mut write = || -> Result<(String, Var)> {
            let environment = self.terms(&item.terms);
            let ty = self.types.resolve(item.ty, &environment)?;
            let (slots, vars) = self.initial(&item.initial, &environment)?;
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
                let (name, var) = self.static_of(path)?;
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
