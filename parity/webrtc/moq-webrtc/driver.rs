//! What `cases.rt` calls of the ICE driver.

use super::*;
use crate::server::mux::open::{Place, addr, place};

pub(crate) fn pick_local(locals: &[Place], src: Place) -> Place {
    let locals: Vec<_> = locals.iter().copied().map(addr).collect();
    place(super::pick_local(&locals, addr(src)))
}

pub(crate) struct Driver(super::Driver<u64>);

fn at(nanos: u64) -> Instant {
    Instant::ZERO.saturating_add(Duration::from_nanos(nanos))
}

/// str0m makes no transaction ID from bytes, but parses a Binding indication without attributes.
fn id(id: u8) -> TransId {
    let mut indication = [0; 20];
    indication[..8].copy_from_slice(&[0x00, 0x11, 0, 0, 0x21, 0x12, 0xa4, 0x42]);
    indication[19] = id;
    StunMessage::parse(&indication)
        .expect("an indication")
        .trans_id()
}

fn bytes(message: StunMessage<'_>) -> Vec<u8> {
    let mut buf = vec![0; 256];
    let len = message
        .to_bytes(Some(b"p"), &mut buf, |_, _| [0; 20])
        .expect("a message fits");
    buf.truncate(len);
    buf
}

fn result(accepted: bool) -> std::io::Result<()> {
    if accepted {
        Ok(())
    } else {
        Err(std::io::ErrorKind::Other.into())
    }
}

impl Driver {
    pub(crate) fn new(now: u64, shared: bool) -> Self {
        Self(super::Driver::new(at(now), shared))
    }

    // As `Agent::drain` does with what str0m gives.
    pub(crate) fn push(&mut self, event: u64) {
        self.0.events.push_back(event);
    }

    pub(crate) fn set_timeout(&mut self, timeout: u64) {
        self.0.timeout = at(timeout);
    }

    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    pub(crate) fn next(&mut self, now: u64, alive: bool, connected: bool) -> (u8, u64) {
        match self.0.next(at(now), alive, connected) {
            Action::Event(event) => (1, event),
            Action::Send((_, dst, _)) => (2, dst.port().into()),
            Action::Close => (3, 0),
            Action::Timeout => (4, 0),
            Action::Wait(at) => (5, at.duration_since(Instant::ZERO).as_nanos() as u64),
            Action::Expired => (6, 0),
            Action::Failed(Error::Closed) => (7, 1),
            Action::Failed(Error::Timeout) => (7, 2),
            Action::Failed(Error::Rtc(it)) if it == "ICE disconnected" => (7, 3),
            Action::Failed(Error::Rtc(it)) => (7, it.parse::<u64>().expect("our number") + 4),
            Action::Failed(Error::Socket(_)) => unreachable!(),
        }
    }

    pub(crate) fn transmit(&mut self, check: Option<u8>, dst: Place, sending: u8) {
        let data = match check {
            Some(it) => bytes(StunMessage::binding_request(
                "local:peer",
                id(it),
                true,
                0,
                1,
                false,
            )),
            None => vec![1, 2, 3],
        };
        let sending = match sending {
            2 => Poll::Pending,
            it => Poll::Ready(result(it == 0)),
        };
        self.0.transmit(&data, addr(dst), None, sending);
    }

    pub(crate) fn complete(&mut self, accepted: bool) {
        if !self.0.outbox.is_empty() {
            self.0.complete_send(result(accepted));
        }
    }

    pub(crate) fn receive(&mut self, it: u8, src: Place, success: bool) -> u8 {
        let data = bytes(if success {
            StunMessage::binding_reply(id(it), addr(src))
        } else {
            StunMessage::binding_role_conflict_reply(id(it))
        });
        let answer = stun(&data).expect("an answer");
        match self.0.receive(&answer, addr(src)) {
            Answer::Unmatched => 0,
            Answer::Matched => 1,
            Answer::Learn => 2,
        }
    }

    pub(crate) fn ice(&mut self, state: u8) -> Vec<Place> {
        let state = match state {
            0 => IceConnectionState::Connected,
            1 => IceConnectionState::Completed,
            2 => IceConnectionState::Disconnected,
            3 => IceConnectionState::New,
            _ => IceConnectionState::Checking,
        };
        self.0.ice(state).into_iter().map(place).collect()
    }

    pub(crate) fn expire(&mut self) {
        self.0.expire();
    }

    pub(crate) fn fail(&mut self, why: u64) {
        self.0.fail(Error::Rtc(why.to_string()));
    }

    pub(crate) fn sizes(&self) -> (u64, u64) {
        (self.0.outbox.len() as u64, self.0.recent.len() as u64)
    }
}
