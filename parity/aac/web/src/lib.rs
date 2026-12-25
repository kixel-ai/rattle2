//! The exports of both crates as a page calls them, for `web.py` to weigh and to time. All numbers are in one static, which has room
//! for the inputs and outputs of one call.

use core::cell::UnsafeCell;

/// What JavaScript reads and writes, as the names of `web.mjs` have it.
#[repr(C)]
pub struct Memory {
    a: UnsafeCell<[f32; 2048]>,
    b: UnsafeCell<[f32; 2048]>,
    c: UnsafeCell<[f32; 2048]>,
    past: UnsafeCell<[f32; 1152]>,
    bytes: UnsafeCell<[u8; 4096]>,
    lines: UnsafeCell<[i16; 1024]>,
}

// SAFETY: the module has one thread.
unsafe impl Sync for Memory {}

static MEMORY: Memory = Memory {
    a: UnsafeCell::new([0.0; 2048]),
    b: UnsafeCell::new([0.0; 2048]),
    c: UnsafeCell::new([0.0; 2048]),
    past: UnsafeCell::new([0.0; 1152]),
    bytes: UnsafeCell::new([0; 4096]),
    lines: UnsafeCell::new([0; 1024]),
};

/// Where all of it is.
#[unsafe(no_mangle)]
pub extern "C" fn memory_at() -> *const Memory {
    &MEMORY
}

/// Each field, for the length of one call.
macro_rules! field {
    ($name:ident) => {
        // SAFETY: the module has one thread, no export calls another, and each takes a field once.
        unsafe { &mut *MEMORY.$name.get() }
    };
}

#[cfg(feature = "dsp")]
mod dsp {
    use super::MEMORY;
    use aac_dsp_spike::{QmfScratch, Scratch, Sequence, Shape};

    fn sequence(it: u32) -> Sequence {
        [
            Sequence::OnlyLong,
            Sequence::LongStart,
            Sequence::EightShort,
            Sequence::LongStop,
        ][it as usize & 3]
    }

    fn shape(it: u32) -> Shape {
        if it == 0 { Shape::Sine } else { Shape::Kaiser }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn synthesize(window: u32, before: u32, now: u32) -> bool {
        let (lines, samples, overlap) = (field!(a), field!(b), field!(past));
        let mut scratch = Scratch::new();
        let (before, now) = (shape(before), shape(now));
        let (overlap, samples) = (&mut overlap[..1024], &mut samples[..1024]);
        aac_dsp_spike::synthesize(
            &lines[..1024],
            sequence(window),
            before,
            now,
            overlap,
            samples,
            &mut scratch,
        )
        .is_ok()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn analyze(window: u32, before: u32, now: u32) -> bool {
        let (samples, lines) = (field!(a), field!(b));
        let (first, second) = samples.split_at(1024);
        let (before, now) = (shape(before), shape(now));
        aac_dsp_spike::analyze(
            first,
            second,
            sequence(window),
            before,
            now,
            &mut lines[..1024],
            &mut Scratch::new(),
        )
        .is_ok()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn split() -> bool {
        let (samples, bands, past) = (field!(a), field!(b), field!(past));
        let (re, im) = bands.split_at_mut(1024);
        aac_dsp_spike::split(
            &samples[..1024],
            &mut past[..288],
            re,
            im,
            &mut QmfScratch::new(),
        )
        .is_ok()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn join() -> bool {
        let (re, im, samples, past) = (field!(a), field!(b), field!(c), field!(past));
        aac_dsp_spike::join(re, im, past, samples, &mut QmfScratch::new()).is_ok()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn interleave() -> bool {
        let (from, to) = (field!(a), field!(b));
        let (left, right) = from.split_at(1024);
        aac_dsp_spike::interleave(left, right, to).is_ok()
    }
}

#[cfg(feature = "bits")]
mod bits {
    use super::MEMORY;

    /// The bit after the lines, or -1.
    #[unsafe(no_mangle)]
    pub extern "C" fn spectral(size: usize, position: u32, book: u8, lines: usize) -> i32 {
        let bytes = field!(bytes);
        let (Some(data), Some(lines)) = (bytes.get(..size), field!(lines).get_mut(..lines)) else {
            return -1;
        };
        aac_bits_spike::spectral(data, position, book, lines).map_or(-1, |it| it as i32)
    }

    /// The rate and the channels of a config, or -1.
    #[unsafe(no_mangle)]
    pub extern "C" fn parse_config(size: usize) -> i32 {
        let config = field!(bytes)
            .get(..size)
            .and_then(|it| aac_bits_spike::parse_config(it).ok());
        config.map_or(-1, |it| (it.rate * 16 + u32::from(it.channels)) as i32)
    }

    /// How long a frame and its header are, or -1.
    #[unsafe(no_mangle)]
    pub extern "C" fn parse_adts(size: usize) -> i32 {
        let header = field!(bytes)
            .get(..size)
            .and_then(|it| aac_bits_spike::parse_adts(it).ok());
        header.map_or(-1, |it| {
            i32::from(it.frame_bytes) * 256 + i32::from(it.header_bytes)
        })
    }
}
