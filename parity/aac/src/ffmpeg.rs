#![cfg_attr(not(unix), expect(unused, reason = "nothing gets here"))]
//! The MDCT of FFmpeg's libavutil, by its public interface (`libavutil/tx.h`), from the library that `LIBAVUTIL` names.

use std::ffi::{CString, c_char, c_int, c_void};

type Transform = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, isize);
type Init = unsafe extern "C" fn(
    *mut *mut c_void,
    *mut Option<Transform>,
    c_int,
    c_int,
    c_int,
    *const c_void,
    u64,
) -> c_int;

/// `AV_TX_FLOAT_MDCT`.
const FLOAT_MDCT: c_int = 1;

#[cfg(unix)]
unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// Numbers with the alignment that it asks for.
#[repr(align(64))]
pub struct Aligned<const N: usize>(pub [f32; N]);

/// The inverse transform of that many lines, which gives as many numbers: the middle half of the output.
pub struct Mdct {
    context: *mut c_void,
    transform: Transform,
}

impl Mdct {
    /// `None`, as WebAssembly has no libraries.
    #[cfg(not(unix))]
    pub fn new(_: usize, _: f32) -> Option<Mdct> {
        None
    }

    /// `None` without the variable.
    #[cfg(unix)]
    pub fn new(lines: usize, scale: f32) -> Option<Mdct> {
        let path = std::env::var("LIBAVUTIL").ok()?;
        let path = CString::new(path).expect("a path");
        // SAFETY: both strings end with a zero. The library stays loaded.
        let init = unsafe {
            let library = dlopen(path.as_ptr(), 2);
            assert!(!library.is_null(), "{path:?} is no library");
            dlsym(library, c"av_tx_init".as_ptr())
        };
        assert!(!init.is_null(), "{path:?} has no av_tx_init");
        let (mut context, mut transform) = (std::ptr::null_mut(), None);
        // SAFETY: that is the type that `tx.h` declares for it. The scale is a `float` for this kind of transform.
        let failed = unsafe {
            let init: Init = std::mem::transmute(init);
            init(
                &mut context,
                &mut transform,
                FLOAT_MDCT,
                1,
                lines as c_int,
                (&raw const scale).cast(),
                0,
            )
        };
        assert_eq!(failed, 0, "av_tx_init");
        Some(Mdct {
            context,
            transform: transform.expect("a transform"),
        })
    }

    pub fn inverse<const N: usize>(&mut self, lines: &mut Aligned<N>, out: &mut Aligned<N>) {
        // SAFETY: each has as many numbers as the transform was made for, which callers see to, and is aligned to 64 bytes.
        unsafe {
            (self.transform)(
                self.context,
                out.0.as_mut_ptr().cast(),
                lines.0.as_mut_ptr().cast(),
                4,
            )
        }
    }
}
