//! Random functions in Rattle's own language, which take bytes and give a hash of all that they computed.
//!
//! Rattle compiles them with no proof, which checks no index and no overflow. So each is written such that every operator is defined
//! whatever its operands are: `x / (y | 1)`, `(x >> 1) + (y >> 1)`, `items[(x % 8) as usize]`.

use crate::rng::{Rng, mix};
use crate::tree::{self, Case, Items, Node, Wasm, mix_name};
use std::fmt::Write;

/// The path of the function that calls the others.
pub const ENTRY: &str = "fuzz::run";

/// The first byte of an input is the number of a function.
pub const FUNCTIONS: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Int {
    name: &'static str,
    /// Of a word those that it has on every target, as no function may ask how many there are. Wrapping operators give it others too.
    bits: u32,
    is_signed: bool,
}

impl Int {
    fn is_word(self) -> bool {
        self.name.ends_with("size")
    }
}

const fn int(name: &'static str, bits: u32, is_signed: bool) -> Int {
    Int {
        name,
        bits,
        is_signed,
    }
}

const U32: Int = int("u32", 32, false);
const U64: Int = int("u64", 64, false);

/// The last two are words.
const INTS: [Int; 12] = [
    int("u8", 8, false),
    int("u16", 16, false),
    U32,
    U64,
    int("u128", 128, false),
    int("i8", 8, true),
    int("i16", 16, true),
    int("i32", 32, true),
    int("i64", 64, true),
    int("i128", 128, true),
    int("usize", 32, false),
    int("isize", 32, true),
];
/// How many of them aren't words.
const FIXED: usize = 10;

/// A float's name, that of its bits, and some of those: both zeros, ends of the subnormal and the normal numbers, infinities, and NaNs
/// that are quiet and signaling.
const FLOATS: [(&str, &str, [u64; 12]); 2] = [
    (
        "f32",
        "u32",
        [
            0,
            0x8000_0000,
            1,
            0x807f_ffff,
            0x0080_0000,
            0x7f7f_ffff,
            0x7f80_0000,
            0xff80_0000,
            0x7fc0_0000,
            0xff80_0001,
            0x3f00_0000,
            0x4b80_0001,
        ],
    ),
    (
        "f64",
        "u64",
        [
            0,
            1 << 63,
            1,
            0x800f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
            0x7ff8_0000_0000_0000,
            0xfff0_0000_0000_0001,
            0x3fe0_0000_0000_0000,
            0x4340_0000_0000_0001,
        ],
    ),
];

/// How many of the first functions the others call.
const HELPERS: usize = 3;

const USES: &str = "\
use std::num::MaybeNan;
use std::num::casts::FloatCast;
use std::simd::{Select, cmp::*, num::*, prelude::*};
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};
";

/// Each has these at the start.
const HEAD: &str = "\
fn word(input: &[u8], start: u64) -> u64 {
    let mut all = start;
    for &it in input {
        all = (all ^ (it as u64)).wrapping_mul(1099511628211u64).rotate_left(23);
    }
    all
}
";

macro_rules! say {
    ($to:expr, $($what:tt)*) => {{
        let _ = writeln!($to, $($what)*);
    }};
}

fn int_of(name: &str) -> Int {
    INTS.into_iter().find(|it| it.name == name).unwrap_or(U64)
}

/// A `u64` as another type, by its low bits.
fn narrow(ty: &str, it: &str) -> String {
    if ty == "bool" {
        return format!("(({it}) & 1 == 1)");
    }
    let Int {
        bits, is_signed, ..
    } = int_of(ty);
    match (bits, is_signed) {
        // Only what has a place at 32 bits too, or each of these would just trap there.
        (32, false) if ty == "usize" => format!("((({it}) & 4294967295u64) as usize)"),
        (32, true) if ty == "isize" => {
            format!("((((({it}) & 4294967295u64) as u32).cast_signed()) as isize)")
        }
        (64, false) => format!("({it})"),
        (128, false) => format!(
            "((({it}) as u128).wrapping_mul(0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835u128))"
        ),
        (128, true) => format!("({}.cast_signed())", narrow("u128", it)),
        (64, true) => format!("(({it}).cast_signed())"),
        (_, false) => format!("((({it}) & {}u64) as {ty})", (1u64 << bits) - 1),
        (_, true) => format!(
            "((({it}) & {}u64) as u{bits}).cast_signed()",
            (1u64 << bits) - 1
        ),
    }
}

/// All bits of a value in a `u64`.
fn widen(ty: &str, it: &str) -> String {
    match ty {
        "u64" => it.into(),
        "u128" => format!("((({it}) >> 64) as u64 ^ (({it}) & 0xffff_ffff_ffff_ffffu128) as u64)"),
        "i128" => widen("u128", &format!("({it}).cast_unsigned()")),
        _ if ty.starts_with('i') => format!("(({it}).cast_unsigned() as u64)"),
        _ => format!("(({it}) as u64)"),
    }
}

struct Shape {
    name: String,
    /// The types of the fields. A struct has one without a name.
    variants: Vec<Vec<&'static str>>,
    is_struct: bool,
}

/// The function with this number, which is the first byte of the inputs that it gets.
pub fn path(number: usize) -> String {
    format!("fuzz::f{number}")
}

/// Its name in the crate.
fn short(case: &Case) -> &str {
    case.name.rsplit("::").next().unwrap_or_default()
}

pub fn items() -> Items {
    let two = "#[derive(Drop, Clone, Copy)]\nstruct Two<T> { one: T, two: T }\n";
    [("Two".to_string(), two.to_string())].into()
}

pub fn cases(seed: u64, count: usize, items: &mut Items) -> Vec<Case> {
    let mut rng = Rng::new(seed ^ 0x7274);
    let mut shapes = Vec::new();
    for number in 0..5 {
        shapes.push(shape(&mut rng, format!("S{number}"), items));
    }
    let (mut all, mut helpers) = (Vec::new(), Vec::new());
    for number in 0..count {
        let mut writer = Writer {
            has_words: number % 4 == 3,
            wasm: Wasm::Same,
            rng: &mut rng,
            shapes: &shapes,
            items,
            helpers: &helpers,
            is_modeled: true,
            number,
            temporaries: 0,
            depth: 0,
        };
        let count = writer.rng.within(3, 9);
        let body = writer.body(count);
        let is_modeled = writer.is_modeled;
        let wasm = match (writer.wasm, writer.has_words) {
            (Wasm::Same, true) => Wasm::Word,
            (it, _) => it,
        };
        let case = Case {
            name: path(number),
            seed: mix(seed ^ number as u64),
            body,
            wasm,
            is_modeled,
        };
        if number < HELPERS {
            helpers.push((is_modeled, wasm));
            items.insert(short(&case).into(), function(&case));
        }
        all.push(case);
    }
    all
}

fn shape(rng: &mut Rng, name: String, items: &mut Items) -> Shape {
    let types = [
        "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "bool",
    ];
    let is_struct = rng.one_in(3);
    let count = if is_struct { 1 } else { rng.within(2, 5) };
    let variants: Vec<Vec<&str>> = (0..count)
        .map(|_| {
            let count = rng.within(usize::from(is_struct), 4);
            (0..count).map(|_| rng.pick(&types)).collect()
        })
        .collect();
    let mut text = String::from("#[derive(Drop, Clone, Copy)]\n");
    if is_struct {
        let fields: Vec<String> = variants[0]
            .iter()
            .enumerate()
            .map(|(at, it)| format!("x{at}: {it}"))
            .collect();
        say!(text, "struct {name} {{ {} }}", fields.join(", "));
    } else {
        let all: Vec<String> = variants
            .iter()
            .enumerate()
            .map(|(at, it)| match it.is_empty() {
                true => format!("V{at}"),
                false => format!("V{at}({})", it.join(", ")),
            })
            .collect();
        say!(text, "enum {name} {{ {} }}", all.join(", "));
    }
    items.insert(name.clone(), text);
    Shape {
        name,
        variants,
        is_struct,
    }
}

struct Writer<'g> {
    /// Whether `mir2llvm-tv` can take each function that this one may call, and what it does on wasm32.
    helpers: &'g [(bool, Wasm)],
    has_words: bool,
    wasm: Wasm,
    is_modeled: bool,
    rng: &'g mut Rng,
    shapes: &'g [Shape],
    items: &'g mut Items,
    /// Of this function.
    number: usize,
    temporaries: usize,
    depth: usize,
}

impl Writer<'_> {
    fn body(&mut self, count: usize) -> Vec<Node> {
        (0..count).map(|_| self.node()).collect()
    }

    fn node(&mut self) -> Node {
        if self.depth < 3 && self.rng.one_in(4) {
            self.depth += 1;
            let it = self.nest();
            self.depth -= 1;
            return it;
        }
        let mut text = String::from("{\n");
        let kind = self.rng.below(21);
        // Where ways join, the validator has to guess which of LLVM's memory is for which value, and takes one for another.
        self.is_modeled &= self.depth == 0 || !matches!(kind, 6..=11);
        match kind {
            0 | 1 => self.binary(&mut text),
            2 | 3 => self.strict(&mut text),
            4 => self.compare(&mut text),
            5 => self.cast(&mut text),
            6 => self.array(&mut text),
            7 => self.vec(&mut text),
            8 | 9 => self.shape(&mut text),
            10 => self.dynamic(&mut text),
            11 => self.option(&mut text),
            12 => self.closure(&mut text),
            13 => self.float(&mut text),
            14 => self.bytes(&mut text),
            15 | 16 => self.simd(&mut text),
            17 => self.atomic(&mut text),
            18 | 19 => self.real(&mut text),
            _ => self.call(&mut text),
        }
        text.push('}');
        Node::Leaf(text)
    }

    fn nest(&mut self) -> Node {
        let texts = |it: &[&str]| it.iter().map(|it| it.to_string()).collect::<Vec<_>>();
        match self.rng.below(5) {
            0 | 1 => {
                let it = self.temporary();
                let body = self.short();
                let head = match self.rng.one_in(2) {
                    true => format!("for {it} in 0..{}u32 {{", self.rng.below(6)),
                    false => {
                        let from = self.variable(U64);
                        format!("let mut {it} = {from} & 3;\nwhile {it} != 0 {{\n{it} = {it} - 1;")
                    }
                };
                // The braces keep the count to itself.
                Node::Nest(vec![format!("{{ {head}"), "} }".into()], vec![body])
            }
            2 => {
                let head = format!("if {} {{", self.condition());
                let bodies = vec![self.short(), self.short()];
                Node::Nest(texts(&[&head, "} else {", "}"]), bodies)
            }
            3 => {
                let ty = self.int();
                let on = self.variable(ty);
                let is_dense = self.rng.one_in(2);
                let head = match is_dense {
                    true => format!("match {} & 7u64 {{", widen(ty.name, &on)),
                    false => format!("match {on} {{"),
                };
                let mut all = vec![head];
                let (mut keys, mut bodies) = (Vec::new(), Vec::new());
                for number in 0..self.rng.within(1, 5) {
                    let key = match is_dense {
                        true => number.to_string(),
                        false => (self.rng.edge(ty.bits.min(64))
                            & u128::from(u64::MAX >> 1)
                            & (u128::MAX >> (129 - ty.bits)))
                            .to_string(),
                    };
                    if keys.contains(&key) {
                        continue;
                    }
                    let last = all.len() - 1;
                    let _ = write!(all[last], "\n{key} => {{");
                    all.push("}".into());
                    keys.push(key);
                    bodies.push(self.short());
                }
                let last = all.len() - 1;
                all[last].push_str("\n_ => {");
                all.push("} }".into());
                bodies.push(self.short());
                Node::Nest(all, bodies)
            }
            _ => {
                let label = format!("'{}", self.temporary());
                let middle = format!("if {} {{ break {label}; }}", self.condition());
                let bodies = vec![self.short(), self.short()];
                Node::Nest(vec![format!("{label}: {{"), middle, "}".into()], bodies)
            }
        }
    }

    fn short(&mut self) -> Vec<Node> {
        let count = self.rng.within(1, 3);
        self.body(count)
    }

    // ---- Operands

    fn temporary(&mut self) -> String {
        self.temporaries += 1;
        format!("t{}", self.temporaries)
    }

    fn named(&mut self, ty: &str) -> String {
        format!("‹{}:{ty}›", self.rng.pick(&tree::POOL))
    }

    fn variable(&mut self, ty: Int) -> String {
        self.named(ty.name)
    }

    fn int(&mut self) -> Int {
        match self.has_words && self.rng.one_in(3) {
            true => self.rng.pick(&INTS[FIXED..]),
            false => self.rng.pick(&INTS[..FIXED]),
        }
    }

    fn constant(&mut self, ty: Int) -> String {
        // Not the sign of a word, which has another place at 64 bits.
        let bits = self.rng.edge(ty.bits - u32::from(ty.is_word()));
        if !ty.is_signed || ty.is_word() {
            return format!("{bits}{}", ty.name);
        }
        let shift = 128 - ty.bits;
        match (bits << shift).cast_signed() >> shift {
            it if it == -1 << (ty.bits - 1) => format!("{}::MIN", ty.name),
            it if it < 0 => format!("({it}{})", ty.name),
            it => format!("{it}{}", ty.name),
        }
    }

    fn operand(&mut self, ty: Int) -> String {
        match self.rng.one_in(4) {
            true => self.constant(ty),
            false => self.variable(ty),
        }
    }

    /// Of one of the types that a field has.
    fn scalar(&mut self, ty: &str) -> String {
        match ty {
            "bool" => self.named(ty),
            _ => self.operand(int_of(ty)),
        }
    }

    fn condition(&mut self) -> String {
        if self.rng.one_in(4) {
            return self.named("bool");
        }
        let ty = self.int();
        let (a, b) = (self.variable(ty), self.operand(ty));
        let op = self.rng.pick(&["==", "!=", "<", "<=", ">", ">="]);
        format!("({a} {op} {b})")
    }

    /// Mixes a value into a variable.
    fn keeps(&mut self, text: &mut String, ty: &str, it: &str) {
        let to = self.named(ty);
        say!(text, "{to} = {to} ^ {it};");
    }

    // ---- Pieces, each in a scope of its own

    fn binary(&mut self, text: &mut String) {
        let ty = self.int();
        let (to, a, b) = (self.variable(ty), self.variable(ty), self.operand(ty));
        let by = self.variable(U32);
        match self.rng.below(8) {
            0..=2 => {
                let op = self.rng.pick(&["add", "sub", "mul"]);
                say!(text, "{to} = {a}.wrapping_{op}({b});");
            }
            3 | 4 => {
                let op = self.rng.pick(&["&", "|", "^"]);
                say!(text, "{to} = {a} {op} {b};");
            }
            5 => {
                let op = self.rng.pick(&["<<", ">>"]);
                say!(text, "{to} = {a} {op} ({by} & {}u32);", ty.bits - 1);
            }
            6 if !ty.is_signed => {
                let op = self.rng.pick(&["left", "right"]);
                say!(text, "{to} = {a}.rotate_{op}({by} & {}u32);", ty.bits - 1);
            }
            _ if !ty.is_signed => {
                let op = self
                    .rng
                    .pick(&["count_ones", "leading_zeros", "trailing_zeros"]);
                say!(text, "let it: u32 = {a}.{op}();");
                self.keeps(text, "u32", "it");
            }
            _ => say!(text, "{to} = !{a};"),
        }
    }

    /// Operators that Rattle would have to prove something of, with operands for which it holds.
    fn strict(&mut self, text: &mut String) {
        let ty = self.int();
        let (to, a, b) = (self.variable(ty), self.variable(ty), self.variable(ty));
        let one = format!("1{}", ty.name);
        match self.rng.below(5) {
            0 => say!(text, "{to} = ({a} >> 1) + ({b} >> 1);"),
            // Only a signed one may be below 0.
            1 if ty.is_signed => say!(text, "{to} = ({a} >> 1) - ({b} >> 1);"),
            1 => say!(text, "{to} = {a} - ({a} >> 1);"),
            // At 64 bits a word has more than these, and `mir2llvm` refuses the other, as LLVM would call a helper that nobody proved.
            2 if ty.is_word() || ty.name == "i128" => {
                say!(text, "{to} = {a}.wrapping_mul({b});");
            }
            2 => {
                let half = ty.bits / 2 + 1;
                say!(text, "{to} = ({a} >> {half}) * ({b} >> {half});");
            }
            3 => say!(text, "{to} = ({a} >> 1) / ({b} | {one});"),
            _ => say!(text, "{to} = ({a} >> 1) % ({b} | {one});"),
        }
    }

    fn compare(&mut self, text: &mut String) {
        let (one, two) = (self.condition(), self.condition());
        let to = self.named("bool");
        let op = self.rng.pick(&["&&", "||", "^", "=="]);
        say!(text, "{to} = {one} {op} {two};");
        if self.rng.one_in(2) {
            let ty = self.int();
            let (to, a, b) = (self.variable(ty), self.variable(ty), self.operand(ty));
            say!(
                text,
                "{to} = if {to_bool} {{ {a} }} else {{ {b} }};",
                to_bool = one
            );
        }
    }

    fn cast(&mut self, text: &mut String) {
        let (from, to) = (self.int(), self.int());
        let it = widen(from.name, &self.variable(from));
        self.keeps(text, to.name, &narrow(to.name, &it));
    }

    /// An index below this many.
    fn index(&mut self, count: usize) -> String {
        let it = self.variable(U64);
        format!("({it} % {count}u64) as usize")
    }

    fn array(&mut self, text: &mut String) {
        let ty = self.int();
        let count = self.rng.pick(&[2, 3, 8, 17]);
        if self.rng.one_in(3) {
            let it = self.operand(ty);
            say!(text, "let mut all = [{it}; {count}];");
        } else {
            let all: Vec<String> = (0..count).map(|_| self.operand(ty)).collect();
            say!(text, "let mut all = [{}];", all.join(", "));
        }
        for _ in 0..self.rng.within(1, 3) {
            let (at, value) = (self.index(count), self.operand(ty));
            say!(text, "all[{at}] = {value};");
        }
        let at = self.index(count);
        self.keeps(text, ty.name, &format!("all[{at}]"));
        if self.rng.one_in(2) {
            let to = self.variable(ty);
            say!(text, "for it in &all {{ {to} = {to}.wrapping_add(*it); }}");
        }
        if self.rng.one_in(2) {
            // A part of it, which may be empty.
            let (at, to) = (self.index(count + 1), self.variable(U64));
            say!(text, "let some: &[{}] = &all[{at}..];", ty.name);
            say!(text, "{to} = {to} ^ (some.len() as u64);");
            say!(text, "if let Some(it) = some.first() {{");
            self.keeps(text, ty.name, "*it");
            say!(text, "}}");
        }
    }

    fn vec(&mut self, text: &mut String) {
        let ty = self.int();
        let (value, to) = (self.variable(ty), self.variable(ty));
        let count = self.rng.below(20);
        match self.rng.one_in(2) {
            true => say!(text, "let mut all: Vec<{}> = Vec::new();", ty.name),
            false => say!(
                text,
                "let mut all: Vec<{}> = Vec::with_capacity({count});",
                ty.name
            ),
        }
        say!(
            text,
            "for it in 0..{count}u64 {{ all.push({value} ^ {}); }}",
            narrow(ty.name, "it")
        );
        for _ in 0..self.rng.within(1, 3) {
            match self.rng.below(4) {
                0 => say!(text, "if let Some(it) = all.pop() {{ {to} = {to} ^ it; }}"),
                1 => {
                    let (at, value) = (self.variable(U64), self.operand(ty));
                    say!(
                        text,
                        "if all.len() != 0 {{ let at = ({at} % (all.len() as u64)) as usize; all[at] = {value}; }}"
                    );
                }
                2 => {
                    let at = self.variable(U64);
                    say!(
                        text,
                        "if all.len() != 0 {{ let at = ({at} % (all.len() as u64)) as usize; let it = all.swap_remove(at); {to} = {to} ^ it; }}"
                    );
                }
                _ => {
                    let count = self.rng.below(20);
                    say!(text, "all.truncate({count});");
                }
            }
        }
        say!(text, "for it in &all {{ {to} = {to}.wrapping_add(*it); }}");
        self.keeps(text, "u64", "(all.len() as u64)");
    }

    fn construct(&mut self, shape: &Shape, variant: usize) -> String {
        let all: Vec<String> = shape.variants[variant]
            .iter()
            .map(|it| self.scalar(it))
            .collect();
        let name = &shape.name;
        if shape.is_struct {
            let all = all
                .iter()
                .enumerate()
                .map(|(at, it)| format!("x{at}: {it}"));
            return format!("{name} {{ {} }}", all.collect::<Vec<_>>().join(", "));
        }
        match all.is_empty() {
            true => format!("{name}::V{variant}"),
            false => format!("{name}::V{variant}({})", all.join(", ")),
        }
    }

    fn takes_apart(&mut self, text: &mut String, shape: &Shape, it: &str) {
        if shape.is_struct {
            for (at, ty) in shape.variants[0].iter().enumerate() {
                self.keeps(text, ty, &format!("{it}.x{at}"));
            }
            return;
        }
        say!(text, "match {it} {{");
        for (variant, fields) in shape.variants.iter().enumerate() {
            let names: Vec<String> = (0..fields.len()).map(|it| format!("x{it}")).collect();
            match names.is_empty() {
                true => say!(text, "{}::V{variant} => {{", shape.name),
                false => say!(
                    text,
                    "{}::V{variant}({}) => {{",
                    shape.name,
                    names.join(", ")
                ),
            }
            let mark = self.constant(U64);
            self.keeps(text, "u64", &mark);
            for (name, ty) in names.iter().zip(fields) {
                self.keeps(text, ty, name);
            }
            say!(text, "}}");
        }
        say!(text, "}}");
    }

    fn shape(&mut self, text: &mut String) {
        let shapes = self.shapes;
        let shape = &shapes[self.rng.below(shapes.len())];
        let (first, second) = (
            self.rng.below(shape.variants.len()),
            self.rng.below(shape.variants.len()),
        );
        let condition = self.condition();
        let (one, two) = (self.construct(shape, first), self.construct(shape, second));
        say!(
            text,
            "let mut it = if {condition} {{ {one} }} else {{ {two} }};"
        );
        match self.rng.below(5) {
            0 => {
                let (condition, other) = (self.condition(), self.construct(shape, second));
                say!(text, "let pair = Two {{ one: it, two: {other} }};");
                say!(
                    text,
                    "it = if {condition} {{ pair.one }} else {{ pair.two }};"
                );
            }
            1 => {
                // With a niche, if it has one.
                let condition = self.condition();
                say!(
                    text,
                    "let some: Option<{}> = if {condition} {{ Some(it) }} else {{ None }};",
                    shape.name
                );
                say!(text, "if let Some(own) = some {{ it = own; }} else {{");
                self.keeps(text, "u64", "77u64");
                say!(text, "}}");
            }
            2 => {
                say!(text, "let own = Box::new(it);\nit = *own;");
            }
            3 => {
                let count = self.rng.within(1, 5);
                let at = self.index(count);
                say!(text, "let own = [it; {count}];\nit = own[{at}];");
            }
            _ => {
                let (condition, other) = (self.condition(), self.construct(shape, second));
                say!(
                    text,
                    "{{ let to = &mut it; if {condition} {{ *to = {other}; }} }}"
                );
            }
        }
        self.takes_apart(text, shape, "it");
    }

    /// Two types that have a trait, through a table and without one.
    fn dynamic(&mut self, text: &mut String) {
        // The validator wants to see every table of a trait before a call through one, so each trait has only these.
        let own = self.temporary();
        let step = format!("Step{}_{own}", self.number);
        let item = format!(
            "trait {step} {{ fn step(&self, it: u64) -> u64; }}\nfn twice{step}<T: {step}>(by: &T, it: u64) -> u64 {{ by.step(by.step(it)) }}\n"
        );
        self.items.insert(step.clone(), item);
        let mut names = Vec::new();
        for _ in 0..2 {
            let own = self.temporary();
            let name = format!("D{}_{own}", self.number);
            let ty = self.int();
            let (it, by) = (widen(ty.name, "self.by"), self.constant(U64));
            let how = match self.rng.below(3) {
                0 => format!("it.wrapping_mul({it} | 1)"),
                1 => format!("(it ^ {it}).rotate_left(9)"),
                _ => format!("it.wrapping_add({it}) ^ {by}"),
            };
            let item = format!(
                "#[derive(Drop)]\nstruct {name} {{ by: {} }}\nimpl {step} for {name} {{ fn step(&self, it: u64) -> u64 {{ {how} }} }}\n",
                ty.name
            );
            self.items.insert(name.clone(), item);
            let value = self.operand(ty);
            names.push((name, value));
        }
        for (at, (name, value)) in names.iter().enumerate() {
            say!(text, "let one{at} = {name} {{ by: {value} }};");
        }
        // One that the validator can't foresee, or it never sees what names the other table.
        let condition = format!("(word(input, {}u64) & 1 == 0)", self.rng.next());
        let to = self.variable(U64);
        say!(
            text,
            "let it: &dyn {step} = if {condition} {{ &one0 }} else {{ &one1 }};"
        );
        say!(text, "{to} = it.step({to});");
        // The trait's item has this too.
        say!(text, "{to} = twice{step}(&one1, {to});");
    }

    fn option(&mut self, text: &mut String) {
        let ty = self.int();
        let (a, b, to) = (self.variable(ty), self.operand(ty), self.variable(ty));
        let op = match ty.name {
            // `mir2llvm` refuses such a product, as LLVM would call a helper that nobody proved.
            "i128" => self.rng.pick(&["add", "sub"]),
            _ => self.rng.pick(&["add", "sub", "mul"]),
        };
        say!(text, "let it: Option<{}> = {a}.checked_{op}({b});", ty.name);
        match self.rng.below(3) {
            0 => {
                let other = self.operand(ty);
                say!(text, "{to} = it.unwrap_or({other});");
            }
            1 => {
                say!(
                    text,
                    "match it {{ Some(own) => {{ {to} = own; }} None => {{"
                );
                self.keeps(text, "u64", "1u64");
                say!(text, "}} }}");
            }
            _ => {
                let by = self.operand(ty);
                say!(
                    text,
                    "if let Some(own) = it.map(|own| own ^ {by}) {{ {to} = own; }}"
                );
            }
        }
    }

    fn closure(&mut self, text: &mut String) {
        let ty = self.int();
        let (a, b, to) = (self.variable(ty), self.operand(ty), self.variable(ty));
        let op = self.rng.pick(&["add", "sub", "mul"]);
        say!(text, "let own = {a};");
        say!(
            text,
            "let does = |it: {0}| -> {0} {{ it.wrapping_{op}(own) }};",
            ty.name
        );
        say!(text, "{to} = does(does({b}));");
    }

    /// Of whole numbers that both types have, so that nothing is NaN.
    fn float(&mut self, text: &mut String) {
        let (ty, bits) = self.rng.pick(&[("f64", "u64"), ("f32", "u32")]);
        let (a, b) = (self.variable(U64), self.variable(U64));
        say!(text, "let a = ((({a}) & 4095u64) as u32) as {ty};");
        say!(text, "let b = (((({b}) & 1023u64) | 1u64) as u32) as {ty};");
        let mut it = String::from("a");
        for _ in 0..self.rng.within(1, 3) {
            let op = self.rng.pick(&["+", "-", "*", "/"]);
            it = format!("({it} {op} b)");
        }
        self.keeps(text, bits, &format!("{it}.to_bits()"));
        let to = self.named("bool");
        say!(text, "{to} = a < b;");
    }

    /// Any floats, mostly at an edge. Which NaN an operator gives is open, so it counts only that it is one.
    fn real(&mut self, text: &mut String) {
        let (ty, bits, edges) = self.rng.pick(&FLOATS);
        for own in ["p", "q"] {
            let from = self.variable(U64);
            say!(text, "let {own} = {ty}::from_bits(match {from} & 3 {{");
            for number in 0..3 {
                say!(text, "{number} => {}{bits},", self.rng.pick(&edges));
            }
            say!(text, "_ => {},\n}});", narrow(bits, &from));
        }
        // These keep a NaN's bits.
        for _ in 0..self.rng.within(1, 2) {
            let it = self
                .rng
                .pick(&["p.abs()", "p.copysign(q)", "p.min(q)", "p.max(q)"]);
            self.keeps(text, bits, &format!("{it}.to_bits()"));
        }
        say!(text, "let mut a = MaybeNan::<{ty}>::new(p);");
        say!(text, "let b = MaybeNan::<{ty}>::new(q);");
        for _ in 0..self.rng.within(1, 4) {
            let it = self.rng.pick(&[
                "a + b",
                "a - b",
                "a * b",
                "a / b",
                "b / a",
                "a % b",
                "-a",
                "a.abs()",
                "a.sqrt()",
                "a.min(b)",
                "a.max(b)",
                "a.floor()",
                "a.ceil()",
                "a.trunc()",
                "a.round()",
            ]);
            // wasm32 has no instruction for it.
            if it == "a % b" {
                self.wasm = Wasm::Refused;
            }
            say!(text, "a = {it};");
            self.keeps(
                text,
                bits,
                &format!("(if a.is_nan() {{ 1{bits} }} else {{ a.to_bits() }})"),
            );
        }
        let (to, op) = (
            self.named("bool"),
            self.rng.pick(&["<", "<=", "==", ">", ">=", "!="]),
        );
        say!(text, "{to} = a {op} b;");
        // It stops at the ends of the integer, and a NaN gives 0. None of 128 bits, which `mir2llvm` refuses.
        let to = self.rng.pick(&["i8", "u16", "i32", "u32", "i64", "u64"]);
        say!(text, "let own: {to} = a.cast();");
        self.keeps(text, to, "own");
    }

    /// Lanes of whole numbers, whose operators wrap, and of floats that hold whole numbers.
    fn simd(&mut self, text: &mut String) {
        let ty = loop {
            match self.int() {
                it if it.bits < 128 && !it.is_word() => break it,
                _ => {}
            }
        };
        let count = self.rng.pick(&[2, 4, 8, 16]);
        let name = ty.name;
        for own in ["a", "b"] {
            if self.rng.one_in(3) {
                let it = self.operand(ty);
                say!(text, "let {own} = Simd::<{name}, {count}>::splat({it});");
            } else {
                let all: Vec<String> = (0..count).map(|_| self.operand(ty)).collect();
                say!(
                    text,
                    "let {own} = Simd::<{name}, {count}>::from_array([{}]);",
                    all.join(", ")
                );
            }
        }
        say!(text, "let mut c = a;");
        for _ in 0..self.rng.within(1, 5) {
            let other = self.rng.pick(&["a", "b"]);
            match self.rng.below(9) {
                0 | 1 => {
                    let op = self.rng.pick(&["+", "-", "*", "&", "|", "^"]);
                    say!(text, "c = c {op} {other};");
                }
                2 => {
                    let op = self.rng.pick(&["<<", ">>"]);
                    say!(
                        text,
                        "c = c {op} ({other} & Simd::<{name}, {count}>::splat({}));",
                        ty.bits - 1
                    );
                }
                3 => {
                    let op = self.rng.pick(&[
                        "simd_min",
                        "simd_max",
                        "saturating_add",
                        "saturating_sub",
                        "abs_diff",
                    ]);
                    // Of signed lanes, that difference may not fit.
                    let op = if ty.is_signed && op == "abs_diff" {
                        "simd_max"
                    } else {
                        op
                    };
                    say!(text, "c = c.{op}({other});");
                }
                4 => {
                    let op = self.rng.pick(&["eq", "ne", "lt", "le", "gt", "ge"]);
                    say!(text, "let mask = c.simd_{op}({other});");
                    say!(text, "c = mask.select(b, c);");
                    self.keeps(text, "u64", "mask.to_bitmask()");
                    let to = self.named("bool");
                    let of = self.rng.pick(&["any", "all"]);
                    say!(text, "{to} = mask.{of}();");
                }
                5 => {
                    let all: Vec<String> = (0..count)
                        .map(|_| self.rng.below(2 * count).to_string())
                        .collect();
                    say!(text, "c = c.shuffle({other}, [{}]);", all.join(", "));
                }
                6 => {
                    let of = self.rng.pick(&["interleave", "deinterleave"]);
                    say!(text, "let (one, two) = c.{of}({other});\nc = one ^ two;");
                }
                7 if name == "u8" => say!(text, "c = c.swizzle_dyn({other});"),
                7 => say!(text, "c = c.reverse();"),
                _ => say!(text, "c = !c;"),
            }
        }
        let of = self
            .rng
            .pick(&["sum", "product", "min", "max", "and", "or", "xor"]);
        self.keeps(text, name, &format!("c.reduce_{of}()"));
        let at = self.rng.below(count);
        self.keeps(text, name, &format!("c.to_array()[{at}]"));
        if self.rng.one_in(3) {
            let to = self.int();
            if to.bits < 128 && !to.is_word() {
                // Drops the bits that don't fit.
                say!(text, "let other = c.cast::<{}>();", to.name);
                self.keeps(text, to.name, "other.reduce_xor()");
            }
        }
        if self.rng.one_in(3) {
            let (one, two) = (self.variable(U64), self.variable(U64));
            let (ty, bits) = self.rng.pick(&[("f32", "u32"), ("f64", "u64")]);
            let op = self.rng.pick(&["+", "-", "*", "/"]);
            say!(
                text,
                "let one = Simd::<{ty}, 4>::splat((({one} & 4095u64) as u32) as {ty});"
            );
            say!(
                text,
                "let two = Simd::<{ty}, 4>::from_array([1.5{ty}, ((({two} & 1023u64) | 1u64) as u32) as {ty}, 3.0{ty}, 0.25{ty}]);"
            );
            let at = self.rng.below(4);
            self.keeps(
                text,
                bits,
                &format!("(one {op} two).to_array()[{at}].to_bits()"),
            );
        }
    }

    /// One thread's use of them, so any order gives the same.
    fn atomic(&mut self, text: &mut String) {
        let (ty, name) = match self.has_words && self.rng.one_in(2) {
            true => (INTS[FIXED], "AtomicUsize"),
            false => self.rng.pick(&[(U32, "AtomicU32"), (U64, "AtomicU64")]),
        };
        // wasm32 without threads has none of 64 bits.
        if ty == U64 {
            self.wasm = Wasm::Refused;
        }
        let from = self.operand(ty);
        say!(text, "let all = {name}::new({from});");
        for _ in 0..self.rng.within(1, 5) {
            let (by, other) = (self.operand(ty), self.operand(ty));
            let order = self
                .rng
                .pick(&["Relaxed", "Acquire", "Release", "AcqRel", "SeqCst"]);
            match self.rng.below(5) {
                0 | 1 => {
                    let of = self.rng.pick(&[
                        "fetch_add",
                        "fetch_sub",
                        "fetch_and",
                        "fetch_or",
                        "fetch_xor",
                        "fetch_min",
                        "fetch_max",
                        "swap",
                    ]);
                    self.keeps(text, ty.name, &format!("all.{of}({by}, Ordering::{order})"));
                }
                2 => {
                    let order = self.rng.pick(&["Relaxed", "Release", "SeqCst"]);
                    say!(text, "all.store({by}, Ordering::{order});");
                }
                _ => {
                    // Often what it holds.
                    let expected = match self.rng.one_in(2) {
                        true => "all.load(Ordering::Relaxed)".to_string(),
                        false => other,
                    };
                    let failure = self.rng.pick(&["Relaxed", "Acquire", "SeqCst"]);
                    say!(
                        text,
                        "match all.compare_exchange({expected}, {by}, Ordering::{order}, Ordering::{failure}) {{ Ok(it) => {{"
                    );
                    self.keeps(text, ty.name, "it");
                    say!(text, "}} Err(it) => {{");
                    self.keeps(text, ty.name, "!it");
                    say!(text, "}} }}");
                }
            }
        }
        let order = self.rng.pick(&["Relaxed", "Acquire", "SeqCst"]);
        self.keeps(text, ty.name, &format!("all.load(Ordering::{order})"));
    }

    /// What the function got.
    fn bytes(&mut self, text: &mut String) {
        let to = self.variable(U64);
        match self.rng.below(4) {
            0 => say!(text, "{to} = word(input, {to});"),
            1 => {
                let at = self.variable(U64);
                say!(
                    text,
                    "let at = ({at} % ((input.len() as u64) + 1)) as usize;"
                );
                say!(
                    text,
                    "{to} = word(&input[at..], {to}) ^ word(&input[..at], 3);"
                );
            }
            2 => {
                let at = self.rng.below(12);
                say!(text, "if let Some(it) = input.get({at}) {{");
                self.keeps(text, "u8", "*it");
                say!(text, "}}");
            }
            _ => {
                let own = self.rng.edge(8);
                say!(
                    text,
                    "for (at, it) in input.iter().enumerate() {{ if *it == {own} {{ {to} = {to} ^ (at as u64); }} }}"
                );
            }
        }
    }

    fn call(&mut self, text: &mut String) {
        if self.helpers.len() < HELPERS {
            return self.binary(text);
        }
        let to = self.variable(U64);
        let other = self.rng.below(HELPERS);
        let (is_modeled, wasm) = self.helpers[other];
        self.is_modeled &= is_modeled;
        self.wasm = self.wasm.with(wasm);
        say!(text, "{to} = {to} ^ f{other}(&input[(input.len() / 2)..]);");
    }
}

/// The text of a function.
fn function(case: &Case) -> String {
    let own = tree::text(&case.body);
    let mut text = format!("fn {}(input: &[u8]) -> u64 {{\n", short(case));
    let mut last = String::new();
    for it in tree::variables(&own) {
        let ty = it.split_once(':').map_or("", |it| it.1);
        let salt = mix_name(case.seed, it);
        let from = narrow(ty, &format!("word(input, {salt}u64)"));
        say!(text, "let mut ‹{it}›: {ty} = {from};");
        say!(
            last,
            "answer = (answer ^ {}).wrapping_mul(1099511628211u64).rotate_left(27);",
            widen(ty, &format!("‹{it}›"))
        );
    }
    let text = format!("{text}{own}let mut answer = 0u64;\n{last}answer\n}}\n");
    let mut all = String::new();
    for part in text.split('‹') {
        match part.split_once('›') {
            Some((it, rest)) => {
                all.push_str(&it.replace(':', "_"));
                all.push_str(rest);
            }
            None => all.push_str(part),
        }
    }
    all
}

/// A program of these functions and what they need.
pub fn program(cases: &[&Case], items: &Items) -> String {
    let functions: String = cases.iter().map(|it| function(it)).collect();
    let mut text = format!("{USES}{HEAD}{functions}pub fn run(input: &[u8]) -> u64 {{\n");
    say!(
        text,
        "if input.len() == 0 {{ return 0; }}\nlet own = &input[1..];\nmatch input[0] {{"
    );
    for it in cases {
        say!(
            text,
            "{} => {}(own),",
            short(it).trim_start_matches('f'),
            short(it)
        );
    }
    say!(text, "_ => 0,\n}}\n}}");
    let others: Items = items
        .iter()
        .filter(|(name, _)| !cases.iter().any(|it| short(it) == **name))
        .map(|(name, text)| (name.clone(), text.clone()))
        .collect();
    tree::used(&text, &others) + &text
}
