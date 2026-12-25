//! Finds the functions that do the same, for a translator to write them only once.
//!
//! The MIR has a copy of a generic function for each type, and many of those are one function once a value is what the target has for
//! it. Two are the same if they have the same text up to the names of functions that are the same. So these names are all that can
//! differ, and it starts with all of one text in one class, and splits a class while two in there call functions of two classes.

use std::collections::HashMap;
use std::hash::Hash;

/// The class of each function, from 0 on, and how many there are. A text lacks which functions it calls, whose numbers `calls`
/// has in order.
pub fn classes<T: Eq + Hash>(
    texts: impl IntoIterator<Item = T>,
    calls: &[Vec<usize>],
) -> (Vec<usize>, usize) {
    let mut known = HashMap::new();
    let mut classes: Vec<usize> = Vec::new();
    for it in texts {
        let next = known.len();
        classes.push(*known.entry(it).or_insert(next));
    }
    let mut count = known.len();
    drop(known);
    loop {
        let mut split = HashMap::new();
        let mut next = Vec::with_capacity(classes.len());
        for (own, calls) in classes.iter().zip(calls) {
            let calls: Vec<usize> = calls.iter().map(|&it| classes[it]).collect();
            let number = split.len();
            next.push(*split.entry((*own, calls)).or_insert(number));
        }
        let is_done = plant!(split.len() == count, "js-fold" => true);
        if is_done {
            return (classes, count);
        }
        count = split.len();
        classes = next;
    }
}
