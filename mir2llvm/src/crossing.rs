//! Functions that C calls by the names of a [`Binding`], and those of C's that a crate only declares.
//!
//! Between our own functions a value goes as `form.rs` says, and C has the ways of `abi.rs`. Where those differ, a value goes
//! through memory, which LLVM then removes.

use crate::abi::{self, Convention, Part, Value, Way};
use crate::code::{Code, POINTER, Scalar, U64};
use crate::emit::Emitter;
use crate::form::Form;
use crate::value::{self, at};
use crate::{Target, planted};
use rattle_ir::layout::Layout;
use rattle_ir::types::{Id, Result, Type};

/// A parameter on its way to or from C.
struct Crossing {
    ty: Id,
    /// A slice's address and its length, or one value.
    values: Vec<Value>,
    /// For a slice, what an address that isn't null has to be aligned to.
    slice: Option<u64>,
}

/// What a function takes from C and gives back, or the other way around.
struct Boundary {
    parameters: Vec<Crossing>,
    convention: Convention,
}

impl Emitter<'_, '_> {
    // ---- What C has a type for

    fn boundary(&mut self, parameters: &[Id], result: Id) -> Result<Boundary> {
        let mut crossings = Vec::new();
        for &ty in parameters {
            crossings.push(self.crossing(ty)?);
        }
        let result = match self.types.get(result) {
            Type::Unit => None,
            _ if self.slice_of(result).is_some() => {
                return Err(self.no_type(result, "C can't return a slice"));
            }
            _ => Some(self.c_value(result)?),
        };
        let mut values: Vec<Value> = Vec::new();
        for it in &crossings {
            values.extend(it.values.iter().cloned());
        }
        let target = planted!(self.options, OtherRules => match self.options.target {
            Target::WindowsX64 => Target::LinuxX64,
            _ => Target::WindowsX64,
        }, self.options.target);
        Ok(Boundary {
            convention: abi::convention(target, &values, result.as_ref())?,
            parameters: crossings,
        })
    }

    fn crossing(&mut self, ty: Id) -> Result<Crossing> {
        let Some(element) = self.slice_of(ty) else {
            return Ok(Crossing {
                ty,
                values: vec![self.c_value(ty)?],
                slice: None,
            });
        };
        let one = |scalar: Scalar| Value {
            size: 8,
            align: 8,
            scalars: vec![(0, scalar)],
            is_aggregate: false,
        };
        // What it leads to has to have a layout that C knows, too.
        self.check_c(element, true)?;
        Ok(Crossing {
            ty,
            values: planted!(self.options, SwappedSlice => vec![one(U64), one(POINTER)],
                vec![one(POINTER), one(U64)]),
            slice: Some(self.layout(element)?.align),
        })
    }

    /// The type of a slice's elements.
    fn slice_of(&self, ty: Id) -> Option<Id> {
        match self.types.get(ty) {
            Type::Named(path, arguments)
                if ["core::slice::RefSlice", "core::slice::MutSlice"].contains(&path.as_str()) =>
            {
                arguments.first().copied()
            }
            _ => None,
        }
    }

    fn no_type(&self, ty: Id, why: &str) -> String {
        format!("no translation for {} in C: {why}", self.types.name(ty))
    }

    /// A value that C passes by itself.
    fn c_value(&mut self, ty: Id) -> Result<Value> {
        self.check_c(ty, false)?;
        let mut scalars = Vec::new();
        self.scalars(ty, 0, &mut scalars)?;
        scalars.sort_by_key(|it| it.0);
        // The variants of an enum have their tag in one place.
        scalars.dedup();
        let is_aggregate = match self.types.get(ty) {
            Type::Named(path, _) if path == OPTION => false,
            // An enum without data is its tag.
            Type::Named(..) => {
                self.is_struct(ty)? || self.layout(ty)?.size != self.layout(ty)?.tag.1
            }
            _ => false,
        };
        let layout = self.layout(ty)?;
        Ok(Value {
            size: layout.size,
            align: layout.align,
            scalars,
            is_aggregate,
        })
    }

    /// Refuses a type that C may lay out in another way, or has none of. Rattle allows these for its own `extern "C"`.
    fn check_c(&mut self, ty: Id, is_inside: bool) -> Result<()> {
        if self.slice_of(ty).is_some() {
            return match is_inside {
                true => Ok(()),
                false => Err(self.no_type(ty, "a slice is only a parameter or a field")),
            };
        }
        match self.types.get(ty).clone() {
            Type::Bool
            | Type::Usize
            | Type::Isize
            | Type::RawPointer
            | Type::NonNull
            | Type::Float(_)
            | Type::MaybeNan(_) => Ok(()),
            Type::Int(it) if it.bits() <= 64 => Ok(()),
            Type::Int(_) => Err(self.no_type(ty, "Windows has no such number")),
            Type::Unit => Err(self.no_type(ty, "nothing there has no size")),
            Type::Simd(..) => {
                Err(self.no_type(ty, "how a vector is passed depends on the processor"))
            }
            Type::MaybeUninit(_) | Type::Array(..) if !is_inside => {
                Err(self.no_type(ty, "it is only a field there"))
            }
            Type::Array(_, 0) => Err(self.no_type(ty, "nothing there has no size")),
            Type::MaybeUninit(inner) | Type::Array(inner, _) => self.check_c(inner, true),
            Type::Named(path, arguments) if path == OPTION => match arguments[..] {
                [it] if *self.types.get(it) == Type::NonNull => Ok(()),
                _ => Err(self.no_type(ty, "only an address can be missing")),
            },
            Type::Named(path, arguments) => {
                self.check_repr(ty, &path, is_inside)?;
                for fields in self.types.variants(&path, &arguments)? {
                    for it in fields {
                        self.check_c(it, true)?;
                    }
                }
                match self.layout(ty)?.size {
                    0 => Err(self.no_type(ty, "nothing there has no size")),
                    _ => Ok(()),
                }
            }
            Type::Const(_) | Type::Witness(..) => Err(self.no_type(ty, "it is no type")),
        }
    }

    /// MIR has each type's layout, and not whether the source promised that it is C's.
    fn check_repr(&self, ty: Id, path: &str, is_inside: bool) -> Result<()> {
        let shape = self.request.interface.and_then(|it| it.types.get(path));
        let Some(shape) = shape else {
            return Err(self.no_type(ty, "it isn't a public type of our crates, with a `repr`"));
        };
        let reprs: Vec<&str> = shape.reprs.iter().map(String::as_str).collect();
        let is_number = |it: &str| {
            let digits = it.strip_prefix(['u', 'i']).unwrap_or_default();
            ["8", "16", "32", "64"].contains(&digits)
        };
        match (&reprs[..], shape.variants.is_some()) {
            (["C"], false) => Ok(()),
            (["transparent"], false) if is_inside => Ok(()),
            (["transparent"], false) => Err(self.no_type(ty, "it is only a field there")),
            ([it], true) if is_number(it) => Ok(()),
            (_, true) => Err(self.no_type(ty, "an enum needs a `repr` with just its number")),
            (_, false) => Err(self.no_type(ty, "a struct needs `repr(C)`, and nothing else in it")),
        }
    }

    /// Adds each scalar of a value at this offset, in every variant.
    fn scalars(&mut self, ty: Id, offset: u64, into: &mut Vec<(u64, Scalar)>) -> Result<()> {
        if let Some(it) = Scalar::of(self.types, ty) {
            into.push((offset, it));
            return Ok(());
        }
        match self.types.get(ty).clone() {
            Type::MaybeUninit(inner) => self.scalars(inner, offset, into)?,
            Type::Array(element, len) => {
                let size = self.layout(element)?.size;
                // Nobody asks about more than fits in registers, which is 32 bytes.
                for index in 0..len.min(33) {
                    self.scalars(element, offset + index * size, into)?;
                }
            }
            Type::Named(path, _) if path == OPTION => into.push((offset, POINTER)),
            Type::Named(path, arguments) => {
                let layout = self.layout(ty)?;
                let (at, bytes) = layout.tag;
                if bytes > 0 {
                    let bits = 8 * bytes as u32;
                    into.push((offset + at, self.tag_of(ty, bits)));
                }
                let variants = self.types.variants(&path, &arguments)?;
                for (fields, offsets) in variants.iter().zip(&layout.offsets) {
                    for (field, at) in fields.iter().zip(offsets) {
                        self.scalars(*field, offset + at, into)?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// An enum's number, which its `repr` says the sign of.
    fn tag_of(&self, ty: Id, bits: u32) -> Scalar {
        let tag = match self.types.get(ty) {
            Type::Named(path, _) => self.types.program.definitions.get(path),
            _ => None,
        };
        let tag = tag.and_then(|it| it.repr.tag);
        Scalar::integer(bits, tag.is_some_and(|it| it.is_signed()))
    }

    // ---- Between the two

    /// Has what C passes as our own call takes it.
    fn from_c(
        &mut self,
        code: &mut Code,
        form: &Form,
        way: &Way,
        registers: &[String],
    ) -> Vec<String> {
        match (way, registers) {
            (Way::Parts(parts), _) if is_same(form, parts) => parts
                .iter()
                .zip(registers)
                .map(|(part, it)| format!("{} {it}", part.ty))
                .collect(),
            (Way::Parts(parts), _) => {
                let room = room(code, &form.layout, end(parts), 8);
                put(code, parts, registers, &room);
                value::passed(code, form, &room)
            }
            // The memory is only the callee's.
            (Way::Address(_), [address, ..]) => value::passed(code, form, address),
            (Way::Address(_), []) => Vec::new(),
        }
    }

    /// Has what our own call passes as C takes it, without the types.
    fn to_c(
        &mut self,
        code: &mut Code,
        form: &Form,
        way: &Way,
        registers: &[String],
    ) -> Vec<String> {
        match way {
            Way::Parts(parts) if is_same(form, parts) => registers.to_vec(),
            Way::Parts(parts) => {
                let from = memory(code, form, registers, end(parts), 8);
                let load = |it: &Part| {
                    let from = at(code, &from, it.offset);
                    code.value(format_args!("load {}, ptr {from}, align 8", it.ty))
                };
                parts.iter().map(load).collect()
            }
            // The stack has nothing with a smaller alignment.
            Way::Address(_) => vec![memory(code, form, registers, 0, 8)],
        }
    }

    // ---- C calls us

    /// A function of C's with this name, which passes its arguments on to ours.
    pub fn c_export(&mut self, path: &str, symbol: &str) -> Result<String> {
        self.check_callbacks(path)?;
        let (parameters, result) = self.types_of(path, &[])?;
        let boundary = self.boundary(&parameters, result)?;
        let signature = self.signature(&parameters, result)?;
        let name = self.function(path, &[])?;
        let form = self.form(result)?;
        let mut code = Code::new(self.options);
        let (mut own, mut arguments) = (Vec::new(), Vec::new());
        let returned = match &boundary.convention.result {
            Way::Address(attributes) => {
                own.push(format!("ptr {attributes} %result"));
                "%result".to_string()
            }
            Way::Parts(parts) if signature.is_result_in_memory => {
                room(&mut code, &form.layout, end(parts), 8)
            }
            Way::Parts(_) => String::new(),
        };
        if signature.is_result_in_memory {
            arguments.push(format!("ptr {returned}"));
        }
        let mut ways = boundary.convention.parameters.iter();
        for it in &boundary.parameters {
            let form = self.form(it.ty)?;
            let mut taken = Vec::new();
            for way in ways.by_ref().take(it.values.len()) {
                let mut registers = Vec::new();
                for ty in types(way) {
                    let name = format!("%a{}", own.len());
                    own.push(format!("{ty} {name}"));
                    registers.push(name);
                }
                if it.slice.is_some() {
                    taken.extend(registers);
                } else {
                    arguments.extend(self.from_c(&mut code, &form, way, &registers));
                }
            }
            if let (Some(align), [first, second]) = (it.slice, &taken[..]) {
                let (address, len) =
                    planted!(self.options, SwappedSlice => (second, first), (first, second));
                // C may give null for a slice without elements, and Rattle has no such slice.
                let is_null = code.value(format_args!("icmp eq ptr {address}, null"));
                let address = code.value(format_args!(
                    "select i1 {is_null}, ptr inttoptr (i64 {align} to ptr), ptr {address}"
                ));
                arguments.extend([format!("ptr {address}"), format!("i64 {len}")]);
            }
        }
        let call = format!(
            "call fastcc {} {name}({})",
            signature.result,
            arguments.join(", ")
        );
        let registers = if signature.result == "void" {
            code.line(format_args!("{call}"));
            Vec::new()
        } else {
            let value = code.value(format_args!("{call}"));
            let count = form.registers().map_or(0, |it| it.len());
            value::split(&mut code, &signature.result, count, value)
        };
        let way = &boundary.convention.result;
        match way {
            Way::Address(_) => {
                if !signature.is_result_in_memory {
                    value::put(&mut code, &form, &registers, &returned);
                }
                code.line(format_args!("ret void"));
            }
            Way::Parts(parts) => {
                let registers = match signature.is_result_in_memory {
                    true => vec![returned],
                    false => registers,
                };
                let values = match parts[..] {
                    [] => Vec::new(),
                    _ => self.to_c(&mut code, &form, way, &registers),
                };
                let typed = parts.iter().zip(values);
                let typed: Vec<_> = typed
                    .map(|(it, value)| format!("{} {value}", it.ty))
                    .collect();
                value::returns(&mut code, &typed);
            }
        }
        let storage = match self.options.target.triple().contains("windows") {
            true => "dllexport ",
            false => "",
        };
        let symbol =
            planted!(self.options, WrongSymbol => format!("{symbol}_"), symbol.to_string());
        Ok(format!(
            "\n; {path}\ndefine {storage}{} @{symbol}({}) #0 {{\nentry:\n{}}}\n",
            result_text(way),
            own.join(", "),
            code.text
        ))
    }

    // ---- We call C

    /// The body of a function that a crate only declares: it calls C's, in the place of the program's model.
    pub fn import_text(&mut self, symbol: &str, parameters: &[Id], result: Id) -> Result<String> {
        let boundary = self.boundary(parameters, result)?;
        let signature = self.signature(parameters, result)?;
        let form = self.form(result)?;
        let mut code = Code::new(self.options);
        let (mut declared, mut given) = (Vec::new(), Vec::new());
        let returned = match (&boundary.convention.result, signature.is_result_in_memory) {
            (_, true) => "%a0".to_string(),
            (Way::Address(_), false) => room(&mut code, &form.layout, 0, 1),
            (Way::Parts(_), false) => String::new(),
        };
        if let Way::Address(attributes) = &boundary.convention.result {
            declared.push(format!("ptr {attributes}"));
            given.push(format!("ptr {attributes} {returned}"));
        }
        let mut next = usize::from(signature.is_result_in_memory);
        let mut ways = boundary.convention.parameters.iter();
        for it in &boundary.parameters {
            let form = self.form(it.ty)?;
            let count = form.registers().map_or(1, |it| it.len());
            let registers: Vec<_> = (next..next + count).map(|it| format!("%a{it}")).collect();
            next += count;
            for (index, way) in ways.by_ref().take(it.values.len()).enumerate() {
                let index =
                    planted!(self.options, SwappedSlice if it.slice.is_some() => 1 - index, index);
                let values = match it.slice {
                    Some(_) => vec![registers[index].clone()],
                    None => self.to_c(&mut code, &form, way, &registers),
                };
                for (ty, value) in types(way).into_iter().zip(values) {
                    given.push(format!("{ty} {value}"));
                    declared.push(ty);
                }
            }
        }
        let way = &boundary.convention.result;
        let call = format!(
            "call {} @{symbol}({}) nounwind",
            result_text(way),
            given.join(", ")
        );
        match way {
            Way::Parts(parts) if !parts.is_empty() => {
                let ty = whole_type(parts);
                let value = code.value(format_args!("{call}"));
                let values = value::split(&mut code, &ty, parts.len(), value);
                if signature.is_result_in_memory {
                    put(&mut code, parts, &values, &returned);
                    code.line(format_args!("ret void"));
                } else {
                    let typed = self.from_c(&mut code, &form, way, &values);
                    value::returns(&mut code, &typed);
                }
            }
            _ => {
                code.line(format_args!("{call}"));
                let typed = match (way, signature.is_result_in_memory) {
                    (Way::Address(_), false) => value::passed(&mut code, &form, &returned),
                    _ => Vec::new(),
                };
                value::returns(&mut code, &typed);
            }
        }
        self.imported.push(format!(
            "declare {} @{symbol}({}) nounwind\n",
            result_text(way),
            declared.join(", ")
        ));
        Ok(code.text)
    }
}

const OPTION: &str = "core::option::Option";

/// Whether C has the same registers for a value as our own calls.
fn is_same(form: &Form, parts: &[Part]) -> bool {
    let own: Vec<(u64, String)> = match (&form.leaves, &form.words) {
        (Some(leaves), _) => leaves
            .iter()
            .map(|it| (it.offset, it.scalar.text()))
            .collect(),
        (None, Some(words)) => words.clone(),
        (None, None) => return false,
    };
    let c = parts.iter().map(|it| (it.offset, &it.ty));
    own.iter().map(|it| (it.0, &it.1)).eq(c)
}

/// The types of the parameters that a value takes, with what LLVM has to know of each.
fn types(way: &Way) -> Vec<String> {
    let text = |ty: &str, attribute: &str| format!("{ty} {attribute}").trim_end().to_string();
    match way {
        Way::Address(attributes) => vec![text("ptr", attributes)],
        Way::Parts(parts) => parts.iter().map(|it| text(&it.ty, it.attribute)).collect(),
    }
}

/// The type of what a call gives in registers.
fn whole_type(parts: &[Part]) -> String {
    match parts {
        [] => "void".into(),
        [only] => only.ty.clone(),
        _ => {
            let types: Vec<&str> = parts.iter().map(|it| it.ty.as_str()).collect();
            format!("{{ {} }}", types.join(", "))
        }
    }
}

fn result_text(way: &Way) -> String {
    match way {
        Way::Address(_) => "void".into(),
        Way::Parts(parts) => {
            let attribute = parts.first().map_or("", |it| it.attribute);
            format!("{attribute} {}", whole_type(parts))
                .trim_start()
                .into()
        }
    }
}

/// Where the last part ends.
fn end(parts: &[Part]) -> u64 {
    parts.last().map_or(0, |it| it.offset + it.bytes)
}

/// New memory for a value, with at least this size and alignment.
fn room(code: &mut Code, layout: &Layout, bytes: u64, align: u64) -> String {
    code.value(format_args!(
        "alloca [{} x i8], align {}",
        layout.size.max(bytes),
        layout.align.max(align)
    ))
}

/// Where a value is that our own call passes, with at least this many bytes there, and this alignment.
fn memory(code: &mut Code, form: &Form, registers: &[String], bytes: u64, align: u64) -> String {
    let layout = &form.layout;
    if form.registers().is_some() {
        let room = room(code, layout, bytes, align);
        value::put(code, form, registers, &room);
        return room;
    }
    // The callee has it for itself.
    let own = registers.first().cloned().unwrap_or_default();
    if bytes <= layout.size && align <= layout.align {
        return own;
    }
    let room = room(code, layout, bytes, align);
    value::copy(code, layout, &room, &own, false);
    room
}

/// Puts what C passed in registers into memory that `room` made for it.
fn put(code: &mut Code, parts: &[Part], registers: &[String], to: &str) {
    for (part, value) in parts.iter().zip(registers) {
        let to = at(code, to, part.offset);
        code.line(format_args!("store {} {value}, ptr {to}, align 8", part.ty));
    }
}
