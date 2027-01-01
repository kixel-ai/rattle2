//! Shifts of SIMD lanes of 8 and 16 bits by varying amounts, where LLVM knows what it shifts as scalars. LLVM 23 gets those to the right
//! without a sign wrong for wasm32 with `simd128` ([#873](https://github.com/kixel-ai/snek/issues/873)), and the other ones are here to
//! tell that bug from another. This is a test, and proves nothing.

use crate::backend::{Backend, Inputs, Result};
use crate::check::{Failure, Setup, Wrong};
use crate::rattle::Rattle;
use crate::tree::{Case, Items, Node, Wasm};
use crate::{check_rattle, rt};

/// Each vector that LLVM 23 gets wrong, by its lanes and their bits.
const VECTORS: [(usize, u32); 5] = [(4, 8), (8, 8), (16, 8), (4, 16), (8, 16)];
/// A right shift without a sign, one with it, and a left one.
const SHIFTS: [(&str, char); 3] = [(">>", 'u'), (">>", 'i'), ("<<", 'u')];
/// What is shifted: one constant, a constant for each lane, one variable, and a variable in every second lane of constants.
const SHIFTED: [&str; 4] = ["constant", "constants", "splat", "inserted"];

fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    for (lanes, bits) in VECTORS {
        for (operator, sign) in SHIFTS {
            for shifted in SHIFTED {
                all.push(Case {
                    name: rt::path(all.len()),
                    seed: all.len() as u64,
                    body: vec![Node::Leaf(body(lanes, bits, operator, sign, shifted))],
                    wasm: Wasm::Same,
                    is_modeled: true,
                });
            }
        }
    }
    all
}

/// It takes its variables from the input, and gives each lane of the answer.
fn body(lanes: usize, bits: u32, operator: &str, sign: char, shifted: &str) -> String {
    let ty = format!("{sign}{bits}");
    let simd = format!("Simd::<{ty}, {lanes}>");
    // The top bit is set, where the two shifts to the right differ.
    let constant = |lane: usize| match sign {
        'i' => format!("({ty}::MIN + {lane}{ty})"),
        _ => format!("{}{ty}", (1usize << (bits - 1)) + lane),
    };
    let variable = format!("‹a:{ty}›");
    let own = match shifted {
        "constant" => format!("{simd}::splat({})", constant(0)),
        "splat" => format!("{simd}::splat({variable})"),
        _ => {
            let all: Vec<String> = (0..lanes)
                .map(|lane| match shifted == "inserted" && lane % 2 == 0 {
                    true => variable.clone(),
                    false => constant(lane),
                })
                .collect();
            format!("{simd}::from_array([{}])", all.join(", "))
        }
    };
    let by: Vec<String> = (0..lanes).map(|it| format!("‹by{it}:{ty}›")).collect();
    let mut text = format!(
        "let by = {simd}::from_array([{}]) & {simd}::splat({});\nlet all = ({own} {operator} by).to_array();\n",
        by.join(", "),
        bits - 1,
    );
    for lane in 0..lanes {
        text += &format!("‹lane{lane}:{ty}› = all[{lane}];\n");
    }
    text
}

/// Compares all backends with Rattle's interpreter. `simd128` is among them where `llc` gets it right. Where `setup` has it refused for
/// what `-O3` does, it has to be wrong here, or that refuses what works.
pub fn check(setup: &mut Setup, rattle: &Rattle) -> Result<()> {
    let cases = cases();
    let cases: Vec<&Case> = cases.iter().collect();
    let text = rt::program(&cases, &Items::new());
    let words = [0x80u8, 0xff, 0x01, 0x93, 0x40, 0x07, 0xec, 0x2a];
    let inputs = (0..cases.len()).flat_map(|number| {
        (0..words.len()).map(move |it| [&[number as u8][..], &words[..it]].concat())
    });
    let inputs = Inputs::Bytes(inputs.collect());
    let show = |it: &Failure| {
        let place = it.input.map(|at| format!(" for {}", inputs.show(at)));
        let place = place.unwrap_or_default();
        format!("{:?}{place}: {}\n{text}", it.wrong, it.details)
    };
    check_rattle(setup, rattle, &cases, &text, &inputs, None).map_err(|it| show(&it))?;
    let Some(why) = setup.simd128_bug.take() else {
        return Ok(());
    };
    // That backend only runs at `-O3`.
    if why.level != 3 {
        setup.simd128_bug = Some(why);
        return Ok(());
    }
    let wrong = Wrong::Answer(Backend::WasmSimd.name());
    let forced = check_rattle(setup, rattle, &cases, &text, &inputs, Some(&wrong));
    let forced = match forced {
        Err(it) if it.wrong == wrong => Ok(()),
        Err(it) => Err(show(&it)),
        Ok(()) => Err(format!("each shift is right, and yet: {why}")),
    };
    setup.simd128_bug = Some(why);
    forced
}
