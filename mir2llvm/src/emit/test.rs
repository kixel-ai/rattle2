//! So that the runtime's names here and there can't drift, and that the bytes of a static hold all of its addresses.

use super::*;

#[test]
fn the_runtime_has_what_is_declared() {
    for line in DECLARATIONS.lines() {
        let Some((_, rest)) = line.split_once("@mir2llvm_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        assert!(
            crate::RUNTIME.contains(&format!("mir2llvm_{name}(")),
            "{name}"
        );
    }
}

fn image(size: usize, pointers: &[u64]) -> Result<String> {
    let mut image = Image {
        bytes: vec![0; size],
        pointers: BTreeMap::new(),
    };
    for (index, &at) in pointers.iter().enumerate() {
        image.put_pointer(at, format!("@p{index}"))?;
    }
    Ok(image.text())
}

#[test]
fn a_pointer_has_its_own_bytes_in_a_static() {
    assert_eq!(
        image(28, &[16, 0]).expect("both fit"),
        "<{ ptr, [8 x i8], ptr, [4 x i8] }> <{ ptr @p1, [8 x i8] zeroinitializer, ptr @p0, [4 x i8] zeroinitializer }>"
    );
    image(16, &[0, 8]).expect("one after the other");
    for (size, at) in [
        (0, 0),
        (7, 0),
        (16, 9),
        (16, 16),
        (16, 40),
        (16, u64::MAX - 7),
        (16, u64::MAX),
    ] {
        assert_eq!(
            image(size, &[at]).expect_err("it doesn't fit"),
            format!("a pointer at byte {at} doesn't fit in its static of {size} bytes")
        );
    }
    for (first, second) in [(8, 8), (8, 1), (8, 15), (1, 8)] {
        assert_eq!(
            image(32, &[first, second]).expect_err("they overlap"),
            format!("a pointer at byte {second} of a static overlaps the one at byte {first}")
        );
    }
}

#[test]
fn bytes_past_the_end_of_a_static() {
    let mut image = Image {
        bytes: vec![0; 4],
        pointers: BTreeMap::new(),
    };
    image.put(2, &[1, 2]).expect("they fit");
    for at in [3, 4, u64::MAX] {
        image.put(at, &[1, 2]).expect_err("they don't fit");
    }
}
