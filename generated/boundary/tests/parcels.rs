//! Types of another Rattle crate, which safe Rust makes, reads and drops as it does `boundary`'s own.

use boundary::{
    Bag, Fault, Slip, Stamp, bag, hash, last, latest, paid, price, put, slip, slip_number, weighed,
};

/// What `parcels_cases` does in Rattle, but each value is Rust's.
fn parcels_cases(bytes: &[u8], seen: &mut [bool; 5]) -> u64 {
    let mut stamps: Vec<Stamp> = Vec::new();
    let mut things: Vec<Vec<u8>> = Vec::new();
    let mut all: Bag = bag();
    let mut result: u64 = 7;
    let mut rest = bytes;
    while let Some((&byte, more)) = rest.split_first() {
        seen[usize::from(byte % 5)] = true;
        let found = match byte % 5 {
            0 => {
                let grams = u16::from(byte) * 150;
                match weighed(grams) {
                    Ok(it) => {
                        assert_eq!(price(it), (30000 - grams) / 100);
                        u64::from(price(it))
                    }
                    Err(fault) => {
                        assert_eq!((fault, grams > 30000), (Fault::Heavy, true));
                        fault as u64
                    }
                }
            }
            1 => {
                let stamp = Stamp {
                    day: byte.into(),
                    is_paid: byte.is_multiple_of(2),
                };
                stamps.push(match byte < 128 {
                    true => stamp,
                    false => {
                        let day = stamp.day.wrapping_add(4294967200);
                        let own = Stamp { is_paid: true, day };
                        assert_eq!(paid(stamp, 4294967200), own);
                        own
                    }
                });
                stamps.len() as u64
            }
            2 => {
                let days = stamps.iter().filter(|it| it.is_paid).map(|it| it.day);
                let own = days.max().ok_or(Fault::Unpaid);
                assert_eq!(latest(&stamps), own);
                own.map_or_else(|it| it as u64, u64::from)
            }
            3 => {
                things.push(more.to_vec());
                assert_eq!(put(&mut all, more), things.len());
                assert_eq!(last(&all), Some(more));
                hash(more).wrapping_add(things.len() as u64)
            }
            _ => {
                let own = match more {
                    [] | [_] => Slip::Blank,
                    [day, to @ ..] => Slip::Written {
                        stamp: Stamp {
                            is_paid: day.is_multiple_of(2),
                            day: u32::from(*day),
                        },
                        to,
                    },
                };
                assert_eq!(slip(more), own);
                slip_number(own)
            }
        };
        result = result.wrapping_mul(31).wrapping_add(found);
        rest = more;
    }
    result
}

#[test]
fn values_of_another_crate_agree_with_the_interpreter() {
    let cases = include_str!("../../../rattle/boundary/mir/cases.txt");
    let answers = include_str!("../../../rattle/boundary/mir/parcels_cases.txt");
    assert_eq!(cases.lines().count(), answers.lines().count());
    let mut seen = [false; 5];
    for (case, answer) in cases.lines().zip(answers.lines()) {
        // Miri would take hours for the long ones.
        if cfg!(miri) && case.len() > 2 * 12 {
            continue;
        }
        let bytes: Vec<u8> = (0..case.len() / 2)
            .map(|it| u8::from_str_radix(&case[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let found = parcels_cases(&bytes, &mut seen);
        assert_eq!(found.to_string(), answer, "{case}");
    }
    assert_eq!(seen, [true; 5], "the cases don't reach each operation");
}
