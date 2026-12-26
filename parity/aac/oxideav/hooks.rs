//! `patch.sh` adds this module to oxideav-aac: what its decoder calls in place of its own functions, on a thread that says so.

use std::cell::Cell;

use crate::ics_info::{WindowSequence, WindowShape};
use crate::sbr_qmf::Complex;

/// Each gets the state that the decoder keeps for its own, as that has it.
#[derive(Clone, Copy, Debug)]
pub struct Hooks {
    /// The lines, the shapes of the windows before and now, the overlap and the samples.
    pub synthesize: fn(&[f64], WindowSequence, [WindowShape; 2], &mut [f64], &mut [f64]),
    /// The samples of a slot, and the last 320 with the newest first.
    pub split: fn(&[f64], &mut [f64]) -> [Complex; 32],
    /// The bands of a slot, and the last ten slots of 128 numbers.
    pub join: fn(&[Complex], &mut [f64]) -> [f64; 64],
    /// The bits, the book and the lines of a section. Gives how many bits it used.
    pub spectral: fn(&[u8], u8, &mut [i32]) -> Option<u32>,
}

thread_local! {
    static HOOKS: Cell<Option<Hooks>> = const { Cell::new(None) };
}

/// What this thread's decoders call from now on, or with `None` their own functions.
pub fn set(hooks: Option<Hooks>) {
    HOOKS.set(hooks);
}

pub(crate) fn get() -> Option<Hooks> {
    HOOKS.get()
}

/// Its forward transform, of samples that a window went over, which is private.
pub fn forward(samples: &[f64]) -> Vec<f64> {
    crate::filterbank::forward_mdct(samples, samples.len())
}
