//! What `just record` builds the tests with, to see which code each input reaches: it runs a test on inputs of its own, and
//! writes how often each of LLVM's counters went up for each. No other build has this.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::slice;

/// The file with the inputs, each a number and hexadecimal on a line.
const INPUTS: &str = "RECORD_INPUTS";
/// The file to write to.
const COUNTS: &str = "RECORD_COUNTS";
/// Whether to leave LLVM's own profile of the first input, with which `choose.py` checks how it reads the counters.
const CHECKS: &str = "RECORD_CHECKS";

unsafe extern "C" {
    fn __llvm_profile_reset_counters();
    fn __llvm_profile_begin_counters() -> *const u64;
    fn __llvm_profile_end_counters() -> *const u64;
    fn __llvm_profile_write_file() -> i32;
    fn __llvm_profile_set_filename(name: *const std::ffi::c_char);
}

/// For each input its number, how many counters went up, and each of those with its count. Returns false if there are none to
/// run. What a program with two sets of registers runs twice comes twice.
pub fn measure(run: impl Fn(&[u8]) -> u64) -> bool {
    let Some(inputs) = std::env::var_os(INPUTS) else {
        return false;
    };
    let inputs = fs::read_to_string(inputs).expect("the inputs");
    let counts = std::env::var_os(COUNTS).expect("where to write");
    let is_checked = std::env::var_os(CHECKS).is_some();
    if is_checked && fs::exists(&counts).expect("a folder") {
        // The profile is only of the first run.
        return true;
    }
    let counts = File::options().append(true).create(true).open(counts);
    let mut counts = BufWriter::new(counts.expect("a file for the counts"));
    let mut own = Vec::new();
    for (index, line) in inputs.lines().enumerate() {
        let (number, hex) = line.split_once(' ').expect("a number and an input");
        let number: u32 = number.parse().expect("a number");
        let input = super::bytes(hex);
        // SAFETY: the counters are the program's own, and another thread that still runs only adds to them.
        unsafe { __llvm_profile_reset_counters() };
        let answer = run(&input);
        // SAFETY: the runtime of LLVM's profiles says where they start and end, and they are there as long as the program.
        let all = unsafe {
            let (start, end) = (
                __llvm_profile_begin_counters(),
                __llvm_profile_end_counters(),
            );
            slice::from_raw_parts(start, end.offset_from(start) as usize)
        };
        own.clear();
        own.extend_from_slice(all);
        if index == 0 && is_checked {
            // SAFETY: as before. The profile is of this input and of the few lines since, and nothing writes over it.
            unsafe {
                assert_eq!(__llvm_profile_write_file(), 0);
                __llvm_profile_set_filename(c"/dev/null".as_ptr());
            }
        }
        std::hint::black_box(answer);
        let up = own.iter().enumerate().filter(|it| *it.1 != 0);
        let mut write = |it: &[u8]| counts.write_all(it).expect("room for the counts");
        write(&number.to_le_bytes());
        write(&(up.clone().count() as u32).to_le_bytes());
        for (at, count) in up {
            write(&(at as u32).to_le_bytes());
            write(&count.to_le_bytes());
        }
    }
    counts.flush().expect("room for the counts");
    true
}
