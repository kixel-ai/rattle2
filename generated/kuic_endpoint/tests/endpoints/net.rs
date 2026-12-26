//! Endpoints with their connections, as a program has them, and a network that loses nothing.

use std::collections::BTreeMap;

use kuic_endpoint::{
    Address, Arrived, Begun, Config, Connection, Endpoint, Event, Ids, Invalid, Ip, NoDial,
    Settings, Taken, Unmade, VarInt, defaults, server_settings, settings,
};

pub const MILLI: u64 = 1_000_000;
pub const SECOND: u64 = 1000 * MILLI;

/// When a run starts. A time before that has to fit.
pub const START: u64 = 1000 * SECOND;
/// What the time since 1970 is ahead of ours.
pub const WALL: u64 = 1_700_000_000 * SECOND;

const LATENCY: u64 = 10 * MILLI;

pub const SERVER: Address = place(1);
pub const CLIENT: Address = place(2);

pub const fn place(at: u8) -> Address {
    Address {
        ip: Ip::V4([10, 0, 0, at]),
        port: 4000,
        scope: 0,
    }
}

pub fn keyed() -> Ids {
    Ids::Keyed {
        key: [3; 16],
        legacy: None,
    }
}

pub fn client(ids: Ids) -> Settings {
    settings(ids)
}

pub fn server(ids: Ids) -> Settings {
    let mut it = settings(ids);
    it.server = Some(server_settings());
    it
}

#[derive(Clone, Debug)]
pub struct Datagram {
    pub from: Address,
    pub to: Address,
    pub bytes: Vec<u8>,
}

/// What a server does with an attempt.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Policy {
    Accept,
    /// It asks for a token first.
    Retry,
    Refuse,
    /// The test decides later.
    Hold,
}

/// Makes a connection of what an endpoint gives, with keys.
pub type Make = Box<dyn FnMut(Begun, &Config) -> Result<Connection, Invalid>>;

/// A connection and its application.
pub struct Link {
    pub conn: Connection,
    is_drained: bool,
    writes: Vec<(VarInt, Vec<u8>)>,
    /// What it read of each stream, and whether that ended.
    pub reads: Vec<(VarInt, Vec<u8>, bool)>,
    /// Whether the client's address was known to be its own from the start.
    pub is_validated: bool,
}

impl Link {
    /// Writes this to a new stream, and the end of it.
    pub fn say(&mut self, bytes: Vec<u8>) {
        let Ok(Some(id)) = self.conn.open(true, None, 0) else {
            panic!("no stream may open");
        };
        self.writes.push((id, bytes));
        self.work();
    }

    pub fn heard(&self) -> Vec<&[u8]> {
        let over = self.reads.iter().filter(|it| it.2);
        over.map(|it| &it.1[..]).collect()
    }

    fn work(&mut self) {
        self.writes.retain_mut(|(id, bytes)| {
            while !bytes.is_empty() {
                match self.conn.write(*id, bytes) {
                    Ok(Some(count)) => _ = bytes.drain(..count),
                    Ok(None) => return true,
                    Err(_) => return false,
                }
            }
            _ = self.conn.finish(*id);
            false
        });
        while let Ok(Some(id)) = self.conn.accept(true) {
            self.reads.push((id, Vec::new(), false));
        }
        for (id, bytes, is_over) in &mut self.reads {
            while !*is_over {
                let Ok(Some(lease)) = self.conn.lease(*id, 1) else {
                    break;
                };
                bytes.extend(self.conn.leased(*id));
                self.conn.give_back(*id, lease.len, None);
                *is_over = lease.fin;
            }
        }
    }
}

/// An endpoint at an address, and all its connections.
pub struct Host {
    pub at: Address,
    /// Where its other sockets are, by the numbers that `open_path` has for them.
    pub sockets: Vec<Address>,
    pub endpoint: Endpoint,
    pub policy: Policy,
    pub config: Config,
    make: Make,
    pub links: BTreeMap<u64, Link>,
    /// Attempts that wait for the test.
    pub held: Vec<u64>,
    /// Those that failed at once.
    pub failed: usize,
    /// The tokens that its clients got.
    pub tokens: Vec<Vec<u8>>,
    out: Vec<Datagram>,
}

impl Host {
    pub fn new(at: Address, endpoint: Endpoint, make: Make) -> Host {
        Host {
            at,
            sockets: Vec::new(),
            endpoint,
            policy: Policy::Accept,
            config: defaults(),
            make,
            links: BTreeMap::new(),
            held: Vec::new(),
            failed: 0,
            tokens: Vec::new(),
            out: Vec::new(),
        }
    }

    /// The settings of a connection that begins.
    fn config_of(&self, begun: &Begun) -> Config {
        Config {
            max_paths: begun.max_paths,
            ..self.config
        }
    }

    fn listens(&self, at: Address) -> bool {
        self.at == at || self.sockets.contains(&at)
    }

    /// Starts a connection, with a token from an earlier one.
    pub fn dial(&mut self, now: u64, to: Address, token: Vec<u8>) -> Result<u64, NoDial> {
        let mut begun = self.endpoint.dial(to, now)?;
        begun.start.token = token;
        let id = begun.id;
        let config = self.config_of(&begun);
        let made = (self.make)(begun, &config);
        let conn = self.endpoint.dialed(id, made);
        self.link(now, id, conn.expect("valid settings"), false);
        Ok(id)
    }

    fn link(&mut self, now: u64, id: u64, conn: Connection, is_validated: bool) {
        let link = Link {
            conn,
            is_drained: false,
            writes: Vec::new(),
            reads: Vec::new(),
            is_validated,
        };
        assert!(self.links.insert(id, link).is_none());
        self.follow(now, id);
    }

    fn answer(&mut self, to: Address, bytes: Vec<u8>) {
        self.out.push(Datagram {
            from: self.at,
            to,
            bytes,
        });
    }

    pub fn receive(&mut self, now: u64, it: Datagram) {
        let arrived = Arrived {
            path: 0,
            remote: it.from,
            local: None,
            mark: None,
            at: now,
            stamp: None,
        };
        let mut out = Vec::new();
        let taken = self
            .endpoint
            .handle(&it.bytes, &arrived, WALL + now, &mut out);
        match taken {
            Taken::Nothing => {}
            Taken::Answer => self.answer(it.from, out),
            Taken::Connection(id, path) => {
                let arrived = Arrived { path, ..arrived };
                let link = self.links.get_mut(&id).expect("a connection that is there");
                link.conn.receive(&mut { it.bytes }, arrived);
                self.follow(now, id);
            }
            Taken::Attempt(id) => {
                let attempt = self.endpoint.attempt(id).expect("an attempt");
                assert_eq!(attempt.remote, it.from);
                match self.policy {
                    Policy::Retry if !attempt.is_validated => {
                        assert!(self.endpoint.retry(id, WALL + now, &mut out));
                        self.answer(it.from, out);
                    }
                    Policy::Accept | Policy::Retry => self.accept(now, id),
                    Policy::Refuse => {
                        assert!(self.endpoint.refuse(id, &mut out));
                        self.answer(it.from, out);
                    }
                    Policy::Hold => self.held.push(id),
                }
            }
        }
    }

    pub fn accept(&mut self, now: u64, id: u64) {
        let mut out = Vec::new();
        let begun = self.endpoint.accept(id, now, &mut out);
        let (begun, first) = begun.unwrap_or_else(|why| panic!("not accepted: {why:?}"));
        let (remote, is_validated) = (begun.start.remote, begun.start.is_validated);
        let config = self.config_of(&begun);
        let made = (self.make)(begun, &config);
        match self.endpoint.join(id, made, first, &mut out) {
            Ok(conn) => self.link(now, id, conn, is_validated),
            Err(Unmade::Unknown) => panic!("it was just accepted"),
            Err(Unmade::Invalid(_) | Unmade::Fault(_)) => {
                self.failed += 1;
                self.answer(remote, out);
            }
        }
    }

    /// Does what a connection asks of its endpoint and its application.
    pub fn follow(&mut self, now: u64, id: u64) {
        let link = self.links.get_mut(&id).expect("a connection");
        while let Some(event) = self.endpoint.next_event(id, &mut link.conn, now) {
            match event {
                Event::Token(token) => self.tokens.push(token),
                Event::Drained => link.is_drained = true,
                _ => {}
            }
        }
        while link.conn.next_wake().is_some() {}
        link.work();
    }

    fn send(&mut self, now: u64) -> Vec<Datagram> {
        let mut all = std::mem::take(&mut self.out);
        let mut out = Vec::new();
        for id in self.links.keys().copied().collect::<Vec<_>>() {
            let link = self.links.get_mut(&id).expect("a connection");
            if link.is_drained {
                continue;
            }
            while let Some(it) = link.conn.transmit(now, 10, &mut out) {
                let socket = it.socket.map(|it| self.sockets[it as usize]);
                all.extend(out.chunks(it.segment).map(|bytes| Datagram {
                    from: socket.unwrap_or(self.at),
                    to: it.remote,
                    bytes: bytes.to_vec(),
                }));
            }
            self.follow(now, id);
        }
        all
    }

    fn next_timeout(&self) -> Option<u64> {
        let live = self.links.values().filter(|it| !it.is_drained);
        live.filter_map(|it| it.conn.next_timeout()).min()
    }

    fn handle_timeouts(&mut self, now: u64) {
        for id in self.links.keys().copied().collect::<Vec<_>>() {
            let link = self.links.get_mut(&id).expect("a connection");
            if !link.is_drained && link.conn.next_timeout().is_some_and(|at| at <= now) {
                link.conn.handle_timeout(now);
                self.follow(now, id);
            }
        }
    }
}

pub struct Net<const N: usize> {
    pub now: u64,
    pub hosts: [Host; N],
    pub flights: Vec<(u64, Datagram)>,
    /// All that goes from or to there is lost.
    pub dead: Vec<Address>,
}

impl<const N: usize> Net<N> {
    pub fn new(hosts: [Host; N]) -> Net<N> {
        Net {
            now: START,
            hosts,
            flights: Vec::new(),
            dead: Vec::new(),
        }
    }

    /// Goes on for so long.
    pub fn run(&mut self, time: u64) {
        let until = self.now + time;
        loop {
            for host in &mut self.hosts {
                let at = self.now + LATENCY;
                let all = host.send(self.now);
                self.flights.extend(all.into_iter().map(|it| (at, it)));
            }
            let timeouts = self.hosts.iter().filter_map(Host::next_timeout);
            let next = self.flights.iter().map(|it| it.0).chain(timeouts).min();
            let Some(due) = next.filter(|it| *it <= until) else {
                self.now = until;
                return;
            };
            self.now = due.max(self.now);
            let come: Vec<_> = self.flights.extract_if(.., |it| it.0 <= due).collect();
            for (_, it) in come {
                if self.dead.contains(&it.from) || self.dead.contains(&it.to) {
                    continue;
                }
                // To no other address does anyone listen.
                if let Some(host) = self.hosts.iter_mut().find(|host| host.listens(it.to)) {
                    host.receive(self.now, it);
                }
            }
            for host in &mut self.hosts {
                host.handle_timeouts(self.now);
            }
        }
    }
}

/// Everything ended, and nothing of it is left.
pub fn is_empty(it: &Endpoint) -> bool {
    let it = it.sizes();
    (
        it.connections,
        it.attempts,
        it.paths,
        it.owners,
        it.names,
        it.buffered,
    ) == (0, 0, 0, 0, 0, 0)
}
