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
        "bool",
        "u8",
        "i16",
        "u32",
        "u64",
        "usize",
        "isize",
        "f32",
        "f64",
        "non_null",
        "raw_pointer",
        "unit",
        "u128",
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
    for width in [Width::Bits64, Width::Bits32] {
        agree(width);
    }
}

fn agree(width: Width) {
    let mut compared = [0; 3];
    for seed in 0..600 {
        let text = program(&mut Random(seed), 12);
        let program = rattle_ir::parse::parse(&text).unwrap_or_else(|it| panic!("{it}\n{text}"));
        let mut types = Types::new(&program);
        let mut layouts = Layouts::new(width.bytes());
        for index in 0..12 {
            let id = types.intern(Type::Named(format!("t::T{index}"), Vec::new()));
            let own = layouts.of(&mut types, id);
            let other = types.layout(id, width);
            let (own, other) = match (own, other) {
                (Ok(own), Ok(other)) => (own, other),
                (Ok(_), Err(error)) if error.contains("invalid repr.valid size") => {
                    continue;
                }
                (Err(_), Err(_)) => continue,
                (own, other) => panic!("{width:?} T{index}: {own:?}\n{other:?}\n{text}"),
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
                "{width:?} T{index}\n{text}"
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
    assert!(
        compared.iter().all(|it| *it > 500),
        "{width:?} {compared:?}"
    );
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
        for width in [Width::Bits64, Width::Bits32] {
            let own = Layouts::new(width.bytes()).of(&mut types, id);
            assert!(own.is_err(), "{width:?} {name}");
        }
    }
}

/// No object has more bytes than an `isize` counts, and that is another number for each width. `rattle-ir` has one limit of 2^46 for
/// both, so here the two readings differ, and what is too large for 32 bits is refused by this one alone.
#[test]
fn what_is_too_large_for_32_bits() {
    let text = "type t::Most { term t0 = [u8; 2147483647] variant(t0) }
        type t::More { term t0 = [u8; 2147483648] variant(t0) }
        type t::Words { term t0 = [usize; 536870912] variant(t0) }";
    let program = rattle_ir::parse::parse(text).expect("it is MIR");
    let mut types = Types::new(&program);
    for (name, sizes) in [
        ("t::Most", [Some(2147483647), Some(2147483647)]),
        ("t::More", [None, Some(2147483648)]),
        ("t::Words", [None, Some(4294967296)]),
    ] {
        let id = types.intern(Type::Named(name.into(), Vec::new()));
        for (width, size) in [Width::Bits32, Width::Bits64].into_iter().zip(sizes) {
            let own = Layouts::new(width.bytes()).of(&mut types, id);
            assert_eq!(own.ok().map(|it| it.size), size, "{width:?} {name}");
            let other = types.layout(id, width).expect("it is below 2^46");
            let words = name == "t::Words" && width == Width::Bits32;
            let expected = if words {
                2147483648
            } else {
                sizes[1].unwrap_or(0)
            };
            assert_eq!(other.size, expected, "{width:?} {name}");
        }
    }
}
