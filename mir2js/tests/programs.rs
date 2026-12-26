//! Translates MIR of our own to TypeScript and, with `mir2rs`, to Rust, and compares what both give for the same inputs.

mod run;

use run::oracle::{
    CALLS_OF_MEMORY, Case, FLOATS, IN_MEMORY, INTEGERS, MEMORY, answers, caller, operators,
};
use std::fmt::Write;

/// Builds this MIR's functions as Rust and as both kinds of TypeScript, and compares each line that `main` prints.
#[track_caller]
fn compare(mir: &str, entries: &[&str], main: &str) {
    let folder = tempfile::tempdir().expect("a folder");
    let folder = folder.path();
    let answers = answers(mir, entries, main, folder);
    let program = rattle_ir::parse::parse(mir).expect("MIR");
    for is_debug in [false, true] {
        let module = folder.join(is_debug.to_string());
        run::write(
            &module,
            &mir2js::translate(&program, entries, is_debug).expect("TypeScript"),
        );
        run::check_types(&module, &["index.ts".into()]);
        for engine in run::selected(&run::ENGINES) {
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
    compare(MEMORY, &IN_MEMORY, CALLS_OF_MEMORY);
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
        for engine in run::selected(&run::ENGINES) {
            let printed = run::script(engine, "wide.mjs", &[&module]);
            assert!(
                printed.trim().parse::<usize>().is_ok_and(|it| it > 100_000),
                "{printed}"
            );
        }
    }
}
