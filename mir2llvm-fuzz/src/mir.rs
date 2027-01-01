//! Random functions in MIR's text, which take a `u64` and give a hash of all that they computed.
//!
//! Each is defined for every input: what a strict operator, an index or a pointer asks for is made true right before it. No answer has
//! padding, an unset byte or the bits of a NaN in it, as MIR leaves those open: a float is `canonical` before it counts.
//!
//! `«TERM»` stands for a type that MIR numbers in each function.

use crate::rng::{Rng, mix};
use crate::tree::{self, Case, Items, Node, Wasm, mix_name};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Int {
    name: &'static str,
    /// On a target of 64 bits.
    bits: u32,
    is_signed: bool,
    is_word: bool,
}

const fn int(name: &'static str, bits: u32, is_signed: bool) -> Int {
    Int {
        name,
        bits,
        is_signed,
        is_word: false,
    }
}

const U8: Int = int("u8", 8, false);
const U32: Int = int("u32", 32, false);
const U64: Int = int("u64", 64, false);

/// `mir2llvm` refuses a cast from a float to one of these, and a signed product of two that has to say whether it fits. LLVM would call
/// a helper for either that nobody proved. Its own tests have the refusals. What stands in for them here comes after the same random
/// numbers, so that a seed gives the same program otherwise.
fn is_wide(ty: Int) -> bool {
    ty.bits == 128
}

impl Int {
    /// How many bits it has on every target.
    fn least_bits(self) -> u32 {
        if self.is_word { 32 } else { self.bits }
    }

    /// Whether a cast to this other type never changes a number on a target of 64 bits, whatever it is.
    fn always_fits(self, to: Int) -> bool {
        self.name == to.name || self.bits < to.bits && (to.is_signed || !self.is_signed)
    }
}

/// The last two are words.
const INTS: [Int; 12] = [
    U8,
    int("u16", 16, false),
    U32,
    U64,
    int("u128", 128, false),
    int("i8", 8, true),
    int("i16", 16, true),
    int("i32", 32, true),
    int("i64", 64, true),
    int("i128", 128, true),
    Int {
        is_word: true,
        ..int("usize", 64, false)
    },
    Int {
        is_word: true,
        ..int("isize", 64, true)
    },
];

/// A float that may be NaN, and has no bits then.
const FLOATS: [(&str, &str, Int); 2] =
    [("maybe_nan_f32", "f32", U32), ("maybe_nan_f64", "f64", U64)];

const TRAIT: &str = "fuzz::Step";

/// A function that later ones call.
struct Helper {
    name: String,
    wasm: Wasm,
    is_modeled: bool,
}

/// A struct or an enum, by what its fields are.
struct Shape {
    name: String,
    variants: Vec<Vec<Field>>,
}

#[derive(Clone)]
enum Field {
    Scalar(&'static str),
    /// The number of an earlier one.
    Shape(usize),
}

pub fn items() -> Items {
    [
        ("fuzz::Over", "type fuzz::Over<t0> { variant(t0, bool) }\n"),
        (
            "fuzz::Halves",
            "type fuzz::Halves<t0, t1> { variant(t0, t1) }\n",
        ),
        (
            "fuzz::Maybe",
            "type fuzz::Maybe<t0> { variant() variant(t0) }\n",
        ),
    ]
    .map(|(name, text)| (name.to_string(), text.to_string()))
    .into()
}

/// The functions of a seed. What they share goes to the items.
pub fn cases(seed: u64, count: usize, items: &mut Items) -> Vec<Case> {
    let mut rng = Rng::new(seed);
    let mut shapes = Vec::new();
    for number in 0..4 {
        let shape = shape(&mut rng, format!("fuzz::S{seed}_{number}"), &shapes, items);
        shapes.push(shape);
    }
    let mut helpers = Vec::new();
    let mut all = Vec::new();
    for number in 0..count {
        let name = format!("fuzz::f{seed}_{number}");
        if number % 8 == 7 {
            all.push(trapping(&mut rng, name, seed, items));
            continue;
        }
        let mut writer = Writer {
            has_words: number % 4 == 3,
            wasm: Wasm::Same,
            is_modeled: true,
            temporaries: 0,
            depth: 0,
            shapes: &shapes,
            helpers: &helpers,
            rng: &mut rng,
            items,
            prefix: name.clone(),
        };
        let count = writer.rng.within(4, 10);
        let body = writer.body(count);
        let wasm = match (writer.wasm, writer.has_words) {
            (Wasm::Same, true) => Wasm::Word,
            (it, _) => it,
        };
        let is_modeled = writer.is_modeled;
        // Later functions call the first ones, which so are at some depth in what LLVM inlines.
        if number < 3 {
            helpers.push(Helper {
                name: name.clone(),
                wasm,
                is_modeled,
            });
        }
        let case = Case {
            name,
            seed: mix(seed ^ number as u64),
            body,
            wasm,
            is_modeled,
        };
        if number < 3 {
            // The text of an item, so that a reduction of a caller keeps it.
            items.insert(case.name.clone(), function(&case));
        }
        all.push(case);
    }
    all
}

fn shape(rng: &mut Rng, name: String, others: &[Shape], items: &mut Items) -> Shape {
    let scalars = [
        "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "bool",
    ];
    let count = if rng.one_in(2) { 1 } else { rng.within(2, 5) };
    let mut variants = Vec::new();
    for _ in 0..count {
        let fields = rng.within(usize::from(count == 1), 4);
        variants.push(
            (0..fields)
                .map(|_| match others.is_empty() || !rng.one_in(4) {
                    true => Field::Scalar(rng.pick(&scalars)),
                    false => Field::Shape(rng.below(others.len())),
                })
                .collect::<Vec<_>>(),
        );
    }
    let mut terms = String::new();
    let mut numbers = Vec::new();
    let mut text = String::new();
    for fields in &variants {
        let names: Vec<String> = fields
            .iter()
            .map(|it| match it {
                Field::Scalar(it) => it.to_string(),
                Field::Shape(it) => {
                    let at = numbers.iter().position(|own| own == it);
                    let at = at.unwrap_or_else(|| {
                        let _ = write!(terms, "term t{} = {} ", numbers.len(), others[*it].name);
                        numbers.push(*it);
                        numbers.len() - 1
                    });
                    format!("t{at}")
                }
            })
            .collect();
        let _ = write!(text, "variant({}) ", names.join(", "));
    }
    // Any order is a layout, as each field is still aligned.
    if rng.one_in(3) {
        for fields in &variants {
            let mut order: Vec<usize> = (0..fields.len()).collect();
            for at in (1..order.len()).rev() {
                order.swap(at, rng.below(at + 1));
            }
            let order: Vec<String> = order.iter().map(usize::to_string).collect();
            let _ = write!(text, "order [{}] ", order.join(", "));
        }
    }
    if count > 1 && rng.one_in(3) {
        let first = rng.below(200) as i64 - 100;
        let step = rng.within(1, 7) as i64;
        let numbers: Vec<String> = (0..count as i64)
            .map(|it| (first + it * step).to_string())
            .collect();
        let tag = rng.pick(&["i16", "i32", "i64"]);
        let _ = write!(text, "discriminants [{}] tag {tag} ", numbers.join(", "));
    }
    if rng.one_in(5) {
        let _ = write!(text, "align {} ", rng.pick(&[2, 8, 32]));
    }
    items.insert(name.clone(), format!("type {name} {{ {terms}{text}}}\n"));
    Shape { name, variants }
}

struct Writer<'g> {
    has_words: bool,
    wasm: Wasm,
    is_modeled: bool,
    temporaries: usize,
    /// Of nested loops, each of which takes the time of the others again.
    depth: usize,
    shapes: &'g [Shape],
    helpers: &'g [Helper],
    rng: &'g mut Rng,
    items: &'g mut Items,
    prefix: String,
}

macro_rules! say {
    ($text:expr, $($what:tt)*) => { let _ = writeln!($text, $($what)*); };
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
        let mut text = String::new();
        match self.rng.below(32) {
            0..=2 => self.binary(&mut text),
            3 | 4 => self.strict(&mut text),
            5 => self.quotient(&mut text),
            6 => self.unary(&mut text),
            7 => self.compare(&mut text),
            8 | 9 => self.cast(&mut text),
            10 => self.wide(&mut text),
            11 | 12 => self.float(&mut text),
            13 => self.float_cast(&mut text),
            14 | 15 => self.shape(&mut text),
            16 | 17 => self.array(&mut text),
            18 => self.bytes(&mut text),
            19 | 20 => self.lanes(&mut text),
            21 => self.dynamic(&mut text),
            22 => self.call(&mut text),
            23 => self.atomic(&mut text),
            24 | 25 => self.exact(&mut text),
            26 => self.transmute(&mut text),
            27 => self.restricted(&mut text),
            28 | 29 => self.pointer(&mut text),
            30 => self.static_item(&mut text),
            _ => self.sha256(&mut text),
        }
        Node::Leaf(text)
    }

    fn nest(&mut self) -> Node {
        let own = |it: &[&str]| it.iter().map(|it| it.to_string()).collect::<Vec<_>>();
        match self.rng.below(5) {
            0 | 1 => {
                let (count, is_done) = (self.temporary("u32"), self.temporary("bool"));
                let start = match self.rng.one_in(2) {
                    true => format!("{count} = {}:u32", self.rng.below(6)),
                    false => {
                        let from = self.variable("u32");
                        format!("{count} = bit_and u32 {from}, 3:u32")
                    }
                };
                let count = self.rng.within(1, 4);
                let body = self.body(count);
                let head = format!(
                    "{start}\nblock {{ loop {{\n{is_done} = eq u32 {it}, 0:u32\ncond {is_done} {{ exit 1 }}\n{it} = sub.strict u32 {it}, 1:u32",
                    it = start.split(" =").next().unwrap_or_default(),
                );
                Node::Nest(vec![head, "} }".into()], vec![body])
            }
            2 => {
                let mut head = String::new();
                let it = self.condition(&mut head);
                let (first, second) = (self.short(), self.short());
                let _ = write!(head, "cond {it} {{");
                let mut texts = own(&["} else {", "}"]);
                texts.insert(0, head);
                Node::Nest(texts, vec![first, second])
            }
            3 => {
                // Dense keys make a table, and sparse ones a search.
                let is_dense = self.rng.one_in(2);
                let ty = self.rng.pick(&[U8, U32, U64, INTS[4]]);
                let on = self.temporary(ty.name);
                let from = self.variable(ty.name);
                let mut texts = vec![match is_dense {
                    true => format!("{on} = bit_and {} {from}, 7:{0}\nswitch {on} {{", ty.name),
                    false => format!("{on} = {from}\nswitch {on} {{"),
                }];
                let count = self.rng.within(1, 5);
                let mut keys = Vec::new();
                let mut bodies = Vec::new();
                for number in 0..count {
                    let mut own = Vec::new();
                    for _ in 0..self.rng.within(1, 2) {
                        let key = match is_dense {
                            true => (number + 2 * own.len()) as u128 % 8,
                            false => self.rng.edge(ty.bits),
                        };
                        if !keys.contains(&key) {
                            keys.push(key);
                            own.push(key.to_string());
                        }
                    }
                    if !own.is_empty() {
                        let last = texts.len() - 1;
                        let _ = write!(texts[last], "\n{} => {{", own.join(", "));
                        texts.push("}".into());
                        bodies.push(self.short());
                    }
                }
                let last = texts.len() - 1;
                texts[last].push_str("\notherwise => {");
                texts.push("} }".into());
                bodies.push(self.short());
                Node::Nest(texts, bodies)
            }
            _ => {
                let mut middle = String::new();
                let it = self.condition(&mut middle);
                let _ = write!(middle, "cond {it} {{ exit 0 }}");
                let bodies = vec![self.short(), self.short()];
                Node::Nest(vec!["block {".into(), middle, "}".into()], bodies)
            }
        }
    }

    fn short(&mut self) -> Vec<Node> {
        let count = self.rng.within(1, 3);
        self.body(count)
    }

    // ---- Operands

    fn temporary(&mut self, ty: &str) -> String {
        self.temporaries += 1;
        format!("‹t{}:{ty}›", self.temporaries)
    }

    fn variable(&mut self, ty: &str) -> String {
        format!("‹{}:{ty}›", self.rng.pick(&tree::POOL))
    }

    fn int(&mut self) -> Int {
        match self.has_words && self.rng.one_in(3) {
            true => self.rng.pick(&INTS[10..]),
            false => self.rng.pick(&INTS[..10]),
        }
    }

    /// One without a word, for what has another meaning at 32 bits.
    fn fixed(&mut self) -> Int {
        self.rng.pick(&INTS[..10])
    }

    fn constant(&mut self, ty: Int) -> String {
        let bits = if ty.is_word { 31 } else { ty.bits };
        format!("{}:{}", self.rng.edge(bits), ty.name)
    }

    fn operand(&mut self, ty: Int) -> String {
        match self.rng.one_in(4) {
            true => self.constant(ty),
            false => self.variable(ty.name),
        }
    }

    /// Any other operand.
    fn scalar(&mut self, ty: &str) -> String {
        match INTS.iter().find(|it| it.name == ty) {
            Some(&it) => self.operand(it),
            None => self.variable(ty),
        }
    }

    fn condition(&mut self, text: &mut String) -> String {
        let it = self.temporary("bool");
        let ty = self.int();
        let op = self.rng.pick(&["eq", "ne", "lt", "le", "gt", "ge"]);
        let (a, b) = (self.variable(ty.name), self.operand(ty));
        say!(text, "{it} = {op} {} {a}, {b}", ty.name);
        it
    }

    /// Has a value count for the answer.
    fn keeps(&mut self, text: &mut String, ty: &str, it: &str) {
        let to = self.variable(ty);
        match ty.starts_with("maybe_nan") {
            true => say_line(text, format!("{to} = {it}")),
            false => say_line(text, format!("{to} = bit_xor {ty} {to}, {it}")),
        }
    }

    // ---- Numbers

    fn binary(&mut self, text: &mut String) {
        let ty = self.int();
        let to = self.variable(ty.name);
        let (a, mut b) = (self.operand(ty), self.operand(ty));
        let op = match self.rng.below(5) {
            0 | 1 => {
                let op = self.rng.pick(&["add", "sub", "mul"]);
                let mut mode = self.rng.pick(&["wrapping", "saturating"]);
                if op == "mul" && is_wide(ty) && ty.is_signed {
                    mode = "wrapping";
                }
                format!("{op}.{mode}")
            }
            2 => self
                .rng
                .pick(&["bit_and", "bit_or", "bit_xor", "bit_nand"])
                .into(),
            3 => {
                let op = self.rng.pick(&[
                    "min.strict",
                    "max.strict",
                    "bit_deposit",
                    "bit_extract",
                    "carryless_mul",
                ]);
                op.into()
            }
            _ => {
                // Any integer is an amount.
                let own = self.int();
                b = self.operand(own);
                self.rng
                    .pick(&[
                        "shl.wrapping",
                        "shr.wrapping",
                        "rotate_left",
                        "rotate_right",
                    ])
                    .into()
            }
        };
        say!(text, "{to} = {op} {} {a}, {b}", ty.name);
    }

    /// The operand shifted to the right, so that no sum of a few can overflow.
    fn halved(&mut self, text: &mut String, ty: Int, by: u32) -> String {
        let (it, from) = (self.temporary(ty.name), self.operand(ty));
        say!(text, "{it} = shr.wrapping {} {from}, {by}:u32", ty.name);
        it
    }

    fn strict(&mut self, text: &mut String) {
        let ty = self.int();
        let (name, to) = (ty.name, self.variable(ty.name));
        match self.rng.below(6) {
            0 => {
                let (a, b) = (self.halved(text, ty, 1), self.halved(text, ty, 2));
                say!(text, "{to} = add.strict {name} {a}, {b}");
            }
            1 => {
                let (a, b) = (self.halved(text, ty, 1), self.halved(text, ty, 1));
                let (most, least) = (self.temporary(name), self.temporary(name));
                say!(text, "{most} = max.strict {name} {a}, {b}");
                say!(text, "{least} = min.strict {name} {a}, {b}");
                say!(text, "{to} = sub.strict {name} {most}, {least}");
            }
            2 => {
                let by = ty.bits / 2;
                let (a, b) = (self.halved(text, ty, by), self.halved(text, ty, by));
                let mode = match is_wide(ty) && ty.is_signed {
                    true => "wrapping",
                    false => "strict",
                };
                say!(text, "{to} = mul.{mode} {name} {a}, {b}");
            }
            3 if ty.is_signed => {
                let a = self.halved(text, ty, 1);
                let op = self.rng.pick(&["neg", "abs.strict"]);
                say!(text, "{to} = {op} {name} {a}");
            }
            4 => {
                let own = self.rng.pick(&[U8, U32, ty]);
                let (amount, from) = (self.temporary(own.name), self.variable(own.name));
                let a = self.operand(ty);
                let op = self.rng.pick(&["shl", "shr"]);
                say!(
                    text,
                    "{amount} = bit_and {} {from}, {}:{0}",
                    own.name,
                    ty.bits - 1
                );
                say!(text, "{to} = {op}.strict {name} {a}, {amount}");
            }
            _ => {
                let (amount, from) = (self.temporary("u32"), self.variable("u32"));
                let (a, b) = (self.operand(ty), self.operand(ty));
                let op = self.rng.pick(&["funnel_shl", "funnel_shr"]);
                say!(text, "{amount} = bit_and u32 {from}, {}:u32", ty.bits - 1);
                say!(text, "{to} = intrinsic {op}<{name}>({a}, {b}, {amount})");
            }
        }
    }

    fn quotient(&mut self, text: &mut String) {
        let ty = self.int();
        let (name, to) = (ty.name, self.variable(ty.name));
        let mode = self.rng.pick(&["strict", "wrapping", "saturating"]);
        let op = self.rng.pick(&["div", "rem"]);
        // Only the least number by -1 has no quotient.
        let a = match mode == "strict" && ty.is_signed {
            true => self.halved(text, ty, 1),
            false => self.operand(ty),
        };
        let b = match self.rng.below(3) {
            0 if !ty.is_word => {
                let all = u128::MAX >> (128 - ty.bits);
                format!("{}:{name}", self.rng.pick(&[1, 2, 3, 7, 10, all, all - 1]))
            }
            _ => {
                let (it, from) = (self.temporary(name), self.operand(ty));
                say!(text, "{it} = bit_or {name} {from}, 1:{name}");
                it
            }
        };
        say!(text, "{to} = {op}.{mode} {name} {a}, {b}");
    }

    fn unary(&mut self, text: &mut String) {
        let ty = self.int();
        let (to, a) = (self.variable(ty.name), self.operand(ty));
        let mut ops = vec![
            "not",
            "leading_zeros",
            "trailing_zeros",
            "count_ones",
            "swap_bytes",
            "reverse_bits",
        ];
        if ty.is_signed {
            ops.extend(["abs.wrapping", "abs.saturating"]);
        }
        let op = self.rng.pick(&ops);
        say!(text, "{to} = {op} {} {a}", ty.name);
    }

    fn compare(&mut self, text: &mut String) {
        let ty = self.int();
        match self.rng.below(4) {
            0 => {
                let (to, a, b) = (self.variable("i8"), self.operand(ty), self.operand(ty));
                say!(text, "{to} = three_way {} {a}, {b}", ty.name);
            }
            1 => {
                let it = self.condition(text);
                let to = self.variable(ty.name);
                let (a, b) = (self.operand(ty), self.operand(ty));
                say!(text, "{to} = intrinsic select<{}>({it}, {a}, {b})", ty.name);
            }
            2 => {
                let (to, a, b) = (
                    self.variable("bool"),
                    self.variable("bool"),
                    self.variable("bool"),
                );
                let op = self.rng.pick(&[
                    "bit_and", "bit_or", "bit_xor", "bit_nand", "eq", "ne", "lt", "ge",
                ]);
                say!(text, "{to} = {op} bool {a}, {b}");
            }
            _ => {
                let it = self.condition(text);
                self.keeps(text, "bool", &it);
            }
        }
    }

    fn cast(&mut self, text: &mut String) {
        let (from, to) = (self.int(), self.int());
        let (it, a) = (self.variable(to.name), self.operand(from));
        let is_kept = from.always_fits(to);
        let cast = match self.rng.below(4) {
            0 => {
                let a = self.variable("bool");
                say!(text, "{it} = cast bool -> {} {a}", to.name);
                return;
            }
            1 if is_kept => "cast",
            1 | 2 => "saturating_cast",
            _ => "truncating_cast",
        };
        say!(text, "{it} = {cast} {} -> {} {a}", from.name, to.name);
    }

    /// Strict casts to a type that doesn't have all numbers, of one that it has.
    fn exact(&mut self, text: &mut String) {
        let from = self.int();
        let known = if self.has_words { 12 } else { 10 };
        let mut all = INTS[..known].to_vec();
        all.retain(|it| !from.always_fits(*it));
        let to = self.rng.pick(&all);
        let (a, it) = (self.operand(from), self.temporary(from.name));
        let result = self.variable(to.name);
        if from.is_signed == to.is_signed {
            // The high bits, so that the ends of one type become those of the other. At 32 bits, a shift of a word wraps to just what
            // that needs.
            let by = from.bits - to.least_bits();
            say!(text, "{it} = shr.wrapping {} {a}, {by}:u32", from.name);
        } else {
            let room = |ty: Int| ty.least_bits() - u32::from(ty.is_signed);
            let mask = (1u128 << room(from).min(room(to))) - 1;
            say!(text, "{it} = bit_and {} {a}, {mask}:{0}", from.name);
        }
        say!(text, "{result} = cast {} -> {} {it}", from.name, to.name);
    }

    /// The same bytes as another type. None has padding.
    fn transmute(&mut self, text: &mut String) {
        // As for vectors.
        self.is_modeled &= self.depth == 0;
        let size = self.rng.pick(&[16, 32, 64, 128]);
        let mut wholes = INTS[..10].to_vec();
        wholes.retain(|it| it.bits == size);
        let mut parts = INTS[..10].to_vec();
        parts.retain(|it| it.bits < size);
        let array = |own: Int| (own.name, (size / own.bits) as usize);
        match self.rng.below(5) {
            0 => {
                // To an array.
                let (from, (element, count)) =
                    (self.rng.pick(&wholes), array(self.rng.pick(&parts)));
                let ty = format!("«[{element}; {count}]»");
                let (a, it) = (self.operand(from), self.temporary(&ty));
                say!(text, "{it} = intrinsic transmute<{}, {ty}>({a})", from.name);
                self.keeps_all(text, element, count, &it);
            }
            1 => {
                // From one.
                let (to, own) = (self.rng.pick(&wholes), self.rng.pick(&parts));
                let (_, count) = array(own);
                let ty = format!("«[{}; {count}]»", own.name);
                let it = self.new_array(text, own, count);
                let result = self.variable(to.name);
                say!(
                    text,
                    "{result} = intrinsic transmute<{ty}, {}>({it})",
                    to.name
                );
            }
            2 => {
                let (one, two) = (self.rng.pick(&parts), self.rng.pick(&parts));
                let ((_, first), (element, second)) = (array(one), array(two));
                let (from, to) = (
                    format!("«[{}; {first}]»", one.name),
                    format!("«[{element}; {second}]»"),
                );
                let (a, it) = (self.new_array(text, one, first), self.temporary(&to));
                say!(text, "{it} = intrinsic transmute<{from}, {to}>({a})");
                self.keeps_all(text, element, second, &it);
            }
            3 => {
                let halves: Vec<Int> = parts.into_iter().filter(|it| 2 * it.bits == size).collect();
                let (one, two) = (self.rng.pick(&halves), self.rng.pick(&halves));
                let pair = format!("«fuzz::Halves<«{}», «{}»>»", one.name, two.name);
                let it = self.temporary(&pair);
                let to = self.rng.pick(&wholes);
                let (result, a, b) = (self.variable(to.name), self.operand(one), self.operand(two));
                say!(text, "{it} = construct {pair}.0({a}, {b})");
                say!(
                    text,
                    "{result} = intrinsic transmute<{pair}, {}>({it})",
                    to.name
                );
            }
            _ => {
                // Any pattern of bits is a float, and stays as it is.
                let (_, bare, bits) = self.rng.pick(&FLOATS);
                let signed = bits.name.replace('u', "i");
                let (it, a) = (self.temporary(bare), self.operand(bits));
                let result = self.variable(&signed);
                say!(
                    text,
                    "{it} = intrinsic transmute<{}, {bare}>({a})",
                    bits.name
                );
                say!(
                    text,
                    "{result} = intrinsic transmute<{bare}, {signed}>({it})"
                );
            }
        }
    }

    fn new_array(&mut self, text: &mut String, element: Int, count: usize) -> String {
        let ty = format!("«[{}; {count}]»", element.name);
        let all: Vec<String> = (0..count).map(|_| self.operand(element)).collect();
        let it = self.temporary(&ty);
        say!(text, "{it} = construct {ty}.0({})", all.join(", "));
        it
    }

    /// Has each element of an array count.
    fn keeps_all(&mut self, text: &mut String, element: &str, count: usize, it: &str) {
        for index in 0..count {
            let own = self.temporary(element);
            say!(text, "{own} = extract {it}.0.{index}");
            self.keeps(text, element, &own);
        }
    }

    /// A type that doesn't have each number, and one that it has. An enum takes one of the others for its tag, and wasm32 tests it
    /// wherever a value is made.
    fn restricted(&mut self, text: &mut String) {
        // As for vectors.
        self.is_modeled &= self.depth == 0;
        let mut all = vec![U8, INTS[1], U32, U64];
        if self.has_words {
            all.push(INTS[10]);
        }
        let ty = self.rng.pick(&all);
        let name = ty.name;
        let (one, two) = (
            self.rng.edge(ty.least_bits()),
            self.rng.edge(ty.least_bits()),
        );
        let (first, last) = (one.min(two), one.max(two));
        let path = format!("{}_valid{}", self.prefix, self.temporaries);
        self.items.insert(
            path.clone(),
            format!("type {path} {{ variant({name}) valid {first} {last} }}\n"),
        );
        let own = format!("«{path}»");
        let number = |writer: &mut Self, text: &mut String| {
            let (it, a) = (writer.temporary(name), writer.operand(ty));
            say!(text, "{it} = min.strict {name} {a}, {last}:{name}");
            say!(text, "{it} = max.strict {name} {it}, {first}:{name}");
            it
        };
        let a = number(self, text);
        let it = self.temporary(&own);
        match self.rng.one_in(2) {
            true => say_line(text, format!("{it} = construct {own}.0({a})")),
            false => say_line(
                text,
                format!("{it} = intrinsic transmute<{name}, {own}>({a})"),
            ),
        }
        match self.rng.below(5) {
            0 => say_line(text, format!("{it} = intrinsic black_box<{own}>({it})")),
            1 => {
                let maybe = format!("«fuzz::Maybe<{own}>»");
                let (some, variant) = (self.temporary(&maybe), self.temporary("u32"));
                let condition = self.condition(text);
                say!(text, "{some} = construct {maybe}.1({it})");
                say!(
                    text,
                    "cond {condition} {{ {some} = construct {maybe}.0() }}"
                );
                say!(text, "{some} = intrinsic black_box<{maybe}>({some})");
                say!(text, "{variant} = variant_of {some}");
                self.keeps(text, "u32", &variant);
                say!(
                    text,
                    "switch {variant} {{ 1 => {{ {it} = extract {some}.1.0 }} otherwise => {{}} }}"
                );
            }
            2 => {
                // Each of an array's.
                let (from, to) = (format!("«[{name}; 2]»"), format!("«[{own}; 2]»"));
                let b = number(self, text);
                let (plain, both) = (self.temporary(&from), self.temporary(&to));
                say!(text, "{plain} = construct {from}.0({a}, {b})");
                say!(text, "{both} = intrinsic transmute<{from}, {to}>({plain})");
                let index = self.rng.below(2);
                say!(text, "{it} = extract {both}.0.{index}");
            }
            _ => {
                let at = self.temporary("non_null");
                say!(
                    text,
                    "with_storage {at}: {own} {{\nstore *({at}: {own}) = {it}"
                );
                if self.rng.one_in(2) {
                    // Its only field, which has to be one of its numbers too.
                    let b = number(self, text);
                    say!(text, "store *({at}: {own}).0.0 = {b}");
                }
                say!(text, "{it} = load *({at}: {own})\n}}");
            }
        }
        let number = self.temporary(name);
        match self.rng.one_in(2) {
            true => say_line(text, format!("{number} = extract {it}.0.0")),
            false => say_line(
                text,
                format!("{number} = intrinsic transmute<{own}, {name}>({it})"),
            ),
        }
        self.keeps(text, name, &number);
    }

    /// Those with two results.
    fn wide(&mut self, text: &mut String) {
        let ty = self.fixed();
        let name = ty.name;
        let (a, b) = (self.operand(ty), self.operand(ty));
        if self.rng.one_in(2) {
            let pair = format!("«fuzz::Over<«{name}»>»");
            let (both, low, over) = (
                self.temporary(&pair),
                self.temporary(name),
                self.temporary("bool"),
            );
            let mut op = self.rng.pick(&["add", "sub", "mul"]).to_string();
            let mut more = String::new();
            if op != "mul" && self.rng.one_in(2) {
                more = format!(", {}", self.variable("bool"));
            }
            if op == "mul" && is_wide(ty) && ty.is_signed {
                op = "sub".into();
            }
            op.insert_str(0, "overflowing_");
            say!(text, "{both} = intrinsic {op}<{pair}>({a}, {b}{more})");
            say!(text, "{low} = extract {both}.0.0");
            say!(text, "{over} = extract {both}.0.1");
            self.keeps(text, name, &low);
            self.keeps(text, "bool", &over);
            return;
        }
        let unsigned = name.replace('i', "u");
        let pair = format!("«fuzz::Halves<«{unsigned}», «{name}»>»");
        let (both, low, high) = (
            self.temporary(&pair),
            self.temporary(&unsigned),
            self.temporary(name),
        );
        // A product of 128 bits by 128 has no rule.
        let op = match ty.bits < 128 && self.rng.one_in(2) {
            true => "widening_mul",
            false => "widening_carryless_mul",
        };
        let mut more = String::new();
        if op == "widening_mul" && self.rng.one_in(2) {
            more = format!(", {}, {}", self.operand(ty), self.operand(ty));
        }
        say!(text, "{both} = intrinsic {op}<{pair}>({a}, {b}{more})");
        say!(text, "{low} = extract {both}.0.0");
        say!(text, "{high} = extract {both}.0.1");
        self.keeps(text, &unsigned, &low);
        self.keeps(text, name, &high);
    }

    // ---- Floats

    fn float(&mut self, text: &mut String) {
        let (ty, bare, bits) = self.rng.pick(&FLOATS);
        let to = self.variable(ty);
        let (a, b, c) = (self.variable(ty), self.variable(ty), self.variable(ty));
        match self.rng.below(9) {
            0 | 1 => {
                let op = self.rng.pick(&["add", "sub", "mul", "div"]);
                say!(text, "{to} = {op}.strict {ty} {a}, {b}");
            }
            2 => {
                let op = self.rng.pick(&["min", "max"]);
                say!(text, "{to} = {op}.strict {ty} {a}, {b}");
            }
            3 => {
                let way = self.rng.pick(&[
                    "toward_zero",
                    "toward_negative",
                    "toward_positive",
                    "ties_away",
                    "ties_even",
                ]);
                let op = self
                    .rng
                    .pick(&["neg", "abs.strict", "sqrt.strict", "to_whole.strict"]);
                match op {
                    "to_whole.strict" => say_line(text, format!("{to} = {op}.{way} {ty} {a}")),
                    _ => say_line(text, format!("{to} = {op} {ty} {a}")),
                }
            }
            4 => {
                let to = self.variable("bool");
                let op = self.rng.pick(&["eq", "ne", "lt", "le", "gt", "ge"]);
                match self.rng.one_in(4) {
                    true => say_line(text, format!("{to} = is_nan {ty} {a}")),
                    false => say_line(text, format!("{to} = {op} {ty} {a}, {b}")),
                }
            }
            5 => {
                // Any pattern of bits is a float, also a signaling NaN.
                let (own, from) = (self.temporary(bare), self.operand(bits));
                say!(text, "{own} = bit_cast {} -> {bare} {from}", bits.name);
                say!(text, "{to} = rounding_cast.strict {bare} -> {ty} {own}");
                say!(text, "{to} = copy_sign {ty} {to}, {own}");
            }
            6 => {
                say!(text, "{to} = mul_add.strict {ty} {a}, {b}, {c}");
                // Which has no instruction for it.
                self.wasm = Wasm::Refused;
            }
            7 => {
                let op = self.rng.pick(&["rem", "minimum", "maximum"]);
                say!(text, "{to} = {op}.strict {ty} {a}, {b}");
                self.wasm = match op {
                    "rem" => Wasm::Refused,
                    _ => self.wasm,
                };
            }
            _ => {
                // An edge, which the variables rarely have.
                let it = self.temporary(bare);
                let edges32: [u64; 11] = [
                    0,
                    0x8000_0000,
                    1,
                    0x007f_ffff,
                    0x7f7f_ffff,
                    0x7f80_0000,
                    0xff80_0000,
                    0x7fc0_0000,
                    0x7f80_0001,
                    0x3f00_0000,
                    0x4b80_0001,
                ];
                let edges64: [u64; 11] = [
                    0,
                    1 << 63,
                    1,
                    0x000f_ffff_ffff_ffff,
                    0x7fef_ffff_ffff_ffff,
                    0x7ff0_0000_0000_0000,
                    0xfff0_0000_0000_0000,
                    0x7ff8_0000_0000_0000,
                    0x7ff0_0000_0000_0001,
                    0x3fe0_0000_0000_0000,
                    0x4340_0000_0000_0001,
                ];
                let edge = match bare {
                    "f32" => self.rng.pick(&edges32),
                    _ => self.rng.pick(&edges64),
                };
                say!(text, "{it} = {edge}:{bare}");
                say!(text, "{to} = rounding_cast.strict {bare} -> {ty} {it}");
            }
        }
    }

    fn float_cast(&mut self, text: &mut String) {
        let ty = self.fixed();
        let (float, bare, bits) = self.rng.pick(&FLOATS);
        match self.rng.below(5) {
            0 | 1 => {
                let (to, a) = (self.variable(float), self.operand(ty));
                say!(
                    text,
                    "{to} = rounding_cast.strict {} -> {float} {a}",
                    ty.name
                );
            }
            2 => {
                let ty = if is_wide(ty) { U64 } else { ty };
                let (to, a) = (self.variable(ty.name), self.variable(float));
                say!(text, "{to} = saturating_cast {float} -> {} {a}", ty.name);
            }
            3 => {
                let other = self.rng.pick(&FLOATS).0;
                let (to, a) = (self.variable(other), self.variable(float));
                say!(text, "{to} = rounding_cast.strict {float} -> {other} {a}");
            }
            _ => {
                let (it, a) = (self.temporary(bare), self.variable(float));
                let own = self.temporary(bits.name);
                say!(text, "{it} = canonical {float} {a}");
                say!(text, "{own} = bit_cast {bare} -> {} {it}", bits.name);
                self.keeps(text, bits.name, &own);
            }
        }
    }

    // ---- Structs and enums

    /// A new value of this variant, and its type.
    fn construct(&mut self, text: &mut String, shape: usize, variant: usize) -> String {
        let shapes = self.shapes;
        let own = &shapes[shape];
        let mut fields = Vec::new();
        for field in &own.variants[variant] {
            fields.push(match field {
                Field::Scalar(ty) => self.scalar(ty),
                Field::Shape(it) => {
                    let variant = self.rng.below(shapes[*it].variants.len());
                    self.construct(text, *it, variant)
                }
            });
        }
        let it = self.temporary(&format!("«{}»", own.name));
        let fields = fields.join(", ");
        say!(text, "{it} = construct «{}».{variant}({fields})", own.name);
        it
    }

    /// Has each field of a value count.
    fn takes_apart(&mut self, text: &mut String, shape: usize, it: &str) {
        let shapes = self.shapes;
        let own = &shapes[shape];
        let is_enum = own.variants.len() > 1;
        if is_enum {
            let variant = self.temporary("u32");
            say!(text, "{variant} = variant_of {it}");
            self.keeps(text, "u32", &variant);
            say!(text, "switch {variant} {{");
        }
        for (number, fields) in own.variants.iter().enumerate() {
            match (is_enum, number + 1 == own.variants.len()) {
                (true, false) => say_line(text, format!("{number} => {{")),
                (true, true) => say_line(text, "otherwise => {".into()),
                _ => {}
            }
            for (index, field) in fields.iter().enumerate() {
                let ty = match field {
                    Field::Scalar(ty) => ty.to_string(),
                    Field::Shape(it) => format!("«{}»", shapes[*it].name),
                };
                let own = self.temporary(&ty);
                say!(text, "{own} = extract {it}.{number}.{index}");
                match field {
                    Field::Scalar(ty) => self.keeps(text, ty, &own),
                    Field::Shape(it) => self.takes_apart(text, *it, &own),
                }
            }
            if is_enum {
                text.push_str("}\n");
            }
        }
        if is_enum {
            text.push_str("}\n");
        }
    }

    fn shape(&mut self, text: &mut String) {
        let shape = self.rng.below(self.shapes.len());
        let shapes = self.shapes;
        let own = &shapes[shape];
        // As for vectors. And where ways join, it no longer knows which bytes of one within another are set.
        self.is_modeled &= self.depth == 0;
        let is_flat = |it: &Vec<Field>| it.iter().all(|it| matches!(it, Field::Scalar(_)));
        self.is_modeled &= own.variants.iter().all(is_flat);
        // LLVM has it as a bit, which the validator can't compare with the byte.
        self.is_modeled &=
            !matches!(&own.variants[..], [it] if matches!(it[..], [Field::Scalar("bool")]));
        let ty = format!("«{}»", own.name);
        let (first, second) = (
            self.rng.below(own.variants.len()),
            self.rng.below(own.variants.len()),
        );
        let it = self.temporary(&ty);
        let condition = self.condition(text);
        let mut other = String::new();
        let one = self.construct(text, shape, first);
        let two = self.construct(&mut other, shape, second);
        say!(text, "{it} = {one}");
        say!(text, "cond {condition} {{\n{other}{it} = {two}\n}}");
        match self.rng.below(6) {
            0 => {
                say!(text, "{it} = intrinsic black_box<{ty}>({it})");
            }
            1 => {
                let name = format!("{}_same{}", self.prefix, self.temporaries);
                let hint = self
                    .rng
                    .pick(&["", "hint inline_never ", "hint inline_always "]);
                let item = format!(
                    "fn {name}(_0: t0) -> t0 {{ {hint}term t0 = {} return _0 }}\n",
                    own.name
                );
                self.items.insert(name.clone(), item);
                say!(text, "{it} = call {name}({it})");
            }
            2 => {
                // An `Option` of it, which takes a niche if it has one.
                let maybe = format!("«fuzz::Maybe<{ty}>»");
                let (some, variant) = (self.temporary(&maybe), self.temporary("u32"));
                let condition = self.condition(text);
                say!(text, "{some} = construct {maybe}.1({it})");
                say!(
                    text,
                    "cond {condition} {{ {some} = construct {maybe}.0() }}"
                );
                say!(text, "{some} = intrinsic black_box<{maybe}>({some})");
                say!(text, "{variant} = variant_of {some}");
                self.keeps(text, "u32", &variant);
                say!(
                    text,
                    "switch {variant} {{ 1 => {{ {it} = extract {some}.1.0 }} otherwise => {{}} }}"
                );
            }
            _ => {
                let (at, other) = (self.temporary("non_null"), self.temporary("non_null"));
                say!(text, "with_storage {at}: {ty} {{");
                say!(text, "store *({at}: {ty}) = {it}");
                let variant = self.temporary("u32");
                say!(text, "{variant} = variant_at *({at}: {ty})");
                self.keeps(text, "u32", &variant);
                // A field through another pointer.
                if let ([fields], false) = (&own.variants[..], self.rng.one_in(3)) {
                    let index = self.rng.below(fields.len());
                    if let Field::Scalar(field) = fields[index] {
                        let value = self.scalar(field);
                        say!(text, "{other} = address_of *({at}: {ty}).0.{index}");
                        say!(text, "store *({other}: {field}) = {value}");
                    }
                }
                // Its bytes elsewhere, with whatever is between its fields.
                if self.rng.one_in(2) {
                    let (size, unit) = (self.temporary("usize"), self.temporary("unit"));
                    say!(text, "with_storage {other}: {ty} {{");
                    say!(text, "{size} = size_of {ty}");
                    let copy = self.rng.pick(&["copy_nonoverlapping", "copy_bytes"]);
                    // Which bytes are set depends on the variant, and the validator doesn't know it of a copy.
                    self.is_modeled &= own.variants.len() == 1;
                    say!(text, "{unit} = bulk {copy}({other}, {at}, {size})");
                    say!(text, "{it} = load *({other}: {ty})\n}}");
                } else {
                    say!(text, "{it} = load *({at}: {ty})");
                }
                say!(text, "}}");
            }
        }
        self.takes_apart(text, shape, &it);
    }

    // ---- Memory

    /// An index below a power of two.
    fn index(&mut self, text: &mut String, count: usize) -> String {
        let (it, low) = (self.temporary("usize"), self.temporary("u32"));
        let from = self.variable("u32");
        say!(text, "{low} = bit_and u32 {from}, {}:u32", count - 1);
        say!(text, "{it} = cast u32 -> usize {low}");
        it
    }

    fn array(&mut self, text: &mut String) {
        let ty = self.fixed();
        let name = ty.name;
        let count = self.rng.pick(&[2, 4, 8, 32]);
        let array = format!("«[{name}; {count}]»");
        let (whole, at) = (self.temporary(&array), self.temporary("non_null"));
        let (start, own) = (self.temporary("non_null"), self.temporary("non_null"));
        let first = self.operand(ty);
        match self.rng.one_in(2) && count < 32 {
            true => {
                let all: Vec<String> = (0..count).map(|_| self.operand(ty)).collect();
                say!(text, "{whole} = construct {array}.0({})", all.join(", "));
            }
            false => say_line(
                text,
                format!("{whole} = intrinsic repeat<{array}>({first})"),
            ),
        }
        say!(
            text,
            "with_storage {at}: {array} {{\nstore *({at}: {array}) = {whole}"
        );
        say!(text, "{start} = address_of *({at}: {array})[0:usize]");
        for _ in 0..self.rng.within(1, 5) {
            let index = self.index(text, count);
            let value = self.operand(ty);
            let it = self.temporary(name);
            // Each way may lead to the same element.
            match self.rng.below(6) {
                0 => say_line(text, format!("store *({at}: {array})[{index}] = {value}")),
                1 => say_line(
                    text,
                    format!("store *({start}: {name}).further({index}) = {value}"),
                ),
                2 => {
                    say!(text, "{own} = address_of *({at}: {array})[{index}]");
                    say!(text, "store *({own}: {name}) = {value}");
                }
                3 => {
                    say!(text, "{it} = load *({at}: {array})[{index}]");
                    self.keeps(text, name, &it);
                }
                4 => {
                    say!(text, "{it} = load *({start}: {name}).further({index})");
                    self.keeps(text, name, &it);
                }
                _ => {
                    let (offset, moved) = (self.temporary("isize"), self.temporary("raw_pointer"));
                    let bytes = self.rng.below(count) * (ty.bits / 8) as usize;
                    say!(text, "{offset} = {bytes}:isize");
                    say!(text, "{moved} = intrinsic offset({start}, {offset})");
                    say!(text, "{it} = load *({moved}: {name})");
                    say!(text, "store *({moved}: {name}) = {value}");
                    self.keeps(text, name, &it);
                }
            }
        }
        say!(text, "{whole} = load *({at}: {array})\n}}");
        for index in [0, count / 2, count - 1] {
            let it = self.temporary(name);
            say!(text, "{it} = extract {whole}.0.{index}");
            self.keeps(text, name, &it);
        }
    }

    /// Pointers from other pointers and from addresses. No address counts for the answer, but what is between two of them does.
    fn pointer(&mut self, text: &mut String) {
        let ty = self.fixed();
        let name = ty.name;
        let size = (ty.bits / 8) as usize;
        let count = self.rng.pick(&[2, 4, 8]);
        let array = format!("«[{name}; {count}]»");
        let whole = self.new_array(text, ty, count);
        let at = self.temporary("non_null");
        say!(
            text,
            "with_storage {at}: {array} {{\nstore *({at}: {array}) = {whole}"
        );
        for _ in 0..self.rng.within(2, 5) {
            let (one, two) = (self.temporary("non_null"), self.temporary("non_null"));
            let (first, second) = (self.index(text, count), self.index(text, count));
            say!(text, "{one} = address_of *({at}: {array})[{first}]");
            say!(text, "{two} = address_of *({at}: {array})[{second}]");
            let (word, offset) = (self.temporary("usize"), self.temporary("isize"));
            let moved = self.temporary("raw_pointer");
            match self.rng.below(7) {
                0 => {
                    let own = self.temporary("i64");
                    say!(text, "{offset} = intrinsic distance({one}, {two})");
                    say!(text, "{own} = cast isize -> i64 {offset}");
                    self.keeps(text, "i64", &own);
                    continue;
                }
                1 => {
                    // The address's own low bits, and how far it is from another.
                    let (other, own) = (self.temporary("usize"), self.temporary("u64"));
                    say!(text, "{word} = intrinsic addr({one})");
                    say!(text, "{other} = bit_and usize {word}, {}:usize", size - 1);
                    say!(text, "{own} = cast usize -> u64 {other}");
                    self.keeps(text, "u64", &own);
                    say!(text, "{other} = intrinsic addr({at})");
                    say!(text, "{word} = sub.wrapping usize {word}, {other}");
                    say!(text, "{own} = cast usize -> u64 {word}");
                    self.keeps(text, "u64", &own);
                    continue;
                }
                // Forwards or back.
                2 => {
                    say!(text, "{offset} = intrinsic distance({two}, {one})");
                    say!(text, "{moved} = intrinsic offset({one}, {offset})");
                }
                3 => {
                    let back = self.rng.below(count) * size;
                    say!(
                        text,
                        "{one} = address_of *({at}: {array})[{}:usize]",
                        count - 1
                    );
                    say!(text, "{offset} = {back}:isize");
                    say!(text, "{offset} = neg isize {offset}");
                    say!(text, "{moved} = intrinsic offset({one}, {offset})");
                }
                4 => {
                    say!(text, "{word} = intrinsic addr({two})");
                    say!(text, "{moved} = intrinsic with_addr({one}, {word})");
                }
                _ => {
                    say!(text, "{word} = intrinsic expose_provenance({two})");
                    say!(text, "{moved} = intrinsic with_exposed_provenance({word})");
                }
            }
            let (it, value) = (self.temporary(name), self.operand(ty));
            say!(text, "{it} = load *({moved}: {name})");
            say!(text, "store *({moved}: {name}) = {value}");
            self.keeps(text, name, &it);
        }
        say!(text, "{whole} = load *({at}: {array})\n}}");
        self.keeps_all(text, name, count, &whole);
    }

    /// A static that nothing writes to, and one that is set before each use, as what an earlier call left there would depend on the
    /// order of the calls.
    fn static_item(&mut self, text: &mut String) {
        let ty = self.fixed();
        let name = ty.name;
        let path = format!("{}_static{}", self.prefix, self.temporaries);
        let (first, second) = (self.constant(ty), self.constant(ty));
        for (own, initial) in [("fixed", &first), ("open", &second)] {
            self.items.insert(
                format!("{path}_{own}"),
                format!("static {path}_{own}: {name} {{ writable initial {initial} }}\n"),
            );
        }
        let (at, other) = (self.temporary("non_null"), self.temporary("non_null"));
        let (it, unit) = (self.temporary(name), self.temporary("unit"));
        say!(text, "{at} = static_pointer {path}_fixed");
        say!(text, "{it} = load *({at}: {name})");
        self.keeps(text, name, &it);
        let value = self.operand(ty);
        say!(text, "{at} = static_pointer {path}_open");
        say!(text, "store *({at}: {name}) = {value}");
        if self.rng.one_in(2) {
            say!(text, "{unit} = intrinsic fence()");
        }
        if self.rng.one_in(2) {
            // Another function changes it in between.
            let hint = self.rng.pick(&["", "hint inline_never "]);
            let by = self.constant(ty);
            self.items.insert(
                format!("{path}_step"),
                format!(
                    "fn {path}_step(_0: u64) -> u64 {{ {hint}let _1: non_null let _2: {name} _1 = static_pointer {path}_open _2 = load *(_1: {name}) _2 = add.wrapping {name} _2, {by} store *(_1: {name}) = _2 return _0 }}\n"
                ),
            );
            let (own, x) = (self.temporary("u64"), self.operand(U64));
            say!(text, "{own} = call {path}_step({x})");
            self.keeps(text, "u64", &own);
        }
        say!(text, "{other} = static_pointer {path}_open");
        say!(text, "{it} = load *({other}: {name})");
        self.keeps(text, name, &it);
    }

    /// Whole blocks, and numbers at any address in them.
    fn bytes(&mut self, text: &mut String) {
        let count = self.rng.pick(&[16, 32, 64]);
        let array = format!("«maybe_uninit «[u8; {count}]»»");
        let plain = format!("«[u8; {count}]»");
        let (at, other) = (self.temporary("non_null"), self.temporary("non_null"));
        let (to, from) = (self.temporary("non_null"), self.temporary("non_null"));
        let unit = self.temporary("unit");
        let (one, two) = (self.scalar("u8"), self.scalar("u8"));
        say!(
            text,
            "with_storage {at}: {array} {{\nwith_storage {other}: {plain} {{"
        );
        say!(text, "{unit} = bulk fill_bytes({at}, {one}, {count}:usize)");
        say!(
            text,
            "{unit} = bulk fill_bytes({other}, {two}, {count}:usize)"
        );
        for _ in 0..self.rng.within(2, 6) {
            let half = count / 2;
            let (first, second) = (self.index(text, half), self.index(text, half));
            let base = self.rng.pick(&[&at, &other]);
            say!(text, "{to} = address_of *({base}: {plain})[{first}]");
            say!(text, "{from} = address_of *({at}: {plain})[{second}]");
            let size = self.rng.within(0, half);
            match self.rng.below(5) {
                // They may overlap.
                0 => say_line(
                    text,
                    format!("{unit} = bulk copy_bytes({to}, {from}, {size}:usize)"),
                ),
                1 => {
                    let whole =
                        format!("{unit} = bulk copy_nonoverlapping({other}, {at}, {count}:usize)");
                    say_line(text, whole);
                }
                2 => {
                    let it = self.temporary("i8");
                    say!(
                        text,
                        "{it} = bulk compare_bytes({to}, {from}, {size}:usize)"
                    );
                    self.keeps(text, "i8", &it);
                }
                _ => {
                    let ty = self.rng.pick(&[INTS[1], U32, U64, INTS[7]]);
                    let (value, it) = (self.operand(ty), self.temporary(ty.name));
                    say!(text, "store *({to}: {}).unaligned = {value}", ty.name);
                    say!(text, "{it} = load *({from}: {}).unaligned", ty.name);
                    self.keeps(text, ty.name, &it);
                }
            }
        }
        for place in [&at, &other] {
            let index = self.index(text, count);
            let it = self.temporary("u8");
            say!(text, "{it} = load *({place}: {plain})[{index}]");
            self.keeps(text, "u8", &it);
        }
        text.push_str("} }\n");
    }

    fn atomic(&mut self, text: &mut String) {
        let mut all = vec![U8, INTS[1], U32, INTS[5], INTS[6], INTS[7]];
        if self.has_words {
            all.extend(&INTS[10..]);
        }
        // wasm32 without threads has none of 64 bits.
        if self.rng.one_in(4) {
            all = vec![U64, INTS[8]];
            self.wasm = Wasm::Refused;
        }
        let ty = self.rng.pick(&all);
        let name = ty.name;
        let (at, unit) = (self.temporary("non_null"), self.temporary("unit"));
        let start = self.operand(ty);
        say!(
            text,
            "with_storage {at}: {name} {{\nstore *({at}: {name}) = {start}"
        );
        for _ in 0..self.rng.within(1, 4) {
            if self.rng.one_in(4) {
                say!(text, "{unit} = intrinsic fence()");
            }
            let order = self.rng.pick(&["seq_cst", "acquire_release"]);
            let (a, b, it) = (self.operand(ty), self.operand(ty), self.temporary(name));
            let what = match self.rng.below(5) {
                0 => {
                    say!(
                        text,
                        "{unit} = intrinsic atomic_store.{order}<{name}>({at}, {a})"
                    );
                    continue;
                }
                1 => format!("atomic_load.{order}<{name}>({at})"),
                2 => format!("swap.{order}<{name}>({at}, {a})"),
                3 => format!("compare_exchange.{order}<{name}>({at}, {a}, {b})"),
                _ => {
                    let op = self.rng.pick(&[
                        "add.wrapping",
                        "sub.wrapping",
                        "bit_and",
                        "bit_or",
                        "bit_xor",
                        "bit_nand",
                        "min.strict",
                        "max.strict",
                    ]);
                    format!("fetch.{op}.{order}<{name}>({at}, {a})")
                }
            };
            say!(text, "{it} = intrinsic {what}");
            self.keeps(text, name, &it);
        }
        let it = self.temporary(name);
        say!(text, "{it} = load *({at}: {name})\n}}");
        self.keeps(text, name, &it);
    }

    // ---- Vectors

    fn lanes(&mut self, text: &mut String) {
        // Where ways join, the validator has to guess which of LLVM's memory is for which vector, and takes one for another.
        self.is_modeled &= self.depth == 0;
        if self.rng.one_in(4) {
            return self.float_lanes(text);
        }
        let ty = self
            .rng
            .pick(&[U8, INTS[1], U32, U64, INTS[5], INTS[6], INTS[7], INTS[8]]);
        let name = ty.name;
        let count = self.rng.pick(&[2, 4, 8, 16]);
        let (array, simd) = (
            format!("«[{name}; {count}]»"),
            format!("«simd [{name}; {count}]»"),
        );
        let mut vectors = Vec::new();
        for _ in 0..2 {
            let all: Vec<String> = (0..count).map(|_| self.operand(ty)).collect();
            let (own, it) = (self.temporary(&array), self.temporary(&simd));
            say!(text, "{own} = construct {array}.0({})", all.join(", "));
            say!(text, "{it} = vector from_array {own}");
            vectors.push(it);
        }
        for _ in 0..self.rng.within(1, 4) {
            let (a, b) = (self.pick(&vectors), self.pick(&vectors));
            let it = self.temporary(&simd);
            match self.rng.below(8) {
                0 | 1 => {
                    let op = self.rng.pick(&[
                        "add.wrapping",
                        "sub.wrapping",
                        "mul.wrapping",
                        "add.saturating",
                        "sub.saturating",
                        "min.strict",
                        "max.strict",
                        "bit_and",
                        "bit_or",
                        "bit_xor",
                    ]);
                    let b = match self.rng.one_in(4) {
                        true => self.operand(ty),
                        false => b,
                    };
                    say!(text, "{it} = vector each_lane {op} {name} {a}, {b}");
                }
                2 => {
                    let amount = self.temporary(&simd);
                    let op = self.rng.pick(&["shl", "shr"]);
                    let last = ty.bits - 1;
                    say!(
                        text,
                        "{amount} = vector each_lane bit_and {name} {b}, {last}:{name}"
                    );
                    say!(
                        text,
                        "{it} = vector each_lane {op}.strict {name} {a}, {amount}"
                    );
                }
                3 => {
                    let all: Vec<String> = (0..count)
                        .map(|_| self.rng.below(2 * count).to_string())
                        .collect();
                    say!(text, "{it} = vector shuffle {a}, {b}, [{}]", all.join(", "));
                }
                4 => {
                    let mask = self.temporary(&simd);
                    let op = self.rng.pick(&["eq", "ne", "lt", "le", "gt", "ge"]);
                    say!(text, "{mask} = vector all_ones_if {op} {name} {a}, {b}");
                    say!(text, "{it} = vector select top_bits {mask}, {a}, {b}");
                }
                5 => {
                    let (bits, own) = (self.variable("u64"), self.temporary("u64"));
                    say!(text, "{it} = vector select set_bits {bits}, {a}, {b}");
                    say!(text, "{own} = vector to_bitmask {it}");
                    self.keeps(text, "u64", &own);
                }
                6 => {
                    let op = self.rng.pick(&[
                        "add.wrapping",
                        "mul.wrapping",
                        "min.strict",
                        "max.strict",
                        "bit_and",
                        "bit_or",
                        "bit_xor",
                        "sub.wrapping",
                    ]);
                    let (start, own) = (self.operand(ty), self.temporary(name));
                    say!(text, "{own} = vector fold {op} {start}, {a}");
                    self.keeps(text, name, &own);
                    continue;
                }
                _ if ty == U8 => say_line(text, format!("{it} = vector swizzle {a}, {b}")),
                _ => {
                    let op = self.rng.pick(&["not", "count_ones", "leading_zeros"]);
                    say!(text, "{it} = vector each_lane {op} {name} {a}");
                }
            }
            vectors.push(it);
        }
        let last = vectors[vectors.len() - 1].clone();
        let own = self.temporary(&array);
        say!(text, "{own} = vector to_array {last}");
        for index in 0..count {
            let it = self.temporary(name);
            say!(text, "{it} = extract {own}.0.{index}");
            self.keeps(text, name, &it);
        }
    }

    /// Rounds and a schedule, for which some processors have instructions.
    fn sha256(&mut self, text: &mut String) {
        // As for vectors.
        self.is_modeled &= self.depth == 0;
        let simd = |count: usize| format!("«simd [u32; {count}]»");
        let vector = |writer: &mut Self, text: &mut String, count: usize| {
            let array = writer.new_array(text, U32, count);
            let it = writer.temporary(&simd(count));
            say!(text, "{it} = vector from_array {array}");
            it
        };
        let words = match self.rng.one_in(2) {
            true => vector(self, text, 4),
            false => {
                let (all, it) = (vector(self, text, 16), self.temporary(&simd(4)));
                say!(text, "{it} = vector sha256_schedule {all}");
                it
            }
        };
        let (last, count) = match self.rng.one_in(2) {
            true => (words, 4),
            false => {
                let state = vector(self, text, 8);
                say!(text, "{state} = vector sha256_rounds {state}, {words}");
                (state, 8)
            }
        };
        let own = self.temporary(&format!("«[u32; {count}]»"));
        say!(text, "{own} = vector to_array {last}");
        self.keeps_all(text, "u32", count, &own);
    }

    fn pick(&mut self, from: &[String]) -> String {
        from[self.rng.below(from.len())].clone()
    }

    /// Lanes can't be NaN, so all of them come from small odd integers: no step overflows, and nothing divides by 0.
    fn float_lanes(&mut self, text: &mut String) {
        let (_, ty, bits) = self.rng.pick(&FLOATS);
        let count = self.rng.pick(&[2, 4, 8]);
        let (array, simd) = (
            format!("«[{ty}; {count}]»"),
            format!("«simd [{ty}; {count}]»"),
        );
        let (one, two) = (self.temporary(&simd), self.temporary(&simd));
        for it in [&one, &two] {
            let all: Vec<String> = (0..count).map(|_| self.odd_float(text, ty)).collect();
            let own = self.temporary(&array);
            say!(text, "{own} = construct {array}.0({})", all.join(", "));
            say!(text, "{it} = vector from_array {own}");
        }
        for _ in 0..self.rng.within(1, 3) {
            // A single draw per step keeps the subsequent functions of existing seeds stable.
            let ops = [
                "add", "sub", "mul", "div", "min", "max", "minimum", "maximum", "abs", "i32", "u32",
            ];
            match self.rng.pick(if ty == "f32" { &ops } else { &ops[..9] }) {
                "abs" => {
                    say!(text, "{one} = vector each_lane abs.strict {ty} {one}");
                }
                int @ ("i32" | "u32") => {
                    let words = self.temporary(&format!("«simd [{int}; {count}]»"));
                    say!(
                        text,
                        "{words} = vector each_lane saturating_cast f32 -> {int} {one}"
                    );
                    say!(
                        text,
                        "{one} = vector each_lane rounding_cast.strict {int} -> f32 {words}"
                    );
                }
                op => {
                    say!(
                        text,
                        "{one} = vector each_lane {op}.strict {ty} {one}, {two}"
                    );
                }
            }
        }
        if self.rng.one_in(2) {
            // In order, as another order rounds otherwise.
            let (start, it) = (self.odd_float(text, ty), self.temporary(ty));
            say!(text, "{it} = vector fold add.strict {start}, {one}");
            let word = self.temporary(bits.name);
            say!(text, "{word} = bit_cast {ty} -> {} {it}", bits.name);
            self.keeps(text, bits.name, &word);
        }
        let words = self.temporary(&format!("«simd [{}; {count}]»", bits.name));
        let own = self.temporary(&format!("«[{}; {count}]»", bits.name));
        say!(
            text,
            "{words} = vector each_lane bit_cast {ty} -> {} {one}",
            bits.name
        );
        say!(text, "{own} = vector to_array {words}");
        for index in 0..count {
            let word = self.temporary(bits.name);
            say!(text, "{word} = extract {own}.0.{index}");
            self.keeps(text, bits.name, &word);
        }
    }

    fn odd_float(&mut self, text: &mut String, ty: &str) -> String {
        let (from, small, it) = (
            self.variable("i16"),
            self.temporary("i16"),
            self.temporary(ty),
        );
        say!(text, "{small} = bit_or i16 {from}, 1:i16");
        say!(text, "{it} = rounding_cast.strict i16 -> {ty} {small}");
        it
    }

    // ---- Calls

    /// A trait's impls for two types, one of which a condition picks.
    fn dynamic(&mut self, text: &mut String) {
        // One that all share has a case for the tables of each function. The validator wants to see every table before a call through
        // one, but this function names some only later.
        let trait_ = match self.rng.one_in(4) {
            true => {
                self.is_modeled = false;
                TRAIT.to_string()
            }
            false => format!("{}_trait{}", self.prefix, self.temporaries),
        };
        let mut names = Vec::new();
        for number in 0..2 {
            let name = format!("{}_impl{}_{number}", self.prefix, self.temporaries);
            let own = self.rng.pick(&INTS[..10]);
            let (value, by) = (self.constant(U64), self.constant(U64));
            let op = self.rng.pick(&["add.wrapping", "mul.wrapping", "bit_xor"]);
            self.items.insert(
                name.clone(),
                format!("impl {name} {{ trait {trait_} term t0 = {} part t0 constant static {name}_static method {name}_method }}\n", own.name),
            );
            self.items.insert(
                format!("{name}_static"),
                format!("static {name}_static: u64 {{ initial {value} }}\n"),
            );
            self.items.insert(
                format!("{name}_method"),
                format!("fn {name}_method(_0: u64) -> u64 {{ let _1: u64 _1 = {op} u64 _0, {by} return _1 }}\n"),
            );
            names.push(format!("«impl {name}»"));
        }
        let at = self.temporary("non_null");
        let (it, own) = (self.temporary("u64"), self.temporary("u64"));
        let (word, same) = (self.temporary("usize"), self.temporary("bool"));
        // One that the validator can't foresee, or it never sees what names the other table.
        let (condition, bits) = (self.temporary("bool"), self.rng.next());
        say!(text, "{condition} = lt u64 _0, {bits}:u64");
        let x = self.operand(U64);
        say!(text, "{at} = table_pointer {}", names[0]);
        say!(
            text,
            "cond {condition} {{ {at} = table_pointer {} }}",
            names[1]
        );
        match self.rng.one_in(2) {
            true => {
                say!(text, "with_witness {at}: {trait_} as «» {{");
                say!(text, "{it} = call method «».{trait_}.0({x})");
                say!(text, "{own} = read_constant «».{trait_}.0\n}}");
            }
            false => {
                say!(text, "{it} = call method table({at}).{trait_}.0({x})");
                say!(text, "{own} = read_constant table({at}).{trait_}.0");
            }
        }
        self.keeps(text, "u64", &it);
        self.keeps(text, "u64", &own);
        for what in ["size_from", "align_from"] {
            say!(text, "{word} = {what} table({at}).0");
            say!(text, "{it} = cast usize -> u64 {word}");
            self.keeps(text, "u64", &it);
        }
        say!(text, "{same} = is_same table({at}), {}", names[1]);
        self.keeps(text, "bool", &same);
    }

    fn call(&mut self, text: &mut String) {
        let helpers = self.helpers;
        if helpers.is_empty() {
            return self.binary(text);
        }
        let (first, second) = (
            &helpers[self.rng.below(helpers.len())],
            &helpers[self.rng.below(helpers.len())],
        );
        let (it, x) = (self.temporary("u64"), self.operand(U64));
        let mut callees = vec![first];
        if self.rng.one_in(2) {
            say!(text, "{it} = call {}({x})", first.name);
        } else {
            let at = self.temporary("non_null");
            let condition = self.condition(text);
            say!(text, "{at} = function_pointer {}", first.name);
            say!(
                text,
                "cond {condition} {{ {at} = function_pointer {} }}",
                second.name
            );
            say!(text, "{it} = call indirect {at}({x})");
            callees.push(second);
        }
        for it in callees {
            self.is_modeled &= it.is_modeled;
            self.wasm = self.wasm.with(it.wasm);
        }
        self.keeps(text, "u64", &it);
    }
}

fn say_line(text: &mut String, line: String) {
    text.push_str(&line);
    text.push('\n');
}

/// What is right at 64 bits and often not at 32, where wasm32 has to trap. The 64-bit answer says where.
fn trapping(rng: &mut Rng, name: String, seed: u64, items: &mut Items) -> Case {
    if rng.one_in(3) {
        return restricted_word(rng, name, seed, items);
    }
    let mut body = Vec::new();
    let is_signed = rng.one_in(3);
    for number in 0..if is_signed { 1 } else { rng.within(1, 4) } {
        let mut text = String::new();
        let (salt, turn) = (rng.next(), rng.below(64));
        let ty = if is_signed { "isize" } else { "usize" };
        let half = if is_signed { "i32" } else { "u32" };
        let it = |what: &str| format!("‹t{number}{what}:{ty}›");
        let (x, y) = (it("x"), it("y"));
        let bits = format!("‹t{number}bits:u64›");
        let small = format!("‹t{number}half:{half}›");
        say!(text, "{bits} = rotate_left u64 _0, {turn}:u32");
        if rng.one_in(2) {
            say!(text, "{bits} = bit_xor u64 {bits}, {salt}:u64");
        }
        // Small numbers rarely overflow, and large ones mostly do.
        let shift = rng.pick(&[0, 1, 8, 16, 20]);
        for (own, from) in [(&x, 0), (&y, 32)] {
            let part = format!("‹t{number}part:u64›");
            say!(text, "{part} = shr.strict u64 {bits}, {from}:u32");
            say!(text, "{small} = truncating_cast u64 -> {half} {part}");
            say!(text, "{small} = shr.strict {half} {small}, {shift}:u32");
            say!(text, "{own} = cast {half} -> {ty} {small}");
        }
        let result = it("r");
        let op = match is_signed {
            true => rng.pick(&["add", "sub", "mul", "i64", "i128", "usize"]),
            false => rng.pick(&["add", "mul", "double", "u64", "u128", "i64", "i128"]),
        };
        match op {
            "double" => say_line(&mut text, format!("{result} = add.strict usize {x}, {x}")),
            "usize" => {
                let own = format!("‹t{number}own:usize›");
                let part = format!("‹t{number}wide:u32›");
                say!(text, "{part} = truncating_cast u64 -> u32 {bits}");
                say!(text, "{part} = shr.strict u32 {part}, {}:u32", shift / 8);
                say!(text, "{own} = cast u32 -> usize {part}");
                say!(text, "{result} = cast usize -> isize {own}");
            }
            "u64" | "u128" | "i64" | "i128" => {
                let part = format!("‹t{number}wide:{op}›");
                // A signed one keeps its sign, and so has one that `usize` lacks.
                let first = if is_signed { "i64" } else { "u64" };
                let whole = format!("‹t{number}whole:{first}›");
                let by = 20 + shift / 2;
                say!(text, "{whole} = truncating_cast u64 -> {first} {bits}");
                say!(text, "{whole} = shr.strict {first} {whole}, {by}:u32");
                say!(text, "{part} = cast {first} -> {op} {whole}");
                say!(text, "{result} = cast {op} -> {ty} {part}");
            }
            _ => say_line(&mut text, format!("{result} = {op}.strict {ty} {x}, {y}")),
        }
        let answer = "‹answer:u64›";
        match is_signed {
            true => say_line(
                &mut text,
                format!("{answer} = truncating_cast isize -> u64 {result}"),
            ),
            false => {
                let own = format!("‹t{number}own:u64›");
                say!(text, "{own} = cast usize -> u64 {result}");
                // Or a sum could hide a step that is too large.
                say!(text, "{answer} = bit_or u64 {answer}, {own}");
            }
        }
        body.push(Node::Leaf(text));
    }
    Case {
        name,
        seed,
        body,
        wasm: match is_signed {
            true => Wasm::TrapsSigned,
            false => Wasm::TrapsUnsigned,
        },
        is_modeled: true,
    }
}

/// A word of a type that doesn't have each number. At 64 bits it is always one of them, and at 32 it is any, for which wasm32 has to
/// test. The answer has a bit above that number, so that it says whether there was one.
fn restricted_word(rng: &mut Rng, name: String, seed: u64, items: &mut Items) -> Case {
    let mut text = String::new();
    let path = format!("{name}_valid");
    let (own, low, it) = ("‹tbits:u64›", "‹tlow:u32›", "‹tword:usize›");
    let (turn, shift) = (rng.below(64), rng.pick(&[0, 1, 8, 16, 24, 31]));
    say!(text, "{own} = rotate_left u64 _0, {turn}:u32");
    say!(text, "{low} = truncating_cast u64 -> u32 {own}");
    say!(text, "{low} = shr.strict u32 {low}, {shift}:u32");
    say!(text, "{it} = cast u32 -> usize {low}");
    let edge = rng.edge(32) as u64;
    let (first, last) = match rng.one_in(2) {
        true => {
            // Above all numbers of 32 bits, and at those only the low ones.
            say!(text, "‹thigh:usize› = 65536:usize");
            say!(
                text,
                "‹thigh:usize› = mul.wrapping usize ‹thigh:usize›, ‹thigh:usize›"
            );
            say!(text, "{it} = add.wrapping usize {it}, ‹thigh:usize›");
            (edge.max(1), u64::MAX)
        }
        false => {
            // Always 0, and a shift by none there.
            say!(text, "{it} = shr.wrapping usize {it}, 32:u32");
            (0, edge.min(u64::from(u32::MAX) - 1))
        }
    };
    items.insert(
        path.clone(),
        format!("type {path} {{ variant(usize) valid {first} {last} }}\n"),
    );
    let valid = format!("‹tvalid:«{path}»›");
    match rng.below(3) {
        0 => say_line(&mut text, format!("{valid} = construct «{path}».0({it})")),
        1 => say_line(
            &mut text,
            format!("{valid} = intrinsic transmute<usize, «{path}»>({it})"),
        ),
        _ => {
            // Its field is all of it.
            say!(text, "with_storage ‹tat:non_null›: «{path}» {{");
            say!(text, "store *(‹tat:non_null›: «{path}»).0.0 = {it}");
            say!(text, "{valid} = load *(‹tat:non_null›: «{path}»)\n}}");
        }
    }
    say!(text, "{valid} = intrinsic black_box<«{path}»>({valid})");
    say!(text, "‹tback:usize› = extract {valid}.0.0");
    say!(text, "‹tback:usize› = bit_xor usize ‹tback:usize›, {it}");
    say!(text, "‹tsame:u64› = cast usize -> u64 ‹tback:usize›");
    let answer = "‹answer:u64›";
    say!(text, "{answer} = cast u32 -> u64 {low}");
    say!(text, "{answer} = bit_or u64 {answer}, {}:u64", 1u64 << 32);
    say!(text, "{answer} = bit_or u64 {answer}, ‹tsame:u64›");
    Case {
        name,
        seed,
        body: vec![Node::Leaf(text)],
        wasm: Wasm::TrapsOutside(first, last),
        is_modeled: true,
    }
}

// ---- The text of a function

/// Numbers a function's locals and terms.
#[derive(Default)]
struct Names {
    locals: Vec<(String, String)>,
    terms: Vec<String>,
}

impl Names {
    fn local(&mut self, name: &str) -> String {
        let at = self.locals.iter().position(|it| it.0 == name);
        let at = at.unwrap_or_else(|| {
            let ty = name.split_once(':').map_or("", |it| it.1);
            let ty = self.write(ty);
            self.locals.push((name.into(), ty));
            self.locals.len() - 1
        });
        // The parameter is the first.
        format!("_{}", at + 1)
    }

    fn term(&mut self, text: &str) -> String {
        if text.is_empty() {
            // The witness of an open table comes after all of them.
            return "«»".into();
        }
        let own = self.write(text);
        let at = self.terms.iter().position(|it| *it == own);
        let at = at.unwrap_or_else(|| {
            self.terms.push(own);
            self.terms.len() - 1
        });
        format!("t{at}")
    }

    fn write(&mut self, text: &str) -> String {
        let mut all = String::new();
        let mut rest = text;
        while let Some(at) = rest.find(['‹', '«']) {
            all.push_str(&rest[..at]);
            let is_local = rest[at..].starts_with('‹');
            let (open, close) = if is_local {
                ('‹', '›')
            } else {
                ('«', '»')
            };
            let start = at + open.len_utf8();
            let mut depth = 1;
            let end = rest[start..].char_indices().find(|&(_, it)| {
                depth += i32::from(it == open);
                depth -= i32::from(it == close);
                depth == 0
            });
            let end = end.map_or(rest.len(), |it| start + it.0);
            let own = &rest[start..end];
            all.push_str(&match is_local {
                true => self.local(own),
                false => self.term(own),
            });
            rest = rest.get(end + close.len_utf8()..).unwrap_or_default();
        }
        all + rest
    }
}

/// The first value of a variable that all pieces share.
fn start(seed: u64, variable: &str) -> String {
    let ty = variable.split_once(':').map_or("", |it| it.1);
    let (salt, turn) = (mix_name(seed, variable), mix_name(!seed, variable) % 64);
    let bits = "‹start:u64›";
    let mut text = format!("{bits} = rotate_left u64 _0, {turn}:u32\n");
    // Without it, the edges of the input stay edges.
    if salt % 3 != 0 {
        say!(text, "{bits} = bit_xor u64 {bits}, {salt}:u64");
    }
    let it = format!("‹{variable}›");
    match ty {
        "bool" => say_line(&mut text, format!("{it} = lt u64 {bits}, {salt}:u64")),
        "u128" | "i128" => {
            say!(text, "{it} = truncating_cast u64 -> {ty} {bits}");
            let by = u128::from(salt | 1) << 64 | u128::from(mix(salt) | 1);
            say!(text, "{it} = mul.wrapping {ty} {it}, {by}:{ty}");
        }
        "maybe_nan_f32" | "maybe_nan_f64" => {
            let (from, bare) = match ty {
                "maybe_nan_f32" => ("i32", "f32"),
                _ => ("i64", "f64"),
            };
            let own = format!("‹start:{from}›");
            say!(text, "{own} = truncating_cast u64 -> {from} {bits}");
            match salt % 2 {
                // A number like most in programs.
                0 => {
                    say!(text, "{own} = shr.strict {from} {own}, {}:u32", salt % 31);
                    say!(text, "{it} = rounding_cast.strict {from} -> {ty} {own}");
                }
                // Any of all.
                _ => {
                    let (word, float) = (
                        format!("‹start:u{}›", &from[1..]),
                        format!("‹start:{bare}›"),
                    );
                    say!(
                        text,
                        "{word} = truncating_cast u64 -> u{} {bits}",
                        &from[1..]
                    );
                    say!(text, "{float} = bit_cast u{} -> {bare} {word}", &from[1..]);
                    say!(text, "{it} = rounding_cast.strict {bare} -> {ty} {float}");
                }
            }
        }
        _ => say_line(
            &mut text,
            format!("{it} = truncating_cast u64 -> {ty} {bits}"),
        ),
    }
    text
}

/// Adds a variable's last value to the answer.
fn count(variable: &str) -> String {
    let ty = variable.split_once(':').map_or("", |it| it.1);
    let it = format!("‹{variable}›");
    let (answer, own) = ("‹answer:u64›", "‹own:u64›");
    let mut text = String::new();
    match ty {
        "bool" => say_line(&mut text, format!("{own} = cast bool -> u64 {it}")),
        "u128" | "i128" => {
            let high = format!("‹high:{ty}›");
            say!(text, "{high} = shr.strict {ty} {it}, 64:u32");
            say!(text, "{own} = truncating_cast {ty} -> u64 {high}");
            say!(text, "{answer} = bit_xor u64 {answer}, {own}");
            say!(
                text,
                "{answer} = mul.wrapping u64 {answer}, 1099511628211:u64"
            );
            say!(text, "{own} = truncating_cast {ty} -> u64 {it}");
        }
        "maybe_nan_f32" | "maybe_nan_f64" => {
            let (bare, bits) = match ty {
                "maybe_nan_f32" => ("f32", "u32"),
                _ => ("f64", "u64"),
            };
            let (float, word) = (format!("‹last:{bare}›"), format!("‹last:{bits}›"));
            say!(text, "{float} = canonical {ty} {it}");
            say!(text, "{word} = bit_cast {bare} -> {bits} {float}");
            say!(text, "{own} = cast {bits} -> u64 {word}");
        }
        _ => say_line(
            &mut text,
            format!("{own} = truncating_cast {ty} -> u64 {it}"),
        ),
    }
    say!(text, "{answer} = bit_xor u64 {answer}, {own}");
    say!(text, "{answer} = rotate_left u64 {answer}, 27:u32");
    say!(
        text,
        "{answer} = mul.wrapping u64 {answer}, 1099511628211:u64"
    );
    text
}

/// The text of a function.
pub fn function(case: &Case) -> String {
    let own = tree::text(&case.body);
    let variables = tree::variables(&own);
    let pooled: Vec<&str> = variables
        .into_iter()
        .filter(|it| tree::is_pooled(it))
        .collect();
    let mut text = String::from("‹answer:u64› = 0:u64\n");
    text.extend(pooled.iter().map(|it| start(case.seed, it)));
    text.push_str(&own);
    text.extend(pooled.iter().map(|it| count(it)));
    text.push_str("return ‹answer:u64›\n");
    let mut names = Names::default();
    let body = names.write(&text);
    let body = body.replace("«»", &format!("t{}", names.terms.len()));
    let mut head = format!("fn {}(_0: u64) -> u64 {{\n", case.name);
    for (index, term) in names.terms.iter().enumerate() {
        say!(head, "term t{index} = {term}");
    }
    for (index, (_, ty)) in names.locals.iter().enumerate() {
        say!(head, "let _{}: {ty}", index + 1);
    }
    format!("{head}{body}}}\n")
}

/// A program of these functions and what they need.
pub fn program(cases: &[&Case], items: &Items) -> String {
    let functions: String = cases.iter().map(|it| function(it)).collect();
    // An export that others call is one of these already.
    let others: Items = items
        .iter()
        .filter(|(name, _)| !cases.iter().any(|it| it.name == **name))
        .map(|(name, text)| (name.clone(), text.clone()))
        .collect();
    let needed = tree::used(&functions, &others);
    needed + &functions
}
