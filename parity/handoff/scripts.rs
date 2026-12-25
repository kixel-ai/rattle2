//! Runs random scripts on moq-relay and on our translation. `patch.sh` adds this to moq-relay, with `drains.rs`, `phases.rs`,
//! `sockets.rs`, `links.rs` and `dials.rs`, which do a script's steps with the real relay and tell what it did, as
//! `rattle/moq_relay` describes them.

/// SplitMix64.
pub(crate) struct Random(u64);

impl Random {
    pub(crate) fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        (it ^ (it >> 31)) % end
    }

    pub(crate) fn pick(&mut self, all: &[u8]) -> u8 {
        all[self.below(all.len() as u64) as usize]
    }
}

/// `moq_relay`'s hash of an answer.
fn hash(text: &str) -> u64 {
    text.bytes().fold(1, |hash: u64, it| {
        hash.wrapping_mul(31).wrapping_add(it.into())
    })
}

/// Compares the relay's answers with the translation's, on as many scripts as `HANDOFF_COUNT` says. With a folder `HANDOFF_RECORD`,
/// it writes the relay's answers there instead.
pub(crate) fn check(
    target: &str,
    make: impl Fn(&mut Random) -> Vec<u8>,
    real: impl Fn(&[u8]) -> String,
    ours: fn(&[u8]) -> translated::Answer,
) {
    use std::fmt::Write as _;
    let count = std::env::var("HANDOFF_COUNT").map_or(1000, |it| it.parse().expect("a count"));
    let record = std::env::var_os("HANDOFF_RECORD");
    let mut random = Random(target.bytes().map(u64::from).sum());
    let mut lines = String::new();
    // What the relay did, to see that the scripts lead somewhere.
    let mut words = std::collections::BTreeMap::<String, u64>::new();
    for _ in 0..count {
        let script = make(&mut random);
        let answer = real(&script);
        for word in answer
            .split_whitespace()
            .filter(|it| it.parse::<u64>().is_err())
        {
            *words.entry(word.to_string()).or_default() += 1;
        }
        if record.is_none() {
            let ours = ours(&script);
            let ours = std::str::from_utf8(ours.bytes()).expect("text");
            assert!(
                answer == ours,
                "{target} {script:?}\nmoq:\n{answer}\nours:\n{ours}"
            );
        }
        write!(lines, "{target}_cases ").expect("a string");
        script
            .iter()
            .for_each(|it| write!(lines, "{it:02x}").expect("a string"));
        writeln!(lines, " {}", hash(&answer)).expect("a string");
    }
    println!("{target}: {count} scripts, {words:?}");
    if let Some(folder) = record {
        std::fs::write(std::path::Path::new(&folder).join(target), lines).expect("a file");
    }
}

/// Runs on a thread with room for the relay's futures.
pub(crate) fn with_stack<T: Send>(run: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .stack_size(32 << 20)
            .spawn_scoped(scope, run);
        match thread.expect("a thread").join() {
            Ok(it) => it,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
