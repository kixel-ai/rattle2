use super::*;

/// Every set that some flags give is closed both ways, and LLVM gets the same set back from the text, by its own rule: it goes through
/// the list, where `+` brings what a feature needs and `-` takes away what needs it.
fn every_set<F: Feature>(known: Features<F>) {
    for &first in F::ALL {
        for &second in F::ALL {
            for [a, b] in [["+", "+"], ["+", "-"], ["-", "+"], ["-", "-"]] {
                let list = format!("{a}{},{b}{}", first.name(), second.name());
                let own = known.parse(&list).unwrap();
                for it in own.iter() {
                    assert!(it.needs().iter().all(|it| own.has(*it)), "{list}: {own:?}");
                }
                assert_eq!(own.has(second), b == "+", "{list}: {own:?}");
                assert_eq!(known.parse(&own.text(known)).unwrap(), own, "{list}");
            }
        }
    }
    assert_eq!(known.text(known), "");
}

#[test]
fn each_set_is_whole_and_its_text_says_it() {
    for cpu in X64Cpu::ALL {
        every_set(cpu.features());
    }
    for cpu in Arm64Cpu::ALL {
        every_set(cpu.features());
    }
    every_set(Features::<Wasm32Feature>::default());
}

#[test]
fn a_feature_comes_after_what_it_needs() {
    fn check<F: Feature>() {
        for (at, it) in F::ALL.iter().enumerate() {
            assert!(it.needs().iter().all(|own| F::ALL[..at].contains(own)));
        }
        assert!(F::ALL.len() <= 32);
    }
    check::<X64Feature>();
    check::<Arm64Feature>();
    check::<Wasm32Feature>();
}

#[test]
fn what_nobody_listed_is_refused() {
    for name in ["prescott", "Haswell", "apple-m1", "native", "a\"b", " "] {
        let error = X64Cpu::named(name).unwrap_err();
        assert!(error.contains("no x86-64 processor"), "{error}");
    }
    assert!(Arm64Cpu::named("x86-64-v3").is_err());
    let none = Features::<X64Feature>::default();
    for list in ["ssse3", "+ssse3,", "+", "+a\"b", "+sha2", "-sse2", "+Avx"] {
        assert!(none.parse(list).is_err(), "{list}");
    }
    // Every ARM64 target has it, and we use it without a question.
    assert!(Features::<Arm64Feature>::default().parse("-neon").is_err());
    assert!(
        Features::<Wasm32Feature>::default()
            .parse("+atomics")
            .is_err()
    );
}
