//! Runs scripts through an original's own code and through the translation of its port, for the harnesses that have some.

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub type Run = fn(&[u8]) -> Vec<u8>;

/// A script's name, what the real crates answer to it, and what the translation of the port does.
pub type Script = (&'static str, Run, Run);

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

pub fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|it| u8::from_str_radix(&text[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

/// The hash that the `*_cases` functions of a port give.
pub fn mix(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, &it| {
        hash.wrapping_mul(31).wrapping_add(u64::from(it))
    })
}

/// Whether the two disagree, or either panics.
fn fails(real: Run, port: Run, script: &[u8]) -> bool {
    let run = |run: Run| std::panic::catch_unwind(|| run(script)).ok();
    let real = run(real);
    real.is_none() || real != run(port)
}

/// A shorter and plainer script that still fails.
fn shrink(real: Run, port: Run, mut script: Vec<u8>) -> Vec<u8> {
    let mut size = script.len();
    while size > 0 {
        let mut at = 0;
        while at < script.len() {
            let end = script.len().min(at + size);
            let mut cut = script.clone();
            cut.drain(at..end);
            let mut plain = script.clone();
            plain[at..end].fill(0);
            if fails(real, port, &cut) {
                script = cut;
            } else {
                if plain != script && fails(real, port, &plain) {
                    script = plain;
                }
                at = end;
            }
        }
        size /= 2;
    }
    script
}

/// Runs `count` scripts of each, up to `longest` bytes long.
pub fn fuzz(scripts: &[Script], count: u64, longest: usize) {
    let threads = 2;
    std::thread::scope(|scope| {
        for (index, (name, real, port)) in scripts.iter().copied().enumerate() {
            for part in 0..threads {
                scope.spawn(move || {
                    let mut random = Pcg64Mcg::seed_from_u64(index as u64 * 100 + part);
                    for _ in 0..count / threads {
                        let mut script = vec![0; random.random_range(0..longest)];
                        random.fill_bytes(&mut script);
                        if fails(real, port, &script) {
                            let script = shrink(real, port, script);
                            eprintln!("{name} fails on {} {script:?}", hex(&script));
                            // A panic of either is in what this prints.
                            let (real, port) = (real(&script), port(&script));
                            let at = real.iter().zip(&port).take_while(|it| it.0 == it.1).count();
                            panic!(
                                "{name} differs at byte {at} of {} and {}",
                                real.len(),
                                port.len()
                            );
                        }
                    }
                });
            }
        }
    });
    println!(
        "scripts: the same answers to {count} of each of {:?}",
        scripts.iter().map(|it| it.0).collect::<Vec<_>>()
    );
}

/// Compares one of these scripts once more, with the bytes that `fuzz` wrote, if that is what the words say.
pub fn again(words: &[String], all: &[&[Script]]) -> bool {
    let [again, name, script] = words else {
        return false;
    };
    let known = all.iter().copied().flatten().find(|it| it.0 == name);
    let (Some((_, real, port)), "again") = (known, again.as_str()) else {
        return false;
    };
    let script = unhex(script);
    assert_eq!(real(&script), port(&script));
    true
}

/// Prints scripts, and the hashes of what the real crates answer.
pub fn print(
    random: &mut Pcg64Mcg,
    scripts: &[Script],
    count: usize,
    longest: usize,
) {
    for (name, run, _) in scripts {
        for _ in 0..count {
            // Of a few, the one that gives the most, since most texts are refused.
            let script = (0..12)
                .map(|_| {
                    let mut script = vec![0; random.random_range(4..longest)];
                    random.fill_bytes(&mut script);
                    script
                })
                .max_by_key(|it| run(it).len())
                .expect("a few");
            println!("{name} {} {}", hex(&script), mix(1, &run(&script)));
        }
    }
}
