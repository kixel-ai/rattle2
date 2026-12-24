//! Calls what `snek js` writes as Rattle's interpreter called its MIR, and with random inputs as `mir2rs`'s Rust is called.

mod run;

use comb::{Comb, Fade, Filter, Tapset, Window, comb, fade, filter, filter_in_place, filter_into};
use mir2js::{Exports, Source};
use record::{Log, Show, call, shown};
use run::{Left, source};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

/// A function that takes bytes and gives one number.
type Cases = (&'static str, fn(&[u8]) -> u64);

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let it = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        let it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        it ^ (it >> 31)
    }

    fn below(&mut self, count: usize) -> usize {
        self.next() as usize % count
    }

    /// Bytes of which many are small, as most of the functions choose what they do by one.
    fn bytes(&mut self, most: usize) -> Vec<u8> {
        let count = self.below(most + 1);
        let bits = [2, 4, 8][self.below(3)];
        (0..count)
            .map(|_| match self.below(4) {
                0 => self.next() as u8,
                _ => (self.next() % (1 << bits)) as u8,
            })
            .collect()
    }
}

/// Has both kinds of a crate's TypeScript answer the lines in `CRATE/mir`, in each engine.
#[track_caller]
fn replays(own: &Source, crate_: &Path, cases: &[String]) -> Left {
    let folder = tempfile::tempdir().expect("a folder");
    let mut left = Left::default();
    for is_debug in [false, true] {
        let folder = folder.path().join(is_debug.to_string());
        let output = run::packages(Some(own), is_debug, &folder);
        let module = folder.join(&own.name);
        run::check_types(&module, "index.ts");
        run::refuse_casts(&output.packages[1].files);
        left = run::replays(&module, crate_, cases);
    }
    left
}

/// All that the interpreter did.
#[track_caller]
fn agrees_with_the_interpreter(name: &str) {
    let own = Source::read(&source(name)).expect("its proof");
    let left = replays(&own, &source(name), &run::cases(name, &own));
    let refused: Vec<String> = own
        .exports
        .refused
        .iter()
        .map(|it| run::called(it))
        .collect();
    for it in &left.skipped {
        assert!(refused.contains(it), "{name} has no `{it}`");
    }
    for it in &left.uncalled {
        // `packages.ts` has those for a `Vec` of the crate's own type.
        assert!(it.ends_with('>'), "nothing calls `{it}` of {name}");
    }
}

/// Random bytes, which these functions of `mir2rs`'s Rust answer.
#[track_caller]
fn agrees_with_rust(name: &str, functions: &[Cases], count: usize) {
    let mut random = Random(functions.len() as u64);
    let inputs: Vec<Vec<u8>> = (0..count).map(|_| random.bytes(80)).collect();
    let folder = tempfile::tempdir().expect("a folder");
    let mut files = Vec::new();
    let mut text = String::new();
    for it in &inputs {
        it.iter()
            .for_each(|byte| write!(text, "{byte:02x}").expect("text"));
        text.push('\n');
    }
    files.push(("mir/cases.txt".to_string(), text));
    let mut cases = Vec::new();
    for (function, answer) in functions {
        let answers = inputs
            .iter()
            .map(|it| format!("{}\n", answer(it)))
            .collect();
        files.push((format!("mir/{function}.txt"), answers));
        cases.push(format!("{function}={function}"));
    }
    run::write(folder.path(), &files);
    let own = Source::read(&source(name)).expect("its proof");
    let left = replays(&own, folder.path(), &cases);
    assert!(left.skipped.is_empty(), "{left:?}");
}

macro_rules! interpreted {
    ($($name:ident)*) => {
        mod interpreted {
            $(#[test] fn $name() { super::agrees_with_the_interpreter(stringify!($name)); })*
        }
    };
}
interpreted! { boundary comb kuic_base spike varint }

mod random {
    use super::*;

    macro_rules! named {
        ($($path:path),* $(,)?) => {
            [$((stringify!($path).rsplit("::").next().unwrap_or_default().trim(), $path as fn(&[u8]) -> u64)),*]
        };
    }

    #[test]
    fn varint() {
        let functions = named![varint::value, varint::rest, varint::size, varint::written];
        agrees_with_rust("varint", &functions, 2000);
    }

    #[test]
    fn boundary() {
        let functions = named![
            boundary::crossing_cases,
            boundary::digit_cases,
            boundary::mask_cases,
            boundary::parcels_cases,
            boundary::remaining_cases,
            boundary::reverse_cases,
        ];
        agrees_with_rust("boundary", &functions, 2000);
    }

    #[test]
    fn kuic_base() {
        let functions = named![kuic_base::codec_cases, kuic_base::varint_cases];
        agrees_with_rust("kuic_base", &functions, 2000);
    }

    #[test]
    fn spike() {
        fn sum_of(bytes: &[u8]) -> u64 {
            spike::sum_of(spike::Summable::try_from(bytes).expect("a short slice"))
        }
        agrees_with_rust("spike", &named![sum_of, spike::tally], 2000);
    }

    struct Here;

    shown! { hidden Comb<'a>, Fade<'a>, Filter, Window<'a> }

    impl Show<Here> for Tapset {
        fn show(&self, log: &mut Log<Here>) {
            u8::from(*self).show(log);
        }
    }

    impl Show<Here> for f32 {
        fn show(&self, log: &mut Log<Here>) {
            self.to_bits().show(log);
        }
    }

    /// Calls `comb` as `rattle/comb/src/calls.rt` does.
    fn comb_calls(random: &mut Random) -> String {
        let mut log: Log<Here> = Log::empty();
        for round in 0..150 {
            let gain = |random: &mut Random| random.below(2001) as f32 / 1000.0 - 1.0;
            let tapset = |random: &mut Random| {
                Tapset::try_from(random.below(3) as u8).expect("one of three")
            };
            let [old, new, slow] = ["old", "new", "fade"].map(|it| format!("{it} {round}"));
            log.gives(&old);
            let (period, by, taps) = (random.below(300), gain(random), tapset(random));
            let from = call!(log, filter(period, by, taps));
            log.gives(&new);
            let (period, by, taps) = (random.below(300), gain(random), tapset(random));
            let to = call!(log, filter(period, by, taps));

            let weights: Vec<f32> = (0..120).map(|it| (it + 1) as f32 / 121.0).collect();
            let window = match random.below(2) {
                0 => None,
                _ => Some(Window::try_from(&weights[..]).expect("120 weights")),
            };
            let from = log.object(&old, from);
            let to = log.object(&new, to);
            let window = match window {
                None => None,
                Some(it) => log.made(&&weights[..], Some(it)),
            };
            log.gives(&slow);
            let it = call!(log, fade(from, to, window));
            let (at, n) = (random.below(400), random.below(200));
            let name = format!("comb {round}");
            log.gives(&name);
            let Some(it) = call!(log, comb(log.object(&slow, it), at, n)) else {
                continue;
            };
            // Now and then one too few.
            let count = (at + n).saturating_sub(random.below(8) / 7);
            let mut buf: Vec<f32> = (0..count)
                .map(|_| match random.below(20) {
                    0 => f32::MIN_POSITIVE / 8.0,
                    1 => -0.0,
                    _ => gain(random),
                })
                .collect();
            let mut out = vec![0.0; n];
            let _ = call!(log, filter_into(&buf[..], log.object(&name, it), &mut out[..]); out);
            let _ = call!(log, filter_in_place(&mut buf[..], log.object(&name, it)); buf);
        }
        log.into_text()
    }

    #[test]
    fn combs() {
        let calls = comb_calls(&mut Random(5));
        assert!(calls.matches("filter_in_place").count() > 50);
        let folder = tempfile::tempdir().expect("a folder");
        run::write(folder.path(), &[("mir/calls.txt".into(), calls)]);
        let own = Source::read(&source("comb")).expect("its proof");
        assert_eq!(replays(&own, folder.path(), &[]), Left::default());
    }
}

/// A crate, a part of what `mir2js` says, and the exports that it says it of.
const REFUSED: &[(&str, &str, &[&str])] = &[
    (
        "boundary",
        "a call through a `dyn`",
        &[
            "boundary::count_if",
            "boundary::values::chosen",
            "boundary::values::piped",
            "boundary::values::sent",
        ],
    ),
    (
        "boundary",
        "the intrinsic `CompareExchange",
        &[
            "boundary::deposit",
            "boundary::levels",
            "boundary::deposit_cases",
            "boundary::owned::owned_cases",
            "boundary::owned::impl-Vault::deposit",
            "boundary::values::impl-Noisy::amount",
            "boundary::values::impl-Noisy::new",
        ],
    ),
    ("boundary", "a float from bits", &["boundary::operators"]),
    (
        "boundary",
        "no package has the functions of a `Vec<(u16, bool)>`",
        &["boundary::aliases::logged"],
    ),
    ("boundary", "a vector", &["boundary::vectors"]),
    (
        "boundary",
        "a `dyn`",
        &[
            "boundary::zoo",
            "boundary::count_cases",
            "boundary::values::values_cases",
        ],
    ),
    (
        "boundary",
        "an address as a number",
        &["boundary::owned::impl-Address::is_none"],
    ),
    (
        "kuic_base",
        "a pointer with another one's address",
        &[
            "kuic_base::plain::impl-Offsets::new",
            "kuic_base::plain::impl-Offsets::len",
            "kuic_base::plain::impl-Offsets::contains",
            "kuic_base::plain::impl-Offsets::insert",
            "kuic_base::plain::impl-Offsets::remove",
            "kuic_base::plain::impl-Offsets::min",
            "kuic_base::plain::impl-Offsets::pop_min",
            "kuic_base::plain::impl-Offsets::overlapping",
            "kuic_base::script::sets_cases",
        ],
    ),
];

/// Each export that a `[js]` refuses is refused, for the reason above.
#[test]
fn what_is_refused() {
    // None of them depends on what the library exports, which would be written once for each.
    let library = run::library();
    let library = Source {
        name: library.name.clone(),
        mir: library.mir.clone(),
        interface: library.interface.clone(),
        exports: Exports::default(),
    };
    for name in ["boundary", "comb", "kuic_base", "spike", "varint"] {
        let mut own = Source::read(&source(name)).expect("its proof");
        let refused: BTreeSet<String> = own.exports.refused.drain(..).collect();
        let mut reasons = BTreeMap::new();
        for (_, why, paths) in REFUSED.iter().filter(|it| it.0 == name) {
            reasons.extend(paths.iter().map(|path| (path.to_string(), *why)));
        }
        assert_eq!(
            refused.iter().collect::<Vec<_>>(),
            reasons.keys().collect::<Vec<_>>(),
            "{name}"
        );
        for (path, why) in reasons {
            own.exports = Exports {
                plain: vec![path.clone()],
                ..Exports::default()
            };
            let error = mir2js::generate(&library, Some(&own), false);
            let error = error.map(|_| ()).expect_err(&path);
            assert!(error.contains(why), "{path}: {error}");
        }
    }
}
