//! What Rust gives, by `mir2rs`, for random inputs of functions in MIR of our own. `mir2wasmgc`'s tests have it too.

use super::engines::succeeds;
use super::write;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const INTEGERS: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];
pub const FLOATS: [&str; 2] = ["f32", "f64"];

/// A function of one operator.
pub struct Case {
    pub name: String,
    pub parameters: Vec<String>,
    pub result: String,
    /// What it does with `_0` and `_1`.
    pub body: String,
    /// What Rattle would have proved of the inputs, in Rust.
    pub requires: String,
    /// The least and the greatest of each input, which the MIR looks at first. Without any, an input is anything.
    pub ranges: Vec<[i128; 2]>,
}

impl Case {
    pub fn new(parameters: &[&str], result: &str, body: String, requires: &str) -> Case {
        let name = body.replace(|it: char| !it.is_ascii_alphanumeric(), "_");
        Case {
            name,
            parameters: parameters.iter().map(|it| it.to_string()).collect(),
            result: result.into(),
            body,
            requires: requires.into(),
            ranges: Vec::new(),
        }
    }

    pub fn mir(&self) -> String {
        let named = |it: &str| match FLOATS.contains(&it) {
            true => format!("maybe_nan_{it}"),
            false => it.to_string(),
        };
        let parameters: Vec<String> = self
            .parameters
            .iter()
            .enumerate()
            .map(|(at, it)| format!("_{at}: {}", named(it)))
            .collect();
        let result = named(&self.result);
        let count = parameters.len();
        let mut tests = String::new();
        for (at, (range, ty)) in self.ranges.iter().zip(&self.parameters).enumerate() {
            for (op, end) in ["lt", "gt"].into_iter().zip(range) {
                let bits = *end as u128 & (u128::MAX >> (128 - bits(ty)));
                let test = format!("_{} = {op} {ty} _{at}, {bits}:{ty}", count + 1);
                let _ = write!(tests, "{test} cond _{} {{ unreachable }} ", count + 1);
            }
        }
        format!(
            "fn {0}({1}) -> {result} {{ let _{count}: {result} let _{2}: bool {tests}_{count} = {3} return _{count} }}\n",
            self.name,
            parameters.join(", "),
            count + 1,
            self.body
        )
    }
}

fn bits(ty: &str) -> u32 {
    ty[1..].parse().unwrap_or(64)
}

/// Every operator on every type that it is for.
pub fn operators() -> Vec<Case> {
    let mut all = Vec::new();
    for ty in INTEGERS {
        let is_signed = ty.starts_with('i');
        for (op, checked) in [
            ("add", "checked_add"),
            ("sub", "checked_sub"),
            ("mul", "checked_mul"),
        ] {
            for mode in ["strict", "wrapping", "saturating"] {
                let requires = match mode {
                    "strict" => format!("a.{checked}(b).is_some()"),
                    _ => String::new(),
                };
                all.push(Case::new(
                    &[ty, ty],
                    ty,
                    format!("{op}.{mode} {ty} _0, _1"),
                    &requires,
                ));
            }
        }
        for op in ["div", "rem"] {
            for mode in ["strict", "wrapping", "saturating"] {
                let requires = match (op, mode) {
                    ("rem", "saturating") => continue,
                    (_, "strict") => "a.checked_div(b).is_some()",
                    _ => "b != 0",
                };
                all.push(Case::new(
                    &[ty, ty],
                    ty,
                    format!("{op}.{mode} {ty} _0, _1"),
                    requires,
                ));
            }
        }
        for op in ["bit_and", "bit_or", "bit_xor", "bit_nand"] {
            all.push(Case::new(&[ty, ty], ty, format!("{op} {ty} _0, _1"), ""));
        }
        for op in ["eq", "ne", "lt", "le", "gt", "ge"] {
            all.push(Case::new(
                &[ty, ty],
                "bool",
                format!("{op} {ty} _0, _1"),
                "",
            ));
        }
        all.push(Case::new(
            &[ty, ty],
            "i8",
            format!("three_way {ty} _0, _1"),
            "",
        ));
        for op in ["shl", "shr"] {
            for mode in ["strict", "wrapping"] {
                let requires = match mode {
                    "strict" => format!("b < {ty}::BITS"),
                    _ => String::new(),
                };
                all.push(Case::new(
                    &[ty, "u32"],
                    ty,
                    format!("{op}.{mode} {ty} _0, _1"),
                    &requires,
                ));
            }
        }
        for op in ["rotate_left", "rotate_right"] {
            all.push(Case::new(&[ty, "u32"], ty, format!("{op} {ty} _0, _1"), ""));
        }
        for op in [
            "not",
            "leading_zeros",
            "trailing_zeros",
            "count_ones",
            "swap_bytes",
            "reverse_bits",
        ] {
            all.push(Case::new(&[ty], ty, format!("{op} {ty} _0"), ""));
        }
        if is_signed {
            for (op, requires) in [
                ("neg", format!("a != {ty}::MIN")),
                ("abs.strict", format!("a != {ty}::MIN")),
                ("abs.wrapping", String::new()),
                ("abs.saturating", String::new()),
            ] {
                all.push(Case::new(&[ty], ty, format!("{op} {ty} _0"), &requires));
            }
        }
        for to in INTEGERS {
            let fits = format!("{to}::try_from(a).is_ok()");
            for (kind, requires) in [
                ("cast", &*fits),
                ("truncating_cast", ""),
                ("saturating_cast", ""),
            ] {
                if ty != to {
                    all.push(Case::new(
                        &[ty],
                        to,
                        format!("{kind} {ty} -> {to} _0"),
                        requires,
                    ));
                }
            }
        }
        for to in FLOATS {
            all.push(Case::new(
                &[ty],
                to,
                format!("rounding_cast.strict {ty} -> maybe_nan_{to} _0"),
                "",
            ));
            all.push(Case::new(
                &[to],
                ty,
                format!("saturating_cast maybe_nan_{to} -> {ty} _0"),
                "",
            ));
        }
    }
    for ty in FLOATS {
        let own = format!("maybe_nan_{ty}");
        for op in [
            "add", "sub", "mul", "div", "rem", "min", "max", "minimum", "maximum",
        ] {
            all.push(Case::new(
                &[ty, ty],
                ty,
                format!("{op}.any_nan {own} _0, _1"),
                "",
            ));
        }
        for op in ["eq", "ne", "lt", "le", "gt", "ge"] {
            all.push(Case::new(
                &[ty, ty],
                "bool",
                format!("{op} {own} _0, _1"),
                "",
            ));
        }
        for op in [
            "neg",
            "abs.strict",
            "canonical",
            "sqrt.any_nan",
            "to_whole.any_nan.toward_zero",
            "to_whole.any_nan.toward_negative",
            "to_whole.any_nan.toward_positive",
            "to_whole.any_nan.ties_away",
            "to_whole.any_nan.ties_even",
        ] {
            all.push(Case::new(&[ty], ty, format!("{op} {own} _0"), ""));
        }
        all.push(Case::new(&[ty], "bool", format!("is_nan {own} _0"), ""));
        all.push(Case::new(
            &[ty, ty, ty],
            ty,
            format!("mul_add.any_nan {own} _0, _1, _2"),
            "",
        ));
    }
    all
}

/// Rust that calls each of these with edge cases and random numbers, and prints a line of what went in and came out.
pub fn caller(cases: &[Case]) -> String {
    let mut calls = String::new();
    for it in cases {
        let names = &["a", "b", "c"][..it.parameters.len()];
        let mut lets = String::new();
        for (at, (name, ty)) in names.iter().zip(&it.parameters).enumerate() {
            let given = match it.ranges.get(at) {
                Some([least, greatest]) => format!("within({least}, {greatest}) as {ty}"),
                None => "give()".into(),
            };
            let _ = write!(lets, "let {name}: {ty} = random.{given}; ");
        }
        let requires = if it.requires.is_empty() {
            "true"
        } else {
            &it.requires
        };
        let shown: Vec<String> = names.iter().map(|it| format!("{it}.shown()")).collect();
        let _ = writeln!(
            calls,
            "for _ in 0..COUNT {{ {lets}if {requires} {{ let it = mir::{0}({1}); println!(\"{0} {{}} {{}}\", [{2}].join(\" \"), it.shown()); }} }}",
            it.name,
            names.join(", "),
            shown.join(", "),
        );
    }
    calls
}

/// Random inputs, and a text for each value that `compare.mjs` reads.
const SUPPORT: &str = r#"
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let it = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        let it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        it ^ (it >> 31)
    }

    fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[(self.next() % all.len() as u64) as usize]
    }

    /// Near a power of 2 half of the time, and otherwise of any size.
    fn integer(&mut self) -> u128 {
        let near = |random: &mut Self, power: u64| (1u128 << power).wrapping_add((random.next() % 5) as u128).wrapping_sub(2);
        let it = match self.next() % 4 {
            0 => { let power = self.next() % 128; near(self, power) }
            1 => { let power = self.pick(&[0, 7, 8, 15, 16, 31, 32, 53, 63, 64, 127]); near(self, power) }
            _ => (((self.next() as u128) << 64) | self.next() as u128) >> (self.next() % 128),
        };
        if self.next() % 3 == 0 { it.wrapping_neg() } else { it }
    }

    fn float(&mut self) -> f64 {
        let sign = self.pick(&[1.0, -1.0]);
        sign * match self.next() % 5 {
            0 => f64::from_bits(self.next()),
            1 => self.pick(&[0.0, 0.5, 1.5, 2.5, 4503599627370495.5, 5e-324, f64::MAX, f64::MIN_POSITIVE, f64::INFINITY, f64::NAN]),
            2 => (self.next() % 100) as f64 / 4.0,
            _ => self.integer() as i128 as f64 * self.pick(&[1.0, 0.5, 0.1]),
        }
    }

    /// At an end of the range half of the time.
    fn within(&mut self, least: i128, greatest: i128) -> i128 {
        match self.next() % 4 {
            0 => least,
            1 => greatest,
            _ => least + self.next() as i128 % (greatest - least + 1),
        }
    }

    fn give<T: Value>(&mut self) -> T {
        T::random(self)
    }
}

trait Value {
    fn random(random: &mut Random) -> Self;
    fn shown(&self) -> String;
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

macro_rules! integers {
    ($($T:ident)*) => {$(
        impl Value for $T {
            fn random(random: &mut Random) -> $T { random.integer() as $T }
            fn shown(&self) -> String { format!("{}:{self}", stringify!($T)) }
        }
    )*};
}
integers!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

impl Value for bool {
    fn random(random: &mut Random) -> bool { random.next() % 2 == 0 }
    fn shown(&self) -> String { format!("bool:{self}") }
}

impl Value for f32 {
    fn random(random: &mut Random) -> f32 {
        if random.next() % 3 == 0 { f32::from_bits(random.next() as u32) } else { random.float() as f32 }
    }
    fn shown(&self) -> String { if self.is_nan() { "f32:nan".into() } else { format!("f32:{}", self.to_bits()) } }
}

impl Value for f64 {
    fn random(random: &mut Random) -> f64 { random.float() }
    fn shown(&self) -> String { if self.is_nan() { "f64:nan".into() } else { format!("f64:{}", self.to_bits()) } }
}
"#;

/// Functions of loads, stores and control flow, and Rust that calls each and prints a line of what went in and came out.
pub const MEMORY: &str = include_str!("memory.mir");
pub const IN_MEMORY: [&str; 13] = [
    "moved",
    "copied",
    "swept",
    "chosen",
    "left",
    "repeated",
    "sized",
    "kept",
    "ordered_bytes",
    "placed",
    "rows",
    "alike",
    "wrapped",
];
pub const CALLS_OF_MEMORY: &str = r#"
        for _ in 0..COUNT * 4 {
            let (a, b): (u32, u32) = (random.give(), random.give());
            let place = random.next() as usize % 3;
            println!("copied {} {} {} {}", a.shown(), b.shown(), place.shown(), mir::copied(a, b, place).shown());
            println!("left {} {}", a.shown(), mir::left(a).shown());
            println!("alike {} {}", a.shown(), mir::alike(a).shown());
            let tag = random.next() as u32 % 3;
            println!("wrapped {} {}", tag.shown(), mir::wrapped(tag).shown());
            println!("chosen {} {} {}", tag.shown(), b.shown(), mir::chosen(tag, b).shown());
            let count = random.next() as usize % 16;
            let [to, from] = [0; 2].map(|_| random.next() as usize % (17 - count));
            let it: u128 = random.give();
            let got = mir::moved(it, to, from, count);
            println!("moved {} {} {} {} {}", it.shown(), to.shown(), from.shown(), count.shown(), got.shown());
            let count = random.next() as usize % 4;
            let [to, from] = [0; 2].map(|_| random.next() as usize % (5 - count));
            let got = mir::swept(a, to, from, count);
            println!("swept {} {} {} {} {}", a.shown(), to.shown(), from.shown(), count.shown(), got.shown());
            let (one, two) = (a as u8, b as u8);
            let place = random.next() as usize % 20;
            println!("repeated {} {} {} {}", one.shown(), two.shown(), place.shown(), mir::repeated(one, two, place).shown());
            let count = random.next() as usize % 5;
            println!("sized {} {} {} {}", a.shown(), b.shown(), count.shown(), mir::sized(a, b, count).shown());
            let mut bytes = b.to_le_bytes();
            let before = hex(&bytes);
            println!("kept at:{before}:0 {} {}", one.shown(), mir::kept(bytes.as_mut_ptr(), one).shown());
            // Often the same, and often in all but one byte.
            let other = if random.next() % 4 == 0 { it } else { it ^ (1 << (random.next() % 128)) };
            let count = random.next() as usize % 17;
            let start = random.next() as usize % (17 - count);
            let to = if random.next() % 4 == 0 { random.next() as usize % (17 - count) } else { start };
            let got = mir::ordered_bytes(it, other, start, to, count);
            println!("ordered_bytes {} {} {} {} {} {}", it.shown(), other.shown(), start.shown(), to.shown(), count.shown(), got.shown());
            let [i, j] = [0; 2].map(|_| random.next() as usize % 4);
            println!("placed {} {} {} {}", a.shown(), i.shown(), j.shown(), mir::placed(a, i, j).shown());
            let k = random.next() as usize % 3;
            println!("rows {} {} {} {} {} {}", one.shown(), two.shown(), i.shown(), k.shown(), j.shown(), mir::rows(one, two, i, k, j).shown());
        }"#;

/// Has Rust's version of this MIR's functions print what `main` does, and gives the file that this is in.
#[track_caller]
pub fn answers(mir: &str, entries: &[&str], main: &str, folder: &Path) -> PathBuf {
    let own: Vec<String> = entries.iter().map(|it| it.to_string()).collect();
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    let translated = mir2rs::translate(&program, &own).expect("Rust");
    let main = format!(
        "#[allow(warnings)] mod mir;\n#[allow(warnings)] mod rt;\n#[allow(warnings)] mod simd;\n{SUPPORT}\n\
         fn main() {{ const COUNT: usize = 60; let mut random = Random(1); unsafe {{ {main} }} }}\n"
    );
    let mut files = vec![("mir.rs".into(), translated), ("main.rs".into(), main)];
    files.extend(mir2rs::runtime().map(|(name, text)| (name.to_string(), text)));
    write(folder, &files);
    let program = folder.join("main");
    let compiler = ["--edition", "2024", "-Copt-level=0", "-Awarnings", "-o"];
    let source = folder.join("main.rs");
    succeeds(
        Command::new("rustc")
            .args(compiler)
            .arg(&program)
            .arg(source),
    );
    let answers = folder.join("answers.txt");
    std::fs::write(&answers, succeeds(&mut Command::new(program))).expect("a file");
    answers
}
