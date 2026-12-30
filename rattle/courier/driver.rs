//! Implements imports.axioms. No reference crosses a thread boundary.
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::{Builder, JoinHandle};

pub struct Worker {
    send: SyncSender<Vec<u8>>,
    receive: Receiver<Vec<u8>>,
    thread: JoinHandle<()>,
}

#[unsafe(no_mangle)]
pub extern "C" fn courier_driver_open() -> Option<Box<Worker>> {
    let (send, requests) = sync_channel(0);
    let (replies, receive) = sync_channel(0);
    let thread = Builder::new()
        .spawn(move || {
            while let Ok(request) = requests.recv() {
                if replies.send(request).is_err() {
                    break;
                }
            }
        })
        .ok()?;
    Some(Box::new(Worker {
        send,
        receive,
        thread,
    }))
}

/// # Safety
/// The two slices must be valid, disjoint, of equal length and held for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn courier_driver_exchange(
    worker: &mut Worker,
    bytes: *const u8,
    len: usize,
    reply: *mut u8,
    room: usize,
) {
    // Rattle lends two non-overlapping slices and the worker exclusively.
    let request = unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec();
    worker.send.send(request).unwrap();
    let response = worker.receive.recv().unwrap();
    unsafe { std::slice::from_raw_parts_mut(reply, room) }.copy_from_slice(&response);
}

#[unsafe(no_mangle)]
pub extern "C" fn courier_driver_close(worker: Box<Worker>) {
    let Worker { send, thread, .. } = *worker;
    drop(send);
    thread.join().unwrap();
}
