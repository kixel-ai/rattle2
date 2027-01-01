//! Replays the cases in a program's `mir/cases.txt`: a line for each, with a function, its input as hexadecimal and what it
//! answers. An answer with `oracle` after it is the original's, which Rattle's interpreter gave too. The others are only the
//! interpreter's. Miri runs only those with `miri` at the end, as it hasn't the time for all.

#[cfg(any(test, mir2rs_choosing))]
#[path = "counters.rs"]
pub(crate) mod counters;

#[cfg(mir2rs_choosing)]
#[path = "choosing.rs"]
mod choosing;

/// Tests functions of `$of`, each on its own cases in the file, in a test with the function's name. The names at the end are of
/// cases that other tests replay.
///
/// `just record` finds a function's test by its name too, to see which code each input reaches.
#[macro_export]
macro_rules! agree {
    ($cases:expr, $of:ident: $($name:ident)+ $(; $($other:ident)+)?) => {
        $(
            #[test]
            fn $name() {
                $crate::replay($cases, stringify!($name), $of::$name);
            }
        )+

        #[test]
        #[cfg_attr(miri, ignore = "it runs nothing of the crate")]
        fn no_other_function_has_cases() {
            $crate::has_only($cases, &[$(stringify!($name),)+ $($(stringify!($other)),+)?]);
        }
    };
}

/// One case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case<'a> {
    /// In a block of its own, so that a sanitizer sees a read past the end.
    pub input: Box<[u8]>,
    /// In the decimal digits that the interpreter prints.
    pub answer: &'a str,
    /// All of the line, for a message.
    pub line: &'a str,
}

/// Those of one function, of which there has to be one. Miri gets only those that `just record` picked for it.
#[track_caller]
pub fn cases<'a>(cases: &'a str, function: &str) -> impl Iterator<Item = Case<'a>> {
    let is_run = |it: &Case| !cfg!(miri) || it.line.ends_with(" miri");
    let mut own = every(cases, function).filter(is_run).peekable();
    assert!(own.peek().is_some(), "{function} has no case");
    own
}

/// Those of one function, all of them in Miri too, for a test that looks for a certain one.
pub fn every<'a>(cases: &'a str, function: &str) -> impl Iterator<Item = Case<'a>> {
    cases.lines().filter_map(move |line| {
        let rest = line.strip_prefix(function)?.strip_prefix(' ')?;
        let mut parts = rest.split(' ');
        let (input, answer) = (parts.next()?, parts.next());
        let answer = answer.filter(|it| *it != "miri");
        let answer = answer.unwrap_or_else(|| panic!("`just mir` has yet to answer `{line}`"));
        Some(Case {
            input: bytes(input),
            answer,
            line,
        })
    })
}

/// Runs this on each of the function's cases, and compares what it gives.
#[track_caller]
pub fn replay(cases: &str, function: &str, run: impl Fn(&[u8]) -> u64) {
    #[cfg(mir2rs_choosing)]
    if choosing::measure(&run) {
        return;
    }
    for it in self::cases(cases, function) {
        assert_eq!(run(&it.input).to_string(), it.answer, "{}", it.line);
    }
}

/// Fails if a function without a name here has cases, which no test would replay.
#[track_caller]
pub fn has_only(cases: &str, functions: &[&str]) {
    let names = cases.lines().filter_map(|it| it.split(' ').next());
    let other = names.into_iter().find(|it| !functions.contains(it));
    assert_eq!(other, None, "no test replays its cases");
}

fn bytes(hex: &str) -> Box<[u8]> {
    let digit = |it: u8| char::from(it).to_digit(16).expect("hexadecimal") as u8;
    let (pairs, []) = hex.as_bytes().as_chunks() else {
        panic!("half a byte");
    };
    let pairs = pairs.iter();
    pairs
        .map(|&[high, low]| digit(high) * 16 + digit(low))
        .collect()
}
