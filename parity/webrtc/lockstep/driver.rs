//! The port's ICE driver beside the real one, for moq-webrtc's own tests: both have to answer the same.

use moq_webrtc_port as port;

use super::*;
use crate::server::mux::open::{inner, outer};

pub(super) struct Both {
    real: Driver<Event>,
    twin: port::Driver,
    /// The number of the next event.
    next: u64,
    /// The numbers of the events that the real one has.
    events: VecDeque<u64>,
}

impl Deref for Both {
    type Target = Driver<Event>;

    fn deref(&self) -> &Self::Target {
        &self.real
    }
}

fn nanos(at: Instant) -> u64 {
    at.duration_since(Instant::ZERO).as_nanos() as u64
}

/// The port numbers what the caller says of an error, and this has no more to tell apart.
fn reason(err: &Error) -> port::Reason {
    match err {
        Error::Closed => port::Reason::Closed,
        Error::Timeout => port::Reason::TimedOut,
        Error::Rtc(it) if it == "ICE disconnected" => port::Reason::Lost,
        Error::Rtc(it) => port::Reason::Other(it.len() as u64),
        Error::Socket(_) => port::Reason::Other(0),
    }
}

fn number(ip: IpAddr) -> u128 {
    inner(SocketAddr::new(ip, 0)).ip
}

fn sending(accepted: bool) -> port::Sending {
    if accepted {
        port::Sending::Accepted
    } else {
        port::Sending::Refused
    }
}

fn id(bytes: &[u8]) -> u128 {
    bytes[8..20]
        .iter()
        .fold(0, |id, it| id << 8 | u128::from(*it))
}

impl Both {
    pub(super) fn new(now: Instant, shared: bool) -> Self {
        Self {
            real: Driver::new(now, shared),
            twin: port::Driver::new(nanos(now), shared),
            next: 0,
            events: VecDeque::new(),
        }
    }

    /// What two tests set by hand, when the connection has sent nothing yet.
    #[cfg(test)]
    pub(super) fn start(&mut self, started: Instant) {
        assert!(self.real.recent.is_empty() && self.real.outbox.is_empty());
        self.real.phase = Phase::Establishing {
            started,
            closing: false,
            answered: None,
        };
        self.twin = port::Driver::new(nanos(started), false);
        self.twin.set_timeout(nanos(self.real.timeout));
        for event in &self.events {
            self.twin.push(*event);
        }
    }

    fn same(&self) {
        let real = (self.real.outbox.len(), self.real.recent.len());
        assert_eq!(self.twin.sizes(), real);
        let connected = matches!(self.real.phase, Phase::Connected { .. });
        assert_eq!(self.twin.is_connected(), connected);
        let failed = match &self.real.phase {
            Phase::Failed(err) => Some(reason(err)),
            _ => None,
        };
        assert!(
            self.twin.failed() == failed,
            "{failed:?}",
            failed = self.real.phase_name()
        );
    }

    pub(super) fn queued(&mut self) -> Option<Event> {
        let event = self.real.events.pop_front();
        assert_eq!(self.twin.queued(), self.events.pop_front());
        event
    }

    pub(super) fn push(&mut self, event: Event) {
        self.real.events.push_back(event);
        self.events.push_back(self.next);
        self.twin.push(self.next);
        self.next += 1;
    }

    pub(super) fn set_timeout(&mut self, timeout: Instant) {
        self.real.timeout = timeout;
        self.twin.set_timeout(nanos(timeout));
    }

    pub(super) fn close(&mut self) {
        self.real.close();
        self.twin.close();
    }

    pub(super) fn next(&mut self, now: Instant, alive: bool, connected: bool) -> Action<'_, Event> {
        let twin = self.twin.next(nanos(now), alive, connected);
        let real = self.real.next(now, alive, connected);
        let is_same = match &real {
            Action::Event(_) => {
                twin == port::Action::Event(self.events.pop_front().expect("an event"))
            }
            Action::Send((data, dst, ip)) => {
                let (bytes, to, from) = self.twin.front().expect("a datagram");
                twin == port::Action::Send
                    && bytes == data
                    && to == inner(*dst)
                    && from == ip.map(number)
            }
            Action::Close => twin == port::Action::Close,
            Action::Timeout => twin == port::Action::Timeout,
            Action::Wait(at) => twin == port::Action::Wait(nanos(*at)),
            Action::Expired => twin == port::Action::Expired,
            Action::Failed(err) => twin == port::Action::Stop(reason(err)),
        };
        assert!(is_same, "the port does something else than {}", kind(&real));
        real
    }

    pub(super) fn transmit(
        &mut self,
        data: &[u8],
        dst: SocketAddr,
        ip: Option<IpAddr>,
        result: Poll<std::io::Result<()>>,
    ) {
        let how = match &result {
            Poll::Pending => port::Sending::Full,
            Poll::Ready(it) => sending(it.is_ok()),
        };
        let check = stun(data).filter(|it| it.is_binding_request());
        let check = check.map(|_| id(data));
        self.twin
            .transmit(data, inner(dst), ip.map(number), check, how);
        self.real.transmit(data, dst, ip, result);
        self.same();
    }

    pub(super) fn complete_send(&mut self, result: std::io::Result<()>) {
        self.twin.complete(result.is_ok());
        self.real.complete_send(result);
        self.same();
    }

    pub(super) fn receive(&mut self, answer: &StunMessage<'_>, src: SocketAddr) -> Answer {
        let mut buf = [0; 128];
        StunMessage::binding_role_conflict_reply(answer.trans_id())
            .to_bytes(None, &mut buf, |_, _| [0; 20])
            .expect("a reply fits");
        let success = answer.is_successful_binding_response();
        let twin = self.twin.receive(id(&buf), inner(src), success);
        let real = self.real.receive(answer, src);
        assert!(
            twin == match real {
                Answer::Unmatched => port::Answer::Unmatched,
                Answer::Matched => port::Answer::Matched,
                Answer::Learn => port::Answer::Learn,
            }
        );
        self.same();
        real
    }

    pub(super) fn ice(&mut self, state: IceConnectionState) -> Vec<SocketAddr> {
        let up = state.is_connected();
        let twin = self.twin.ice(match state {
            IceConnectionState::Disconnected => port::State::Down,
            _ if up => port::State::Up,
            _ => port::State::Between,
        });
        let real = self.real.ice(state);
        assert_eq!(twin.into_iter().map(outer).collect::<Vec<_>>(), real);
        self.same();
        real
    }

    pub(super) fn expire(&mut self) {
        self.twin.expire();
        self.real.expire();
        self.same();
    }

    pub(super) fn fail(&mut self, err: Error) {
        self.twin.fail(reason(&err));
        self.real.fail(err);
        self.same();
    }
}

fn kind(action: &Action<'_, Event>) -> &'static str {
    match action {
        Action::Event(_) => "an event",
        Action::Send(_) => "a send",
        Action::Close => "a close",
        Action::Timeout => "a timeout",
        Action::Wait(_) => "a wait",
        Action::Expired => "its deadline",
        Action::Failed(_) => "its failure",
    }
}

impl Driver<Event> {
    fn phase_name(&self) -> &'static str {
        match &self.phase {
            Phase::Establishing { .. } => "establishing",
            Phase::Connected { .. } => "connected",
            Phase::Failed(_) => "failed",
        }
    }
}
