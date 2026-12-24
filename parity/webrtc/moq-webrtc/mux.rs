//! What `cases.rt` calls of the shared port, by the names that `rattle/moq_webrtc/src/api.rt` has for the port.

use std::net::Ipv6Addr;

use super::*;

pub(crate) type Place = (u128, u16);

pub(crate) fn addr(place: Place) -> SocketAddr {
    crate::ice::canonical(SocketAddr::from((Ipv6Addr::from(place.0), place.1)))
}

pub(crate) fn place(addr: SocketAddr) -> Place {
    let ip = match addr.ip() {
        IpAddr::V4(ip) => ip.to_ipv6_mapped(),
        IpAddr::V6(ip) => ip,
    };
    (ip.into(), addr.port())
}

type Live = (Option<mpsc::Receiver<Packet>>, Registration);

pub(crate) struct Mux {
    registry: Arc<Mutex<Registry>>,
    sessions: [Option<Live>; 4],
}

fn hmac(key: &[u8], payloads: &[&[u8]]) -> [u8; 20] {
    rind_str0m::default_provider()
        .sha1_hmac_provider
        .sha1_hmac(key, payloads)
}

fn bytes(message: StunMessage<'_>, password: &str) -> Vec<u8> {
    let mut buf = vec![0; 256];
    let len = message
        .to_bytes(Some(password.as_bytes()), &mut buf, hmac)
        .expect("a message fits");
    buf.truncate(len);
    buf
}

/// The session's number plus 1, by its name.
fn who(entry: Option<&Arc<Entry>>) -> u8 {
    entry.map_or(0, |it| it.ufrag.as_bytes()[1] - b'0' + 1)
}

impl Mux {
    pub(crate) fn new() -> Self {
        Self {
            registry: Arc::new(Mutex::new(Registry::new())),
            sessions: Default::default(),
        }
    }

    pub(crate) fn register(&mut self, who: u8) -> bool {
        let slot = &mut self.sessions[usize::from(who)];
        let mut registry = self.registry.lock().unwrap();
        // As `super::Mux::register` does.
        if slot.is_some() || registry.closed {
            return false;
        }
        let creds = IceCreds {
            ufrag: format!("u{who}"),
            pass: format!("p{who}"),
        };
        let (sender, inbox) = mpsc::channel(1);
        registry.register(&creds, sender);
        *slot = Some((
            Some(inbox),
            Registration {
                ufrag: creds.ufrag,
                registry: self.registry.clone(),
            },
        ));
        true
    }

    fn route(&mut self, src: Place, data: &[u8]) -> (u8, u8, bool) {
        let mut registry = self.registry.lock().unwrap();
        let ([first, second], signed) = registry.route(addr(src), &Datagram::parse(data));
        (who(first.as_ref()), who(second.as_ref()), signed)
    }

    pub(crate) fn request(&mut self, src: Place, named: u8, signer: u8) -> (u8, u8, bool) {
        let username = match named {
            5 => "nobody".to_string(),
            _ => format!("u{named}:peer"),
        };
        let id = str0m::ice::TransId::new();
        let message = StunMessage::binding_request(&username, id, true, 0, 0, false);
        self.route(src, &bytes(message, &format!("p{signer}")))
    }

    pub(crate) fn answer(&mut self, src: Place, success: bool) -> (u8, u8, bool) {
        let id = str0m::ice::TransId::new();
        let message = if success {
            StunMessage::binding_reply(id, addr(src))
        } else {
            StunMessage::binding_role_conflict_reply(id)
        };
        self.route(src, &bytes(message, "p"))
    }

    pub(crate) fn datagram(&mut self, src: Place, data: &[u8]) -> (u8, u8, bool) {
        self.route(src, data)
    }

    pub(crate) fn confirm(&mut self, who: u8, src: Place) {
        if self.sessions[usize::from(who)].is_some() {
            let route = Route {
                paths: VecDeque::new(),
                ufrag: format!("u{who}"),
                registry: self.registry.clone(),
            };
            route.confirm(addr(src));
        }
    }

    pub(crate) fn close(&mut self, who: u8) {
        if let Some((inbox, _)) = &mut self.sessions[usize::from(who)] {
            *inbox = None;
        }
    }

    pub(crate) fn end(&mut self, who: u8) {
        self.sessions[usize::from(who)] = None;
    }

    pub(crate) fn shut(&mut self) {
        self.registry.lock().unwrap().close();
        self.sessions = Default::default();
    }

    pub(crate) fn sizes(&self) -> (u64, u64) {
        let registry = self.registry.lock().unwrap();
        let claimed = registry.claims.keys();
        let only_claimed = claimed.filter(|it| !registry.by_addr.contains_key(it));
        (
            registry.by_ufrag.len() as u64,
            (registry.by_addr.len() + only_claimed.count()) as u64,
        )
    }

    pub(crate) fn hold(&self, src: Place) -> (u8, u8) {
        let registry = self.registry.lock().unwrap();
        let src = addr(src);
        (
            who(registry.by_addr.get(&src)),
            who(registry.claims.get(&src)),
        )
    }

    pub(crate) fn listed(&self, who: u8) -> Vec<Place> {
        let registry = self.registry.lock().unwrap();
        let session = registry.by_ufrag.get(&format!("u{who}"));
        session.map_or(Vec::new(), |it| {
            it.addrs.iter().copied().map(place).collect()
        })
    }
}

pub(crate) struct Paths(Route);

impl Paths {
    pub(crate) fn new() -> Self {
        Self(Route {
            paths: VecDeque::new(),
            ufrag: String::new(),
            registry: Arc::new(Mutex::new(Registry::new())),
        })
    }

    pub(crate) fn learn(&mut self, peer: Place, candidate: Place, ip: u128) {
        self.0
            .learn(addr(peer), addr(candidate), addr((ip, 0)).ip());
    }

    pub(crate) fn source(&self, peer: Place, candidate: Place) -> Option<u128> {
        let ip = self.0.source(addr(peer), addr(candidate))?;
        Some(place(SocketAddr::new(ip, 0)).0)
    }
}
