//! Finds the function that a failure is about, and makes it as small as it goes with the same failure.

use crate::backend::Inputs;
use crate::check::{Failure, Wrong};
use crate::tree::{Case, size, smaller};

/// How many smaller functions to try at most.
const TRIES: usize = 600;
/// How many to try at the same time.
const THREADS: usize = 6;

/// Checks some functions together on some inputs, for only this failure if there is one.
pub type Probe<'p> = &'p (dyn Fn(&[&Case], &Inputs, Option<&Wrong>) -> Result<(), Failure> + Sync);

pub struct Shrunk {
    pub case: Case,
    pub inputs: Inputs,
    pub failure: Failure,
}

/// `None` if no single function fails in the same way.
pub fn shrink(cases: &[Case], inputs: &Inputs, failure: &Failure, probe: Probe) -> Option<Shrunk> {
    let again = |cases: &[&Case], inputs: &Inputs| {
        let found = probe(cases, inputs, Some(&failure.wrong)).err()?;
        (found.wrong == failure.wrong).then_some(found)
    };
    let named = failure.case.and_then(|it| cases.get(it));
    let named = named.filter(|it| again(&[it], inputs).is_some());
    let mut case = match named {
        Some(it) => it.clone(),
        None => {
            // Such as what a compiler refused, which names none.
            let mut all: Vec<&Case> = cases.iter().collect();
            while all.len() > 1 {
                let (first, second) = all.split_at(all.len() / 2);
                let half = [first, second]
                    .into_iter()
                    .find(|it| again(it, inputs).is_some())?;
                all = half.to_vec();
            }
            all.first().copied()?.clone()
        }
    };
    let mut inputs = inputs.clone();
    let mut last = again(&[&case], &inputs)?;
    if inputs.len() > 1 {
        let first = last.input.into_iter().chain(0..inputs.len());
        for index in first {
            let one = inputs.only(index);
            if let Some(it) = again(&[&case], &one) {
                (inputs, last) = (one, it);
                break;
            }
        }
    }
    let mut tries = 0;
    'smaller: loop {
        let mut less = smaller(&case.body);
        less.retain(|it| size(it) < size(&case.body));
        for some in less.chunks(THREADS) {
            if tries >= TRIES {
                break 'smaller;
            }
            tries += some.len();
            let some: Vec<Case> = some
                .iter()
                .map(|it| Case {
                    body: it.clone(),
                    ..case.clone()
                })
                .collect();
            let found = std::thread::scope(|scope| {
                let (again, inputs) = (&again, &inputs);
                let all: Vec<_> = some
                    .iter()
                    .map(|it| scope.spawn(move || again(&[it], inputs)))
                    .collect();
                // All of them end first. The smallest wins, whichever was the fastest, so a seed always gives the same.
                let all: Vec<_> = all.into_iter().map(|it| it.join().ok().flatten()).collect();
                all.into_iter()
                    .enumerate()
                    .find_map(|(at, it)| Some((at, it?)))
            });
            if let Some((at, it)) = found {
                (case, last) = (some[at].clone(), it);
                continue 'smaller;
            }
        }
        break;
    }
    Some(Shrunk {
        case,
        inputs,
        failure: last,
    })
}
