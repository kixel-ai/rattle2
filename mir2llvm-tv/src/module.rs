//! Checks a whole module: each function of LLVM's against one of MIR's, from the exports on, and what the functions share.
//!
//! A call is taken to do what the function that it names does. That function is then checked too, so the claim is by induction over
//! the calls that a program has made.

mod boundary;

use crate::form::Form;
use crate::layout::{Layouts, Shape};
use crate::llvm::{self, Function, Initial, Instruction, Operand as Llvm, Target, Ty as Type_};
use crate::lockstep;
use crate::rope::{Provenance, Rope};
use crate::source::Address;
use crate::term::{Node, Space, T, Terms, mask, signed};
use crate::walk::{
    Here, Notes, Object, Obligation, Owner, Place, Private, Reg, State, Step, Stop, Value, Walk,
    failed,
};
use rattle_ir::arms;
use rattle_ir::syntax::{Constant, Opened, Ty};
use rattle_ir::types::{Environment, HEAP, Id, Result, Type, Types, lookup, pick};
use rattle_lower::lines::Lines;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// What a function that finds its way by a table is for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Purpose {
    /// A method by its number, its own generic arguments, and the types of the arguments and the result.
    Call(usize, Vec<Id>, Vec<Id>, Id),
    Pointer(usize, Vec<Id>),
    Constant(usize, Id),
}

/// Something in MIR that LLVM has a name for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Symbol {
    Function(String, Vec<Id>),
    /// A trait, the part of the table's witness that is of it, and what for.
    Dispatch(String, Option<usize>, Purpose),
    Static(String),
    ThreadLocal(String),
    Table(Id),
    /// LLVM's name.
    Named(String),
}

/// A place that tells the tables of a trait apart, and which it has a case for.
pub struct Table<'p> {
    pub trait_name: String,
    pub part: Option<usize>,
    pub numbers: Vec<u128>,
    pub way: Way<'p>,
}

pub enum Way<'p> {
    /// The body of a `with_witness`, and what its terms are outside of it.
    Opened(&'p Opened, Environment),
    Dispatch(Purpose),
}

/// How far the walk through a function came.
#[derive(Clone, Debug)]
pub enum Outcome {
    /// To its end, so every goal is trivial, or left to a solver.
    Checked,
    /// All that calls or names it was checked, and never does so where MIR lets it get to.
    Unreached,
    /// There is no rule for something, and where that is.
    Refused(String, Option<Place>),
    /// The two differ, and where they do.
    Failed(String, Option<Place>),
}

#[derive(Clone, Debug)]
pub struct Report {
    /// LLVM's name.
    pub name: String,
    /// What it is in MIR.
    pub path: String,
    pub outcome: Outcome,
    /// What a solver has to prove. If the last pass stopped, it has the goals before that. The passes that learn come first and leave no
    /// goals, so what stops one of them stands alone.
    pub obligations: Vec<Obligation>,
}

impl Report {
    /// Says where each statement is written, if these lines have it.
    pub fn add_lines(&mut self, lines: &Lines) {
        let own = match &mut self.outcome {
            Outcome::Refused(_, place) | Outcome::Failed(_, place) => place.as_mut(),
            Outcome::Checked | Outcome::Unreached => None,
        };
        let goals = self.obligations.iter_mut();
        for it in goals.filter_map(|it| it.place.as_mut()).chain(own) {
            it.written = (|| {
                let written = lines.0.get(it.function.as_ref()?)?;
                let line = (*written.statements.get(it.statement?)?)?;
                Some(format!("{}:{line}", written.file))
            })();
        }
    }
}

/// The function whose answer is only a hint, and which has no translation of its own.
const HAS_KEPT: &str = "heap::alloc::kept::has";

pub struct Module<'p> {
    pub terms: Terms,
    pub types: Types<'p>,
    pub layouts: Layouts,
    pub forms: HashMap<Id, Rc<Form>>,
    pub llvm: &'p llvm::Module,
    numbers: HashMap<Symbol, u32>,
    symbols: Vec<Symbol>,
    /// LLVM's name for each.
    pub names: HashMap<Symbol, String>,
    /// What has its bytes in a space of its own, for people.
    pub values: HashMap<Space, String>,
    owners: HashMap<String, Symbol>,
    queue: VecDeque<(Symbol, String)>,
    /// The witness of each table.
    pub tables: BTreeMap<u128, Id>,
    opened: Vec<Table<'p>>,
    pub compares_tables: bool,
    /// The functions whose address something takes, and the types of the arguments and the result of each call by a pointer.
    pointers: BTreeSet<(String, Vec<Id>)>,
    pointer_calls: BTreeSet<(Vec<Id>, Id)>,
    /// Where the walk through this item is, and the goals that it left so far.
    pub here: Here<'p>,
    pub obligations: Vec<Obligation>,
    binding: Option<(&'p mir2llvm::Binding, &'p rattle_ir::interface::Interface)>,
    tables_space: Space,
}

impl<'p> Module<'p> {
    pub fn new(types: Types<'p>, llvm: &'p llvm::Module) -> Module<'p> {
        let mut terms = Terms::new(llvm.target.pointer_bits());
        let tables_space = terms.space();
        Module {
            terms,
            types,
            layouts: Layouts::new(llvm.target.pointer_bytes()),
            forms: HashMap::new(),
            llvm,
            numbers: HashMap::new(),
            symbols: Vec::new(),
            names: HashMap::new(),
            owners: HashMap::new(),
            queue: VecDeque::new(),
            tables: BTreeMap::new(),
            opened: Vec::new(),
            compares_tables: false,
            pointers: BTreeSet::new(),
            pointer_calls: BTreeSet::new(),
            here: Here::default(),
            obligations: Vec::new(),
            binding: None,
            tables_space,
            values: HashMap::new(),
        }
    }

    // ---- Names

    fn number(&mut self, symbol: Symbol) -> T {
        let next = self.symbols.len() as u32;
        let number = *self.numbers.entry(symbol.clone()).or_insert(next);
        if number == next {
            self.symbols.push(symbol);
        }
        let word = self.terms.word();
        self.terms.intern(Node::Address(number), word)
    }

    /// The address of something in MIR, which is that of LLVM's once it is known which that is.
    pub fn address(&mut self, symbol: Symbol) -> T {
        match self.names.get(&symbol) {
            Some(name) => self.number(Symbol::Named(name.clone())),
            None => self.number(symbol),
        }
    }

    pub fn named(&mut self, name: &str) -> Result<T> {
        if !self.llvm.names.contains_key(name) && !self.llvm.globals.contains_key(name) {
            return Err(format!("LLVM's module has no {name}"));
        }
        Ok(self.number(Symbol::Named(name.into())))
    }

    /// From now on this name is for this, and somebody has to check that.
    pub fn bind(&mut self, symbol: &Symbol, name: &str) -> Step<()> {
        match (self.names.get(symbol), self.owners.get(name)) {
            (Some(it), _) if it == name => return Ok(()),
            (Some(it), _) => {
                return failed(format!("{} is both {it} and {name}", self.path(symbol)));
            }
            (None, Some(it)) => {
                return failed(format!(
                    "{name} is both {} and {}",
                    self.path(it),
                    self.path(symbol)
                ));
            }
            (None, None) => {}
        }
        if let Symbol::Table(witness) = symbol {
            let number = name.strip_prefix("table.").and_then(|it| it.parse().ok());
            let number = number.ok_or_else(|| Stop::Failed(format!("{name} is no table")))?;
            self.tables.insert(number, *witness);
        }
        self.names.insert(symbol.clone(), name.into());
        self.owners.insert(name.into(), symbol.clone());
        self.queue.push_back((symbol.clone(), name.into()));
        Ok(())
    }

    /// Binds two that stand in the same place, if they look alike. If that is wrong then a check fails later.
    pub fn guess(&mut self, mir: u32, llvm: u32) -> Step<()> {
        let (mir, llvm) = (
            self.symbols[mir as usize].clone(),
            self.symbols[llvm as usize].clone(),
        );
        let Symbol::Named(name) = llvm else {
            return Ok(());
        };
        let short = |path: &str| -> String {
            let end = path.rsplit("::").next().unwrap_or(path);
            end.chars()
                .map(|it| if it.is_ascii_alphanumeric() { it } else { '_' })
                .collect()
        };
        let is_like = |first: char, path: &str| {
            name.starts_with(first) && name.split_once('.').is_some_and(|it| it.1 == short(path))
        };
        let is_alike = match &mir {
            Symbol::Function(path, _) => is_like('f', path),
            Symbol::Static(path) => is_like('s', path),
            Symbol::ThreadLocal(path) => is_like('l', path),
            Symbol::Table(_) => name.starts_with("table."),
            Symbol::Dispatch(..) | Symbol::Named(_) => false,
        };
        if is_alike && !self.names.contains_key(&mir) && !self.owners.contains_key(&name) {
            self.bind(&mir, &name)?;
        }
        Ok(())
    }

    /// For people.
    pub fn path(&self, symbol: &Symbol) -> String {
        match symbol {
            Symbol::Function(path, arguments) => format!("{path}{}", self.types.names(arguments)),
            Symbol::Dispatch(name, ..) => format!("a `dyn` of {name}"),
            Symbol::Static(path) | Symbol::ThreadLocal(path) | Symbol::Named(path) => path.clone(),
            Symbol::Table(it) => format!("the table of {}", self.types.name(*it)),
        }
    }

    pub fn describe(&self, it: T) -> String {
        match self.terms.node(it) {
            Node::Address(number) => format!(
                "the address of {}",
                self.path(&self.symbols[*number as usize])
            ),
            Node::Load(space, _, offset) if self.values.contains_key(space) => {
                let end = offset + i64::from(self.terms.width(it) / 8);
                format!("bytes {offset}..{end} of {}", self.values[space])
            }
            Node::Load(space, address, offset) => format!(
                "{} bytes of memory {} at {} + {offset}",
                self.terms.width(it) / 8,
                space.0,
                self.short(*address)
            ),
            Node::Variable(number) => format!("the unknown {number}"),
            _ => self.short(it),
        }
    }

    fn short(&self, it: T) -> String {
        match self.terms.known(it) {
            Some(value) => value.to_string(),
            // An address that was loaded itself.
            None if matches!(self.terms.node(it), Node::Load(..)) => {
                format!("({})", self.describe(it))
            }
            None => format!("#{}", it.0),
        }
    }

    // ---- What terms need of a module

    pub fn tables_space(&self) -> Space {
        self.tables_space
    }

    /// A version of the memory as a number.
    pub fn in_space(&mut self, space: Space) -> T {
        self.terms.constant(space.0.into(), 32)
    }

    /// What LLVM calls a rounding.
    pub fn rounding(&self, name: &str) -> Option<&'static str> {
        Some(match name {
            "trunc" => "to zero",
            "floor" => "down",
            "ceil" => "up",
            "round" => "ties away",
            // `rint` isn't here, as it rounds as the thread does.
            "roundeven" => "ties even",
            _ => return None,
        })
    }

    pub fn static_type(&mut self, path: &str) -> Result<(Id, Rc<Shape>)> {
        let item = self.types.program.statics.get(path);
        let item = item.ok_or_else(|| format!("the static {path} isn't in the input"))?;
        let mut environment = Vec::new();
        self.types.add_terms(&item.terms, &mut environment, 0);
        let ty = self.types.resolve(item.ty, &environment)?;
        Ok((ty, self.shape(ty)?))
    }

    pub fn opens(&mut self, table: Table<'p>) {
        self.opened.push(table);
    }

    /// Rattle takes `usize` for `u64`, which they are only with 64 bits.
    pub(crate) fn are_same(&mut self, a: Id, b: Id) -> bool {
        a == b
            || self.are_same_in_rattle(a, b)
                && (self.llvm.target.pointer_bits() == 64 || self.is_pointer(a))
    }

    fn are_same_in_rattle(&mut self, a: Id, b: Id) -> bool {
        a == b
            || self.is_pointer(a) && self.is_pointer(b)
            || self.types.in_rattle(a) == self.types.in_rattle(b)
    }

    fn is_pointer(&self, it: Id) -> bool {
        matches!(self.types.get(it), Type::RawPointer | Type::NonNull)
    }

    /// Refuses a call of this function with other types than its own.
    pub fn takes(&mut self, path: &str, arguments: &[Id], types: &[Id], result: Id) -> Result<()> {
        let (own, own_result) = self.types_of(path, arguments)?;
        let mut pairs = own.iter().copied().zip(types.iter().copied());
        match own.len() == types.len()
            && self.are_same(own_result, result)
            && pairs.all(|(a, b)| self.are_same(a, b))
        {
            true => Ok(()),
            false => Err(format!("a call of {path} has other types than it")),
        }
    }

    /// Notes that something takes the address of this, if it is a function.
    pub fn points_to(&mut self, symbol: &Symbol) {
        if let Symbol::Function(path, arguments) = symbol {
            self.pointers.insert((path.clone(), arguments.clone()));
        }
    }

    /// Notes a call by a pointer.
    pub fn calls_pointer(&mut self, types: Vec<Id>, result: Id) {
        self.pointer_calls.insert((types, result));
    }

    /// Whether each call by a pointer has just the types of what can be there. Rattle's proof has them the same, but takes `usize` for
    /// `u64`. So with 32 bits, no function here may have the types of a call for Rattle alone.
    fn all_pointers(&mut self) -> Step<()> {
        for (path, arguments) in self.pointers.clone() {
            let (own, own_result) = self.types_of(&path, &arguments)?;
            for (types, result) in self.pointer_calls.clone() {
                let pairs = || own.iter().copied().zip(types.iter().copied());
                if own.len() == types.len()
                    && self.are_same_in_rattle(own_result, result)
                    && pairs().all(|(a, b)| self.are_same_in_rattle(a, b))
                    && !(self.are_same(own_result, result)
                        && pairs().all(|(a, b)| self.are_same(a, b)))
                {
                    return Err(format!(
                        "a call by a pointer may be of {path}, which has other types with 32 bits"
                    )
                    .into());
                }
            }
        }
        Ok(())
    }

    // ---- The whole module

    /// Checks all that these exports reach, and that this is all there is.
    pub fn check(&mut self, exports: &[String]) -> Vec<Report> {
        let mut reports = Vec::new();
        let mut done = HashSet::new();
        self.plain_exports(exports, &mut reports, &mut done);
        self.finish(reports, done)
    }

    fn plain_exports(
        &mut self,
        exports: &[String],
        reports: &mut Vec<Report>,
        done: &mut HashSet<String>,
    ) {
        for path in exports {
            let name = mir2llvm::symbol(path);
            let outcome = self.export(path, &name);
            self.reports(reports, name.clone(), format!("the export {path}"), outcome);
            done.insert(name);
        }
    }

    fn finish(&mut self, mut reports: Vec<Report>, mut done: HashSet<String>) -> Vec<Report> {
        let mut later: Vec<(Symbol, String)> = Vec::new();
        loop {
            let mut has_progress = false;
            while let Some((symbol, name)) = self.queue.pop_front() {
                let outcome = self.item(&symbol, &name);
                if let Err(Stop::Later(_)) = outcome {
                    // All of it runs again.
                    self.here = Here::default();
                    self.obligations.clear();
                    later.push((symbol, name));
                    continue;
                }
                has_progress = true;
                let path = self.path(&symbol);
                self.reports(&mut reports, name.clone(), path, outcome);
                done.insert(name);
            }
            if later.is_empty() {
                break;
            }
            if !has_progress {
                for (symbol, name) in std::mem::take(&mut later) {
                    let path = self.path(&symbol);
                    let why = "it asks for a table that no function names".to_string();
                    self.reports(&mut reports, name.clone(), path, Err(Stop::Refused(why)));
                    done.insert(name);
                }
                // They may have named more.
                continue;
            }
            self.queue.extend(std::mem::take(&mut later));
        }
        let tables = self.all_tables();
        self.reports(
            &mut reports,
            "tables".into(),
            "which tables each `dyn` can have".into(),
            tables,
        );
        if self.llvm.target.pointer_bits() != 64 {
            let pointers = self.all_pointers();
            self.reports(
                &mut reports,
                "pointers".into(),
                "which functions each call by a pointer can have".into(),
                pointers,
            );
        }
        // Whatever was checked calls and names only what was checked too, wherever MIR lets it get to.
        let is_all = reports
            .iter()
            .all(|it| matches!(it.outcome, Outcome::Checked));
        let functions = self.llvm.functions.iter();
        let functions = functions.map(|it| (&it.name, it.path.clone(), it.is_internal));
        // The parser takes no global that is seen outside.
        let globals = self.llvm.globals.iter();
        let globals = globals.map(|(name, _)| (name, None, true));
        for (name, path, is_internal) in functions.chain(globals) {
            if done.contains(name) {
                continue;
            }
            let outcome = match (is_internal, is_all) {
                (false, _) => {
                    Outcome::Failed("anyone can call it, and it isn't an export".into(), None)
                }
                (true, true) => Outcome::Unreached,
                (true, false) => {
                    Outcome::Refused("only what wasn't checked leads to it".into(), None)
                }
            };
            reports.push(Report {
                name: name.clone(),
                path: path.unwrap_or_else(|| name.clone()),
                outcome,
                obligations: Vec::new(),
            });
        }
        reports.sort_by(|a, b| a.name.cmp(&b.name));
        reports
    }

    fn reports(&mut self, all: &mut Vec<Report>, name: String, path: String, outcome: Step<()>) {
        let here = std::mem::take(&mut self.here);
        let place = here.place(here.at);
        let outcome = match outcome {
            Ok(()) => Outcome::Checked,
            Err(Stop::Refused(why) | Stop::Later(why)) => Outcome::Refused(why, place),
            Err(Stop::Failed(why)) => Outcome::Failed(why, place),
            Err(Stop::Dead) => Outcome::Failed("MIR never gets to its start".into(), place),
        };
        all.push(Report {
            name,
            path,
            outcome,
            obligations: std::mem::take(&mut self.obligations),
        });
    }

    fn code(&self, name: &str) -> Step<&'p Function> {
        let module = self.llvm;
        let index = module.names.get(name);
        let index =
            index.ok_or_else(|| Stop::Failed(format!("LLVM's module has no function {name}")))?;
        let code = &module.functions[*index];
        if code.is_fast
            && (!code.attributes.is_empty()
                || code.export_name.is_some()
                || code.parameters.iter().any(|p| !p.attributes.is_empty()))
        {
            return failed("a fastcc function has boundary attributes");
        }
        for it in &code.parameters {
            // Only C's callers extend a number, and nothing reads the bits above.
            if code.is_fast && it.extension.is_some() {
                return Err("a parameter that is extended".into());
            }
        }
        Ok(code)
    }

    fn internal(&self, name: &str) -> Step<&'p Function> {
        let code = self.code(name)?;
        match code.is_fast && code.is_internal && code.extension.is_none() {
            true => Ok(code),
            false => failed(format!("{name} has another calling convention")),
        }
    }

    fn item(&mut self, symbol: &Symbol, name: &str) -> Step<()> {
        match symbol {
            Symbol::Function(path, arguments) => {
                let code = self.internal(name)?;
                if let Some(operation) = path.strip_prefix(HEAP) {
                    return self.allocator(code, operation, path, arguments);
                }
                if path == HAS_KEPT {
                    return is_no(code);
                }
                if let Some((binding, interface)) = self.binding
                    && let Some((source, external)) = binding
                        .imports
                        .iter()
                        .find(|(source, _)| rattle_ir::interface::declared(source) == *path)
                {
                    let signature = interface
                        .imports
                        .get(source)
                        .ok_or("missing C import interface")?;
                    return self.import(code, path, arguments, signature, external);
                }
                lockstep::check(self, code, path, arguments)
            }
            Symbol::Dispatch(trait_name, part, purpose) => {
                let code = self.internal(name)?;
                self.dispatch(code, trait_name, *part, purpose)
            }
            Symbol::Static(path) => self.statics(path, name),
            Symbol::ThreadLocal(path) => self.thread_local(path, name),
            Symbol::Table(witness) => self.table(*witness, name),
            Symbol::Named(_) => Err("a name without an item".into()),
        }
    }

    // ---- Tables

    fn global(&self, name: &str) -> Step<&'p llvm::Global> {
        let module = self.llvm;
        let it = module.globals.get(name);
        it.ok_or_else(|| Stop::Failed(format!("LLVM's module has no global {name}")))
    }

    fn table(&mut self, witness: Id, name: &str) -> Step<()> {
        let global = self.global(name)?;
        let ty = self.types.part(witness, 0, 0)?;
        let shape = self.shape(ty)?;
        let number = self
            .tables
            .iter()
            .find(|it| *it.1 == witness)
            .map(|it| *it.0);
        let target = self.llvm.target;
        let word = target.pointer_bits();
        let expected = [
            Initial::Number(32, number.ok_or("a table without a number")?),
            Initial::Number(word, shape.size.into()),
            Initial::Number(word, shape.align.into()),
        ];
        match global.initial == expected
            && global.is_padded
            && global.align % target.pointer_bytes() == 0
            && global.is_constant
            && !global.is_thread_local
        {
            true => Ok(()),
            false => failed(format!("{name} isn't what its type needs")),
        }
    }

    /// Whether each place that opens a table has a case for all that can be there.
    fn all_tables(&mut self) -> Step<()> {
        let tables: Vec<(u128, Id)> = self.tables.iter().map(|it| (*it.0, *it.1)).collect();
        if self.compares_tables {
            // `is_same` compares their numbers, and Rattle takes some types for one.
            let mut seen = HashSet::new();
            for (_, witness) in &tables {
                if !seen.insert(self.types.in_rattle(*witness)) {
                    return failed("two tables are for one type, and something compares them");
                }
            }
        }
        for it in std::mem::take(&mut self.opened) {
            for &(number, table) in &tables {
                if it.numbers.contains(&number) {
                    continue;
                }
                let witness = match it.part {
                    None => table,
                    Some(index) => match self.types.part(table, index, 0) {
                        Ok(it) if matches!(self.types.get(it), Type::Witness(..)) => it,
                        _ => continue,
                    },
                };
                if self.types.trait_of(witness)? != it.trait_name {
                    continue;
                }
                let gets_there = match &it.way {
                    Way::Opened(body, outside) => {
                        let mut environment = outside.clone();
                        environment.push(Ok(witness));
                        self.types.add_terms(&body.terms, &mut environment, 0);
                        let mut seen = HashSet::new();
                        arms::fits(&mut self.types, &mut seen, &body.body, &environment)
                    }
                    // A call with types that Rattle tells apart would be undefined.
                    Way::Dispatch(Purpose::Call(index, more, types, result)) => {
                        let (path, arguments) =
                            self.types.method(witness, &it.trait_name, *index, more)?;
                        let (own, own_result) = self.types_of(&path, &arguments)?;
                        let mut pairs = own.iter().copied().zip(types.iter().copied());
                        own.len() == types.len()
                            && self.are_same_in_rattle(own_result, *result)
                            && pairs.all(|(a, b)| self.are_same_in_rattle(a, b))
                    }
                    Way::Dispatch(_) => true,
                };
                if !gets_there {
                    continue;
                }
                return failed(format!(
                    "a `dyn` of {} has no case for the table {number}",
                    it.trait_name
                ));
            }
        }
        Ok(())
    }

    /// A function that picks another by its first argument, a table.
    fn dispatch(
        &mut self,
        code: &'p Function,
        trait_name: &str,
        part: Option<usize>,
        purpose: &Purpose,
    ) -> Step<()> {
        let (types, result) = match purpose {
            Purpose::Call(_, _, types, result) => (types.clone(), *result),
            Purpose::Pointer(..) => (Vec::new(), self.types.intern(Type::RawPointer)),
            Purpose::Constant(_, ty) => (Vec::new(), *ty),
        };
        let mut numbers = Vec::new();
        for is_learning in [true, false] {
            numbers.clear();
            let mut walk = Walk::new(
                self,
                code,
                Vec::new(),
                Ty::Unit,
                is_learning,
                Notes::default(),
            )?;
            let mut state = walk.start();
            let table = walk.m.terms.any_word();
            let first = code
                .parameters
                .first()
                .filter(|it| it.ty == Type_::Pointer && !it.noalias);
            let first = first.ok_or_else(|| Stop::Failed("no parameter for a table".into()))?;
            let table_prov = Some(Provenance::new(&mut walk.m.terms, table));
            walk.registers[first.register] = Some(Reg::Pointer(table, table_prov));
            let mut values = Vec::new();
            for &ty in &types {
                values.push((walk.any_value(&mut state, ty, "an argument".into())?, ty));
            }
            walk.passes(&mut state, &values, result, 1)?;
            let number = walk.table_field(&mut state, table, table_prov, 0, 4)?;
            let line = walk.next(&mut state)?;
            let Instruction::Switch((ty, own), other, cases) = &line.does else {
                return failed("a function for a `dyn` has no switch");
            };
            let own = walk.number(&mut state, ty, own)?;
            walk.same(&state, number, own, &|| {
                "a switch is on another number than a table's".into()
            })?;
            walk.is_abort(&state, other)?;
            for (key, to) in cases {
                let witness = walk.witness_of(*key, trait_name, part)?;
                numbers.push(*key);
                let mut state = state.clone();
                walk.goes_to(&mut state, to)?;
                let bytes = match purpose {
                    Purpose::Constant(index, ty) => {
                        let it = walk.read_constant(&mut state, witness, trait_name, *index)?;
                        walk.encode(*ty, &it)?
                    }
                    Purpose::Pointer(index, more) => {
                        let (path, all) = walk.m.types.method(witness, trait_name, *index, more)?;
                        let symbol = Symbol::Function(path, all);
                        walk.m.points_to(&symbol);
                        let it = walk.symbol(symbol);
                        let prov = Some(Provenance::new(&mut walk.m.terms, it));
                        let mut rope = Rope::new();
                        rope.push_pointer(&walk.m.terms, it, prov);
                        rope
                    }
                    Purpose::Call(index, more, ..) => {
                        let (path, all) = walk.m.types.method(witness, trait_name, *index, more)?;
                        walk.passes_on(&mut state, Symbol::Function(path, all), &values, result)?;
                        continue;
                    }
                };
                walk.returns(&mut state, &bytes, result)?;
            }
        }
        self.opens(Table {
            trait_name: trait_name.into(),
            part,
            numbers,
            way: Way::Dispatch(purpose.clone()),
        });
        Ok(())
    }

    fn types_of(&mut self, path: &str, arguments: &[Id]) -> Result<(Vec<Id>, Id)> {
        let function = self.types.program.functions.get(path);
        let function = function.ok_or_else(|| format!("the function {path} isn't in the input"))?;
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        let mut types = Vec::new();
        for &it in &function.locals[..function.parameters] {
            types.push(self.types.resolve(it, &environment)?);
        }
        Ok((types, self.types.resolve(function.result, &environment)?))
    }

    // ---- Statics

    fn statics(&mut self, path: &str, name: &str) -> Step<()> {
        let global = self.global(name)?;
        let item = &self.types.program.statics[path];
        let mut environment = Vec::new();
        self.types.add_terms(&item.terms, &mut environment, 0);
        let (_, shape) = self.static_type(path)?;
        if global.is_constant || global.is_thread_local || global.align % shape.align != 0 {
            return failed(format!("{name} is another kind of static"));
        }
        let mut image = Image {
            // Those of no part of the value may be anything.
            bytes: vec![None; shape.size as usize],
            symbols: BTreeMap::new(),
        };
        self.initial(&item.initial, &environment, 0, &mut image)?;
        if global.is_padded {
            return failed(format!("LLVM pads between the parts of {name}"));
        }
        let mut at = 0;
        for it in &global.initial {
            let bytes = match it {
                Initial::Bytes(it) => it.clone(),
                Initial::Zeros(count) => vec![0; *count as usize],
                Initial::Number(bits, it) => it.to_le_bytes()[..*bits as usize / 8].to_vec(),
                Initial::Address(name, offset) => {
                    let (symbol, own) = image.symbols.remove(&at).ok_or_else(|| {
                        Stop::Failed(format!(
                            "LLVM has an address at {at} of {path}, and MIR has none"
                        ))
                    })?;
                    self.bind(&symbol, name)?;
                    if own != *offset {
                        return failed(format!(
                            "an address in {path} is {offset} bytes further on, and not {own}"
                        ));
                    }
                    at += self.llvm.target.pointer_bytes() as usize;
                    continue;
                }
            };
            for (index, byte) in bytes.iter().enumerate() {
                let own = image.bytes.get(at + index).copied();
                if own.is_none_or(|it| it.is_some_and(|it| it != *byte)) {
                    return failed(format!("byte {} of {path} is {byte}", at + index));
                }
            }
            at += bytes.len();
        }
        match at == shape.size as usize && image.symbols.is_empty() {
            true => Ok(()),
            false => failed(format!("{path} has another size or more addresses")),
        }
    }

    fn thread_local(&mut self, path: &str, name: &str) -> Step<()> {
        let global = self.global(name)?;
        let item = &self.types.program.thread_locals[path];
        let mut environment = Vec::new();
        self.types.add_terms(&item.terms, &mut environment, 0);
        let ty = self.types.resolve(item.ty, &environment)?;
        let shape = self.shape(ty)?;
        // Each thread's starts as zeros. WebAssembly has one thread here, so its own are the module's.
        let is_same = global.is_thread_local == (self.llvm.target != Target::Wasm32)
            && !global.is_constant
            && global.initial == [Initial::Zeros(shape.size)]
            && global.align % shape.align == 0;
        match is_same {
            true => Ok(()),
            false => failed(format!("{name} is another thread local")),
        }
    }

    /// Writes a constant's bytes into a static's.
    fn initial(
        &mut self,
        constant: &Constant,
        environment: &Environment,
        at: u64,
        image: &mut Image,
    ) -> Step<()> {
        match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                let size = self.shape(ty)?.size;
                match self.scalar(ty) {
                    Some(_) => {
                        let bits = self.narrow(*bits, ty)?;
                        image.put(at, &bits.to_le_bytes()[..size as usize])?;
                    }
                    // A `MaybeUninit` that nobody wrote.
                    None if *bits == 0 => {}
                    None => return Err("a number of another type".into()),
                }
            }
            Constant::Aggregate(ty, variant, fields) => {
                let ty = self.types.resolve(*ty, environment)?;
                let shape = self.shape(ty)?;
                match self.types.get(ty).clone() {
                    Type::Array(element, _) | Type::Simd(element, _) => {
                        let size = self.shape(element)?.size;
                        for (index, it) in fields.iter().enumerate() {
                            self.initial(it, environment, at + index as u64 * size, image)?;
                        }
                    }
                    _ => {
                        let offsets = shape
                            .offsets
                            .get(*variant)
                            .ok_or("a constant of no variant")?;
                        if offsets.len() != fields.len() {
                            return Err("a constant has another number of fields".into());
                        }
                        for (it, offset) in fields.iter().zip(offsets) {
                            self.initial(it, environment, at + offset, image)?;
                        }
                    }
                }
                if let Some(Some(tag)) = shape.tags.get(*variant) {
                    let (offset, size) = shape.tag;
                    image.put(at + offset, &tag.to_le_bytes()[..size as usize])?;
                }
                if self.terms.word() == 32
                    && let Some(range) = self.restriction(ty)?
                {
                    let bytes = image
                        .bytes
                        .get(at as usize..(at + shape.size) as usize)
                        .ok_or("repr.valid outside static")?;
                    let mut value = 0u128;
                    for byte in bytes.iter().rev() {
                        value = (value << 8) | u128::from(byte.ok_or("undefined repr.valid byte")?);
                    }
                    if !range.contains(&value) {
                        return failed(format!(
                            "static {value} outside repr.valid of {}",
                            self.types.name(ty)
                        ));
                    }
                }
            }
            Constant::Bytes(_, _, bytes) => image.put(at, bytes)?,
            Constant::Repeat(ty, count, element) => {
                let ty = self.types.resolve(*ty, environment)?;
                let Type::Array(own, _) = *self.types.get(ty) else {
                    return Err("a repeated constant isn't an array".into());
                };
                let size = self.shape(own)?.size;
                for index in 0..if size == 0 { 0 } else { *count } {
                    self.initial(element, environment, at + index * size, image)?;
                }
            }
            Constant::Function(path, arguments) => {
                let arguments = pick(environment, arguments)?;
                let symbol = Symbol::Function(path.clone(), arguments);
                self.points_to(&symbol);
                image.points(at, symbol, 0);
            }
            Constant::Table(term) => {
                let witness = lookup(environment, *term)?;
                image.points(at, Symbol::Table(witness), 0);
            }
            // Rattle counted it by its layouts for 64 bits, and a part of a part may lie elsewhere with others.
            Constant::Static(path, offset)
                if *offset != 0 && self.llvm.target.pointer_bits() != 64 =>
            {
                return Err(format!(
                    "an address {offset} bytes into the static {path}, which MIR has only for 64 bits"
                )
                .into());
            }
            Constant::Static(path, offset) => {
                image.points(at, Symbol::Static(path.clone()), *offset as i64);
            }
        }
        Ok(())
    }

    // ---- What C calls

    /// Checks that a function with C's convention passes its arguments to the one that it is for, and gives its result.
    fn export(&mut self, path: &str, name: &str) -> Step<()> {
        let code = self.code(name)?;
        if code.export_name.is_some()
            || code.attributes.len() != usize::from(code.extension.is_some())
            || code
                .parameters
                .iter()
                .any(|p| p.attributes.len() != usize::from(p.extension.is_some()))
        {
            return failed("a plain export has unexpected ABI attributes");
        }
        if code.is_fast || code.is_internal {
            return failed("an export has another calling convention");
        }
        let (types, result) = self.types_of(path, &[])?;
        for is_learning in [true, false] {
            let mut walk = Walk::new(
                self,
                code,
                Vec::new(),
                Ty::Unit,
                is_learning,
                Notes::default(),
            )?;
            let mut state = walk.start();
            let has_value = walk.m.by_value(result);
            let is_unit = *walk.m.types.get(result) == Type::Unit;
            let mut parameters = code.parameters.iter();
            let mut next = |ty: &Type_, extension: Option<&str>| match parameters.next() {
                Some(it) if it.ty == *ty && !it.noalias && it.extension.as_deref() == extension => {
                    Ok(it.register)
                }
                _ => failed("a parameter of an export has another type"),
            };
            let expected = match (&has_value, is_unit) {
                (Some((ty, extension)), _) => (ty.clone(), *extension),
                (None, _) => (Type_::Void, None),
            };
            if (code.result.clone(), code.extension.as_deref()) != expected {
                return failed("an export has another result");
            }
            let shape = walk.shape(result)?;
            if has_value.is_none() && !is_unit {
                let register = next(&Type_::Pointer, None)?;
                walk.registers[register] = Some(Reg::Private(Private::At(state.objects.len(), 0)));
                state.objects.push(Object {
                    owner: Owner::Result,
                    size: shape.size,
                    align: shape.align,
                    bytes: Rope::hole(shape.size).into(),
                    bound: None,
                    narrow: None,
                });
            }
            let mut values = Vec::new();
            for &ty in &types {
                if let Some((own, extension)) = walk.m.by_value(ty) {
                    let value = walk.any_value(&mut state, ty, "an argument".into())?;
                    let (it, prov) = match value {
                        Value::Scalar(it) => (it, None),
                        Value::Pointer(it, prov) => (it, prov),
                        _ => return Err("a number of C's that isn't one".into()),
                    };
                    walk.registers[next(&own, extension)?] = Some(if own == Type_::Pointer {
                        Reg::Pointer(
                            it,
                            prov.or_else(|| Some(Provenance::new(&mut walk.m.terms, it))),
                        )
                    } else {
                        Reg::Term(it)
                    });
                    values.push((value, ty));
                    continue;
                }
                // C passes the address of any other value.
                let pointer = walk.m.terms.any_word();
                let prov = Some(Provenance::new(&mut walk.m.terms, pointer));
                walk.registers[next(&Type_::Pointer, None)?] = Some(Reg::Pointer(pointer, prov));
                let place = Address {
                    pointer,
                    provenance: prov,
                    ty,
                    is_unaligned: false,
                };
                values.push((walk.load(&mut state, &place)?, ty));
            }
            if parameters.next().is_some() {
                return failed("an export has more parameters");
            }
            let symbol = Symbol::Function(path.into(), Vec::new());
            let value = walk.calls(&mut state, Err(symbol), None, &values, result)?;
            let bytes = walk.encode(result, &value)?;
            let line = walk.next(&mut state)?;
            match (&line.does, has_value) {
                (Instruction::Return(Some((ty, own))), Some((expected, _))) if *ty == expected => {
                    let it = walk.operand(&state, ty, own)?;
                    let (Value::Scalar(value) | Value::Pointer(value, _)) = value else {
                        return Err("a number of C's that isn't one".into());
                    };
                    let (Reg::Term(it) | Reg::Pointer(it, _)) = it else {
                        return failed("an export gives no number");
                    };
                    walk.same(&state, value, it, &|| "an export's result".into())?;
                }
                (Instruction::Return(None), None) => {
                    if !is_unit {
                        let own = state.objects[0].bytes.clone();
                        walk.same_bytes(&state, &bytes, &own, &|| "an export's result".into())?;
                    }
                }
                _ => return failed("an export returns in another way"),
            }
        }
        Ok(())
    }

    /// The bits of a constant of a scalar type at its own width. MIR has a `usize` and an `isize` with 64, whatever the target has, and one
    /// that this target's can't be is refused.
    pub fn narrow(&self, bits: u128, ty: Id) -> Result<u128> {
        let wrong = || format!("{bits} isn't a {} here", self.types.name(ty));
        let scalar = self.scalar(ty).ok_or_else(wrong)?;
        let width = scalar.width();
        let written = match self.types.get(ty) {
            Type::Usize | Type::Isize => 64,
            _ => width,
        };
        let low = bits & mask(width);
        let back = match scalar.is_signed() {
            true => signed(low, width) as u128 & mask(written),
            false => low,
        };
        (back == bits).then_some(low).ok_or_else(wrong)
    }

    /// The register for a type that C passes by value, and how its caller extends it.
    ///
    /// Linux on AArch64 leaves the high bits of a narrow argument or result unspecified.
    fn by_value(&self, ty: Id) -> Option<(Type_, Option<&'static str>)> {
        let scalar = self.scalar(ty).filter(|it| it.bytes <= 8)?;
        let is_narrow =
            scalar.bytes < 4 && !scalar.is_float() && self.llvm.target.extends(&scalar.register());
        let extension = match (is_narrow, scalar.is_signed()) {
            (false, _) => None,
            (true, true) => Some("signext"),
            (true, false) => Some("zeroext"),
        };
        Some((scalar.register(), extension))
    }

    // ---- The allocator

    /// Rattle's own heap has no translation. The runtime takes its place, by this contract:
    ///
    /// - no bytes are a block at the address of the alignment, and freeing it does nothing;
    /// - anything else goes to the runtime with the same numbers, and a null pointer is an error.
    fn allocator(
        &mut self,
        code: &'p Function,
        operation: &str,
        path: &str,
        arguments: &[Id],
    ) -> Step<()> {
        let (types, result) = self.types_of(path, arguments)?;
        let call = match (operation, types.len()) {
            ("allocate", 3) => "mir2llvm_allocate",
            ("allocate_zeroed", 3) => "mir2llvm_allocate_zeroed",
            ("reallocate", 5) => "mir2llvm_reallocate",
            ("deallocate", 4) => "mir2llvm_deallocate",
            _ => return Err(format!("the allocator's `{operation}`").into()),
        };
        let mut walk = Walk::new(self, code, Vec::new(), Ty::Unit, false, Notes::default())?;
        let mut state = walk.start();
        let mut values = Vec::new();
        for &ty in &types {
            let value = walk.any_value(&mut state, ty, "an argument".into())?;
            if let Value::Scalar(it) | Value::Pointer(it, _) = value {
                walk.mark(&mut state, it);
            }
            values.push((value, ty));
        }
        walk.passes(&mut state, &values, result, 0)?;
        let mut words = Vec::new();
        for (it, _) in &values[1..] {
            let (Value::Scalar(it) | Value::Pointer(it, _)) = it else {
                return Err("the allocator takes more than numbers".into());
            };
            words.push(*it);
        }
        let mut ends = Vec::new();
        walk.explores(state, None, None, &mut ends)?;
        for end in &mut ends {
            let state = &mut end.state;
            walk.registers = std::mem::take(&mut end.registers);
            let zero = walk.m.terms.zero();
            // The first is the pointer of the two that take one.
            let size = words[usize::from(types.len() > 3)];
            let is_empty = walk.m.terms.equal(size, zero);
            let gives = |walk: &mut Walk, state: &mut State, at: Option<T>| -> Step<Rope> {
                let field = match at {
                    Some(it) => Rope::term(&walk.m.terms, it),
                    None => Rope::new(),
                };
                let variant = usize::from(at.is_none());
                let it = walk.construct(state, result, variant, &[field])?;
                walk.encode(result, &it)
            };
            let Some((name, given, block)) = &end.call else {
                if operation == "reallocate" {
                    return failed("a block that isn't moved");
                }
                walk.must(state, is_empty, &|| {
                    "only a block without bytes needs no call".into()
                });
                let bytes = match operation {
                    "deallocate" => Rope::new(),
                    _ => gives(&mut walk, state, Some(words[1]))?,
                };
                walk.returns(state, &bytes, result)?;
                continue;
            };
            if name != call || given.len() != words.len() {
                return failed(format!("the allocator's `{operation}` calls {name}"));
            }
            for (own, it) in words.iter().zip(given) {
                walk.same(state, *own, *it, &|| format!("an argument of {name}"))?;
            }
            if operation != "reallocate" {
                let has_bytes = walk.m.terms.not(is_empty);
                walk.must(state, has_bytes, &|| {
                    "a block without bytes needs no call".into()
                });
            }
            let Some(block) = *block else {
                walk.returns(state, &Rope::new(), result)?;
                continue;
            };
            // Each way knows whether it is null.
            let is_null = walk.m.terms.equal(block, zero);
            let is_known = state.known.contains(&is_null);
            if !is_known {
                let is_some = walk.m.terms.not(is_null);
                walk.must(state, is_some, &|| "a null pointer is an error".into());
            }
            let bytes = gives(&mut walk, state, (!is_known).then_some(block))?;
            walk.returns(state, &bytes, result)?;
        }
        Ok(())
    }
}

/// A way through one of the allocator's functions, up to its return.
pub struct End {
    state: State,
    registers: Vec<Option<Reg>>,
    /// The runtime's function, its arguments and its result.
    call: Option<(String, Vec<T>, Option<T>)>,
}

impl Walk<'_, '_> {
    /// Goes each way by itself up to where it returns.
    fn explores(
        &mut self,
        state: State,
        from: Option<usize>,
        call: Option<(String, Vec<T>, Option<T>)>,
        ends: &mut Vec<End>,
    ) -> Step<()> {
        let (mut state, mut call, mut from) = (state, call, from);
        if ends.len() > 8 {
            return Err("the allocator has more ways than it needs".into());
        }
        loop {
            // These depend on the block before.
            while let Instruction::Phi(ty, ways) = &self.line(&state)?.does {
                let line = self.line(&state)?;
                let is_it = |it: &&(Llvm, String)| self.code.labels.get(&it.1).copied() == from;
                let way = ways
                    .iter()
                    .find(is_it)
                    .ok_or("a `phi` without this block")?;
                let it = self.operand(&state, ty, &way.0)?;
                self.registers[line.result.ok_or("a `phi` without a register")?] = Some(it);
                state.at.1 += 1;
            }
            let line = self.next(&mut state)?;
            // Each way ends, as none goes back.
            let goes_on = |walk: &mut Self, state: &mut State, to: &str| {
                let before = state.at.0;
                walk.goes_to(state, to)?;
                match state.at.0 > before {
                    true => Ok(()),
                    false => Err(Stop::from("a jump back in the allocator")),
                }
            };
            match &line.does {
                // A zero-size allocation yields a dangling pointer made
                // from its alignment. The return check verifies the address.
                Instruction::Cast(llvm::Cast::IntToPtr, _, (ty, value), Type_::Pointer)
                    if *ty == self.m.llvm.target.word() && call.is_none() =>
                {
                    let bits = self.number(&mut state, ty, value)?;
                    self.registers[line.result.ok_or("missing allocation result")?] =
                        Some(Reg::Pointer(bits, None));
                    state.at.1 += 1;
                }
                Instruction::Return(_) => {
                    let registers = self.registers.clone();
                    ends.push(End {
                        state,
                        registers,
                        call,
                    });
                    return Ok(());
                }
                Instruction::Jump(to) => {
                    from = Some(state.at.0);
                    goes_on(self, &mut state, to)?;
                }
                Instruction::Branch(condition, yes, no) => {
                    let condition = self.number(&mut state, &Type_::Int(1), condition)?;
                    let opposite = self.m.terms.not(condition);
                    let before = Some(state.at.0);
                    for (to, fact) in [(yes, condition), (no, opposite)] {
                        let mut way = state.clone();
                        match self.given(&mut way, fact) {
                            Err(Stop::Dead) => continue,
                            it => it?,
                        }
                        goes_on(self, &mut way, to)?;
                        self.explores(way, before, call.clone(), ends)?;
                    }
                    return Ok(());
                }
                Instruction::Call {
                    callee: Llvm::Global(name, 0),
                    arguments,
                    is_fast: false,
                    ..
                } if call.is_none() => {
                    let mut given = Vec::new();
                    for it in arguments {
                        given.push(self.number(&mut state, &it.value.0, &it.value.1)?);
                    }
                    let mut result = None;
                    if let Some(index) = line.result {
                        let it = self.m.terms.any_word();
                        self.registers[index] = Some(Reg::Pointer(
                            it,
                            Some(Provenance::new(&mut self.m.terms, it)),
                        ));
                        result = Some(it);
                    }
                    call = Some((name.clone(), given, result));
                    state.at.1 += 1;
                }
                _ => return failed(format!("the allocator does `{}`", line.text)),
            }
        }
    }

    /// A function for a `dyn` calls the one that it found with its own arguments, and gives what that gives.
    fn passes_on(
        &mut self,
        state: &mut State,
        symbol: Symbol,
        values: &[(Value, Id)],
        result: Id,
    ) -> Step<()> {
        // Its result goes right to where the caller wants it, which is memory that nothing here reads.
        let value = self.calls(state, Err(symbol), None, values, result)?;
        let bytes = self.encode(result, &value)?;
        self.returns(state, &bytes, result)
    }
}

/// Its contract allows any answer.
fn is_no(code: &Function) -> Step<()> {
    let [block] = &code.blocks[..] else {
        return failed("a hint that does something");
    };
    match &block[..] {
        [only] if only.does == Instruction::Return(Some((Type_::Int(1), Llvm::Number(0)))) => {
            Ok(())
        }
        _ => failed("a hint that does something"),
    }
}

/// A static's first bytes, where some may be anything, and the addresses in it.
struct Image {
    bytes: Vec<Option<u8>>,
    symbols: BTreeMap<usize, (Symbol, i64)>,
}

impl Image {
    fn put(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let start = at as usize;
        let place = self.bytes.get_mut(start..start + bytes.len());
        for (to, it) in place
            .ok_or("a constant doesn't fit in its static")?
            .iter_mut()
            .zip(bytes)
        {
            *to = Some(*it);
        }
        Ok(())
    }

    fn points(&mut self, at: u64, symbol: Symbol, offset: i64) {
        self.symbols.insert(at as usize, (symbol, offset));
    }
}
