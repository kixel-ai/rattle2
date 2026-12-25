//! The text of MIR, for people, `rattle/mir2wasm` and Rattle's corpus. [`crate::parse`] reads it too.

use super::wire::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

pub fn all(items: &[Item]) -> String {
    let mut text = Text::default();
    for it in items {
        text.item(it);
    }
    text.0
}

/// These functions, and then each type that they name or that one of those does.
pub fn some(items: &[Item], functions: &[String]) -> Result<String, String> {
    let (mut own, mut types) = (BTreeMap::new(), BTreeMap::new());
    for it in items {
        match it {
            Item::Function(it) => drop(own.insert(it.name, it)),
            Item::Type(it) => drop(types.insert(it.name, it)),
            _ => {}
        }
    }
    let mut text = Text::default();
    let mut named = Vec::new();
    for name in functions {
        let function = own
            .get(name.as_str())
            .ok_or_else(|| format!("the package has no function {name}"))?;
        text.function(function);
        add_named(&function.generics.terms, &mut named);
        add_opened(&function.body, &mut named);
    }
    let (mut at, mut seen) = (0, BTreeSet::new());
    while let Some(name) = named.get(at).copied() {
        at += 1;
        if seen.insert(name)
            && let Some(definition) = types.get(name)
        {
            text.definition(definition);
            add_named(&definition.generics.terms, &mut named);
        }
    }
    Ok(text.0)
}

fn add_named<'a>(terms: &[Term<'a>], names: &mut Vec<&'a str>) {
    for it in terms {
        if let Term::Named(name, _) = it {
            names.push(name);
        }
    }
}

/// The types that a `with_witness` in this body names.
fn add_opened<'a>(body: &[Statement<'a>], names: &mut Vec<&'a str>) {
    for it in body {
        match it {
            Statement::WithWitness(it) => {
                add_named(&it.terms, names);
                add_opened(&it.body, names);
            }
            Statement::WithStorage(_, _, it) | Statement::Block(it) | Statement::Loop(it) => {
                add_opened(it, names);
            }
            Statement::Cond(_, on_true, on_false) => {
                add_opened(on_true, names);
                add_opened(on_false, names);
            }
            Statement::Switch(_, arms, otherwise) => {
                for (_, it) in arms {
                    add_opened(it, names);
                }
                add_opened(otherwise, names);
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct Text(String);

impl Text {
    fn line(&mut self, depth: usize, line: impl Display) {
        self.0.push_str(&"    ".repeat(depth));
        self.0.push_str(&line.to_string());
        self.0.push('\n');
    }

    fn item(&mut self, item: &Item) {
        match item {
            Item::Function(it) => self.function(it),
            Item::Type(it) => self.definition(it),
            Item::Impl(it) => self.implementation(it),
            Item::Static(it) => {
                self.line(0, format!("static {}: {} {{", quoted(it.name), it.ty));
                self.terms(1, 0, &it.terms);
                if it.writable {
                    self.line(1, "writable");
                }
                self.line(1, format!("initial {}", constant(&it.initial)));
                self.line(0, "}\n");
            }
            Item::ThreadLocal(it) => {
                self.line(0, format!("thread_local {}: {} {{", quoted(it.name), it.ty));
                self.terms(1, 0, &it.terms);
                self.line(0, "}\n");
            }
            Item::Missing(name) => self.line(0, format!("missing {}\n", quoted(name))),
        }
    }

    fn function(&mut self, it: &Function) {
        let parameters = it.parameters.iter().enumerate();
        let parameters = parameters.map(|(index, ty)| format!("_{index}: {ty}"));
        self.line(
            0,
            format!(
                "fn {}{}({}) -> {} {{",
                quoted(it.name),
                in_angles(0..it.generics.parameters),
                joined(parameters),
                it.result
            ),
        );
        if !it.hint.is_empty() {
            self.line(1, format!("hint {}", it.hint.join(" ")));
        }
        self.terms(1, it.generics.parameters, &it.generics.terms);
        if let Some((state, local, labels)) = &it.entry {
            self.line(
                1,
                format!("entry resume {} _{local} {labels}", place(state)),
            );
        }
        self.variables(1, it.parameters.len(), &it.variables);
        self.body(1, &it.body);
        self.line(0, "}\n");
    }

    fn terms(&mut self, depth: usize, first: usize, terms: &[Term]) {
        for (index, it) in terms.iter().enumerate() {
            self.line(depth, format!("term t{} = {}", first + index, term(it)));
        }
    }

    fn variables(&mut self, depth: usize, first: usize, types: &[&str]) {
        for (index, ty) in types.iter().enumerate() {
            self.line(depth, format!("let _{}: {ty}", first + index));
        }
    }

    fn definition(&mut self, it: &Definition) {
        let parameters = in_angles(0..it.generics.parameters);
        self.line(0, format!("type {}{parameters} {{", quoted(it.name)));
        self.terms(1, it.generics.parameters, &it.generics.terms);
        for fields in &it.variants {
            self.line(1, format!("variant({})", fields.join(", ")));
        }
        // Only what differs from the default.
        for order in &it.orders {
            self.line(1, format!("order [{}]", joined(order)));
        }
        if !it.discriminants.is_empty() {
            self.line(1, format!("discriminants [{}]", joined(&it.discriminants)));
        }
        if let Some(tag) = it.tag {
            self.line(1, format!("tag {tag}"));
        }
        if it.align != 1 {
            self.line(1, format!("align {}", it.align));
        }
        if let Some((first, last)) = it.valid {
            self.line(1, format!("valid {first} {last}"));
        }
        if it.hides_niche {
            self.line(1, "hides_niche");
        }
        self.line(0, "}\n");
    }

    fn implementation(&mut self, it: &Impl) {
        let parameters = in_angles(0..it.generics.parameters);
        self.line(0, format!("impl {}{parameters} {{", quoted(it.name)));
        self.line(1, format!("trait {}", quoted(it.trait_name)));
        self.terms(1, it.generics.parameters, &it.generics.terms);
        for part in &it.parts {
            self.line(1, format!("part t{part}"));
        }
        for constant in &it.constants {
            let text = match constant {
                ImplConstant::Static(name) => format!("static {}", quoted(name)),
                ImplConstant::Forwarded(parameter, name, index) => {
                    format!("forwarded t{parameter}.{}.{index}", quoted(name))
                }
                ImplConstant::Parameter(parameter) => format!("parameter t{parameter}"),
            };
            self.line(1, format!("constant {text}"));
        }
        for (name, own) in &it.methods {
            self.line(1, format!("method {}{}", quoted(name), in_angles(own)));
        }
        self.line(0, "}\n");
    }

    fn body(&mut self, depth: usize, body: &[Statement]) {
        for it in body {
            self.statement(depth, it);
        }
    }

    /// The end of this line, and then the body in it.
    fn inner(&mut self, depth: usize, head: impl Display, body: &[Statement]) {
        self.line(depth, format!("{head} {{"));
        self.body(depth + 1, body);
        self.line(depth, "}");
    }

    fn statement(&mut self, depth: usize, it: &Statement) {
        match it {
            Statement::Assign(local, it) => {
                self.line(depth, format!("_{local} = {}", rvalue(it)));
            }
            Statement::Store(to, it) => {
                self.line(depth, format!("store {} = {}", place(to), operand(it)));
            }
            Statement::Call(local, of, all) => {
                let line = format!("_{local} = call {}({})", callee(of), operands(all));
                self.line(depth, line);
            }
            Statement::WithStorage(local, ty, body) => {
                self.inner(depth, format!("with_storage _{local}: {ty}"), body);
            }
            Statement::Cond(it, on_true, on_false) => {
                self.line(depth, format!("cond {} {{", operand(it)));
                self.body(depth + 1, on_true);
                if !on_false.is_empty() {
                    self.line(depth, "} else {");
                    self.body(depth + 1, on_false);
                }
                self.line(depth, "}");
            }
            Statement::Switch(it, arms, otherwise) => {
                self.line(depth, format!("switch {} {{", operand(it)));
                for (keys, body) in arms {
                    let keys = joined(keys.iter().map(|it| it.0));
                    self.inner(depth + 1, format!("{keys} =>"), body);
                }
                self.inner(depth + 1, "otherwise =>", otherwise);
                self.line(depth, "}");
            }
            Statement::Block(body) => self.inner(depth, "block", body),
            Statement::Loop(body) => self.inner(depth, "loop", body),
            Statement::Exit(levels) => self.line(depth, format!("exit {levels}")),
            Statement::Return(it) => self.line(depth, format!("return {}", operand(it))),
            Statement::Bulk(local, op, all) => {
                self.line(depth, format!("_{local} = bulk {op}({})", operands(all)));
            }
            Statement::ReadConstant(local, witness, name, index) => {
                let of = format!("{}.{}.{index}", generic(witness), quoted(name));
                self.line(depth, format!("_{local} = read_constant {of}"));
            }
            Statement::WithWitness(it) => {
                let name = quoted(it.trait_name);
                let table = operand(&it.table);
                let witness = it.witness;
                self.line(
                    depth,
                    format!("with_witness {table}: {name} as t{witness} {{"),
                );
                self.terms(depth + 1, witness + 1, &it.terms);
                self.variables(depth + 1, it.first, &it.variables);
                self.body(depth + 1, &it.body);
                self.line(depth, "}");
            }
            Statement::Label(number) => self.line(depth, format!("label {number}")),
            Statement::Abort(kind) => self.line(depth, format!("abort {kind}")),
            Statement::Unreachable => self.line(depth, "unreachable"),
            Statement::Vector(local, it) => {
                self.line(depth, format!("_{local} = vector {}", vector(it)));
            }
        }
    }
}

fn joined<T: Display>(all: impl IntoIterator<Item = T>) -> String {
    let all: Vec<String> = all.into_iter().map(|it| it.to_string()).collect();
    all.join(", ")
}

fn quoted(name: &str) -> String {
    let is_plain = name
        .bytes()
        .all(|it| it.is_ascii_alphanumeric() || it == b'_' || it == b':');
    // One without a name has its number.
    if is_plain || name.starts_with('#') {
        name.to_owned()
    } else {
        format!("\"{name}\"")
    }
}

fn in_angles<T: Display>(terms: impl IntoIterator<Item = T>) -> String {
    let terms = joined(terms.into_iter().map(|it| format!("t{it}")));
    if terms.is_empty() {
        terms
    } else {
        format!("<{terms}>")
    }
}

fn term(it: &Term) -> String {
    match it {
        Term::Type(ty) => (*ty).to_owned(),
        Term::FixedArray(ty, len) => format!("[{ty}; {len}]"),
        Term::FixedSimd(ty, count) => format!("simd [{ty}; {count}]"),
        Term::Simd(lane, count) => format!("simd [t{lane}; t{count}]"),
        Term::MaybeUninit(ty) => format!("maybe_uninit {ty}"),
        Term::Named(name, own) => format!("{}{}", quoted(name), in_angles(own)),
        Term::Impl(name, own) => format!("impl {}{}", quoted(name), in_angles(own)),
        Term::Apply(witness, own) => format!("apply t{witness}{}", in_angles(own)),
        Term::Const(number) => format!("const {number}"),
        Term::Array(element, len) => format!("[t{element}; t{len}]"),
        Term::Part(witness, index) => format!("part t{witness}.{index}"),
    }
}

fn constant(it: &Constant) -> String {
    match it {
        Constant::Scalar(ty, bits) => format!("{}:{ty}", bits.0),
        Constant::Construct(ty, variant, fields) => {
            format!(
                "construct {ty}.{variant}({})",
                joined(fields.iter().map(constant))
            )
        }
        Constant::Bytes(ty, variant, hex) => format!("bytes {ty}.{variant} \"{hex}\""),
        Constant::Function(name, own) => format!("function {}{}", quoted(name), in_angles(own)),
        Constant::Table(witness) => format!("table t{witness}"),
        Constant::Static(name, offset) => format!("static {} {offset}", quoted(name)),
        Constant::Repeat(ty, count, it) => format!("repeat {ty} {count} ({})", constant(it)),
    }
}

fn vector(it: &Vector) -> String {
    match it {
        Vector::EachLane(it) => format!("each_lane {}", rvalue(it)),
        Vector::AllOnesIf(it) => format!("all_ones_if {}", rvalue(it)),
        Vector::FromArray(it) => format!("from_array {}", operand(it)),
        Vector::ToArray(it) => format!("to_array {}", operand(it)),
        Vector::ToBitmask(it) => format!("to_bitmask {}", operand(it)),
        Vector::Select(kind, mask, left, right) => {
            format!("select {kind} {}", operands(&[*mask, *left, *right]))
        }
        Vector::Fold(op, start, it) => format!("fold {op} {}", operands(&[*start, *it])),
        Vector::Shuffle(left, right, lanes) => {
            format!(
                "shuffle {}, [{}]",
                operands(&[*left, *right]),
                joined(lanes)
            )
        }
        Vector::Swizzle(table, indices) => format!("swizzle {}", operands(&[*table, *indices])),
        Vector::Other(name) => format!("other {name}"),
    }
}

fn callee(it: &Callee) -> String {
    match it {
        Callee::Function(name, own) => format!("{}{}", quoted(name), generics(own)),
        Callee::Method(witness, name, index, own) => {
            let witness = generic(witness);
            format!("method {witness}.{}.{index}{}", quoted(name), generics(own))
        }
        Callee::Indirect(it) => format!("indirect {}", operand(it)),
        Callee::IndirectC(it) => format!("indirect_c {}", operand(it)),
    }
}

fn rvalue(it: &Rvalue) -> String {
    match it {
        Rvalue::Operand(it) => operand(it),
        Rvalue::Unary(op, ty, it) => format!("{op} {ty} {}", operand(it)),
        Rvalue::Binary(op, ty, left, right) => format!("{op} {ty} {}", operands(&[*left, *right])),
        Rvalue::Cast(kind, from, to, it) => format!("{kind} {from} -> {to} {}", operand(it)),
        Rvalue::Construct(ty, variant, fields) => {
            format!("construct {ty}.{variant}({})", operands(fields))
        }
        Rvalue::Extract(it, variant, index) => format!("extract {}.{variant}.{index}", operand(it)),
        Rvalue::VariantOf(it) => format!("variant_of {}", operand(it)),
        Rvalue::Load(it) => format!("load {}", place(it)),
        Rvalue::AddressOf(it) => format!("address_of {}", place(it)),
        Rvalue::VariantAt(it) => format!("variant_at {}", place(it)),
        Rvalue::SizeOf(ty) => format!("size_of {ty}"),
        Rvalue::AlignOf(ty) => format!("align_of {ty}"),
        Rvalue::FunctionPointer(it) => format!("function_pointer {}", callee(it)),
        Rvalue::StaticPointer(name) => format!("static_pointer {}", quoted(name)),
        Rvalue::ThreadLocalPointer(name) => format!("thread_local_pointer {}", quoted(name)),
        Rvalue::CFunctionPointer(name) => format!("c_function_pointer {}", quoted(name)),
        Rvalue::TablePointer(witness) => format!("table_pointer t{witness}"),
        Rvalue::ConstValue(term) => format!("const_value t{term}"),
        Rvalue::SizeFrom(it) => format!("size_from {}", generic(it)),
        Rvalue::AlignFrom(it) => format!("align_from {}", generic(it)),
        Rvalue::IsSame(left, right) => format!("is_same {}, {}", generic(left), generic(right)),
        Rvalue::MulAdd(mode, ty, a, b, c) => {
            format!("mul_add.{mode} {ty} {}", operands(&[*a, *b, *c]))
        }
        Rvalue::ChooseBits(format, it) => format!("choose_bits {format} {}", operand(it)),
        Rvalue::Intrinsic(name, types, all) => {
            let types = match types[..] {
                [] => String::new(),
                _ => format!("<{}>", types.join(", ")),
            };
            format!("intrinsic {name}{types}({})", operands(all))
        }
    }
}

fn operand(it: &Operand) -> String {
    match it {
        Operand::Copy(local) => format!("_{local}"),
        Operand::Constant(ty, bits) => format!("{}:{ty}", bits.0),
    }
}

fn operands(all: &[Operand]) -> String {
    joined(all.iter().map(operand))
}

fn place(it: &Place) -> String {
    let mut text = format!("*({}: {})", operand(&it.pointer), it.ty);
    for it in &it.projections {
        text += &match it {
            Projection::Field(variant, index) => format!(".{variant}.{index}"),
            Projection::Element(index) => format!("[{}]", operand(index)),
            Projection::Further(count) => format!(".further({})", operand(count)),
            Projection::Unaligned => ".unaligned".to_owned(),
        };
    }
    text
}

fn generic(it: &Generic) -> String {
    match it {
        Generic::Known(index) => format!("t{index}"),
        Generic::Table(pointer, None) => format!("table({})", operand(pointer)),
        Generic::Table(pointer, Some(index)) => format!("table({}).{index}", operand(pointer)),
    }
}

fn generics(all: &[Generic]) -> String {
    match all {
        [] => String::new(),
        _ => format!("<{}>", joined(all.iter().map(generic))),
    }
}
