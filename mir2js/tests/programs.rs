//! Translates MIR of our own to TypeScript and, with `mir2rs`, to Rust, and compares what both give for the same inputs.

mod run;

use std::fmt::Write;
use std::process::Command;

const INTEGERS: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];
const FLOATS: [&str; 2] = ["f32", "f64"];

/// A function of one operator.
struct Case {
    name: String,
    parameters: Vec<String>,
    result: String,
    /// What it does with `_0` and `_1`.
    body: String,
    /// What Rattle would have proved of the inputs, in Rust.
    requires: String,
    /// The least and the greatest of each input, which the MIR looks at first. Without any, an input is anything.
    ranges: Vec<[i128; 2]>,
}

impl Case {
    fn new(parameters: &[&str], result: &str, body: String, requires: &str) -> Case {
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

    fn mir(&self) -> String {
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
fn operators() -> Vec<Case> {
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
fn caller(cases: &[Case]) -> String {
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

/// Builds this MIR's functions as Rust and as both kinds of TypeScript, and compares each line that `main` prints.
#[track_caller]
fn compare(mir: &str, entries: &[&str], main: &str) {
    let folder = tempfile::tempdir().expect("a folder");
    let folder = folder.path();
    let own: Vec<String> = entries.iter().map(|it| it.to_string()).collect();
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    let translated = mir2rs::translate(&program, &own).expect("Rust");
    let main = format!(
        "#[allow(warnings)] mod mir;\n#[allow(warnings)] mod rt;\n#[allow(warnings)] mod simd;\n{SUPPORT}\n\
         fn main() {{ const COUNT: usize = 60; let mut random = Random(1); unsafe {{ {main} }} }}\n"
    );
    let mut files = vec![("mir.rs".into(), translated), ("main.rs".into(), main)];
    files.extend(mir2rs::runtime().map(|(name, text)| (name.to_string(), text)));
    run::write(folder, &files);
    let binary = folder.join("main");
    let compiler = ["--edition", "2024", "-Copt-level=0", "-Awarnings", "-o"];
    let source = folder.join("main.rs");
    run::succeeds(
        Command::new("rustc")
            .args(compiler)
            .arg(&binary)
            .arg(source),
    );
    let answers = folder.join("answers.txt");
    std::fs::write(&answers, run::succeeds(&mut Command::new(binary))).expect("a file");

    for is_debug in [false, true] {
        let module = folder.join(is_debug.to_string());
        run::write(
            &module,
            &mir2js::translate(&program, entries, is_debug).expect("TypeScript"),
        );
        run::check_types(&module, "index.ts");
        for engine in run::ENGINES {
            let printed = run::script(engine, "compare.mjs", &[&module, &answers]);
            assert!(
                printed.trim().parse::<usize>().is_ok_and(|it| it > 0),
                "{printed}"
            );
        }
    }
}

#[test]
fn each_operator_on_each_type() {
    let cases = operators();
    let mir: String = cases.iter().map(Case::mir).collect();
    let entries: Vec<&str> = cases.iter().map(|it| it.name.as_str()).collect();
    compare(&mir, &entries, &caller(&cases));
}

/// Pairs of ranges that end where a plain number does, or a word of 32 bits, and those that go just past it.
const WITHIN: [[[i128; 2]; 2]; 11] = [
    [[0, 1 << 52], [0, (1 << 52) - 1]],
    [[0, 1 << 52], [0, 1 << 52]],
    [[0, 1 << 26], [0, (1 << 27) - 1]],
    [[0, 1 << 26], [0, 1 << 27]],
    [[0, (1 << 32) - 1], [0, (1 << 32) - 1]],
    [[0, 1 << 32], [0, 1 << 32]],
    [[1 << 40, 1 << 41], [1, 1000]],
    [[-(1 << 52), 1 << 52], [1 - (1 << 52), (1 << 52) - 1]],
    [[-(1 << 31), (1 << 31) - 1], [-(1 << 31), (1 << 31) - 1]],
    [[-(1 << 26), 1 << 26], [-(1 << 27), 1 << 27]],
    [[-7, 5], [-300, -1]],
];

/// Operators on wide integers that a test before them keeps in a range, so that the translator may take JavaScript's own.
#[test]
fn operators_within_ranges() {
    let mut cases = Vec::new();
    for it in operators() {
        let ty = it.parameters[0].as_str();
        let is_cast = it.body.contains("cast");
        if !["u64", "i64", "u128", "i128"].contains(&ty)
            || FLOATS.contains(&it.result.as_str())
            || is_cast && !["u32", "u64", "i64", "i128"].contains(&it.result.as_str())
        {
            continue;
        }
        let mut seen = Vec::new();
        for (at, [left, right]) in WITHIN.into_iter().enumerate() {
            let has_sign = left[0] < 0 || right[0] < 0;
            // A shift goes less far than the type is wide.
            let right = match it.body.starts_with("sh") || it.body.starts_with("rotate") {
                true => [0, [0, 3, 21, 31, 32, 52][at % 6]],
                false => right,
            };
            let ranges = &[left, right][..it.parameters.len()];
            if has_sign != ty.starts_with('i') || seen.contains(&ranges.to_vec()) {
                continue;
            }
            seen.push(ranges.to_vec());
            cases.push(Case {
                name: format!("{}_within_{at}", it.name),
                parameters: it.parameters.clone(),
                result: it.result.clone(),
                body: it.body.clone(),
                requires: it.requires.clone(),
                ranges: ranges.to_vec(),
            });
        }
    }
    let mir: String = cases.iter().map(Case::mir).collect();
    let entries: Vec<&str> = cases.iter().map(|it| it.name.as_str()).collect();
    compare(&mir, &entries, &caller(&cases));
}

/// What `rattle/boundary/src/numbers.rt` does with each integer type, through Rattle's own library.
#[test]
fn the_methods_of_each_integer() {
    let folder = run::here().join("../rattle/boundary");
    let json = rattle_ir::proof::json(&folder).expect("the package of boundary");
    let mut mir = rattle_ir::pkg::text(&json, &[]).expect("its MIR");
    let (mut names, mut main) = (Vec::new(), String::new());
    for ty in INTEGERS.into_iter().filter(|it| !it.ends_with("size")) {
        let name = format!("try_{ty}");
        let _ = write!(
            mir,
            "\nfn {name}(_0: u64, _1: u128, _2: u128) -> u64 {{
                term t0 = boundary::numbers::Hash
                let _3: non_null let _4: unit let _5: non_null let _6: u64
                with_storage _3: t0 {{
                    store *(_3: t0).0.0 = _0
                    _5 = address_of *(_3: t0)
                    _4 = call boundary::numbers::{ty}s(_5, _1, _2)
                    _6 = load *(_3: t0).0.0
                    return _6
                }}
            }}\n"
        );
        let _ = writeln!(
            main,
            "for _ in 0..COUNT {{
                let [a, b]: [u128; 2] = [random.give(), random.give()];
                println!(\"{name} u64:7 {{}} {{}} {{}}\", a.shown(), b.shown(), mir::{name}(7, a, b).shown());
            }}"
        );
        names.push(name);
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    compare(&mir, &names, &main);
}

/// What gives a number and whether it wrapped, or two halves of a product. Each is two functions here, for one of the two.
#[test]
fn results_of_two_parts() {
    let (mut mir, mut names, mut main) = (String::new(), Vec::new(), String::new());
    let mut add = |name: &str, ty: &str, low: &str, high: &str, intrinsic: &str, count: usize| {
        let locals: Vec<String> = (0..count).map(|it| format!("_{it}")).collect();
        for (part, result) in [(0, low), (1, high)] {
            let has_carry = count == 3 && intrinsic.starts_with("overflowing");
            let types = |at: usize| if at == 2 && has_carry { "bool" } else { ty };
            let parameters: Vec<String> = (0..count)
                .map(|it| format!("_{it}: {}", types(it)))
                .collect();
            let _ = writeln!(
                mir,
                "fn {name}_{ty}_{part}({}) -> {result} {{
                    term t0 = Pair::{name}_{ty} let _{count}: t0 let _{}: {result}
                    _{count} = intrinsic {intrinsic}<t0>({}) _{1} = extract _{count}.0.{part} return _{1}
                }}",
                parameters.join(", "),
                count + 1,
                locals.join(", "),
            );
            let lets: String = (0..count)
                .map(|it| format!("let _{it}: {} = random.give();", types(it)))
                .collect();
            let shown: Vec<String> = locals.iter().map(|it| format!("{it}.shown()")).collect();
            let _ = writeln!(
                main,
                "for _ in 0..COUNT {{ {lets} println!(\"{name}_{ty}_{part} {{}} {{}}\", [{}].join(\" \"), \
                 mir::{name}_{ty}_{part}({}).shown()); }}",
                shown.join(", "),
                locals.join(", "),
            );
            names.push(format!("{name}_{ty}_{part}"));
        }
        let _ = writeln!(mir, "type Pair::{name}_{ty} {{ variant({low}, {high}) }}");
    };
    for ty in INTEGERS {
        for op in ["add", "sub", "mul"] {
            add(op, ty, ty, "bool", &format!("overflowing_{op}"), 2);
        }
        add("add_carry", ty, ty, "bool", "overflowing_add", 3);
        add("sub_carry", ty, ty, "bool", "overflowing_sub", 3);
        if !ty.ends_with("128") {
            let low = ty.replace('i', "u");
            let low = if ty.ends_with("size") { "usize" } else { &low };
            add("widening", ty, low, ty, "widening_mul", 2);
            add("widening_more", ty, low, ty, "widening_mul", 4);
        }
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    compare(&mir, &names, &main);
}

/// Integers at any address in a block of bytes.
#[test]
fn unaligned_integers() {
    let (mut mir, mut names, mut main) = (String::new(), Vec::new(), String::new());
    for ty in ["u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128"] {
        let _ = writeln!(
            mir,
            "fn load_{ty}(_0: non_null) -> {ty} {{ let _1: {ty} _1 = load *(_0: {ty}).unaligned return _1 }}
             fn store_{ty}(_0: non_null, _1: {ty}) -> unit {{ store *(_0: {ty}).unaligned = _1 return 0:unit }}"
        );
        let _ = writeln!(
            main,
            "for at in 0..COUNT {{
                let at = at % 8;
                let mut bytes: [u8; 24] = std::array::from_fn(|_| random.next() as u8);
                let before = hex(&bytes);
                let it = mir::load_{ty}(bytes.as_mut_ptr().add(at));
                println!(\"load_{ty} at:{{before}}:{{at}} {{}}\", it.shown());
                let it: {ty} = random.give();
                mir::store_{ty}(bytes.as_mut_ptr().add(at), it);
                println!(\"store_{ty} at:{{before}}:{{at}} {{}} bytes:{{}}\", it.shown(), hex(&bytes));
            }}"
        );
        names.extend([format!("load_{ty}"), format!("store_{ty}")]);
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    compare(&mir, &names, &main);
}

/// `moved` copies bytes over each other, and `swept` structs with padding, by their size in bytes. `copied` copies a struct
/// with an array out, changes the original, and puts the copy back. `left` has two ways out of three scopes.
/// `repeated` repeats a struct of two fields, `sized` copies a size that an earlier branch looked at, and `kept` reads an
/// array and then changes the bytes that it came from. `ordered_bytes` compares two runs of bytes, `placed` looks at whether two
/// addresses are null or the same, and `rows` changes one of an array's arrays. `alike` calls two functions that differ only in
/// what those call.
#[test]
fn memory_and_control() {
    let main = r#"
        for _ in 0..COUNT * 4 {
            let (a, b): (u32, u32) = (random.give(), random.give());
            let place = random.next() as usize % 3;
            println!("copied {} {} {} {}", a.shown(), b.shown(), place.shown(), mir::copied(a, b, place).shown());
            println!("left {} {}", a.shown(), mir::left(a).shown());
            println!("alike {} {}", a.shown(), mir::alike(a).shown());
            let tag = random.next() as u32 % 3;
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
    compare(
        include_str!("run/memory.mir"),
        &[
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
        ],
        main,
    );
}

/// Operators on each lane of a vector, and masks of them. `lane_` gives one lane, and `mask_` a bit for each.
#[test]
fn lanes_of_vectors() {
    let (mut mir, mut names, mut main) = (String::new(), Vec::new(), String::new());
    let integers = ["u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64"];
    for ty in integers {
        // Two arrays, of which many lanes are the same.
        let vectors = |count: usize| {
            let lanes = |of: [&'static str; 4]| (0..count).map(|it| of[it % 4]).collect::<Vec<_>>();
            let (a, b) = (
                lanes(["_0", "_1", "_2", "_0"]),
                lanes(["_1", "_1", "_0", "_2"]),
            );
            format!(
                "_4 = construct t0.0({}) _5 = construct t0.0({}) _6 = vector from_array _4 _7 = vector from_array _5",
                a.join(", "),
                b.join(", ")
            )
        };
        let mut add = |name: String, count: usize, result: &str, body: &str| {
            let _ = writeln!(
                mir,
                "fn {name}(_0: {ty}, _1: {ty}, _2: {ty}, _3: usize) -> {result} {{
                    term t0 = [{ty}; {count}] term t1 = simd [{ty}; {count}]
                    let _4: t0 let _5: t0 let _6: t1 let _7: t1 let _8: {result} let _9: non_null
                    {} {body} return _8
                }}",
                vectors(count)
            );
            let _ = writeln!(
                main,
                "for _ in 0..COUNT {{
                    let [a, b, c]: [{ty}; 3] = [random.give(), random.give(), random.give()];
                    let at = random.next() as usize % {count};
                    println!(\"{name} {{}} {{}} {{}} {{}} {{}}\", a.shown(), b.shown(), c.shown(), at.shown(), mir::{name}(a, b, c, at).shown());
                }}"
            );
            names.push(name);
        };
        let one = "_4 = vector to_array _6 with_storage _9: t0 { store *(_9: t0) = _4 _8 = load *(_9: t0)[_3] }";
        for op in [
            "add.wrapping",
            "sub.wrapping",
            "sub.saturating",
            "bit_and",
            "bit_or",
            "bit_xor",
        ] {
            let name = format!("lane_{}_{ty}", op.replace('.', "_"));
            // The last operand is one number for all lanes.
            let body = format!(
                "_7 = vector each_lane {op} {ty} _6, _7 _6 = vector each_lane {op} {ty} _7, _2 {one}"
            );
            add(name, 4, ty, &body);
        }
        add(
            format!("lane_splat_{ty}"),
            4,
            ty,
            &format!("_6 = vector each_lane _1 {one}"),
        );
        for op in ["eq", "ne", "lt", "ge"] {
            let test = format!("_6 = vector all_ones_if {op} {ty} _6, _7");
            add(format!("lane_{op}_{ty}"), 4, ty, &format!("{test} {one}"));
            if !ty.ends_with("64") {
                let mask = format!("{test} _8 = vector to_bitmask _6");
                add(format!("mask_{op}_{ty}"), 32, "u64", &mask);
            }
        }
        if !ty.ends_with("64") {
            add(format!("mask_{ty}"), 8, "u64", "_8 = vector to_bitmask _6");
        }
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    compare(&mir, &names, &main);
}

/// Where the range of a wide integer comes from, with numbers that would be past a range which claimed too much. `units` has a
/// slice of 2^64 - 1 elements without room, and `tripled` a sum that grows in a loop. `called` gives one function two ranges,
/// and `capped` has another one on each side of a test. `both` adds any two, `swapped` turns two numbers around in a loop,
/// `counted` calls itself, `stored` keeps one in memory, and `ordered` takes what two tests say of three numbers.
#[test]
fn ranges_of_wide_integers() {
    let main = r#"
        for times in 0..40u32 {
            println!("tripled {} {}", times.shown(), mir::tripled(times).shown());
        }
        for at in 0..COUNT * 4 {
            let is_near = at % 2 == 0;
            let [a, b, c] = [0; 3].map(|_| if is_near { random.within(0, 1002) as u64 } else { random.give::<u64>() });
            let times = random.next() as u32 % 5;
            let is_set = random.next() % 2 == 0;
            println!("units {} {}", (a as usize).shown(), mir::units(a as usize).shown());
            println!("called {} {}", a.shown(), mir::called(a).shown());
            println!("beside {} {}", a.shown(), mir::beside(a).shown());
            println!("capped {} {}", a.shown(), mir::capped(a).shown());
            if a.checked_add(b).is_some() {
                println!("both {} {} {}", a.shown(), b.shown(), mir::both(a, b).shown());
            }
            println!("swapped {} {} {}", a.shown(), times.shown(), mir::swapped(a, times).shown());
            println!("counted {} {} {}", a.shown(), times.shown(), mir::counted(a, times).shown());
            println!("stored {} {} {}", a.shown(), is_set.shown(), mir::stored(a, is_set).shown());
            for (b, c) in [(b, c), (b, b), (a, c)] {
                println!("ordered {} {} {} {}", a.shown(), b.shown(), c.shown(), mir::ordered(a, b, c).shown());
            }
        }"#;
    compare(
        include_str!("run/bounds.mir"),
        &[
            "units", "tripled", "called", "capped", "both", "swapped", "counted", "stored",
            "ordered", "beside",
        ],
        main,
    );
}

/// The runtime's own arithmetic, on every pair of its edges.
#[test]
fn wide_integers_at_their_edges() {
    let folder = tempfile::tempdir().expect("a folder");
    let mir = "fn f(_0: u64) -> u64 { return _0 }";
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    for is_debug in [false, true] {
        let module = folder.path().join(is_debug.to_string());
        run::write(
            &module,
            &mir2js::translate(&program, &["f"], is_debug).expect("TypeScript"),
        );
        for engine in run::ENGINES {
            let printed = run::script(engine, "wide.mjs", &[&module]);
            assert!(
                printed.trim().parse::<usize>().is_ok_and(|it| it > 100_000),
                "{printed}"
            );
        }
    }
}
