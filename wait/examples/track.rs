//! How `moq-net` could tell the readers of a track of new groups, and those of a group of new frames.
//!
//! The state is plain data in a `Mutex`. The engine that Rattle proved only counts its changes, so one copy of it serves
//! every type.

use rattle_wait::{Channel, Closed, Reader};
use std::collections::BTreeMap;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker, ready};
use std::thread::{self, Thread};

/// What the readers of a group share.
#[derive(Default)]
struct Frames {
    frames: Vec<Vec<u8>>,
    is_finished: bool,
}

/// What the readers of a track share. A group has a channel of its own, so a frame wakes only that group's readers.
#[derive(Default)]
struct Groups {
    groups: BTreeMap<u64, Arc<Channel<Frames>>>,
}

struct Track {
    groups: Channel<Groups>,
}

impl Track {
    fn new() -> Track {
        Track {
            groups: Channel::new(Groups::default()),
        }
    }

    fn append(&self, sequence: u64) -> Result<Arc<Channel<Frames>>, Closed> {
        let group = Arc::new(Channel::new(Frames::default()));
        self.groups
            .write(|it| it.groups.insert(sequence, group.clone()))?;
        Ok(group)
    }

    fn subscribe(&self) -> TrackReader {
        TrackReader {
            groups: self.groups.reader(),
            next: 0,
        }
    }
}

struct TrackReader {
    groups: Reader<Groups>,
    next: u64,
}

impl TrackReader {
    /// The next group, or `None` once the track is closed and has no more.
    fn poll_group(&mut self, waker: &Waker) -> Poll<Option<GroupReader>> {
        let next = self.next;
        let found = ready!(self.groups.poll(waker, |it| {
            match it.groups.range(next..).next() {
                Some((sequence, group)) => Poll::Ready((*sequence, group.reader())),
                None => Poll::Pending,
            }
        }));
        let Ok((sequence, frames)) = found else {
            return Poll::Ready(None);
        };
        self.next = sequence + 1;
        Poll::Ready(Some(GroupReader { frames, next: 0 }))
    }
}

struct GroupReader {
    frames: Reader<Frames>,
    next: usize,
}

impl GroupReader {
    /// The next frame, or `None` after the last. It is an error if the group was dropped before it was finished.
    fn poll_frame(&mut self, waker: &Waker) -> Poll<Result<Option<Vec<u8>>, Closed>> {
        let next = self.next;
        let frame = ready!(self.frames.poll(waker, |it| match it.frames.get(next) {
            Some(frame) => Poll::Ready(Some(frame.clone())),
            None if it.is_finished => Poll::Ready(None),
            None => Poll::Pending,
        }))?;
        self.next += 1;
        Poll::Ready(Ok(frame))
    }
}

/// Runs a future on this thread. `moq-net` would leave that to its runtime.
fn block_on<T>(future: impl Future<Output = T>) -> T {
    struct Unpark(Thread);

    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut Context::from_waker(&waker)) {
            Poll::Ready(it) => return it,
            Poll::Pending => thread::park(),
        }
    }
}

async fn read_all(mut track: TrackReader) -> Result<Vec<Vec<u8>>, Closed> {
    let mut all = Vec::new();
    while let Some(mut group) = std::future::poll_fn(|cx| track.poll_group(cx.waker())).await {
        while let Some(frame) = std::future::poll_fn(|cx| group.poll_frame(cx.waker())).await? {
            all.push(frame);
        }
    }
    Ok(all)
}

fn main() {
    let track = Track::new();
    let readers: Vec<_> = (0..3)
        .map(|_| {
            let reader = track.subscribe();
            thread::spawn(move || block_on(read_all(reader)))
        })
        .collect();

    let mut sent = Vec::new();
    for sequence in 0..4 {
        let group = track.append(sequence).expect("it is open");
        for frame in 0..8 {
            let frame = format!("group {sequence}, frame {frame}").into_bytes();
            sent.push(frame.clone());
            group.write(|it| it.frames.push(frame)).expect("it is open");
        }
        group.write(|it| it.is_finished = true).expect("it is open");
    }
    track.groups.close();
    for reader in readers {
        let read = reader.join().expect("no panic");
        assert_eq!(read, Ok(sent.clone()));
    }
    println!("3 readers got {} frames each", sent.len());
}
