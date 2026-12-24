//! `costs MODE COUNT` does one small thing so many times, for `rattle/thread_costs/run.sh`: our doorbell, moq-crypto's
//! `Signal` as it is in `tls/watch.rs`, and a channel.

use doorbell::Doorbell;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Condvar, Mutex, PoisonError};
use std::thread;

#[derive(Default, PartialEq)]
enum State {
    #[default]
    Idle,
    Pending,
    Closed,
}

#[derive(Default)]
struct Signal {
    state: Mutex<State>,
    wake: Condvar,
}

/// What each of them does.
trait Bell: Sync {
    fn raise(&self);
    fn close(&self);
    fn next(&self) -> bool;
}

impl Bell for Signal {
    fn raise(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if *state == State::Idle {
            *state = State::Pending;
            self.wake.notify_one();
        }
    }

    fn close(&self) {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = State::Closed;
        self.wake.notify_one();
    }

    fn next(&self) -> bool {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            match *state {
                State::Idle => {
                    state = self
                        .wake
                        .wait(state)
                        .unwrap_or_else(PoisonError::into_inner)
                }
                State::Pending => {
                    *state = State::Idle;
                    return true;
                }
                State::Closed => return false,
            }
        }
    }
}

impl Bell for Doorbell {
    fn raise(&self) {
        self.raise();
    }

    fn close(&self) {
        self.close();
    }

    fn next(&self) -> bool {
        self.next()
    }
}

/// `None` closes it. A `Receiver` has one owner, so a lock that nobody else takes stands for that.
struct Channel(Sender<Option<()>>, Mutex<Receiver<Option<()>>>);

impl Channel {
    fn new() -> Channel {
        let (sender, receiver) = mpsc::channel();
        Channel(sender, Mutex::new(receiver))
    }
}

impl Bell for Channel {
    fn raise(&self) {
        let _ = self.0.send(Some(()));
    }

    fn close(&self) {
        let _ = self.0.send(None);
    }

    fn next(&self) -> bool {
        matches!(
            self.1.lock().unwrap_or_else(PoisonError::into_inner).recv(),
            Ok(Some(()))
        )
    }
}

/// Nobody sleeps, as the thread that hears it is busy when it is rung.
fn awake(bell: &impl Bell, count: u64) {
    for _ in 0..count {
        bell.raise();
        assert!(bell.next());
    }
}

/// Two threads take turns, and each sleeps until the other has rung.
fn asleep(there: &impl Bell, back: &impl Bell, count: u64) {
    thread::scope(|scope| {
        scope.spawn(|| {
            while there.next() {
                back.raise();
            }
        });
        for _ in 0..count {
            there.raise();
            assert!(back.next());
        }
        there.close();
    });
}

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let (Some(mode), Some(Ok(count))) = (words.next(), words.next().map(|it| it.parse())) else {
        return ExitCode::from(2);
    };
    match mode.as_str() {
        "nothing" => {}
        "awake-doorbell" => awake(&Doorbell::new(), count),
        "awake-signal" => awake(&Signal::default(), count),
        "awake-channel" => awake(&Channel::new(), count),
        "asleep-doorbell" => asleep(&Doorbell::new(), &Doorbell::new(), count),
        "asleep-signal" => asleep(&Signal::default(), &Signal::default(), count),
        "asleep-channel" => asleep(&Channel::new(), &Channel::new(), count),
        _ => return ExitCode::from(2),
    }
    ExitCode::SUCCESS
}
