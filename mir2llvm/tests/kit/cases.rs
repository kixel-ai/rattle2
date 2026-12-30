//! Random functions that cross to C and back, as MIR and as C, with a value for each argument and result.
//!
//! C calls `f0`, which is ours and only calls `g0`, which is C's again. So each field crosses twice in each direction. It calls that
//! twice with the same values, and C overwrites its own copies of them, as it may.
//! `clang` says how it calls both on each target, and this host runs them.

use mir2llvm::{Binding, NativeTarget};
use rattle_ir::interface::Interface;
use rattle_ir::layout::Width;
use rattle_ir::parse;
use rattle_ir::types::{Type, Types};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Always the same numbers, by SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^ (it >> 31)
    }

    fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }

    fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())]
    }
}

/// Rattle's name, MIR's and C's.
type Scalar = (&'static str, &'static str, &'static str);

const SCALARS: [Scalar; 16] = [
    ("bool", "bool", "bool"),
    ("u8", "u8", "uint8_t"),
    ("i8", "i8", "int8_t"),
    ("u16", "u16", "uint16_t"),
    ("i16", "i16", "int16_t"),
    ("u32", "u32", "uint32_t"),
    ("i32", "i32", "int32_t"),
    ("u64", "u64", "uint64_t"),
    ("i64", "i64", "int64_t"),
    ("usize", "usize", "uintptr_t"),
    ("isize", "isize", "intptr_t"),
    ("*mut u8", "raw_pointer", "void *"),
    ("NonNull<u8>", "non_null", "void *"),
    ("f32", "f32", "float"),
    ("f64", "f64", "double"),
    ("f32", "f32", "float"),
];
const FLOATS: [Scalar; 2] = [SCALARS[13], SCALARS[14]];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Scalar(Scalar),
    /// By its number.
    Defined(usize),
    /// An address that may be missing.
    Optional,
    Slice(Scalar),
    /// The address of what only C can look into.
    Opaque(Hold),
    /// What C passes nothing for.
    Token,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Owned,
    Optional,
    /// Null is the error.
    Fallible,
    Borrowed,
}

#[derive(Clone, Copy, Debug)]
struct Field {
    kind: Kind,
    /// An array of so many.
    count: Option<u64>,
    is_uninit: bool,
}

/// A type with a name. An enum has a number for each variant, and a struct has one variant.
struct Definition {
    /// Of an enum: Rattle's name and C's for its number, and each variant's.
    tag: Option<(&'static str, &'static str, Vec<i64>)>,
    is_transparent: bool,
    /// Whether each variant ends in a `PhantomData`, which C doesn't have.
    has_phantom: bool,
    variants: Vec<Vec<Field>>,
}

impl Definition {
    fn has_data(&self) -> bool {
        self.variants.iter().any(|it| !it.is_empty())
    }
}

struct Signature {
    parameters: Vec<Kind>,
    result: Option<Kind>,
}

/// One number in a value: how C reaches it, and what it is there.
type Leaf = (String, String);

/// How many of them the tests have.
pub const COUNT: usize = 400;

pub struct Cases {
    definitions: Vec<Definition>,
    signatures: Vec<Signature>,
}

fn field(kind: Kind) -> Field {
    Field {
        kind,
        count: None,
        is_uninit: false,
    }
}

impl Cases {
    pub fn new(seed: u64, count: usize) -> Cases {
        let mut random = Random(seed);
        let mut cases = Cases {
            definitions: Vec::new(),
            signatures: Vec::new(),
        };
        for _ in 0..count / 2 {
            let it = cases.definition(&mut random);
            cases.definitions.push(it);
        }
        for _ in 0..count {
            let parameters = (0..random.below(9)).map(|_| cases.kind(&mut random, true));
            let parameters = parameters.collect();
            let result = (random.below(8) > 0).then(|| cases.kind(&mut random, false));
            cases.signatures.push(Signature { parameters, result });
        }
        cases
    }

    /// A type that C passes by itself.
    fn kind(&self, random: &mut Random, is_parameter: bool) -> Kind {
        match random.below(24) {
            0 => Kind::Optional,
            1 if is_parameter => Kind::Slice(random.pick(&SCALARS)),
            2 => Kind::Token,
            3 => Kind::Opaque(Hold::Borrowed),
            4..6 => owner(random),
            6..12 => Kind::Scalar(random.pick(&SCALARS)),
            _ => loop {
                let it = random.below(self.definitions.len());
                if self.is_passed(it) {
                    return Kind::Defined(it);
                }
            },
        }
    }

    /// Whether C passes this type by itself. An array is only a field there, and a `transparent` type is what is in it.
    fn is_passed(&self, index: usize) -> bool {
        let it = &self.definitions[index];
        if !it.is_transparent {
            return true;
        }
        let only = it.variants[0][0];
        only.count.is_none()
            && !only.is_uninit
            && !matches!(only.kind, Kind::Defined(it) if !self.is_passed(it))
    }

    fn definition(&self, random: &mut Random) -> Definition {
        let known = self.definitions.len();
        let fields = |most: usize, random: &mut Random| -> Vec<Field> {
            let count = 1 + random.below(most);
            let one = |random: &mut Random| Field {
                kind: match random.below(13) {
                    0..3 if known > 0 => Kind::Defined(random.below(known)),
                    3 => Kind::Optional,
                    12 => owner(random),
                    _ => Kind::Scalar(random.pick(&SCALARS)),
                },
                count: (random.below(8) == 0).then(|| 1 + random.below(3) as u64),
                is_uninit: random.below(10) == 0,
            };
            (0..count).map(|_| one(random)).collect()
        };
        let mut definition = Definition {
            tag: None,
            is_transparent: false,
            has_phantom: random.below(6) == 0,
            variants: Vec::new(),
        };
        match random.below(12) {
            // Floats of one size, where one more or another field changes all.
            0..4 => {
                let float = field(Kind::Scalar(random.pick(&FLOATS)));
                let mut own = vec![float; 1 + random.below(4)];
                if random.below(4) == 0 {
                    own[0].count = Some(1 + random.below(4) as u64);
                }
                if random.below(5) == 0 {
                    own.push(field(Kind::Scalar(random.pick(&SCALARS))));
                }
                definition.variants.push(own);
            }
            4 => {
                definition.is_transparent = true;
                definition.variants.push(fields(1, random));
            }
            5 | 6 => {
                let number = random.pick(&SCALARS[1..9]);
                let is_signed = number.0.starts_with('i');
                let has_data = random.below(3) > 0;
                let count = 1 + random.below(3);
                let first = if is_signed { -1 } else { 3 };
                let numbers = (0..count).map(|it| first + 2 * it as i64).collect();
                definition.tag = Some((number.0, number.2, numbers));
                // Those of both sizes in one place.
                let has_floats = random.below(3) == 0;
                for _ in 0..count {
                    let float = |random: &mut Random| field(Kind::Scalar(random.pick(&FLOATS)));
                    definition.has_phantom &= has_data;
                    definition.variants.push(match (has_data, has_floats) {
                        (false, _) => Vec::new(),
                        (true, true) => (0..1 + random.below(2)).map(|_| float(random)).collect(),
                        (true, false) => fields(2, random),
                    });
                }
                // `clang` loses some floats of the others, and `mir2llvm` refuses those.
                if number.0.ends_with("64")
                    && let Some(first) = definition.variants.first().cloned()
                {
                    definition.variants.fill(first);
                }
            }
            7 => definition.variants.push(fields(7, random)),
            _ => definition.variants.push(fields(3, random)),
        }
        definition
    }

    // ---- Rattle's side

    fn mir_of(&self, kind: Kind, terms: &mut Vec<String>) -> String {
        let text = match kind {
            Kind::Scalar(it) => return it.1.into(),
            Kind::Defined(it) => format!("t::T{it}"),
            Kind::Optional => {
                let address = term("non_null", terms);
                format!("core::option::Option<{address}>")
            }
            Kind::Slice(it) => {
                let element = term(it.1, terms);
                format!("core::slice::RefSlice<{element}>")
            }
            Kind::Token => "t::Token".into(),
            Kind::Opaque(Hold::Borrowed) => return "non_null".into(),
            Kind::Opaque(hold) => {
                let owned = term("t::Owned", terms);
                match hold {
                    Hold::Optional => format!("core::option::Option<{owned}>"),
                    Hold::Fallible => {
                        let error = term("t::Token", terms);
                        format!("core::result::Result<{owned}, {error}>")
                    }
                    _ => return owned,
                }
            }
        };
        term(&text, terms)
    }

    fn field_in_mir(&self, it: Field, terms: &mut Vec<String>) -> String {
        let mut text = self.mir_of(it.kind, terms);
        if let Some(count) = it.count {
            text = term(&format!("[{text}; {count}]"), terms);
        }
        match it.is_uninit {
            true => term(&format!("maybe_uninit {text}"), terms),
            false => text,
        }
    }

    pub fn mir(&self) -> String {
        let mut text = String::new();
        for (index, it) in self.signatures.iter().enumerate() {
            let mut terms = Vec::new();
            let own = it.parameters.iter().enumerate();
            let own: Vec<String> = own
                .map(|(at, kind)| format!("_{at}: {}", self.mir_of(*kind, &mut terms)))
                .collect();
            let given: Vec<String> = (0..own.len()).map(|it| format!("_{it}")).collect();
            let result = match it.result {
                Some(it) => self.mir_of(it, &mut terms),
                None => "unit".into(),
            };
            let (own, given, last) = (own.join(", "), given.join(", "), given.len());
            let terms = written(&terms);
            let _ = write!(
                text,
                "fn t::f{index}({own}) -> {result} {{ {terms} let _{last}: {result} _{last} = call \"t::extern-g{index}\"({given}) _{last} = call \"t::extern-g{index}\"({given}) return _{last} }}\n\
                 fn \"t::extern-g{index}\"({own}) -> {result} {{ {terms} let _{last}: {result} return _{last} }}\n"
            );
        }
        for (index, it) in self.definitions.iter().enumerate() {
            let mut terms = Vec::new();
            let mut variants = String::new();
            for fields in &it.variants {
                let fields = fields.iter().map(|it| self.field_in_mir(*it, &mut terms));
                let mut fields: Vec<_> = fields.collect();
                if it.has_phantom {
                    let inner = term("u64", &mut terms);
                    let phantom = format!("core::marker::PhantomData<{inner}>");
                    fields.push(term(&phantom, &mut terms));
                }
                let _ = write!(variants, "variant({}) ", fields.join(", "));
            }
            if let Some((number, _, numbers)) = &it.tag {
                let _ = write!(variants, "discriminants {numbers:?} tag {number} ");
            }
            let _ = writeln!(text, "type t::T{index} {{ {} {variants}}}", written(&terms));
        }
        text + "type core::option::Option<t0> { variant() variant(t0) }\n\
                type core::result::Result<t0, t1> { variant(t0) variant(t1) }\n\
                type core::slice::RefSlice<t0> { variant(non_null, usize) }\n\
                type core::marker::PhantomData<t0> { variant() }\n\
                type alloc::alloc::Global { variant() }\n\
                type alloc::boxed::Box<t0, t1> { variant(non_null, t1) }\n\
                type t::Object { variant(u64) }\n\
                type t::Owned { term t0 = t::Object term t1 = alloc::alloc::Global term t2 = alloc::boxed::Box<t0, t1> variant(t2) }\n\
                type t::Token { variant(unit) }\n"
    }

    /// As the source has it, with the path of the type in it.
    fn written(&self, kind: Kind) -> String {
        match kind {
            Kind::Scalar(it) => format!("\"{}\"", it.0),
            Kind::Defined(it) => format!("\"T{it}\" \"t::T{it}\""),
            Kind::Optional => "\"Option<&u8>\"".into(),
            Kind::Slice(it) => format!("\"&[{}]\"", it.0),
            Kind::Token => "\"Token\" \"t::Token\"".into(),
            Kind::Opaque(Hold::Owned) => "\"Owned\" \"t::Owned\"".into(),
            Kind::Opaque(Hold::Borrowed) => "\"&Object\" \"t::Object\"".into(),
            Kind::Opaque(Hold::Optional) => "\"Option<Owned>\" \"t::Owned\"".into(),
            Kind::Opaque(Hold::Fallible) => {
                "\"Result<Owned, Token>\" \"t::Owned\" \"t::Token\"".into()
            }
        }
    }

    fn field_in_interface(&self, at: usize, it: Field) -> String {
        let text = self.written(it.kind);
        let mut text = text.split('"').nth(1).unwrap_or_default().to_string();
        if let Some(count) = it.count {
            text = format!("[{text}; {count}]");
        }
        if it.is_uninit {
            text = format!("MaybeUninit<{text}>");
        }
        format!("field \"{at}\" \"{text}\" public\n")
    }

    pub fn interface(&self) -> Interface {
        let mut text = "public_type t::Object {\nfield \"a\" \"u64\" private\n}\n\
             public_type t::Owned {\nrepr \"transparent\"\nfield \"object\" \"Box<Object>\" private\n}\n\
             public_type t::Token {\nfield \"set\" \"()\" private\n}\n"
            .to_string();
        for (index, it) in self.signatures.iter().enumerate() {
            let mut own = String::new();
            for it in &it.parameters {
                let _ = writeln!(own, "parameter it {}", self.written(*it));
            }
            if let Some(it) = it.result {
                let _ = writeln!(own, "result {}", self.written(it));
            }
            let _ = write!(
                text,
                "public_fn t::f{index} {{\n{own}}}\npublic_import t::g{index} {{\n{own}}}\n"
            );
        }
        for (index, it) in self.definitions.iter().enumerate() {
            let repr = match &it.tag {
                Some((number, _, _)) => format!("repr \"{number}\"\nenum"),
                None if it.is_transparent => "repr \"transparent\"".into(),
                None => "repr \"C\"".into(),
            };
            let mut own = String::new();
            for (variant, fields) in it.variants.iter().enumerate() {
                if it.tag.is_some() {
                    let _ = writeln!(own, "variant \"V{variant}\" tuple");
                }
                for (at, it) in fields.iter().enumerate() {
                    own += &self.field_in_interface(at, *it);
                }
                if it.has_phantom {
                    own += "field \"last\" \"PhantomData<u64>\" private\n";
                }
            }
            let _ = write!(text, "public_type t::T{index} {{\n{repr}\n{own}}}\n");
        }
        rattle_fixtures::interface("t", &text).expect("an interface")
    }

    pub fn binding(&self) -> Binding {
        let names = |path: &str, name: &str| -> BTreeMap<String, String> {
            let all = 0..self.signatures.len();
            all.map(|it| (format!("t::{path}{it}"), format!("{name}{it}")))
                .collect()
        };
        Binding {
            jni: false,
            exports: names("f", "f"),
            opaque: ["t::Object".to_string()].into(),
            handles: BTreeSet::new(),
            pointers: BTreeSet::new(),
            borrows: BTreeSet::new(),
            values: BTreeMap::new(),
            imports: names("g", "g"),
        }
    }

    // ---- C's side

    fn c_of(&self, kind: Kind) -> String {
        match kind {
            Kind::Scalar(it) => it.2.into(),
            // `transparent` says that it is passed as its only field, and in C it is that.
            Kind::Defined(it) => format!("T{it}"),
            Kind::Optional => "void *".into(),
            Kind::Slice(_) => unreachable!("a slice is two parameters, and nothing else"),
            Kind::Opaque(_) => "struct Object *".into(),
            Kind::Token => "void".into(),
        }
    }

    /// A field's declaration, after which its array's length comes.
    fn field_in_c(&self, name: &str, it: Field) -> String {
        let count = it.count.map_or(String::new(), |it| format!("[{it}]"));
        format!("{} {name}{count};", self.c_of(it.kind))
    }

    /// The types, with an assertion for what `rattle-ir` says of each field.
    fn types_in_c(&self) -> String {
        let mut text =
            "#include <stdbool.h>\n#include <stddef.h>\n#include <stdint.h>\n".to_string();
        let mir = self.mir();
        let program = parse::parse(&mir).expect("our own MIR");
        let mut types = Types::new(&program);
        for (index, it) in self.definitions.iter().enumerate() {
            let fields = |start: &str, variant: usize| -> String {
                let own = it.variants[variant].iter().enumerate();
                let own = own.map(|(at, it)| self.field_in_c(&format!("f{at}"), *it));
                format!("struct {{ {start}{} }}", own.collect::<Vec<_>>().join(" "))
            };
            let id = types.intern(Type::Named(format!("t::T{index}"), Vec::new()));
            let layout = types.layout(id, Width::Bits64).expect("a layout");
            let name = format!("T{index}");
            match &it.tag {
                None if it.is_transparent => {
                    let only = it.variants[0][0];
                    let _ = writeln!(text, "typedef {}", self.field_in_c(&name, only));
                }
                None => {
                    let _ = writeln!(text, "typedef {} {name};", fields("", 0));
                }
                Some((_, number, _)) if !it.has_data() => {
                    let _ = writeln!(
                        text,
                        "typedef enum E{index} : {number} {{ E{index}_none }} {name};"
                    );
                }
                Some((_, number, _)) => {
                    let start = format!("{number} tag; ");
                    let own =
                        (0..it.variants.len()).map(|at| format!("{} v{at};", fields(&start, at)));
                    let _ = writeln!(
                        text,
                        "typedef union {{ {} }} {name};",
                        own.collect::<Vec<_>>().join(" ")
                    );
                }
            }
            let _ = writeln!(
                text,
                "_Static_assert(sizeof({name}) == {}, \"\");",
                layout.size
            );
            for (variant, offsets) in layout.offsets.iter().enumerate() {
                let named = offsets.iter().take(it.variants[variant].len());
                for (at, offset) in named.enumerate().filter(|_| !it.is_transparent) {
                    let place = if it.tag.is_some() {
                        format!("v{variant}.f{at}")
                    } else {
                        format!("f{at}")
                    };
                    let _ = writeln!(
                        text,
                        "_Static_assert(offsetof({name}, {place}) == {offset}, \"\");"
                    );
                }
            }
        }
        text
    }

    /// Every number of a random value.
    fn leaves(&self, kind: Kind, place: &str, random: &mut Random, into: &mut Vec<Leaf>) {
        match kind {
            Kind::Scalar(it) => into.push((place.into(), number(it, random))),
            Kind::Optional => {
                let it = if random.below(2) == 0 {
                    "0".into()
                } else {
                    number(SCALARS[12], random)
                };
                into.push((place.into(), it.replace("(void *)", "").to_string()));
                let last = into.last_mut().expect("it was just added");
                last.1 = format!("(void *){}", last.1);
            }
            Kind::Token => {}
            Kind::Opaque(hold) => {
                let has_null = [Hold::Optional, Hold::Fallible].contains(&hold);
                let it = match has_null && random.below(2) == 0 {
                    true => "0".into(),
                    false => address(random),
                };
                into.push((place.into(), format!("(struct Object *){it}")));
            }
            Kind::Slice(_) => unreachable!("a slice is no field"),
            Kind::Defined(it) => {
                let own = &self.definitions[it];
                let variant = random.below(own.variants.len());
                let mut place = place.to_string();
                if let Some((_, number, numbers)) = &own.tag {
                    if own.has_data() {
                        let _ = write!(place, ".v{variant}");
                        into.push((
                            format!("{place}.tag"),
                            format!("({number}){}", numbers[variant]),
                        ));
                    } else {
                        into.push((place.clone(), format!("(T{it}){}", numbers[variant])));
                    }
                }
                for (at, field) in own.variants[variant].iter().enumerate() {
                    let place = match own.is_transparent {
                        true => place.clone(),
                        false => format!("{place}.f{at}"),
                    };
                    match field.count {
                        None => self.leaves(field.kind, &place, random, into),
                        Some(count) => {
                            for index in 0..count {
                                let place = format!("{place}[{index}]");
                                self.leaves(field.kind, &place, random, into);
                            }
                        }
                    }
                }
            }
        }
    }

    /// The whole program: `g` checks what it gets, and `main` calls each `f` and checks what that gives.
    pub fn c(&self) -> String {
        let mut random = Random(self.signatures.len() as u64);
        let mut text = self.types_in_c();
        text += "int puts(const char *text);\n\
                 static int failures;\n\
                 static void check(bool is_so, const char *what) {\n  \
                 if (!is_so) failures += 1, puts(what);\n}\n\
                 static void overwrite(volatile void *it, size_t size) {\n  \
                 for (size_t at = 0; at < size; at += 1) ((volatile char *)it)[at] = 0x55;\n}\n";
        let mut main = String::new();
        let check = |to: &mut String, number: usize, condition: &str| {
            let _ = writeln!(to, "  check({condition}, \"{number}: {condition}\");");
        };
        let mut calls = String::new();
        for (index, it) in self.signatures.iter().enumerate() {
            let (mut own, mut given) = (Vec::new(), Vec::new());
            let (mut checks, mut before) = (String::new(), String::new());
            let mut after = String::new();
            for (at, kind) in it.parameters.iter().enumerate() {
                let name = format!("a{at}");
                if *kind == Kind::Token {
                    continue;
                }
                if let Kind::Slice(element) = kind {
                    own.extend([
                        format!("{} const *{name}", element.2),
                        format!("uintptr_t {name}_len"),
                    ]);
                    let count = random.below(4);
                    let (whole, len) = (format!("s{index}_{at}"), format!("{count}u"));
                    let initializer = if element.0 == "NonNull<u8>" {
                        " = {(void *)8, (void *)8, (void *)8, (void *)8}"
                    } else {
                        ""
                    };
                    let _ = writeln!(text, "static {} {whole}[4]{initializer};", element.2);
                    match count {
                        // Ours gets an address all the same, that leads to nothing.
                        0 => {
                            given.push("0".into());
                            check(
                                &mut checks,
                                index,
                                &format!("{name} && (uintptr_t){name} % sizeof *{name} == 0"),
                            );
                        }
                        _ => {
                            given.push(whole.clone());
                            check(
                                &mut checks,
                                index,
                                &format!("(uintptr_t){name} == (uintptr_t){whole}"),
                            );
                        }
                    }
                    check(&mut checks, index, &format!("{name}_len == {len}"));
                    given.push(len);
                    continue;
                }
                own.push(format!("{} {name}", self.c_of(*kind)));
                let mut leaves = Vec::new();
                self.leaves(*kind, &name, &mut random, &mut leaves);
                let _ = writeln!(before, "  {} {name};", self.c_of(*kind));
                for (place, value) in leaves {
                    let _ = writeln!(before, "  {place} = {value};");
                    check(&mut checks, index, &format!("{place} == {value}"));
                }
                let _ = writeln!(after, "  overwrite(&{name}, sizeof {name});");
                given.push(name);
            }
            let own = if own.is_empty() {
                "void".into()
            } else {
                own.join(", ")
            };
            let result = it.result.map_or("void".into(), |it| self.c_of(it));
            let _ = writeln!(
                text,
                "{result} f{index}({own});\n{result} g{index}({own}) {{\n{checks}{after}"
            );
            let call = format!("f{index}({})", given.join(", "));
            let _ = write!(calls, "static void call{index}(void) {{\n{before}");
            if let Some(kind) = it.result.filter(|it| *it != Kind::Token) {
                let mut leaves = Vec::new();
                self.leaves(kind, "r", &mut random, &mut leaves);
                let _ = writeln!(text, "  {result} r;");
                let _ = writeln!(calls, "  {result} r = {call};");
                for (place, value) in leaves {
                    let _ = writeln!(text, "  {place} = {value};");
                    check(&mut calls, index, &format!("{place} == {value}"));
                }
                text += "  return r;\n";
            } else {
                let _ = writeln!(calls, "  {call};");
            }
            text += "}\n";
            calls += "}\n";
            let _ = writeln!(main, "  call{index}();");
        }
        format!("{text}{calls}int main(void) {{\n{main}  return failures == 0 ? 0 : 3;\n}}\n")
    }

    pub fn count(&self) -> usize {
        self.signatures.len()
    }
}

/// The number of a type among those that an item names, which this adds.
fn term(text: &str, terms: &mut Vec<String>) -> String {
    let at = terms.iter().position(|it| it == text).unwrap_or_else(|| {
        terms.push(text.into());
        terms.len() - 1
    });
    format!("t{at}")
}

fn written(terms: &[String]) -> String {
    let all = terms.iter().enumerate();
    let all = all.map(|(at, it)| format!("term t{at} = {it}"));
    all.collect::<Vec<_>>().join(" ")
}

/// An owned address of C's, which may be missing.
fn owner(random: &mut Random) -> Kind {
    Kind::Opaque(random.pick(&[Hold::Owned, Hold::Optional, Hold::Fallible]))
}

fn address(random: &mut Random) -> String {
    format!("0x{:x}u", 1 + random.next() % (1 << 47))
}

/// Some number of this type, as C writes it.
fn number((_, mir, c): Scalar, random: &mut Random) -> String {
    let bits = random.next();
    match mir {
        "bool" => ["false", "true"][random.below(2)].into(),
        // Each has few enough digits to be exact.
        "f32" | "f64" => format!("({c}){}", (bits % 60_000) as f64 / 8.0 - 3000.0),
        "raw_pointer" | "non_null" => format!("({c}){}", address(random)),
        _ => {
            let size = match mir.trim_start_matches(['u', 'i']) {
                "8" => 8,
                "16" => 16,
                "32" => 32,
                _ => 64,
            };
            format!("({c})0x{:x}u", bits >> (64 - size))
        }
    }
}

// ---- What a module says of a call

/// The lines of a module that say how a function of `f` or `g` is called, by its name.
pub fn signatures(module: &str, has: impl Fn(&str) -> bool) -> BTreeMap<String, Vec<String>> {
    let mut structs: BTreeMap<&str, &str> = BTreeMap::new();
    for line in module.lines() {
        if let Some((name, fields)) = line.split_once(" = type ") {
            structs.insert(name, fields);
        }
    }
    let mut found = BTreeMap::new();
    for line in module.lines() {
        let Some(rest) = line
            .strip_prefix("define ")
            .or(line.strip_prefix("declare "))
        else {
            continue;
        };
        let Some((result, rest)) = rest.split_once('@') else {
            continue;
        };
        let Some((name, rest)) = rest.split_once('(') else {
            continue;
        };
        if !has(name) {
            continue;
        }
        let mut words = vec![format!("-> {}", flat(&plain(result), &structs).join(" "))];
        words.extend(
            split(rest)
                .iter()
                .filter(|it| !it.is_empty())
                .map(|it| plain(it)),
        );
        found.insert(name.to_string(), words);
    }
    found
}

/// Whether a function is one of ours, by its name.
pub fn is_own(name: &str) -> bool {
    let digits = name.strip_prefix(['f', 'g']).unwrap_or_default();
    !digits.is_empty() && digits.bytes().all(|it| it.is_ascii_digit())
}

/// The parameters of a list, up to the `)` that ends it.
fn split(text: &str) -> Vec<String> {
    let (mut parts, mut depth) = (vec![String::new()], 0);
    for it in text.chars() {
        match it {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' if depth == 0 => break,
            ')' | ']' | '}' | '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = parts.last_mut() {
            last.push(it);
        }
    }
    parts
}

/// The type of a value and what decides where it goes, without what only helps to optimize.
fn plain(text: &str) -> String {
    let mut own = text.to_string();
    // Which type it leads to is no part of how it is passed. Its size is, and `_Static_assert` has that.
    for name in ["sret(", "byval("] {
        if let Some((before, rest)) = own.clone().split_once(name) {
            let rest = rest.split_once(')').map_or("", |it| it.1);
            own = format!("{before}{}{rest}", name.trim_end_matches('('));
        }
    }
    let is_by_address = own.contains("sret") || own.contains("byval");
    let mut words = Vec::new();
    let mut all = own.split_whitespace().peekable();
    while let Some(it) = all.next() {
        match it {
            "noundef" | "noalias" | "writable" | "dead_on_unwind" | "dead_on_return"
            | "dso_local" | "dllexport" | "local_unnamed_addr" | "nonnull" => {}
            "align" if !is_by_address => {
                all.next();
            }
            // `rustc` says which numbers a `char` can be.
            _ if it.starts_with("range(") => {
                let _ = all.find(|it| it.ends_with(')'));
            }
            _ if it.starts_with('%') && !it.starts_with("%struct") && !it.starts_with("%union") => {
            }
            _ => words.push(it),
        }
    }
    words.join(" ")
}

/// The scalars of a result, which has a register for each, however they are put together.
fn flat(text: &str, structs: &BTreeMap<&str, &str>) -> Vec<String> {
    let text = text.trim();
    if let Some(fields) = structs.get(text) {
        return flat(fields, structs);
    }
    if let Some(inner) = text.strip_prefix('{').and_then(|it| it.strip_suffix('}')) {
        return split(inner)
            .iter()
            .flat_map(|it| flat(it, structs))
            .collect();
    }
    if let Some(inner) = text.strip_prefix('[').and_then(|it| it.strip_suffix(']'))
        && let Some((count, element)) = inner.split_once(" x ")
    {
        let one = flat(element, structs);
        let count = count.parse().unwrap_or(0);
        return std::iter::repeat_n(one, count).flatten().collect();
    }
    vec![text.to_string()]
}

/// The words of a parameter or a result, where a vector is one.
fn registers(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for it in text.split(' ') {
        match words.last_mut() {
            Some(last) if last.starts_with('<') && !last.ends_with('>') => {
                last.push(' ');
                *last += it;
            }
            _ => words.push(it.into()),
        }
    }
    words
}

/// Whether two signatures say the same. Of eight bytes that end in padding, `clang` names fewer or more for the System V ABI, and it
/// tells an address from a number in other places. The register is the same, and running them checks what is in it.
pub fn are_same(target: NativeTarget, left: &[String], right: &[String]) -> bool {
    let is_system_v = matches!(
        target,
        NativeTarget::LinuxX64 | NativeTarget::MacX64 | NativeTarget::AndroidX64
    );
    let is_word = |it: &str| {
        let bits = it.strip_prefix('i').and_then(|it| it.parse::<u32>().ok());
        it == "ptr" || bits.is_some_and(|it| it <= 64)
    };
    let is_floats = |it: &str| ["float", "<2 x float>"].contains(&it);
    let one = |left: &str, right: &str| {
        let is_bool = [left, right].contains(&"i1") && [left, right].contains(&"i8");
        let is_one_register =
            is_word(left) && is_word(right) || is_floats(left) && is_floats(right);
        left == right || is_bool || is_system_v && is_one_register
    };
    left.len() == right.len()
        && left.iter().zip(right).all(|(left, right)| {
            let is_whole = left.starts_with("->") == right.starts_with("->");
            let (left, right) = (registers(left), registers(right));
            is_whole
                && left.len() == right.len()
                && left
                    .iter()
                    .zip(&right)
                    .all(|(left, right)| one(left, right))
        })
}
