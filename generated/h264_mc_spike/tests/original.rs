//! Compares the translation with what the real kodecs-h264 answered, which `just record h264_mc_spike` wrote.

mod script;

/// FNV-1a.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

#[test]
fn kodecs_agrees() {
    let lines = include_str!("../../../rattle/h264_mc_spike/kodecs.txt").lines();
    assert!(lines.clone().count() > 300);
    record::each_set(h264_mc_spike::allow_avx2, || {
        for (index, line) in lines.clone().enumerate() {
            // Miri would take minutes for all.
            if cfg!(miri) && index % 32 != 0 {
                continue;
            }
            let [_, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
                panic!("{line} has other than 3 parts")
            };
            let bytes: Vec<u8> = (0..hex.len() / 2)
                .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
                .collect();
            let answered = script::Case::new(&bytes).ours();
            assert_eq!(hash(&answered).to_string(), answer, "{line}");
        }
    });
}
