//! Two connections with their endpoints, applications that send each other something, and a network that a test controls.

use std::collections::BTreeMap;

use kuic_connection::{
    Address, Arrived, Change, Config, Congestion, Connection, Event, Id, Ip, Lost, Mark, Open,
    Says, Start, Toys, VarInt, Wake, defaults, parameters, retry_tag,
};

use crate::toy::{self, Packet};

pub const MILLI: u64 = 1_000_000;

/// When a run starts. A time before that has to fit.
pub const START: u64 = 1_000_000 * MILLI;

/// The ID that a client's Initials go to at first, and the first one of each end.
pub const FIRST: [u8; 8] = [1; 8];
pub const CLIENT: [u8; 8] = [7; 8];
pub const SERVER: [u8; 8] = [8; 8];

/// Where the server is, and the client at first.
pub const SERVER_AT: Address = place(1);
pub const CLIENT_AT: Address = place(2);

/// Where the client's datagrams come from that leave by this socket. The first path has none.
pub const fn socket_at(socket: u32) -> Address {
    place(10 + socket as u8)
}

pub const fn place(at: u8) -> Address {
    Address {
        ip: Ip::V4([10, 0, 0, at]),
        port: 4000,
        scope: 0,
    }
}

/// What ends a connection whose peer has this ID, if we lost its state.
pub fn reset_token(id: &[u8]) -> [u8; 16] {
    retry_tag(&[0xfe], id)
}

#[derive(Clone)]
pub struct Datagram {
    pub from: Address,
    pub to: Address,
    pub mark: Option<Mark>,
    pub bytes: Vec<u8>,
}

/// What a connection starts with, beside what [`start`] fills in.
#[derive(Clone)]
pub struct Setup {
    pub config: Config,
    /// How many packets a key may seal.
    pub seals: u64,
    /// The ID that a server's Retry chose, and its token.
    pub retried: Option<([u8; 8], Vec<u8>)>,
    /// How long an ID of its own is good for.
    pub lifetime: Option<u64>,
}

impl Setup {
    /// `kuic`'s defaults, but for a window that is always open and no pace, so that all goes out at once.
    pub fn new() -> Setup {
        let mut config = defaults();
        config.congestion = Congestion::Fixed(1 << 20);
        Setup {
            config,
            seals: u64::MAX,
            retried: None,
            lifetime: None,
        }
    }

    /// The same for an end that takes so many paths.
    pub fn several(paths: u8) -> Setup {
        let mut it = Setup::new();
        it.config.max_paths = Some(paths);
        it
    }
}

/// How an end starts, and what it says of itself.
pub fn start(now: u64, is_server: bool, setup: &Setup) -> (Start, Vec<u8>) {
    let ours = if is_server { SERVER } else { CLIENT };
    let retry = setup.retried.as_ref().map(|it| it.0.to_vec());
    // A client hears of a Retry later.
    let first = match &retry {
        Some(it) if is_server => it.clone(),
        _ => FIRST.to_vec(),
    };
    let says = Says {
        is_server,
        ours: ours.to_vec(),
        max_udp_payload: 1472,
        grease: true,
        may_move: true,
        first: is_server.then(|| FIRST.to_vec()),
        retry: if is_server { retry } else { None },
        reset_token: is_server.then(|| reset_token(&ours)),
        prefers: None,
    };
    let start = Start {
        now,
        is_server,
        version: 1,
        initial: first.clone(),
        ours: ours.to_vec(),
        prefers: false,
        lifetime: setup.lifetime,
        theirs: if is_server { CLIENT.to_vec() } else { first },
        remote: if is_server { CLIENT_AT } else { SERVER_AT },
        local: None,
        token: match &setup.retried {
            Some((_, token)) if is_server => token.clone(),
            _ => Vec::new(),
        },
        is_validated: is_server && setup.retried.is_some(),
        may_move: true,
        grease: true,
        tokens: 2,
    };
    let says = parameters(&setup.config, &says).unwrap_or_else(|_| panic!("valid settings"));
    (start, says)
}

/// One end with its endpoint and its application.
pub struct End {
    pub conn: Connection,
    is_server: bool,
    /// By path and number.
    ids: BTreeMap<(u32, u64), Vec<u8>>,
    /// The next number of each path but the first, which starts with one.
    issued: BTreeMap<u32, u64>,
    /// What it still writes to each stream.
    writes: Vec<(VarInt, Vec<u8>)>,
    /// What it read of each stream, and whether that ended.
    pub reads: Vec<(VarInt, Vec<u8>, bool)>,
    pub is_draining: bool,
    pub is_drained: bool,
    /// Whom the connection named, and which paths changed.
    pub wakes: Vec<Wake>,
    pub changes: Vec<Change>,
}

impl End {
    pub fn new(conn: Connection, is_server: bool) -> End {
        let ours = if is_server { SERVER } else { CLIENT };
        let mut it = End {
            conn,
            is_server,
            ids: BTreeMap::from([((0, 0), ours.to_vec())]),
            issued: BTreeMap::from([(0, 1)]),
            writes: Vec::new(),
            reads: Vec::new(),
            is_draining: false,
            is_drained: false,
            wakes: Vec::new(),
            changes: Vec::new(),
        };
        it.follow(START);
        it
    }

    pub fn toy(now: u64, is_server: bool, setup: &Setup) -> End {
        let (start, says) = start(now, is_server, setup);
        let toys = Toys {
            says,
            seed: 5,
            seals: setup.seals,
            failures: 1000,
        };
        let conn = Connection::insecure(start, &setup.config, toys);
        End::new(conn.unwrap_or_else(|_| panic!("valid settings")), is_server)
    }

    pub fn lost(&mut self) -> Option<Lost> {
        self.conn.lost()
    }

    /// Does what the connection asks of its endpoint and its application.
    pub fn follow(&mut self, now: u64) {
        while let Some(event) = self.conn.next_event() {
            match event {
                Event::NeedIds(path, count) => {
                    let mut ids = Vec::new();
                    let issued = self.issued.entry(path).or_default();
                    for number in *issued..*issued + u64::from(count) {
                        // Which path it is for shows in it, for `toy`.
                        let side = if self.is_server { 0x80 } else { 0x70 };
                        let id = vec![
                            side,
                            side,
                            side,
                            side,
                            side,
                            side,
                            side ^ path as u8,
                            number as u8,
                        ];
                        self.ids.insert((path, number), id.clone());
                        ids.push(Id {
                            number,
                            reset_token: reset_token(&id),
                            id,
                        });
                    }
                    *issued += u64::from(count);
                    assert!(self.conn.add_ids(path, count, ids, now).is_ok());
                }
                Event::Retired(path, number) => _ = self.ids.remove(&(path, number)),
                Event::PathGone(path) => self.ids.retain(|it, _| it.0 != path),
                Event::Draining => self.is_draining = true,
                Event::Drained => self.is_drained = true,
                Event::ResetToken(..)
                | Event::ForgetToken(_)
                | Event::Token(_)
                | Event::Report(_) => {}
            }
        }
        self.changes
            .extend(std::iter::from_fn(|| self.conn.next_change()));
        self.wakes
            .extend(std::iter::from_fn(|| self.conn.next_wake()));
        self.work();
    }

    /// Writes this to a new stream, and the end of it.
    pub fn say(&mut self, bytes: Vec<u8>) {
        let Ok(Some(id)) = self.conn.open(true, None, 0) else {
            panic!("no stream may open");
        };
        self.writes.push((id, bytes));
        self.work();
    }

    /// Asks each stream again, so it needs no wakes.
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

    /// All that it has to send now.
    pub fn send(&mut self, now: u64) -> Vec<Datagram> {
        let mut all = Vec::new();
        let mut out = Vec::new();
        while let Some(it) = self.conn.transmit(now, 10, &mut out) {
            all.extend(out.chunks(it.segment).map(|bytes| Datagram {
                from: match it.socket {
                    Some(socket) => socket_at(socket),
                    None if self.is_server => SERVER_AT,
                    None => CLIENT_AT,
                },
                to: it.remote,
                mark: it.ecn.then_some(Mark::Ect0),
                bytes: bytes.to_vec(),
            }));
        }
        self.follow(now);
        all
    }

    /// Its first ID for a path.
    pub fn id(&self, path: u32) -> Vec<u8> {
        self.ids[&(path, 0)].clone()
    }

    /// The path whose ID a datagram goes to. One that isn't ours is for the first, as the client's first one is.
    fn path_of(&self, bytes: &[u8]) -> u32 {
        let to = if bytes[0] & 0x80 == 0 {
            bytes.get(1..9)
        } else {
            bytes.get(6..14)
        };
        let mut ids = self.ids.iter();
        ids.find(|(_, id)| Some(&id[..]) == to)
            .map_or(0, |(key, _)| key.0)
    }

    pub fn receive(&mut self, now: u64, datagram: &Datagram) {
        let arrived = Arrived {
            path: self.path_of(&datagram.bytes),
            remote: datagram.from,
            local: None,
            mark: datagram.mark,
            at: now,
            stamp: None,
        };
        self.conn.receive(&mut datagram.bytes.clone(), arrived);
        self.follow(now);
    }

    pub fn is_due(&self, now: u64) -> bool {
        self.conn.next_timeout().is_some_and(|at| at <= now)
    }

    pub fn handle_timeout(&mut self, now: u64) {
        self.conn.handle_timeout(now);
        self.follow(now);
    }

    /// Everything that it says until that time, if it hears nothing.
    pub fn alone(&mut self, now: &mut u64, until: u64) -> Vec<Datagram> {
        let mut all = self.send(*now);
        while let Some(at) = self.conn.next_timeout().filter(|at| *at <= until) {
            *now = at.max(*now);
            self.handle_timeout(*now);
            all.extend(self.send(*now));
        }
        *now = until;
        all
    }
}

/// Two ends, each a datagram's time apart from the other.
pub struct Pair {
    pub now: u64,
    pub client: End,
    pub server: End,
    /// Where the client's datagrams come from, but for those that leave by another socket.
    pub client_at: Address,
    /// Nothing gets there.
    pub deaf: Option<Address>,
    /// What comes from there met congestion.
    pub marked: Option<Address>,
}

/// How long each datagram takes in [`Pair::settle`].
pub const LATENCY: u64 = 10 * MILLI;

impl Pair {
    /// A server only starts once a client's first datagram came, but that changes nothing for either.
    pub fn new(client: &Setup, server: &Setup) -> Pair {
        Pair {
            now: START,
            client: End::toy(START, false, client),
            server: End::toy(START, true, server),
            client_at: CLIENT_AT,
            deaf: None,
            marked: None,
        }
    }

    /// Two that have finished their handshake, and sent all that they had to say.
    pub fn connected(client: &Setup, server: &Setup) -> Pair {
        let mut it = Pair::new(client, server);
        it.settle(START + 1000 * MILLI);
        assert!(it.client.conn.is_confirmed() && it.server.conn.is_confirmed());
        it
    }

    /// Has the client's datagrams come from where it is.
    fn leave(&self, all: &mut [Datagram]) {
        let first = all.iter_mut().filter(|it| it.from == CLIENT_AT);
        first.for_each(|it| it.from = self.client_at);
    }

    /// Opens another path by a socket of this number, and lets both ends talk until it's live.
    pub fn open_path(&mut self, socket: u32) -> u32 {
        let open = Open {
            socket: Some(socket),
            remote: SERVER_AT,
            is_backup: false,
        };
        let opened = self.client.conn.open_path(self.now, open);
        let path = opened.unwrap_or_else(|error| panic!("{error:?}"));
        self.client.follow(self.now);
        self.settle(self.now + 1000 * MILLI);
        path
    }

    pub fn send(&mut self, from_client: bool) -> Vec<Datagram> {
        let end = if from_client {
            &mut self.client
        } else {
            &mut self.server
        };
        let mut all = end.send(self.now);
        if from_client {
            self.leave(&mut all);
        }
        all
    }

    /// All that an end has to send, for which the pacer takes some time.
    pub fn flight(&mut self, from_client: bool) -> Vec<Datagram> {
        let end = if from_client {
            &mut self.client
        } else {
            &mut self.server
        };
        let until = self.now + 50 * MILLI;
        let mut all = end.alone(&mut self.now, until);
        if from_client {
            self.leave(&mut all);
        }
        all
    }

    /// They talk until that time, over a network that loses nothing. It only gives a client what goes to where it is.
    pub fn settle(&mut self, until: u64) {
        let mut flights: Vec<(u64, bool, Datagram)> = Vec::new();
        loop {
            for to_server in [true, false] {
                let at = self.now + LATENCY;
                flights.extend(
                    self.send(to_server)
                        .into_iter()
                        .map(|it| (at, to_server, it)),
                );
            }
            let timeouts = [&self.client, &self.server].map(|it| it.conn.next_timeout());
            let due = flights
                .iter()
                .map(|it| it.0)
                .chain(timeouts.into_iter().flatten())
                .min();
            let Some(due) = due.filter(|it| *it <= until) else {
                self.now = until;
                return;
            };
            self.now = due.max(self.now);
            for (_, to_server, mut datagram) in flights.extract_if(.., |it| it.0 <= due) {
                if self.deaf == Some(datagram.to) {
                    continue;
                }
                if self.marked == Some(datagram.from) {
                    datagram.mark = Some(Mark::Ce);
                }
                if to_server {
                    self.server.receive(self.now, &datagram);
                } else if datagram.to == self.client_at || datagram.to != CLIENT_AT {
                    self.client.receive(self.now, &datagram);
                }
            }
            for end in [&mut self.client, &mut self.server] {
                if end.is_due(self.now) {
                    end.handle_timeout(self.now);
                }
            }
        }
    }

    /// Gives an end a packet that its peer would send, with these frames.
    pub fn forge(&mut self, to_server: bool, level: u8, number: u64, payload: &[u8]) {
        let packet = forged(to_server, level, number, payload);
        self.give(to_server, packet.seal(&FIRST));
    }

    /// Gives an end these bytes from where its peer is.
    pub fn give(&mut self, to_server: bool, bytes: Vec<u8>) {
        let from = if to_server { self.client_at } else { SERVER_AT };
        self.give_from(to_server, from, bytes);
    }

    pub fn give_from(&mut self, to_server: bool, from: Address, bytes: Vec<u8>) {
        let (end, to) = if to_server {
            (&mut self.server, SERVER_AT)
        } else {
            (&mut self.client, self.client_at)
        };
        let datagram = Datagram {
            from,
            to,
            mark: None,
            bytes,
        };
        end.receive(self.now, &datagram);
    }

    /// The packets that an end has to send now, in one list for each datagram.
    pub fn packets(&mut self, from_client: bool) -> Vec<Vec<Packet>> {
        let all = self.send(from_client);
        all.iter()
            .map(|it| toy::open(&it.bytes, from_client, &FIRST))
            .collect()
    }
}

pub fn forged(from_client: bool, level: u8, number: u64, payload: &[u8]) -> Packet {
    let (to, from) = match (from_client, level) {
        (true, toy::INITIAL) => (FIRST, CLIENT),
        (true, _) => (SERVER, CLIENT),
        (false, _) => (CLIENT, SERVER),
    };
    Packet {
        level,
        from_client,
        number,
        phase: 0,
        to: to.to_vec(),
        from: if level == toy::DATA {
            Vec::new()
        } else {
            from.to_vec()
        },
        token: Vec::new(),
        payload: payload.to_vec(),
    }
}
