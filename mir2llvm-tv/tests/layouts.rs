//! That both readings of Rattle's `Layout/Rules.antt` agree: ours, and the one that `mir2llvm` has from `rattle-ir`. They share no
//! code, so a mistake in one shows here on a small type, and not only in a crate that happens to have such a type.

use mir2llvm_tv::layout::Layouts;
use rattle_ir::layout::Width;
use rattle_ir::types::{Type, Types};
use std::fmt::Write as _;

/// SplitMix64, whose numbers are the same each time.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((it ^ (it >> 31)) % end as u64) as usize
    }
}

/// A program whose types have each other as fields, the last ones the deepest.
fn program(random: &mut Random, count: usize) -> String {
    let plain = [
        "bool", "u8", "i16", "u32", "u64", "usize", "f32", "f64", "non_null", "unit", "u128",
    ];
    let mut text = String::new();
    for index in 0..count {
        let mut terms = String::new();
        let mut next = 0;
        let mut variants = String::new();
        let mut orders = String::new();
        let cases = [0, 1, 1, 1, 2, 2, 2, 3, 4, 5][random.below(10)];
        for _ in 0..cases {
            let mut fields = Vec::new();
            for _ in 0..random.below(4) {
                let own = match random.below(4) {
                    0 if index > 0 => format!("t::T{}", random.below(index)),
                    1 => {
                        let element = plain[random.below(plain.len())];
                        format!("[{element}; {}]", random.below(4))
                    }
                    2 if index > 0 => {
                        let _ = write!(terms, " term t{next} = t::T{}", random.below(index));
                        next += 1;
                        format!("[t{}; {}]", next - 1, random.below(3))
                    }
                    _ => {
                        fields.push(plain[random.below(plain.len())].to_string());
                        continue;
                    }
                };
                let _ = write!(terms, " term t{next} = {own}");
                fields.push(format!("t{next}"));
                next += 1;
            }
            let mut order: Vec<String> = (0..fields.len()).map(|it| it.to_string()).collect();
            for it in (1..order.len()).rev() {
                order.swap(it, random.below(it + 1));
            }
            let _ = write!(variants, " variant({})", fields.join(", "));
            let _ = write!(orders, " order [{}]", order.join(", "));
        }
        let mut rest = String::new();
        if cases > 0 && random.below(4) == 0 {
            let own: Vec<String> = (0..cases).map(|it| (it * 3 + 1).to_string()).collect();
            let _ = write!(rest, " discriminants [{}]", own.join(", "));
        }
        if cases > 0 && random.below(5) == 0 {
            let _ = write!(rest, " tag {}", ["u8", "u16", "u32"][random.below(3)]);
        }
        if random.below(6) == 0 {
            let _ = write!(rest, " align {}", 1 << random.below(6));
        }
        if random.below(8) == 0 {
            let first = random.below(300);
            let _ = write!(rest, " valid {first} {}", first + random.below(300));
        }
        if random.below(10) == 0 {
            rest += " hides_niche";
        }
        let _ = writeln!(
            text,
            "type t::T{index} {{{terms}{variants}{orders}{rest} }}"
        );
    }
    text
}

#[test]
fn two_readings_of_the_rules_agree() {
    let mut compared = [0; 3];
    for seed in 0..600 {
        let text = program(&mut Random(seed), 12);
        let program = rattle_ir::parse::parse(&text).unwrap_or_else(|it| panic!("{it}\n{text}"));
        let mut types = Types::new(&program);
        let mut layouts = Layouts::default();
        for index in 0..12 {
            let id = types.intern(Type::Named(format!("t::T{index}"), Vec::new()));
            let own = layouts.of(&mut types, id);
            let other = types.layout(id, Width::Bits64);
            let (own, other) = match (own, other) {
                (Ok(own), Ok(other)) => (own, other),
                (Err(_), Err(_)) => continue,
                (own, other) => panic!("T{index}: {own:?}\n{other:?}\n{text}"),
            };
            assert_eq!(
                (
                    own.size,
                    own.align,
                    &own.offsets,
                    own.tag,
                    &own.tags,
                    own.untagged
                ),
                (
                    other.size,
                    other.align,
                    &other.offsets,
                    other.tag,
                    &other.tags,
                    other.untagged
                ),
                "T{index}\n{text}"
            );
            // A struct, one with a tag of its own, and one whose tag is in another's niche.
            let tagged = own.tags.iter().flatten().count();
            compared[match (tagged, own.untagged) {
                (0, _) => 0,
                (_, None) => 1,
                (_, Some(_)) => 2,
            }] += 1;
        }
    }
    assert!(compared.iter().all(|it| *it > 500), "{compared:?}");
}

/// Sizes that no number has are refused, and don't wrap to small ones.
#[test]
fn what_is_too_large() {
    let text = "type t::T0 { term t0 = [u8; 9223372036854775807] variant(t0, t0, t0) }
        type t::T1 { term t0 = simd [u64; 2305843009213693952] variant(t0) }";
    let program = rattle_ir::parse::parse(text).expect("it is MIR");
    let mut types = Types::new(&program);
    for name in ["t::T0", "t::T1"] {
        let id = types.intern(Type::Named(name.into(), Vec::new()));
        assert!(Layouts::default().of(&mut types, id).is_err(), "{name}");
    }
}
