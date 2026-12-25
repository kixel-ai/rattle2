//! Puts a module together: its types, functions and constants, each only once and with a number of its own.

use crate::emit::{Emitter, Global};
use crate::ir::{self, Encoder, Expr, Function, Statement};
use crate::memory::Defined;
use rattle_ir::typed::fold;
use rattle_ir::types::Result;
use std::collections::{BTreeSet, HashMap};
use wasm_encoder::{
    ArrayType, CodeSection, CompositeInnerType, CompositeType, ConstExpr, DataSection, Encode,
    ExportKind, ExportSection, FieldType, FunctionSection, GlobalSection, GlobalType,
    HeapType, Instruction as I, MemorySection, MemoryType, NameMap, NameSection, StorageType,
    StructType, SubType, TypeSection, ValType,
};

/// Where a program's own data starts in linear memory. No pointer is less than this but those that lead nowhere.
pub const DATA: i32 = 1024;

const PAGE: usize = 1 << 16;

/// A function that a host can call.
pub struct Export {
    pub name: String,
    pub function: usize,
}

fn each_expr(body: &[Statement], visit: &mut impl FnMut(&Expr)) {
    for it in body {
        it.operands().into_iter().for_each(|it| it.each(visit));
        it.bodies()
            .into_iter()
            .for_each(|it| each_expr(it, visit));
    }
}

fn each_statement(body: &[Statement], visit: &mut impl FnMut(&Statement)) {
    for it in body {
        visit(it);
        it.bodies()
            .into_iter()
            .for_each(|it| each_statement(it, visit));
    }
}

/// The functions that a function calls.
fn callees(function: &Function) -> Vec<usize> {
    let mut all = Vec::new();
    each_expr(&function.body, &mut |it| {
        if let Expr::Call(it, _) = it {
            all.push(*it);
        }
    });
    each_statement(&function.body, &mut |it| {
        if let Statement::Call(_, it, _) = it {
            all.push(*it);
        }
    });
    all
}

fn in_type(ty: ValType, found: &mut BTreeSet<u32>) {
    if let ValType::Ref(it) = ty
        && let HeapType::Concrete(it) = it.heap_type
    {
        found.insert(it);
    }
}

fn in_expr(it: &Expr, found: &mut BTreeSet<u32>) {
    match it {
        Expr::Op(it, _) => {
            ir::retyped(it, &mut |it| {
                found.insert(it);
                it
            });
        }
        Expr::Null(HeapType::Concrete(it)) => {
            found.insert(*it);
        }
        _ => {}
    }
}

/// All types that these functions and constants have something to do with.
fn types_of(functions: &[&Function], globals: &[Global]) -> BTreeSet<u32> {
    let mut found = BTreeSet::new();
    for function in functions {
        let own = function.locals.iter().chain(&function.results);
        own.for_each(|it| in_type(*it, &mut found));
        each_expr(&function.body, &mut |it| in_expr(it, &mut found));
        each_statement(&function.body, &mut |it| {
            if let Statement::Do(it, _) = it {
                in_expr(&Expr::Op(it.clone(), Vec::new()), &mut found);
            }
        });
    }
    for it in globals {
        in_type(it.ty, &mut found);
        it.value.each(&mut |it| in_expr(it, &mut found));
    }
    found
}

fn fields_of(it: &Defined) -> Vec<FieldType> {
    match it {
        Defined::Struct(all) => all.clone(),
        Defined::Array(it) => vec![*it],
    }
}

/// The class of each type, where two are in one if they are the same all the way.
fn same_types(types: &[Defined]) -> (Vec<u32>, usize) {
    let shape = |it: &Defined| {
        let is_array = matches!(it, Defined::Array(_));
        let fields = fields_of(it).into_iter().map(|it| match it.element_type {
            StorageType::Val(ValType::Ref(own)) => match own.heap_type {
                HeapType::Concrete(_) => (None, it.mutable),
                _ => (Some(it.element_type), it.mutable),
            },
            own => (Some(own), it.mutable),
        });
        (is_array, fields.collect::<Vec<_>>())
    };
    let leads: Vec<Vec<usize>> = types
        .iter()
        .map(|it| {
            let mut all = Vec::new();
            for it in fields_of(it) {
                if let StorageType::Val(ValType::Ref(own)) = it.element_type
                    && let HeapType::Concrete(it) = own.heap_type
                {
                    all.push(it as usize);
                }
            }
            all
        })
        .collect();
    let (classes, count) = fold::classes(types.iter().map(shape), &leads);
    (classes.into_iter().map(|it| it as u32).collect(), count)
}

/// Whether an engine computes it before anything runs.
fn is_constant(it: &Expr) -> bool {
    match it {
        Expr::I32(_)
        | Expr::I64(_)
        | Expr::F32(_)
        | Expr::F64(_)
        | Expr::V128(_)
        | Expr::Null(_) => true,
        Expr::Op(it, all) => {
            matches!(
                it,
                I::GlobalGet(_)
                    | I::StructNew(_)
                    | I::StructNewDefault(_)
                    | I::ArrayNew(_)
                    | I::ArrayNewDefault(_)
                    | I::ArrayNewFixed { .. }
            ) && all.iter().all(is_constant)
        }
        _ => false,
    }
}

/// A function's bytes but for the numbers of those that it calls.
struct Written {
    ty: u32,
    locals: Vec<ValType>,
    bytes: Vec<u8>,
    holes: Vec<(usize, usize)>,
}

/// The module's bytes.
pub fn write(emitter: Emitter, exports: &[Export], has_names: bool) -> Result<Vec<u8>> {
    let is_hybrid = emitter.is_hybrid;
    let (functions, globals, data) = (emitter.functions, emitter.globals, emitter.data);
    let types: Result<Vec<Defined>> = emitter
        .gc
        .types
        .into_iter()
        .map(|it| it.ok_or("a type isn't finished".into()))
        .collect();
    let types = types?;

    // What nothing calls is left out.
    let mut places: HashMap<usize, usize> = HashMap::new();
    let mut all = Vec::new();
    let mut open: Vec<usize> = exports.iter().rev().map(|it| it.function).collect();
    while let Some(it) = open.pop() {
        if places.contains_key(&it) {
            continue;
        }
        places.insert(it, all.len());
        all.push(&functions[it]);
        open.extend(callees(&functions[it]).into_iter().rev());
    }

    let mut section = TypeSection::new();
    let (classes, _) = same_types(&types);
    let mut numbers = vec![u32::MAX; types.len()];
    let mut order = Vec::new();
    let mut number_of_class: HashMap<u32, u32> = HashMap::new();
    let mut open: Vec<u32> = types_of(&all, &globals).into_iter().rev().collect();
    while let Some(it) = open.pop() {
        let class = classes[it as usize];
        if number_of_class.contains_key(&class) {
            continue;
        }
        number_of_class.insert(class, order.len() as u32);
        order.push(it);
        let mut more = BTreeSet::new();
        for field in fields_of(&types[it as usize]) {
            if let StorageType::Val(it) = field.element_type {
                in_type(it, &mut more);
            }
        }
        open.extend(more);
    }
    for (number, class) in numbers.iter_mut().zip(&classes) {
        *number = number_of_class.get(class).copied().unwrap_or(u32::MAX);
    }
    let renumbered = |it: FieldType| FieldType {
        element_type: match it.element_type {
            StorageType::Val(it) => StorageType::Val(ir::value_type(it, &numbers)),
            it => it,
        },
        ..it
    };
    if !order.is_empty() {
        section.ty().rec(order.iter().map(|&it| {
            let inner = match &types[it as usize] {
                Defined::Struct(fields) => CompositeInnerType::Struct(StructType {
                    fields: fields.iter().map(|it| renumbered(*it)).collect(),
                }),
                Defined::Array(it) => CompositeInnerType::Array(ArrayType(renumbered(*it))),
            };
            SubType {
                is_final: true,
                supertype_idxs: Vec::new().into(),
                composite_type: CompositeType {
                    inner,
                    shared: false,
                    descriptor: None,
                    describes: None,
                },
            }
        }));
    }

    let mut signatures: HashMap<(Vec<ValType>, Vec<ValType>), u32> = HashMap::new();
    let mut written = Vec::new();
    for function in &all {
        let own = |all: &[ValType]| -> Vec<ValType> {
            let all = all.iter().map(|it| ir::value_type(*it, &numbers));
            all.collect()
        };
        let key = (own(&function.parameters), own(&function.results));
        let next = order.len() as u32 + signatures.len() as u32;
        let ty = *signatures.entry(key.clone()).or_insert_with(|| {
            section.ty().function(key.0, key.1);
            next
        });
        let (locals, more) = ir::numbered(function);
        let mut encoder = Encoder {
            locals: &locals,
            types: &numbers,
            ..Encoder::default()
        };
        encoder
            .statements(&function.body)
            .map_err(|error| format!("in {}: {error}", function.path))?;
        written.push(Written {
            ty,
            locals: own(&more),
            bytes: encoder.bytes,
            holes: encoder.calls,
        });
    }

    let texts = written.iter().map(|it| (it.ty, &it.locals, &it.bytes));
    let calls: Vec<Vec<usize>> = written
        .iter()
        .map(|it| it.holes.iter().map(|it| places[&it.1]).collect())
        .collect();
    let (classes, count) = fold::classes(texts, &calls);
    // The more calls there are of one, the fewer bytes its number should take.
    let mut firsts = vec![usize::MAX; count];
    let mut uses = vec![0; count];
    for (at, &class) in classes.iter().enumerate() {
        if firsts[class] == usize::MAX {
            firsts[class] = at;
            calls[at].iter().for_each(|&it| uses[classes[it]] += 1);
        }
    }
    let mut sorted: Vec<usize> = (0..count).collect();
    sorted.sort_by_key(|&it| std::cmp::Reverse(uses[it]));
    let mut final_number = vec![0u32; count];
    for (number, &class) in sorted.iter().enumerate() {
        final_number[class] = number as u32;
    }

    let mut module = wasm_encoder::Module::new();
    module.section(&section);
    let (mut declared, mut code) = (FunctionSection::new(), CodeSection::new());
    let mut names = NameMap::new();
    for (number, &class) in sorted.iter().enumerate() {
        let at = firsts[class];
        let own = &written[at];
        declared.function(own.ty);
        names.append(number as u32, &all[at].path);
        let mut bytes = Vec::new();
        let mut runs: Vec<(u32, ValType)> = Vec::new();
        for &it in &own.locals {
            match runs.last_mut() {
                Some(run) if run.1 == it => run.0 += 1,
                _ => runs.push((1, it)),
            }
        }
        runs.len().encode(&mut bytes);
        for (count, ty) in runs {
            count.encode(&mut bytes);
            ty.encode(&mut bytes);
        }
        let mut start = 0;
        for &(hole, callee) in &own.holes {
            bytes.extend(&own.bytes[start..hole]);
            final_number[classes[places[&callee]]].encode(&mut bytes);
            start = hole;
        }
        bytes.extend(&own.bytes[start..]);
        bytes.push(0x0b);
        code.raw(&bytes);
    }
    module.section(&declared);

    let heap = (DATA as usize + data.len()).next_multiple_of(16);
    if is_hybrid {
        let mut memories = MemorySection::new();
        memories.memory(MemoryType {
            minimum: heap.div_ceil(PAGE) as u64,
            maximum: None,
            memory64: false,
            shared: false,
            page_size_log2: None,
        });
        module.section(&memories);
    }
    let mut constants = GlobalSection::new();
    for it in &globals {
        if !is_constant(&it.value) {
            return Err("no translation for a static that takes code to make".into());
        }
        let mut encoder = Encoder {
            types: &numbers,
            ..Encoder::default()
        };
        encoder.expr(&it.value)?;
        let ty = GlobalType {
            val_type: ir::value_type(it.ty, &numbers),
            mutable: false,
            shared: false,
        };
        constants.global(ty, &ConstExpr::raw(encoder.bytes));
    }
    let mut exported = ExportSection::new();
    if is_hybrid {
        // Where a host can put what it lends.
        let ty = GlobalType {
            val_type: ValType::I32,
            mutable: false,
            shared: false,
        };
        constants.global(ty, &ConstExpr::i32_const(heap as i32));
        exported.export("memory", ExportKind::Memory, 0);
        exported.export("heap", ExportKind::Global, globals.len() as u32);
    }
    if !constants.is_empty() {
        module.section(&constants);
    }
    for it in exports {
        let number = final_number[classes[places[&it.function]]];
        exported.export(&it.name, ExportKind::Func, number);
    }
    module.section(&exported);
    module.section(&code);
    if !data.is_empty() {
        let mut section = DataSection::new();
        section.active(0, &ConstExpr::i32_const(DATA), data);
        module.section(&section);
    }
    if has_names {
        let mut section = NameSection::new();
        section.functions(&names);
        module.section(&section);
    }
    Ok(module.finish())
}
