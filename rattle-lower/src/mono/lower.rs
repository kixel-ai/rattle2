//! Finds all that the entries of a program reach.

use super::effects::EffectTable;
use super::{
    Arm, CallTarget, ConstantTarget, Dispatch, DispatchArm, DispatchId, FuncKind, Item,
    LoweredUnit, Method, MonoDispatch, MonoFunc, MonoFuncId, MonoProgram, MonoSignature,
    MonoStatic, Purpose, Request, Scope, StaticId, ThreadLocalId, VTable, VTableId, kind_of,
    no_static, table,
};
use crate::export::ExportSchema;
use rattle_ir::arms::{self, Instance};
use rattle_ir::layout::Abi;
use rattle_ir::syntax::{
    Callee, Constant, Function, Generic, Opened, Operand, Rvalue, Statement, Term, Vector,
};
use rattle_ir::types::{Environment, Held, Id, Result, Type, Types, lookup, pick};
use std::collections::{HashMap, HashSet, VecDeque};

/// Lowers a program from its exports and the entries of the request on. `types` are those that the exports were made with, and know
/// which the backend [hides](Types::hide).
pub fn lower<'p>(
    types: Types<'p>,
    mut exports: ExportSchema<'p>,
    request: &Request,
) -> LoweredUnit<'p> {
    let mut types = types;
    if let Some(binding) = exports.binding {
        for name in &binding.opaque {
            types.hide(name);
        }
    }
    exports.derive_heap(&types);
    let mut lowerer = Lowerer {
        types,
        request,
        exports: &exports,
        functions: Vec::new(),
        known: HashMap::new(),
        dispatches: Vec::new(),
        dispatch_ids: HashMap::new(),
        statics: Vec::new(),
        static_ids: HashMap::new(),
        thread_locals: Vec::new(),
        thread_local_ids: HashMap::new(),
        tables: Vec::new(),
        table_ids: HashMap::new(),
        listed: None,
        compares_tables: false,
        fits: HashSet::new(),
        queue: VecDeque::new(),
        dependencies: Ok(()),
    };
    for (path, arguments) in exports.instances().iter().chain(request.entries) {
        let result = lowerer.function(path, arguments);
        lowerer.record(result);
    }
    let items = lowerer.run();
    let compares = match lowerer.compares_tables {
        true => lowerer.check_types_differ(),
        false => Ok(()),
    };
    let source = lowerer.types.program;
    exports.name_types(&mut lowerer.types);
    let (types, layouts) = table::freeze(lowerer.types);
    let program = MonoProgram {
        source,
        types,
        functions: lowerer.functions,
        dispatches: lowerer.dispatches,
        statics: lowerer.statics,
        thread_locals: lowerer.thread_locals,
        tables: lowerer.tables,
        known: lowerer.known,
        table_ids: lowerer.table_ids,
        items,
        compares,
    };
    let dependencies = lowerer.dependencies;
    let effects = EffectTable::new(&program);
    exports.settle(&program, &effects);
    LoweredUnit {
        program,
        layouts,
        effects,
        exports,
        dependencies,
    }
}

struct Lowerer<'r, 'p> {
    types: Types<'p>,
    request: &'r Request<'r>,
    exports: &'r ExportSchema<'p>,
    functions: Vec<MonoFunc<'p>>,
    known: HashMap<Instance, Result<MonoFuncId>>,
    dispatches: Vec<MonoDispatch>,
    dispatch_ids: HashMap<Dispatch, DispatchId>,
    statics: Vec<MonoStatic<'p>>,
    static_ids: HashMap<&'p str, StaticId>,
    thread_locals: Vec<MonoStatic<'p>>,
    thread_local_ids: HashMap<&'p str, ThreadLocalId>,
    /// Every witness that has a table.
    tables: Vec<VTable>,
    table_ids: HashMap<Id, Result<VTableId>>,
    /// How many tables there were when the item at hand first listed them. It may add one after that.
    listed: Option<usize>,
    compares_tables: bool,
    /// The functions that `arms::fits` found to use each witness as one of its own trait.
    fits: HashSet<Instance>,
    queue: VecDeque<Item>,
    dependencies: Result<()>,
}

impl<'p> Lowerer<'_, 'p> {
    // Dependencies with no dedicated slot (entries, pointers, initializers, storage).
    fn record<T>(&mut self, result: Result<T>) {
        if self.dependencies.is_ok() {
            self.dependencies = result.map(|_| ());
        }
    }

    fn value(&mut self, ty: rattle_ir::syntax::Ty, environment: &Environment) -> Result<Id> {
        let id = self.types.resolve(ty, environment)?;
        for abi in Abi::ALL {
            self.types.layout(id, abi)?;
        }
        Ok(id)
    }

    /// Reads each item that is asked for, and again each that listed the tables before there were all.
    fn run(&mut self) -> Vec<Item> {
        let mut read: Vec<(Item, Option<usize>)> = Vec::new();
        loop {
            while let Some(item) = self.queue.pop_front() {
                let tables = self.read(item);
                read.push((item, tables));
            }
            let count = self.tables.len();
            let mut is_done = true;
            for (item, tables) in &mut read {
                if tables.is_some_and(|it| it < count) {
                    *tables = self.read(*item);
                    is_done = false;
                }
            }
            if is_done {
                return read.into_iter().map(|it| it.0).collect();
            }
        }
    }

    /// Finds what an item asks for, and gives how many tables there were when it listed them, if it does.
    fn read(&mut self, item: Item) -> Option<usize> {
        self.listed = None;
        match item {
            Item::Function(id) => {
                let own = &self.functions[id.0];
                let (source, arguments) = (own.source, own.arguments.clone());
                if own.kind == FuncKind::Body {
                    self.functions[id.0].scope = self.body(source, &arguments);
                }
            }
            Item::Dispatch(id) => {
                let dispatch = self.dispatches[id.0].dispatch.clone();
                self.dispatches[id.0].arms = self.dispatch_arms(&dispatch);
            }
            Item::Static(id) => {
                let own = &self.statics[id.0];
                let (path, environment) = (own.path, own.environment.clone());
                let result = self.initial(&self.types.program.statics[path].initial, &environment);
                self.record(result.map_err(|error| format!("{path}: {error}")));
            }
            Item::ThreadLocal(_) => {}
        }
        self.listed
    }

    // ---- What an item can ask for

    fn function(&mut self, path: &str, arguments: &[Id]) -> Result<MonoFuncId> {
        let key = (path.to_string(), arguments.to_vec());
        if let Some(it) = self.known.get(&key) {
            return it.clone();
        }
        let next = MonoFuncId(self.functions.len());
        let own = self.types.program.function(path).and_then(|it| {
            match arguments.iter().any(|&it| self.types.nests_too_deeply(it)) {
                true => Err(format!(
                    "no translation for {path}, which needs a copy for each of endless types"
                )),
                false => Ok(it),
            }
        });
        let found = own.map(|(path, source)| {
            let signature = self.signature(path, arguments);
            self.functions.push(MonoFunc {
                path,
                arguments: arguments.to_vec(),
                source,
                kind: kind_of(path, self.types.program, self.request, self.exports),
                signature,
                scope: Scope::default(),
            });
            self.queue.push_back(Item::Function(next));
            next
        });
        self.known.insert(key, found.clone());
        found
    }

    fn signature(&mut self, path: &str, arguments: &[Id]) -> Result<MonoSignature> {
        let (parameters, result) = self.types.signature(path, arguments)?;
        Ok(MonoSignature { parameters, result })
    }

    fn dispatch(&mut self, dispatch: Dispatch) -> DispatchId {
        if let Some(&it) = self.dispatch_ids.get(&dispatch) {
            return it;
        }
        let next = DispatchId(self.dispatches.len());
        self.dispatch_ids.insert(dispatch.clone(), next);
        self.dispatches.push(MonoDispatch {
            dispatch,
            arms: Ok(Vec::new()),
        });
        self.queue.push_back(Item::Dispatch(next));
        next
    }

    fn table(&mut self, witness: Id) -> Result<VTableId> {
        if let Some(it) = self.table_ids.get(&witness) {
            return it.clone();
        }
        // A trait's first part is its `Self`.
        let ty = self.types.part(witness, 0, 0);
        let found = ty.and_then(|ty| {
            if let Type::Witness(..) | Type::Const(_) = self.types.get(ty) {
                let name = self.types.name(witness);
                return Err(format!("the table of {name} has no type"));
            }
            self.tables.push(VTable { witness, ty });
            Ok(VTableId(self.tables.len() - 1))
        });
        self.table_ids.insert(witness, found.clone());
        found
    }

    fn static_id(&mut self, path: &str) -> Result<StaticId> {
        if let Some(&it) = self.static_ids.get(path) {
            return Ok(it);
        }
        let program = self.types.program;
        let own = program.statics.get_key_value(path);
        let (path, own) = own.ok_or_else(|| no_static(program, path))?;
        let id = StaticId(self.statics.len());
        let made = self.memory(path, &own.terms, own.ty);
        self.statics.push(made);
        self.static_ids.insert(path, id);
        self.queue.push_back(Item::Static(id));
        Ok(id)
    }

    fn thread_local(&mut self, path: &str) -> Result<()> {
        let program = self.types.program;
        let Some((path, own)) = program.thread_locals.get_key_value(path) else {
            return Err(format!("the thread local {path} isn't in the input"));
        };
        if self.thread_local_ids.contains_key(path.as_str()) {
            return Ok(());
        }
        let id = ThreadLocalId(self.thread_locals.len());
        let made = self.memory(path, &own.terms, own.ty);
        self.thread_locals.push(made);
        self.thread_local_ids.insert(path, id);
        self.queue.push_back(Item::ThreadLocal(id));
        Ok(())
    }

    fn memory(
        &mut self,
        path: &'p str,
        terms: &[Term],
        ty: rattle_ir::syntax::Ty,
    ) -> MonoStatic<'p> {
        let mut environment = Vec::new();
        self.types.add_terms(terms, &mut environment, 0);
        MonoStatic {
            path,
            ty: self.types.resolve(ty, &environment),
            environment,
        }
    }

    /// Asks for all that a constant leads to.
    fn initial(&mut self, constant: &Constant, environment: &Environment) -> Result<Id> {
        Ok(match constant {
            Constant::Scalar(_, ty) | Constant::Bytes(ty, ..) => self.value(*ty, environment)?,
            Constant::Aggregate(ty, _, fields) => {
                for it in fields {
                    self.initial(it, environment)?;
                }
                self.value(*ty, environment)?
            }
            Constant::Repeat(ty, count, element) => {
                let array = self.value(*ty, environment)?;
                let &Type::Array(own, len) = self.types.get(array) else {
                    return Err("a repeated constant isn't an array".into());
                };
                // Rust still emits the element expression when the array occupies zero bytes.
                let found = self.initial(element, environment)?;
                if len != *count || !self.are_same(&[own], &[found]) {
                    return Err("a repeated constant has another length or element type".into());
                }
                array
            }
            Constant::Function(path, arguments) => {
                self.function(path, &pick(environment, arguments)?)?;
                self.types.intern(Type::RawPointer)
            }
            Constant::Table(term) => {
                self.table(lookup(environment, *term)?)?;
                self.types.intern(Type::RawPointer)
            }
            Constant::Static(path, _) => {
                self.static_id(path)?;
                self.types.intern(Type::RawPointer)
            }
        })
    }

    // ---- Tables

    /// The tables that can be where one of this trait is asked for, with the witness of the trait in each.
    fn candidates(&mut self, trait_name: &str, part: Option<usize>) -> Result<Vec<(VTableId, Id)>> {
        self.listed.get_or_insert(self.tables.len());
        let mut found = Vec::new();
        for number in 0..self.tables.len() {
            let table = self.tables[number].witness;
            let witness = match part {
                None => table,
                // Another trait may have fewer parts, or something else there.
                Some(index) => match self.types.part(table, index, 0) {
                    Ok(it) if matches!(self.types.get(it), Type::Witness(..)) => it,
                    _ => continue,
                },
            };
            if self.types.trait_of(witness)? == trait_name {
                found.push((VTableId(number), witness));
            }
        }
        Ok(found)
    }

    fn dispatch_arms(&mut self, dispatch: &Dispatch) -> Result<Vec<(VTableId, DispatchArm)>> {
        let Dispatch {
            trait_name,
            part,
            purpose,
        } = dispatch;
        let mut arms = Vec::new();
        for (table, witness) in self.candidates(trait_name, *part)? {
            let method = match purpose {
                Purpose::Constant(index, ty) => {
                    let found = self.constant(witness, trait_name, *index, *ty)?;
                    arms.push((table, DispatchArm::Constant(found)));
                    continue;
                }
                Purpose::Call(it) | Purpose::Pointer(it) => it,
            };
            let own = self
                .types
                .method(witness, trait_name, method.index, &method.more)?;
            let (path, arguments) = own;
            if let Purpose::Call(_) = purpose {
                let own = self.signature(&path, &arguments)?;
                // A call with other types would be undefined, so this table never gets here.
                if !self.are_same(&own.parameters, &method.parameters)
                    || !self.are_same(&[own.result], &[method.result])
                {
                    continue;
                }
            }
            let function = self.function(&path, &arguments)?;
            arms.push((table, DispatchArm::Function(function)));
        }
        Ok(arms)
    }

    fn are_same(&mut self, left: &[Id], right: &[Id]) -> bool {
        let is_pointer =
            |it: Id, types: &Types| matches!(types.get(it), Type::RawPointer | Type::NonNull);
        left.len() == right.len()
            && left.iter().zip(right).all(|(&left, &right)| {
                left == right
                    || is_pointer(left, &self.types) && is_pointer(right, &self.types)
                    || self.types.in_rattle(left) == self.types.in_rattle(right)
            })
    }

    /// `is_same` compares tables. That is wrong if two of `Any` are for types that Rattle takes for one.
    fn check_types_differ(&mut self) -> Result<()> {
        let mut seen = HashMap::new();
        for number in 0..self.tables.len() {
            let table = self.tables[number].witness;
            if let Some(other) = seen.insert(self.types.in_rattle(table), table) {
                return Err(format!(
                    "no translation for `is_same` with both {} and {}",
                    self.types.name(other),
                    self.types.name(table)
                ));
            }
        }
        Ok(())
    }

    /// A witness's constant, which has to be of this type.
    fn constant(
        &mut self,
        witness: Id,
        trait_name: &str,
        index: usize,
        ty: Id,
    ) -> Result<ConstantTarget> {
        let (own, found) = match self.types.constant(witness, trait_name, index)? {
            Held::Number(number) => (
                self.types.intern(Type::Usize),
                ConstantTarget::Number(number),
            ),
            Held::Static(path) => {
                let id = self.static_id(&path)?;
                (self.statics[id.0].ty.clone()?, ConstantTarget::Static(id))
            }
        };
        match self.are_same(&[own], &[ty]) {
            true => Ok(found),
            false => Err(format!("a constant of {trait_name} has another type")),
        }
    }

    // ---- Bodies

    fn body(&mut self, source: &'p Function, arguments: &[Id]) -> Scope {
        let environment = self.types.instantiate(&source.generics, arguments, 0);
        let mut scope = Scope {
            environment: environment.unwrap_or_else(|error| vec![Err(error)]),
            ..Scope::default()
        };
        let Ok(statements) = &source.body else {
            return scope;
        };
        if scope.check_terms().is_err() {
            return scope;
        }
        for &it in &source.locals {
            let ty = self.types.resolve(it, &scope.environment);
            scope.locals.push(ty);
        }
        let mut walk = Walk {
            lowerer: self,
            scope,
            exits: Vec::new(),
            is_live: true,
        };
        walk.statements(statements);
        walk.scope
    }
}

/// Goes through the statements of a body that something leads to.
struct Walk<'l, 'r, 'p> {
    lowerer: &'l mut Lowerer<'r, 'p>,
    scope: Scope,
    /// Whether something leaves each block or loop around the statement.
    exits: Vec<bool>,
    is_live: bool,
}

impl Walk<'_, '_, '_> {
    fn statements(&mut self, statements: &[Statement]) {
        for it in statements {
            // What nothing leads to may have anything.
            if !self.is_live {
                break;
            }
            self.statement(it);
        }
    }

    fn statement(&mut self, statement: &Statement) {
        match statement {
            Statement::Assign(_, rvalue)
            | Statement::Vector(_, Vector::EachLane(rvalue) | Vector::AllOnesIf(rvalue)) => {
                let result = self.rvalue(rvalue);
                self.lowerer.record(result);
            }
            Statement::Call(local, callee, operands) => {
                let found = self.call(callee, operands, *local);
                self.scope.calls.insert(callee.id(), found);
            }
            Statement::ReadConstant(local, witness, trait_name, index, id) => {
                let found = self.constant(*local, witness, trait_name, *index);
                self.scope.constants.insert(*id, found);
            }
            Statement::Storage(_, ty, body) => {
                let result = self.lowerer.value(*ty, &self.scope.environment);
                self.lowerer.record(result);
                self.statements(body);
            }
            Statement::WithWitness(opened) => self.with_witness(opened),
            Statement::Cond(_, on_true, on_false) => self.either([on_true, on_false]),
            Statement::Switch(_, arms, otherwise) => {
                self.either(arms.iter().map(|it| &it.1).chain([otherwise]));
            }
            Statement::Block(body) => {
                self.exits.push(false);
                self.statements(body);
                self.is_live |= self.exits.pop().unwrap_or(false);
            }
            // A loop's end goes round again, so only an `exit` of a block around it gets any further.
            Statement::Loop(body) => {
                self.exits.push(false);
                self.statements(body);
                self.exits.pop();
                self.is_live = false;
            }
            Statement::Exit(depth) => {
                if let Some(it) = self.exits.iter_mut().rev().nth(*depth) {
                    *it = true;
                } else {
                    self.lowerer.record::<()>(Err(format!(
                        "exit {depth} leaves the function, outside {} enclosing blocks or loops",
                        self.exits.len()
                    )));
                }
                self.is_live = false;
            }
            Statement::Return(_) | Statement::Abort | Statement::Unreachable => {
                self.is_live = false;
            }
            Statement::Store(..) | Statement::Bulk(..) | Statement::Vector(..) => {}
        }
    }

    fn either<'a>(&mut self, bodies: impl IntoIterator<Item = &'a Vec<Statement>>) {
        let mut is_live = false;
        for it in bodies {
            self.is_live = true;
            self.statements(it);
            is_live |= self.is_live;
        }
        self.is_live = is_live;
    }

    fn rvalue(&mut self, rvalue: &Rvalue) -> Result<()> {
        match rvalue {
            Rvalue::FunctionPointer(callee) => {
                let found = self.pointer(callee);
                self.scope.calls.insert(callee.id(), found);
            }
            Rvalue::TablePointer(term) => {
                self.lowerer
                    .table(lookup(&self.scope.environment, *term)?)?;
            }
            // `#7d1` is the hosted process input pointer. The hosted backend emits it
            // directly, while other backends refuse it when they try to materialize it.
            Rvalue::StaticPointer(path) if path != "#7d1" => {
                self.lowerer.static_id(path)?;
            }
            Rvalue::ThreadLocalPointer(path) => self.lowerer.thread_local(path)?,
            Rvalue::IsSame(left, right) => {
                self.lowerer.compares_tables = true;
                for it in [left, right] {
                    if let Generic::Known(term) = it {
                        self.lowerer
                            .table(lookup(&self.scope.environment, *term)?)?;
                    }
                }
            }
            Rvalue::SizeOf(ty) | Rvalue::AlignOf(ty) => {
                self.lowerer.value(*ty, &self.scope.environment)?;
            }
            _ => {}
        }
        Ok(())
    }

    // ---- What code a call runs

    fn local(&self, index: usize) -> Result<Id> {
        let own = self.scope.locals.get(index);
        own.ok_or(format!("there is no local _{index}"))?.clone()
    }

    fn operand(&mut self, operand: &Operand) -> Result<Id> {
        match *operand {
            Operand::Copy(local) => self.local(local),
            Operand::Constant(_, ty) => self.lowerer.types.resolve(ty, &self.scope.environment),
        }
    }

    /// Rattle gives a table no generic arguments, so only a `with_witness` opens one.
    fn known(&self, generics: &[Generic]) -> Result<Vec<Id>> {
        let known = generics.iter().map(|it| match it {
            Generic::Known(term) => lookup(&self.scope.environment, *term),
            _ => Err("a table is a generic argument".into()),
        });
        known.collect()
    }

    /// The function that a callee is, or what to do with the table that has it.
    fn callee(&mut self, callee: &Callee) -> Result<Found> {
        Ok(match callee {
            Callee::Function(path, arguments, _) => {
                Found::Function((path.clone(), self.known(arguments)?))
            }
            Callee::Method(witness, trait_name, index, more, _) => {
                let more = self.known(more)?;
                let part = match witness {
                    Generic::Known(term) => {
                        let witness = lookup(&self.scope.environment, *term)?;
                        let types = &mut self.lowerer.types;
                        let own = types.method(witness, trait_name, *index, &more)?;
                        return Ok(Found::Function(own));
                    }
                    Generic::Table(_) => None,
                    Generic::TablePart(_, part) => Some(*part),
                };
                Found::Table(trait_name.clone(), part, *index, more)
            }
            // Its type is what the call says, as in Rattle.
            Callee::Indirect(..) => Found::Indirect,
        })
    }

    fn call(&mut self, callee: &Callee, operands: &[Operand], local: usize) -> Result<CallTarget> {
        let parameters = operands.iter().map(|it| self.operand(it));
        let parameters: Vec<Id> = parameters.collect::<Result<_>>()?;
        let result = self.local(local)?;
        let (path, arguments) = match self.callee(callee)? {
            Found::Function(it) => it,
            Found::Indirect => return Ok(CallTarget::Indirect),
            Found::Table(trait_name, part, index, more) => {
                let method = Method {
                    index,
                    more,
                    parameters,
                    result,
                };
                return Ok(CallTarget::Dispatch(self.lowerer.dispatch(Dispatch {
                    trait_name,
                    part,
                    purpose: Purpose::Call(method),
                })));
            }
        };
        let own = self.lowerer.signature(&path, &arguments)?;
        if !self.lowerer.are_same(&own.parameters, &parameters) {
            return Err(format!("a call of {path} has other arguments"));
        }
        if !self.lowerer.are_same(&[result], &[own.result]) {
            let types = &self.lowerer.types;
            return Err(format!(
                "a value is a {}, and not a {}",
                types.name(result),
                types.name(own.result)
            ));
        }
        Ok(CallTarget::Direct(
            self.lowerer.function(&path, &arguments)?,
        ))
    }

    fn pointer(&mut self, callee: &Callee) -> Result<CallTarget> {
        Ok(match self.callee(callee)? {
            Found::Function((path, arguments)) => {
                CallTarget::Direct(self.lowerer.function(&path, &arguments)?)
            }
            Found::Indirect => CallTarget::Indirect,
            Found::Table(trait_name, part, index, more) => {
                let method = Method {
                    index,
                    more,
                    parameters: Vec::new(),
                    result: self.lowerer.types.intern(Type::Unit),
                };
                CallTarget::Dispatch(self.lowerer.dispatch(Dispatch {
                    trait_name,
                    part,
                    purpose: Purpose::Pointer(method),
                }))
            }
        })
    }

    fn constant(
        &mut self,
        local: usize,
        witness: &Generic,
        trait_name: &str,
        index: usize,
    ) -> Result<ConstantTarget> {
        let ty = self.local(local)?;
        let part = match witness {
            Generic::Known(term) => {
                let witness = lookup(&self.scope.environment, *term)?;
                return self.lowerer.constant(witness, trait_name, index, ty);
            }
            Generic::Table(_) => None,
            Generic::TablePart(_, part) => Some(*part),
        };
        Ok(ConstantTarget::Dispatch(self.lowerer.dispatch(Dispatch {
            trait_name: trait_name.to_string(),
            part,
            purpose: Purpose::Constant(index, ty),
        })))
    }

    /// Goes through the body once for each type that the `dyn` can hide.
    fn with_witness(&mut self, opened: &Opened) {
        let mut is_live = false;
        let found = self.arms(opened, &mut is_live);
        self.scope.opened.insert(opened.id, found);
        self.is_live = is_live;
    }

    fn arms(&mut self, opened: &Opened, is_live: &mut bool) -> Result<Vec<Arm>> {
        if opened.witness != self.scope.environment.len() {
            return Err("a witness's number isn't the next term's".into());
        }
        let (first, variables) = &opened.variables;
        if !variables.is_empty() && *first != self.scope.locals.len() {
            return Err("a scope's variables aren't the next locals".into());
        }
        let mut arms = Vec::new();
        for (table, witness) in self.lowerer.candidates(&opened.trait_name, None)? {
            let mut environment = self.scope.environment.clone();
            environment.push(Ok(witness));
            let lowerer = &mut *self.lowerer;
            lowerer.types.add_terms(&opened.terms, &mut environment, 0);
            let fits = arms::fits(
                &mut lowerer.types,
                &mut lowerer.fits,
                &opened.body,
                &environment,
            );
            if !fits {
                continue;
            }
            let mut inner = Scope {
                environment,
                locals: self.scope.locals.clone(),
                ..Scope::default()
            };
            inner.check_terms()?;
            for &it in variables {
                let ty = lowerer.types.resolve(it, &inner.environment);
                inner.locals.push(ty);
            }
            let outer = std::mem::replace(&mut self.scope, inner);
            self.is_live = true;
            self.statements(&opened.body);
            *is_live |= self.is_live;
            let scope = std::mem::replace(&mut self.scope, outer);
            arms.push(Arm { table, scope });
        }
        Ok(arms)
    }
}

enum Found {
    Function(Instance),
    /// The trait that is asked for, the part of the table that is of it, the method's index and its own arguments.
    Table(String, Option<usize>, usize, Vec<Id>),
    Indirect,
}
