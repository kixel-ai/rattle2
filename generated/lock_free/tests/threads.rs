//! Real threads, for ThreadSanitizer and Miri too: one writes audio while another reads it, and many ask for what a secret
//! determines at once.
#![cfg(not(target_family = "wasm"))]

use lock_free::{Secret, audio, pads};
use std::sync::Barrier;
use std::thread;

fn stream(blocks: usize, write: usize, read: usize) {
    let total: u32 = if cfg!(miri) { 2_000 } else { 400_000 };
    let (mut writer, mut reader) = audio(blocks).expect("not 0");
    thread::scope(|scope| {
        scope.spawn(move || {
            let mut next = 0;
            while next < total {
                let samples: Vec<u32> = (next..total).take(write).collect();
                let done = writer.push(&samples);
                next += done as u32;
                if done == 0 {
                    thread::yield_now();
                }
            }
        });
        scope.spawn(move || {
            let mut next = 0;
            let mut out = vec![0; read];
            while next < total {
                let done = reader.read(&mut out);
                for sample in &out[..done] {
                    assert_eq!(*sample, next);
                    next += 1;
                }
                if done == 0 {
                    thread::yield_now();
                }
            }
        });
    });
}

#[test]
fn every_sample_arrives_once_and_in_order() {
    stream(1, 100, 100);
    stream(2, 480, 128);
    stream(8, 960, 441);
}

/// The end that goes last frees the blocks, whichever that is.
#[test]
fn either_end_may_go_first() {
    for round in 0..if cfg!(miri) { 4 } else { 200 } {
        let (mut writer, mut reader) = audio(3).expect("not 0");
        thread::scope(|scope| {
            scope.spawn(move || {
                for _ in 0..round % 7 {
                    writer.push(&[7; 200]);
                }
            });
            scope.spawn(move || {
                let mut out = [0; 64];
                for _ in 0..round % 5 {
                    let done = reader.read(&mut out);
                    assert!(out[..done].iter().all(|it| *it == 7));
                }
            });
        });
    }
}

#[test]
fn all_threads_get_the_pads_of_the_key() {
    for round in 0..if cfg!(miri) { 4 } else { 200_u8 } {
        let secret = Secret::new(vec![round; 32]).expect("short enough");
        let start = Barrier::new(4);
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    start.wait();
                    for _ in 0..3 {
                        let both = pads(&secret);
                        assert_eq!(both.inner[..32], [round ^ 0x36; 32]);
                        assert_eq!(both.outer[32..], [0x5c; 32]);
                    }
                });
            }
        });
    }
}
