//! Every pair of edges through each `min` and `max` of floats, scalar and SIMD: MIR's `min`, `max`, `minimum` and `maximum`, and what
//! Rattle's own methods are. Then the [`shifts`]. This is a test, and proves nothing.
//!
//! These are two things. `a.min(b)` and `a.simd_min(b)` in Rattle are a comparison and a selection, which give the second of two zeros
//! where MIR's `min` gives the first, and no source gives `minimum` or `maximum`. So [`source`] calls the methods, which
//! Rattle's compiler and interpreter take as they are, and for [`Matrix`] `rattle/corpus/operators` has that interpreter run the operators
//! themselves. All backends have to give its bits.
//!
//! For the operators each side does `OPERATOR.any_nan` and then `canonical`, as `any_nan` gives a NaN any bits. The methods keep them.

use crate::backend::{Inputs, RUNS, Result, execute};
use crate::check::{Failure, Setup, Task};
use crate::rattle::{INTERPRETER, Rattle, TOOLS};
use crate::rt::ENTRY;
use crate::shifts;
use crate::tree::{Case, Wasm};
use rattle_ir::parse::parse;
use std::fmt::Write;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::Instant;

const OPERATORS: [&str; 4] = ["min", "max", "minimum", "maximum"];
/// How many lanes a vector has, and 0 for a scalar.
const LANES: [usize; 4] = [0, 2, 4, 8];

struct Format {
    name: &'static str,
    bits: &'static str,
    /// NaNs that are quiet and signaling, infinities, zeros, the ends of the subnormal and of the normal numbers, and 1.
    edges: [u64; EDGES],
}

const EDGES: usize = 16;
const PAIRS: usize = EDGES * EDGES;

const FORMATS: [Format; 2] = [
    Format {
        name: "f32",
        bits: "u32",
        edges: [
            0x7fc0_0000,
            0xffc0_0000,
            0x7f80_0001,
            0xff80_0001,
            0x7f80_0000,
            0xff80_0000,
            0,
            0x8000_0000,
            1,
            0x8000_0001,
            0x007f_ffff,
            0x0080_0000,
            0x3f80_0000,
            0x3f80_0001,
            0xbf80_0000,
            0x7f7f_ffff,
        ],
    },
    Format {
        name: "f64",
        bits: "u64",
        edges: [
            0x7ff8_0000_0000_0000,
            0xfff8_0000_0000_0000,
            0x7ff0_0000_0000_0001,
            0xfff0_0000_0000_0001,
            0x7ff0_0000_0000_0000,
            0xfff0_0000_0000_0000,
            0,
            0x8000_0000_0000_0000,
            1,
            0x8000_0000_0000_0001,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x3ff0_0000_0000_0001,
            0xbff0_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
        ],
    },
];

/// Where a lane's two numbers are among the edges. Over all pairs of the first lane, each other lane has all pairs too.
fn places(pair: usize, lane: usize) -> [usize; 2] {
    [(pair + lane) % EDGES, (pair / EDGES + 3 * lane) % EDGES]
}

/// A function for each operator and format, with this many lanes. Its input has the pair of the first lane in the low 8 bits, and the
/// lane to give above those. LLVM knows neither, so it can't compute an answer itself.
pub struct Matrix {
    lanes: usize,
}

impl Matrix {
    pub fn new(lanes: usize) -> Self {
        Matrix { lanes }
    }

    fn count(&self) -> usize {
        self.lanes.max(1)
    }

    pub fn inputs(&self) -> Vec<u64> {
        (0..(self.count() * PAIRS) as u64).collect()
    }

    fn functions(&self) -> impl Iterator<Item = (&'static Format, &'static str)> {
        let all = FORMATS.iter();
        all.flat_map(|format| OPERATORS.iter().map(move |&operator| (format, operator)))
    }

    pub fn cases(&self) -> Vec<Case> {
        self.functions()
            .map(|(format, operator)| {
                let name = format!("fuzz::{operator}_{}_{}", format.name, self.lanes);
                case(name, Wasm::Same)
            })
            .collect()
    }

    pub fn mir(&self) -> String {
        let mut text: String = FORMATS.iter().map(table).collect();
        for ((format, operator), case) in self.functions().zip(self.cases()) {
            text += &self.function(&case.name, format, operator);
        }
        text
    }

    fn function(&self, path: &str, format: &Format, operator: &str) -> String {
        let (count, Format { name, bits, .. }) = (self.count(), format);
        let mut locals = Locals::default();
        let mut body = String::new();
        let mut sides = [Vec::new(), Vec::new()];
        for lane in 0..count {
            for (side, all) in sides.iter_mut().enumerate() {
                let [shifted, place] = [locals.add("u64"), locals.add("u64")];
                let [word, float] = [locals.add(bits), locals.add(name)];
                let _ = writeln!(
                    body,
                    "{shifted} = shr.strict u64 _0, {}:u32\n{place} = add.wrapping u64 {shifted}, {}:u64\n\
                     {word} = call fuzz::edge_{name}({place})\n{float} = bit_cast {bits} -> {name} {word}",
                    4 * side,
                    places(0, lane)[side],
                );
                all.push(float);
            }
        }
        let [left, right] = &sides;
        let mut answers = Vec::new();
        if self.lanes == 0 {
            let [open, fixed] = [locals.add(name), locals.add(name)];
            let _ = writeln!(
                body,
                "{open} = {operator}.any_nan {name} {}, {}\n{fixed} = canonical {name} {open}",
                left[0], right[0],
            );
            answers.push(fixed);
        } else {
            let own = [left, right].map(|all| {
                let [array, vector] = [locals.add("t0"), locals.add("t1")];
                let _ = writeln!(
                    body,
                    "{array} = construct t0.0({})\n{vector} = vector from_array {array}",
                    all.join(", ")
                );
                vector
            });
            let [open, fixed, array] = ["t1", "t1", "t0"].map(|it| locals.add(it));
            let _ = writeln!(
                body,
                "{open} = vector each_lane {operator}.any_nan {name} {}, {}\n\
                 {fixed} = vector each_lane canonical {name} {open}\n{array} = vector to_array {fixed}",
                own[0], own[1],
            );
            for lane in 0..count {
                let it = locals.add(name);
                let _ = writeln!(body, "{it} = extract {array}.0.{lane}");
                answers.push(it);
            }
        }
        let [lane, word, wide] = ["u64", bits, "u64"].map(|it| locals.add(it));
        let _ = writeln!(body, "{lane} = shr.strict u64 _0, 8:u32\nswitch {lane} {{");
        for (index, it) in answers.iter().enumerate() {
            let widen = match *bits {
                "u64" => format!("{wide} = {word}"),
                _ => format!("{wide} = cast {bits} -> u64 {word}"),
            };
            let _ = writeln!(
                body,
                "{index} => {{ {word} = bit_cast {name} -> {bits} {it}\n{widen}\nreturn {wide} }}"
            );
        }
        let terms = match self.lanes {
            0 => String::new(),
            _ => format!("term t0 = [{name}; {count}]\nterm t1 = simd [{name}; {count}]\n"),
        };
        let locals = locals.text();
        format!(
            "fn {path}(_0: u64) -> u64 {{\n{terms}{locals}{body}otherwise => {{ return 0:u64 }}\n}}\n}}\n"
        )
    }

    /// What `rattle/corpus/operators` takes: a line for each function and pair.
    fn questions(&self) -> String {
        let mut text = String::new();
        for (format, operator) in self.functions() {
            for pair in 0..PAIRS {
                let _ = write!(text, "{operator} {} {}", format.name, self.lanes);
                for side in 0..2 {
                    for lane in 0..self.count() {
                        let own = format.edges[places(pair, lane)[side]];
                        let _ = write!(text, " {own:x}");
                    }
                }
                text.push('\n');
            }
        }
        text
    }

    /// Its answers, in the order of the functions and of their inputs.
    fn answers(&self, folder: &Path) -> Result<Vec<String>> {
        let tool = Path::new(TOOLS).join("operators");
        if !tool.is_file() {
            return Err(format!(
                "{tool:?} is missing. `just fuzz-mir --extremes` makes it"
            ));
        }
        let questions = mir2llvm::tools::save(folder.join("questions"), &self.questions())?;
        let ran = execute(&mut Command::new(tool), folder, Some(&questions), RUNS)?;
        if let Some(why) = ran.stopped {
            return Err(format!("{INTERPRETER}: {why}"));
        }
        let mut rows = Vec::new();
        for line in &ran.answers {
            let row: std::result::Result<Vec<u64>, _> = line
                .split(' ')
                .map(|it| u64::from_str_radix(it, 16))
                .collect();
            let row = row.map_err(|it| format!("{INTERPRETER} answered {line}: {it}"))?;
            if row.len() != self.count() {
                return Err(format!(
                    "{INTERPRETER} answered {line} for {} lanes",
                    self.count()
                ));
            }
            rows.push(row);
        }
        let wanted = self.functions().count() * PAIRS;
        if rows.len() != wanted {
            return Err(format!(
                "{INTERPRETER} gave {} answers of {wanted}",
                rows.len()
            ));
        }
        let mut all = Vec::new();
        for function in rows.chunks(PAIRS) {
            for lane in 0..self.count() {
                all.extend(function.iter().map(|it| it[lane].to_string()));
            }
        }
        Ok(all)
    }

    /// Compares all backends with these answers, or with each other.
    pub fn check(
        &self,
        setup: &Setup,
        known: Option<&[String]>,
    ) -> std::result::Result<(), Failure> {
        let text = self.mir();
        let program = parse(&text).unwrap_or_else(|it| panic!("{it}\n{text}"));
        let cases = self.cases();
        let exports: Vec<String> = cases.iter().map(|it| it.name.clone()).collect();
        setup.check(Task {
            program: &program,
            cases: &cases.iter().collect::<Vec<_>>(),
            exports: &exports,
            inputs: &Inputs::Numbers(self.inputs()),
            known,
            only: None,
        })
    }

    /// The function, the lane and the two numbers of a failure.
    fn explain(&self, failure: &Failure) -> String {
        let (Some(case), Some(input)) = (failure.case, failure.input) else {
            return String::new();
        };
        let (pair, lane) = (input % PAIRS, input / PAIRS);
        let Some((format, operator)) = self.functions().nth(case) else {
            return String::new();
        };
        let [a, b] = places(pair, lane).map(|it| format.edges[it]);
        format!(
            " for {operator}({a:#x}, {b:#x}) in lane {lane} of {} {}",
            self.lanes, format.name
        )
    }
}

/// Gives the bits of an edge, by the low bits of its input.
fn table(format: &Format) -> String {
    let Format { name, bits, edges } = format;
    let mut text = format!(
        "fn fuzz::edge_{name}(_0: u64) -> {bits} {{\nlet _1: u64\n_1 = bit_and u64 _0, {}:u64\nswitch _1 {{\n",
        EDGES - 1
    );
    let [first, others @ ..] = edges;
    for (index, it) in others.iter().enumerate() {
        let _ = writeln!(text, "{} => {{ return {it}:{bits} }}", index + 1);
    }
    let _ = writeln!(text, "otherwise => {{ return {first}:{bits} }}\n}}\n}}");
    text
}

/// Rattle's own methods, by their name in the crate and their text. Each takes the pair of the first lane, and gives the bits of all
/// lanes in one number, which is another one if any lane is.
fn methods() -> Vec<(String, String)> {
    let mut all = Vec::new();
    for format in &FORMATS {
        for method in ["min", "max"] {
            for lanes in LANES {
                let name = format!("{method}_{}_{lanes}", format.name);
                let text = method_text(&name, format, method, lanes);
                all.push((name, text));
            }
        }
    }
    all
}

fn method_text(own: &str, format: &Format, method: &str, lanes: usize) -> String {
    let name = format.name;
    let [left, right] = std::array::from_fn(|side| {
        let edge = |lane| {
            let by = places(0, lane)[side];
            format!("edge_{name}((pair >> {}) + {by})", 4 * side)
        };
        let all: Vec<String> = (0..lanes.max(1)).map(edge).collect();
        all.join(", ")
    });
    if lanes == 0 {
        return format!(
            "fn {own}(pair: usize) -> u64 {{\n{left}.{method}({right}).to_bits() as u64\n}}\n"
        );
    }
    let mut text = format!(
        "fn {own}(pair: usize) -> u64 {{\nlet left = Simd::<{name}, {lanes}>::from_array([{left}]);\n\
         let right = Simd::<{name}, {lanes}>::from_array([{right}]);\n\
         let all = left.simd_{method}(right).to_array();\nlet mut bits = 0u64;\n"
    );
    for lane in 0..lanes {
        let _ = writeln!(
            text,
            "bits = bits.rotate_left(7) ^ all[{lane}].to_bits() as u64;"
        );
    }
    text + "bits\n}\n"
}

/// The crate that has these, whose `run` takes the number of one and a pair.
fn source(methods: &[(String, String)]) -> String {
    let mut text = String::from("use std::simd::{num::*, prelude::*};\n");
    for Format { name, edges, .. } in &FORMATS {
        let _ = writeln!(
            text,
            "fn edge_{name}(place: usize) -> {name} {{\n{name}::from_bits(match place & {} {{",
            EDGES - 1
        );
        let [first, others @ ..] = edges;
        for (index, it) in others.iter().enumerate() {
            let _ = writeln!(text, "{} => {it},", index + 1);
        }
        let _ = writeln!(text, "_ => {first},\n}})\n}}");
    }
    text.extend(methods.iter().map(|it| it.1.as_str()));
    text += "pub fn run(input: &[u8]) -> u64 {\nmatch input[0] {\n";
    for (number, (name, _)) in methods.iter().enumerate() {
        let _ = writeln!(text, "{number} => {name}(input[1] as usize),");
    }
    text + "_ => 0,\n}\n}\n"
}

fn check_methods(setup: &Setup, rattle: &Rattle) -> Result<()> {
    let methods = methods();
    let text = source(&methods);
    let pairs = |number| (0..PAIRS).map(move |pair| vec![number as u8, pair as u8]);
    let inputs = Inputs::Bytes((0..methods.len()).flat_map(pairs).collect());
    // On wasm32 each function is called by itself, and only with a slice.
    let own = |it: &(String, String)| case(format!("fuzz::{}", it.0), Wasm::Refused);
    let cases: Vec<Case> = methods.iter().map(own).collect();
    let show = |it: Failure| {
        let place = it.input.map(|at| format!(" for {}", inputs.show(at)));
        let place = place.unwrap_or_default();
        format!("{:?}{place}: {}\n{text}", it.wrong, it.details)
    };
    let (program, answers) = rattle.run(&setup.work()?, &text, &inputs).map_err(show)?;
    let task = Task {
        program: &program,
        cases: &cases.iter().collect::<Vec<_>>(),
        exports: &[ENTRY.to_string()],
        inputs: &inputs,
        known: Some(&answers),
        only: None,
    };
    setup.check(task).map_err(show)
}

/// Without a body, as nothing makes these smaller.
fn case(name: String, wasm: Wasm) -> Case {
    Case {
        name,
        seed: 0,
        body: Vec::new(),
        wasm,
        is_modeled: true,
    }
}

/// The variables of a function after its parameter.
#[derive(Default)]
struct Locals(Vec<String>);

impl Locals {
    fn add(&mut self, ty: &str) -> String {
        self.0.push(ty.into());
        format!("_{}", self.0.len())
    }

    fn text(&self) -> String {
        let all = self.0.iter().enumerate();
        all.map(|(at, ty)| format!("let _{}: {ty}\n", at + 1))
            .collect()
    }
}

pub fn run() -> Result<()> {
    let start = Instant::now();
    let rattle = Rattle::find()?;
    let folder = crate::own_folder()?;
    let mut setup = Setup::new(folder.clone(), true, true)?;
    let operators = |lanes: usize| {
        let it = Matrix::new(lanes);
        let known = it.answers(&setup.work()?)?;
        it.check(&setup, Some(&known)).map_err(|failure| {
            let place = it.explain(&failure);
            format!("{:?}{place}: {}", failure.wrong, failure.details)
        })
    };
    let done = check_methods(&setup, &rattle)
        .and_then(|()| LANES.into_iter().try_for_each(operators))
        .and_then(|()| shifts::check(&mut setup, &rattle));
    let _ = std::fs::remove_dir_all(&folder);
    done?;
    assert_eq!(setup.undecided.load(Ordering::Relaxed), 0);
    println!(
        "Rattle's `min` and `max` of floats, and MIR's `{}`, gave the bits of {INTERPRETER} everywhere, for all {PAIRS} pairs of edges, \
         as scalars and in 2, 4 and 8 lanes. So did shifts of lanes of 8 and 16 bits by varying amounts. It took {:.1?}, and proves \
         nothing. `mir2llvm-tv` validated each function.",
        OPERATORS.join("`, `"),
        start.elapsed(),
    );
    setup.say_what_is_left_out();
    Ok(())
}
