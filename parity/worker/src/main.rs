//! What `just worker-bench` can't show: how long each reader waits for a message, and what all of it takes on the heap.
//!
//! parity-worker latency MESSAGES_PER_SECOND SECONDS READERS
//! parity-worker heap READERS

use parity_worker::{DESIGNS, MESSAGE, run, sides};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

struct Counting;

static LIVE: AtomicI64 = AtomicI64::new(0);

// SAFETY: It hands each call on to `System` unchanged, and only counts the bytes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size() as i64, Ordering::Relaxed);
        // SAFETY: The caller keeps `alloc`'s contract, which is the same.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size() as i64, Ordering::Relaxed);
        // SAFETY: The caller keeps `dealloc`'s contract, which is the same.
        unsafe { System.dealloc(block, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const WORKERS: [usize; 3] = [1, 4, 16];

/// Publishes at a steady rate, whatever the readers do, and prints how old each message was when a reader had it. A message
/// that was published late counts from when it was due.
fn latency(rate: u64, seconds: u64, readers: usize) {
    println!("design,workers,p50_us,p99_us,p999_us,max_us,samples");
    let groups = rate * seconds;
    for design in DESIGNS {
        for workers in WORKERS {
            let base = Instant::now() + Duration::from_millis(50);
            let due = |group: u64| Duration::from_nanos(group * 1_000_000_000 / rate);
            let (_, all) = run(
                sides(design, workers, readers, groups as usize),
                readers,
                groups,
                |group, message| {
                    let early = (base + due(group)).saturating_duration_since(Instant::now());
                    if !early.is_zero() {
                        return Err(early);
                    }
                    message[..8].copy_from_slice(&(due(group).as_nanos() as u64).to_le_bytes());
                    Ok(())
                },
                || Vec::<u32>::with_capacity(readers / workers * groups as usize),
                |ages, bytes| {
                    let due = u64::from_le_bytes(bytes[..8].try_into().expect("8 bytes"));
                    ages.push((base.elapsed().as_nanos() as u64 - due) as u32);
                },
                |ages| ages,
            );
            let mut all = all.concat();
            all.sort_unstable();
            let at = |part: f64| f64::from(all[((all.len() - 1) as f64 * part) as usize]) / 1000.0;
            let (p50, p99, p999, max) = (at(0.5), at(0.99), at(0.999), at(1.0));
            println!(
                "{design},{workers},{p50:.0},{p99:.0},{p999:.0},{max:.0},{}",
                all.len()
            );
        }
    }
}

/// Bytes on the heap once 200 messages went through, which is more than any design keeps.
fn heap(readers: usize) {
    println!("design,workers,bytes,bytes_per_reader");
    for design in &DESIGNS[..2] {
        for workers in WORKERS {
            let before = LIVE.load(Ordering::Relaxed);
            let mut all = sides(*design, workers, readers, 0);
            for _ in 0..200 {
                all[0].publish(&[7; MESSAGE]);
                for it in &mut all {
                    it.serve(&mut |_| ());
                }
            }
            let bytes = LIVE.load(Ordering::Relaxed) - before;
            println!("{design},{workers},{bytes},{}", bytes / readers as i64);
        }
    }
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let number = |at: usize| {
        words
            .get(at)
            .and_then(|it| it.parse::<u64>().ok())
            .expect("a number")
    };
    match words.first().map(String::as_str) {
        Some("latency") => latency(number(1), number(2), number(3) as usize),
        Some("heap") => heap(number(1) as usize),
        _ => panic!("latency MESSAGES_PER_SECOND SECONDS READERS, or heap READERS"),
    }
}
