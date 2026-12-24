//! The port's registry beside the real one, for moq-webrtc's own tests: each step runs on both, and has to leave the same.

use std::net::Ipv6Addr;

use moq_webrtc_port as port;

use super::*;

pub(crate) fn inner(addr: SocketAddr) -> port::Addr {
    let ip = match addr.ip() {
        IpAddr::V4(ip) => ip.to_ipv6_mapped(),
        IpAddr::V6(ip) => ip,
    };
    port::Addr {
        ip: ip.into(),
        port: addr.port(),
    }
}

pub(crate) fn outer(addr: port::Addr) -> SocketAddr {
    crate::ice::canonical(SocketAddr::from((Ipv6Addr::from(addr.ip), addr.port)))
}

pub(super) struct Twin {
    mux: port::Mux,
    ids: HashMap<String, u64>,
}

impl Default for Twin {
    fn default() -> Self {
        Self {
            mux: port::Mux::new(1, 2),
            ids: HashMap::new(),
        }
    }
}

impl Twin {
    pub(super) fn register(&mut self, creds: &IceCreds) {
        // The real one takes the place of a session with that name, and the port refuses.
        self.end(&creds.ufrag);
        let id = self
            .mux
            .register(creds.ufrag.as_bytes(), creds.pass.clone().into());
        self.ids
            .insert(creds.ufrag.clone(), id.expect("a new name"));
    }

    pub(super) fn end(&mut self, ufrag: &str) {
        if let Some(id) = self.ids.remove(ufrag) {
            self.mux.end(id);
        }
    }

    pub(super) fn shut(&mut self) {
        self.mux.shut();
        self.ids.clear();
    }
}

impl Registry {
    /// The port hears that an inbox closed, where the real one looks.
    fn hear(&mut self) {
        for (ufrag, session) in &self.by_ufrag {
            if session.entry.sender.is_closed() {
                self.twin.mux.close(self.twin.ids[ufrag]);
            }
        }
    }

    fn id(&self, entry: Option<&Arc<Entry>>) -> Option<u64> {
        // A session that another with its name replaced is gone from the port.
        self.twin.ids.get(&entry?.ufrag).copied()
    }

    /// Both have the same sessions, and each has the same addresses.
    pub(super) fn same(&self) {
        let mux = &self.twin.mux;
        let addrs = self.by_addr.len()
            + self
                .claims
                .keys()
                .filter(|it| !self.by_addr.contains_key(it))
                .count();
        assert_eq!(mux.sizes(), (self.by_ufrag.len(), addrs));
        for addr in self.by_addr.keys().chain(self.claims.keys()) {
            let real = (
                self.id(self.by_addr.get(addr)),
                self.id(self.claims.get(addr)),
            );
            assert_eq!(mux.hold(inner(*addr)), real, "{addr}");
        }
        for (ufrag, session) in &self.by_ufrag {
            let listed = mux.listed(self.twin.ids[ufrag]).into_iter().map(outer);
            assert_eq!(listed.collect::<VecDeque<_>>(), session.addrs);
        }
    }

    pub(super) fn route(
        &mut self,
        src: SocketAddr,
        datagram: &Datagram,
    ) -> ([Option<Arc<Entry>>; 2], bool) {
        self.hear();
        let mux = &mut self.twin.mux;
        let routed = match datagram {
            Datagram::Request(request) => {
                let name = request.split_username().map(|(local, _)| local.as_bytes());
                let hmac = self.hmac;
                let signature = match name.and_then(|it| mux.password(it)) {
                    Some(pass) => {
                        let signed =
                            request.verify(pass, |key, payloads| hmac.sha1_hmac(key, payloads));
                        port::Signature::new(pass.to_vec(), signed)
                    }
                    None => port::Signature::none(),
                };
                mux.request(inner(src), name, &signature)
            }
            Datagram::Answer => mux.answer(inner(src)),
            Datagram::Dtls => mux.datagram(inner(src), &[22]),
            Datagram::Other => mux.datagram(inner(src), &[128]),
        };
        let real = self.route_alone(src, datagram);
        let (first, second) = (self.id(real.0[0].as_ref()), self.id(real.0[1].as_ref()));
        assert_eq!(
            (routed.first, routed.second, routed.signed),
            (first, second, real.1)
        );
        self.same();
        real
    }

    pub(super) fn confirmed(&mut self, ufrag: &str, src: SocketAddr) {
        if let Some(id) = self.twin.ids.get(ufrag) {
            self.twin.mux.confirm(*id, inner(src));
        }
        self.same();
    }
}
