//! Runs scripts on moq-net's own origin, and makes them up. `patch.sh` adds this to moq-net's module `origin`, whose table is private to it.
//! What a script means is in `rattle/moq_origin/src/{origin,world}.rt`, and this does the same with moq's own.

use super::table_twin::{IS_MIGRATING, IS_ON};
use super::*;

mod bench;

const PATHS: [&str; 8] = ["", "a", "a/b", "a/b/c", "a/.x", "a/.x/y", "b", "a/bc"];

fn path(number: u8) -> Path {
    Path::new(PATHS[usize::from(number % 8)]).expect("a path")
}

fn identity(number: u8) -> Identity {
    let (text, is_minted) = [
        ("x", false),
        ("y", false),
        ("z", false),
        ("w", false),
        ("x", true),
        ("n", true),
    ][usize::from(number % 6)];
    kixel_net::identity::wire::decoded(text, is_minted).expect("an identity")
}

fn node(relay: u64, marked: bool) -> Option<crate::route::NodeName> {
    Some(crate::route::NodeName {
        relay: crate::NodeId::new(relay)?,
        marked,
    })
}

fn hop(id: u64) -> Hop {
    NonZeroU64::new(id).map_or(Hop::UNKNOWN, Hop::from)
}

fn hops(count: u8, mut which: u8) -> Hops {
    let mut hops = Hops::new();
    for _ in 0..count % 4 {
        // One that is there already is refused, but for the unnamed one.
        let _ = hops.push(hop((which % 5).into()));
        which /= 5;
    }
    hops
}

struct Bytes<'a> {
    rest: std::slice::Iter<'a, u8>,
    tokens: &'a [crate::auth::Credential],
}

impl Bytes<'_> {
    fn byte(&mut self) -> u8 {
        self.rest.next().copied().unwrap_or(0)
    }

    fn says(&mut self) -> RouteInfo {
        let [run, count, which, price, lane, more, is] = std::array::from_fn(|_| self.byte());
        RouteInfo {
            identity: Some(identity(run)),
            epoch: (run / 6 % 4).into(),
            hops: hops(count, which),
            cost: Cost::try_from(u64::from(price % 4)).expect("a small one"),
            auth: (more / 12 % 4 == 3).then(|| self.tokens[usize::from(more / 48)].clone()),
            via: hop((price / 4 % 5).into()),
            peer_node: (price / 20 % 3 == 2)
                .then(|| crate::NodeId::new(1 + u64::from(price / 60)).expect("a relay")),
            node: match lane % 5 {
                2 => node(1, false),
                3 => node(2, false),
                4 => node(1, true),
                _ => None,
            },
            lane: Lane {
                primary: is % 2 == 1,
                priority: [None, Some(-1), Some(0), Some(1)][usize::from(lane / 5 % 4)],
                above: (lane / 20 % 4).saturating_sub(1),
                lifecycle: (more % 3).into(),
                ..Lane::default()
            },
            draining: is / 2 % 4 == 3,
            available: is / 8 % 4 != 3,
            marked: is / 32 % 4 == 3,
        }
    }

    fn horizon(&mut self) -> Horizon {
        let [from, more] = std::array::from_fn(|_| self.byte());
        Horizon {
            exclude: (from % 7).checked_sub(3).map(|it| hop(it.into())),
            local: from / 7 % 4 == 3,
            upstream: from / 28 % 4 == 3,
            max_hops: (more % 4 == 3)
                .then(|| NonZeroUsize::MIN.saturating_add((more / 4 % 3).into())),
            node: match more / 12 % 7 {
                4 => NodeFilter::Own,
                5 => NodeFilter::Route {
                    node: node(1, false).expect("a name"),
                },
                6 => NodeFilter::Route {
                    node: node(2, false).expect("a name"),
                },
                _ => NodeFilter::Any,
            },
        }
    }
}

/// Who asks for a path.
struct Asker {
    horizon: Horizon,
    link: Link,
    identity: Option<Identity>,
    is_peer: bool,
}

/// What a listing shows.
struct Scope {
    root: Path,
    allowed: Vec<Path>,
    horizon: Horizon,
    hidden: Hidden,
    is_covering: bool,
    holes: Vec<Path>,
    exact: Exact,
    is_lookup: bool,
}

impl Bytes<'_> {
    fn asker(&mut self) -> Asker {
        let horizon = self.horizon();
        let [who, named] = std::array::from_fn(|_| self.byte());
        Asker {
            horizon,
            link: [Link::Local, Link::Local, Link::Peer, Link::Upstream][usize::from(who % 4)],
            identity: (named % 12 < 6).then(|| identity(named)),
            is_peer: who / 4 % 3 == 2,
        }
    }

    fn scope(&mut self) -> Scope {
        let [root, which, is] = std::array::from_fn(|_| self.byte());
        let root = path(root);
        let horizon = self.horizon();
        let [hole, only, other] = std::array::from_fn(|_| self.byte());
        let mut allowed: Vec<Path> = Vec::new();
        for it in (0..8).filter(|bit| which >> bit & 1 == 1).map(path) {
            if it.has_prefix(&root) && !allowed.iter().any(|head| it.has_prefix(head)) {
                allowed.push(it);
            }
        }
        if allowed.is_empty() {
            allowed.push(root.clone());
        }
        let is_lookup = is % 4 == 3;
        let include = is_lookup || is / 4 % 4 == 0;
        Scope {
            root,
            allowed,
            horizon,
            hidden: Hidden {
                include,
                from: (!include && is / 4 % 4 == 1).then(|| path(hole / 8)),
            },
            is_covering: is_lookup || is / 16 % 2 == 1,
            holes: if other / 64 == 3 {
                vec![path(hole)]
            } else {
                Vec::new()
            },
            exact: match only % 4 {
                3 => Exact::of(vec![path(only / 4), path(other), path(other / 8)]).expect("some"),
                _ => Exact::Whole,
            },
            is_lookup,
        }
    }
}

/// A request, until whoever made it lets go of it.
struct Asked {
    lookup: Option<Lookup>,
    is_answered: bool,
}

/// A front, by the channel through which its requests hear of it.
struct Seen {
    request: kio::Consumer<PendingFront>,
    broadcast: broadcast::WeakConsumer,
    /// How it was last shown.
    state: String,
}

struct Runner {
    producer: Producer,
    driver: Driver,
    /// Each with its id, its prefix, and how far that is below the announced one.
    announced: Vec<(AnnounceProducer, u64, Path, u8)>,
    /// Each listing that was started.
    listed: Vec<Routes>,
    /// The sessions that have yet to send what they have.
    awaited: Vec<Snapshot>,
    /// Every source: what was published, and what a session or a handler answered.
    broadcasts: Vec<Option<broadcast::Producer>>,
    /// Who answers for each route.
    servers: Vec<Option<kio::Shared<ServeState>>>,
    asked: Vec<Asked>,
    fronts: Vec<Seen>,
    /// The questions as they were last shown.
    questions: String,
    /// As the port numbers them.
    tokens: Vec<crate::auth::Credential>,
    bench: bench::Bench,
    text: String,
}

fn bit(is: bool, bit: u64) -> u64 {
    if is { bit } else { 0 }
}

impl Runner {
    fn new(standby: bool, tokens: &[crate::auth::Credential]) -> Self {
        let node = NonZeroU64::new(9);
        let (producer, driver) = Producer::new(Config {
            node,
            update_hold: Duration::ZERO,
            standby,
            ..Config::default()
        });
        Self {
            producer,
            driver,
            announced: Vec::new(),
            listed: Vec::new(),
            awaited: Vec::new(),
            broadcasts: Vec::new(),
            servers: Vec::new(),
            asked: Vec::new(),
            fronts: Vec::new(),
            questions: String::new(),
            tokens: tokens.to_vec(),
            bench: bench::Bench::new(),
            text: String::new(),
        }
    }

    fn put(&mut self, name: &str, number: u64) {
        self.text += &format!("{name} {number} ");
    }

    fn word(&mut self, word: &str) {
        self.text += word;
        self.text.push(' ');
    }

    fn route(&mut self, route: Option<u64>) {
        self.text += &route.map_or("- ".to_string(), |it| format!("{it} "));
    }

    fn nth(&self, number: u8) -> Option<usize> {
        usize::from(number).checked_rem(self.announced.len())
    }

    fn put_table(&mut self, prefix: &Path) {
        let shared = self.producer.shared.clone();
        let table = shared.lock();
        for entry in table
            .routes
            .node(prefix)
            .into_iter()
            .flat_map(Entries::iter)
        {
            self.put("at", entry.id);
            self.put("since", entry.since);
            self.put(
                "is",
                bit(entry.advertised, 1) | bit(entry.stale, 2) | bit(entry.retired, 4),
            );
        }
        self.word("best");
        for number in 0..8 {
            let best =
                table
                    .routes
                    .best_route(&path(number), Horizon::default(), &HashSet::new(), |_| true);
            self.route(best.map(|it| it.id));
        }
    }

    fn source(&mut self, path: &Path) -> broadcast::Consumer {
        let frames = self.producer.frames.clone();
        let source = broadcast::Info {
            path: path.clone(),
            frames,
            ..broadcast::Info::default()
        }
        .produce();
        let reader = source.consume();
        self.broadcasts.push(Some(source));
        reader
    }

    fn announce(&mut self, bytes: &mut Bytes) {
        let prefix = path(bytes.byte());
        let mut says = bytes.says();
        let [limits, from, more] = std::array::from_fn(|_| bytes.byte());
        let limited = vec![path(limits / 8), path(from), prefix.clone()];
        let (server, source) = match from / 8 % 5 {
            0 => (None, None),
            1 => (None, Some(self.source(&prefix))),
            kind => {
                let server = kio::Shared::<ServeState>::default();
                server.lock().publishing = kind == 2;
                server.lock().requests.add_handler();
                (Some(server), None)
            }
        };
        self.servers.push(server.clone());
        let depth = prefix.parts().count() as u8;
        let below = (more / 48 % 2).min(depth);
        // moq's session refuses a claim that is made above the root.
        says.lane.above = says.lane.above.min(depth - below);
        let announcing = Announcing {
            hop: Hop::from(self.producer.node),
            shared: self.producer.shared.clone(),
            requested: prefix.clone(),
            prefixes: vec![(prefix.clone(), below)],
            unserved: if limits % 8 == 4 {
                [path(limits / 8)].into()
            } else {
                [].into()
            },
            hidden: if limits % 8 == 5 {
                [path(limits / 8)].into()
            } else {
                [].into()
            },
            exact: if limits % 8 >= 6 {
                Exact::of(limited).expect("some")
            } else {
                Exact::Whole
            },
            alone: limits % 8 == 7,
            local: from / 40 % 3 == 2,
            link: [Link::Local, Link::Local, Link::Peer, Link::Upstream][usize::from(more % 4)],
            priority: Priority::new([0, 1, -1][usize::from(more / 4 % 3)]),
            stats: stats::Session::default(),
        };
        let id = self.producer.shared.lock().next_route;
        let serving = Serving {
            server,
            job: None,
            source,
            advertised: more / 12 % 4 != 3,
        };
        let announced = announcing.announce(says, serving).expect("an open origin");
        // It has its id after what else moved.
        let id = announced.entries.first().map_or(id, |(_, id)| *id);
        self.announced.push((announced, id, prefix.clone(), below));
        self.put_table(&prefix);
    }

    fn is_there(&self, index: usize) -> bool {
        let (_, id, prefix, _) = &self.announced[index];
        self.producer
            .shared
            .lock()
            .routes
            .entry(prefix, *id)
            .is_some()
    }

    fn step(&mut self, bytes: &mut Bytes) {
        self.act(bytes);
        self.settle();
        for _ in 0..4 {
            if !self.judges() {
                break;
            }
            self.settle();
        }
        self.settle();
        self.show_judge();
    }

    fn act(&mut self, bytes: &mut Bytes) {
        match bytes.byte() % 16 {
            0..=2 => self.announce(bytes),
            3 => {
                let route = self.nth(bytes.byte());
                let mut says = bytes.says();
                let Some(index) = route.filter(|it| self.is_there(*it)) else {
                    return;
                };
                let (_, _, prefix, below) = &self.announced[index];
                says.lane.above = says.lane.above.min(prefix.parts().count() as u8 - below);
                self.announced[index].0.update(says).expect("a route");
                self.put_table(&self.announced[index].2.clone());
            }
            4 => {
                let Some(index) = self.nth(bytes.byte()).filter(|it| self.is_there(*it)) else {
                    return;
                };
                if self.announced[index].0.is_live().is_ok_and(|it| it) {
                    self.announced[index].0.withdraw();
                    self.put_table(&self.announced[index].2.clone());
                }
            }
            5 => {
                let route = self.nth(bytes.byte());
                let how = match bytes.byte() % 5 {
                    0 => Retract::Lost,
                    1 => Retract::Ended,
                    2 => Retract::Withdrawn,
                    3 => Retract::Retired { ended: true },
                    _ => Retract::Retired { ended: false },
                };
                let Some(index) = route.filter(|it| self.is_there(*it)) else {
                    return;
                };
                self.announced[index].0.retract(how);
                self.put_table(&self.announced[index].2.clone());
            }
            6 => {
                let path = path(bytes.byte());
                let [silent, live] = std::array::from_fn(|_| identity(bytes.byte()));
                let shared = self.producer.shared.clone();
                let mut table = shared.lock();
                if silent != live
                    && table.routes.exact(&path, &silent, false)
                    && table.routes.exact(&path, &live, false)
                {
                    table.demote(&path, silent, live);
                    drop(table);
                    self.put_table(&path);
                }
            }
            7 => self.ask(bytes),
            8 => {
                let scope = bytes.scope();
                self.list(scope);
                self.put_list(self.listed.len() - 1);
            }
            9 => {
                let [list, count] = std::array::from_fn(|_| bytes.byte());
                let Some(index) = usize::from(list).checked_rem(self.listed.len()) else {
                    return;
                };
                for _ in 0..1 + count % 4 {
                    let Some((event, is_lost)) = self.listed[index].try_next_with_lost() else {
                        break;
                    };
                    self.put_event(&event, is_lost);
                }
                self.put_list(index);
            }
            10 => {
                let path = path(bytes.byte());
                let link = bytes.byte();
                if link % 2 == 1 {
                    self.awaited.pop();
                } else {
                    let link = [Link::Local, Link::Peer, Link::Upstream][usize::from(link / 2 % 3)];
                    let shared = self.producer.shared.clone();
                    let snapshot = shared
                        .lock()
                        .snapshot(&shared, path, link, &Landing::default());
                    self.awaited.push(snapshot);
                }
                for index in 0..self.listed.len() {
                    self.put_list(index);
                }
            }
            11 => {
                let path = path(bytes.byte());
                let by = bytes.asker();
                self.request(path, by);
            }
            12 => {
                if let Some(index) = usize::from(bytes.byte()).checked_rem(self.asked.len()) {
                    self.asked[index].lookup = None;
                }
            }
            13 => {
                let [question, said] = std::array::from_fn(|_| bytes.byte());
                self.answer(question, said);
            }
            14 => {
                if let Some(index) = usize::from(bytes.byte()).checked_rem(self.broadcasts.len()) {
                    self.broadcasts[index] = None;
                }
            }
            _ => self.bench(bytes),
        }
    }

    // ---- Fronts

    fn request(&mut self, path: Path, by: Asker) {
        let mut consumer = self.producer.consume();
        consumer.horizon = by.horizon;
        consumer.link = by.link;
        let lookup = consumer
            .lookup_inner(path, by.identity.as_ref(), by.is_peer)
            .into_inner();
        let word = match &lookup.inner {
            RequestState::Failed(Error::Stream(crate::StreamError::NotFound)) => "absent",
            RequestState::Failed(Error::Stream(crate::StreamError::Unroutable)) => "unroutable",
            RequestState::Failed(err) => panic!("{err}"),
            RequestState::Refused => "refused",
            RequestState::Pending { front, broadcast } => {
                let index = self.fronts.iter().position(|it| it.request.is_clone(front));
                match index {
                    Some(index) => self.put("shared", index as u64),
                    None => {
                        self.put("new", self.fronts.len() as u64);
                        let (request, broadcast) = (front.clone(), broadcast.weak());
                        self.fronts.push(Seen {
                            request,
                            broadcast,
                            state: String::new(),
                        });
                    }
                }
                self.asked.push(Asked {
                    lookup: Some(lookup),
                    is_answered: false,
                });
                return;
            }
        };
        self.word(word);
    }

    /// Each path that a front waits for a route to answer: the route, and the path's number.
    fn waiting(&self) -> Vec<(usize, u8)> {
        let mut found = Vec::new();
        for (index, server) in self.servers.iter().enumerate() {
            let Some(server) = server else { continue };
            let server = server.lock();
            for number in 0..8 {
                let is_wanted = |it: &kio::Producer<PendingBroadcast>| it.wanted();
                if server.requests.get(&path(number)).is_some_and(is_wanted) {
                    found.push((index, number));
                }
            }
        }
        found
    }

    fn answer(&mut self, question: u8, said: u8) {
        let waiting = self.waiting();
        let Some(index) = usize::from(question).checked_rem(waiting.len()) else {
            return;
        };
        let (route, number) = waiting[index];
        let result = match said < 64 {
            true => Err(crate::model::front_parity::error(said)),
            false => Ok(self.source(&path(number))),
        };
        let server = self.servers[route].as_ref().expect("it was asked");
        let request = server
            .lock()
            .requests
            .take(&path(number))
            .expect("somebody waits");
        request.write().ok().expect("it is open").resolved = Some(result);
    }

    /// Lets moq's fronts do all that they can, and says what became of them.
    fn settle(&mut self) {
        struct Woken(std::sync::atomic::AtomicBool);
        impl std::task::Wake for Woken {
            fn wake(self: Arc<Self>) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let woken = Arc::new(Woken(true.into()));
        let waiter = kio::Waiter::new(woken.clone().into());
        while woken.0.swap(false, Ordering::SeqCst) {
            let _ = self.driver.poll(Instant::ZERO, &waiter);
        }
        for index in 0..self.fronts.len() {
            let Seen {
                request,
                broadcast,
                state,
            } = &self.fronts[index];
            let run = |it: &Incarnation| format!("{} epoch {} ", it.0.as_str(), it.1);
            let is_over = broadcast.is_closed();
            let mut now = match &*request.read() {
                _ if is_over => "over ".to_string(),
                PendingFront::Selected(it) => format!("waits {}", run(it)),
                PendingFront::Serving(it) => format!("serves {}", run(it)),
                PendingFront::Detached(it) => format!("idles {} ", it.0.as_str()),
                PendingFront::Failed { .. } => "failed ".to_string(),
            };
            if !is_over {
                for route in fronts_twin::heard(request) {
                    now += &format!("other {route} ");
                }
            }
            if now != *state {
                self.put("front", index as u64);
                self.text += &now;
                self.fronts[index].state = now;
            }
        }
        for index in 0..self.asked.len() {
            let Asked {
                lookup: Some(lookup),
                is_answered: false,
            } = &self.asked[index]
            else {
                continue;
            };
            let Poll::Ready(result) = lookup.poll_ok(&kio::Waiter::noop()) else {
                continue;
            };
            self.put("asked", index as u64);
            match result {
                Ok(_) => self.word("ok"),
                Err(err) => self.text += &crate::model::front_parity::said(&format!("{err:?}")),
            }
            self.asked[index].is_answered = true;
        }
        let mut questions = String::new();
        for (route, number) in self.waiting() {
            questions += &format!("question {} path {number} ", self.announced[route].1);
        }
        if questions != self.questions {
            self.text += &questions;
            self.word("asked");
            self.questions = questions;
        }
    }

    fn list(&mut self, scope: Scope) {
        let Scope {
            root,
            allowed,
            horizon,
            hidden,
            is_covering,
            holes,
            exact,
            is_lookup,
        } = scope;
        let prefix = |path: &Path| {
            crate::Prefix::all()
                .rooted(path.as_str())
                .expect("a prefix")
        };
        let state = kio::Producer::<OriginConsumerState>::default();
        let cursor = TableCursor {
            heads: if is_lookup {
                vec![root.clone()]
            } else {
                allowed.clone()
            },
            root: root.clone(),
            allowed: allowed.iter().map(prefix).collect(),
            horizon,
            hidden,
            covering: is_covering,
            state: state.clone(),
            under: Path::default(),
            holes,
            exact,
            shared: Default::default(),
            mount: None,
            interested: false,
            current: HashMap::new(),
            ranked: horizon.node == NodeFilter::Own,
            lookup: is_lookup,
        };
        let (stats, shared, timers) = (
            stats::Session::default(),
            &self.producer.shared,
            self.producer.timers.clone(),
        );
        self.listed.push(Routes::new(
            root,
            vec![cursor],
            state,
            stats,
            shared,
            timers,
        ));
    }

    /// How many events a listing has for its reader, and whether that is in sync.
    fn put_list(&mut self, index: usize) {
        let state = self.listed[index].state.read();
        let (left, is_told, is_synced) =
            (state.pending.len(), state.sources_synced(), state.synced());
        drop(state);
        self.put("left", left as u64);
        self.put("synced", bit(is_told, 1) | bit(is_synced, 2));
    }

    fn put_event(&mut self, event: &RouteEvent, is_lost: bool) {
        self.word(match event.kind {
            RouteKind::Start => "start",
            RouteKind::Update => "update",
            RouteKind::Restart => "restart",
            RouteKind::End => "end",
            RouteKind::Offline => "offline",
        });
        self.text.push('/');
        self.word(event.announce.prefix.as_str());
        let route = &event.announce.route;
        self.word(route.identity().as_str());
        self.put("epoch", route.epoch);
        for hop in route.hops.iter() {
            self.put("hop", hop.id());
        }
        self.put("cost", route.cost.value());
        if let Some(auth) = &route.auth {
            let number = self
                .tokens
                .iter()
                .position(|it| it == auth)
                .expect("one of ours");
            self.put("auth", number as u64);
        }
        if let Some(peer) = route.peer_node {
            self.put("peer", peer.get());
        }
        if let Some(node) = route.node {
            self.put(
                if node.marked { "marked" } else { "node" },
                node.relay.get(),
            );
        }
        self.put("above", route.lane.above.into());
        let is = bit(route.available, 1) | bit(route.draining, 2) | bit(is_lost, 4);
        self.put("says", is | bit(route.identity().is_minted(), 8));
        if let Some(priority) = route.lane.priority {
            self.put("priority", (i64::from(priority) + 200).unsigned_abs());
        }
    }

    fn ask(&mut self, bytes: &mut Bytes) {
        let path = path(bytes.byte());
        let horizon = bytes.horizon();
        let mut excluded = HashSet::new();
        for _ in 0..2 {
            excluded.extend(self.nth(bytes.byte()).map(|it| self.announced[it].1));
        }
        let identity = identity(bytes.byte());
        let shared = self.producer.shared.clone();
        let table = &shared.lock().routes;
        self.word("best");
        self.route(
            table
                .best_route(&path, horizon, &HashSet::new(), |_| true)
                .map(|it| it.id),
        );
        self.route(
            table
                .best_route(&path, horizon, &excluded, |_| true)
                .map(|it| it.id),
        );
        self.word("of");
        let best = table
            .best_of(&path, horizon, &excluded, &identity)
            .map(|it| it.id);
        self.route(best);
        self.word("others");
        for route in table.ranked(&path, horizon, &excluded, &identity) {
            if Some(route.id) != best {
                self.route(Some(route.id));
            }
        }
        let (mut covers, mut place) = (0u64, 1u64);
        for (_, id, _, _) in &self.announced {
            covers = covers.saturating_add(bit(table.covers(&path, *id), place));
            place = place.wrapping_mul(3);
        }
        self.put("covers", covers);
        let absent = bit(table.absent(&path, horizon, None), 1)
            | bit(table.absent(&path, horizon, Some(&identity)), 2);
        self.put("absent", absent);
        for peer in 1..5 {
            let hides = table
                .nodes(&path)
                .any(|entries| entries.hides_from(&hop(peer)));
            self.put("hides", bit(hides, 1));
        }
    }
}

/// What moq's origin does by a script, with the port beside it or not.
pub fn real(script: &[u8], is_beside: bool) -> String {
    IS_ON.set(is_beside);
    crate::model::front_parity::set_beside(is_beside);
    IS_MIGRATING.set(false);
    fronts_twin::HEARD.set(Some(Vec::new()));
    let tokens = crate::auth::Handle::new();
    let tokens: Vec<_> = (0..6u8)
        .map(|it| tokens.add(vec![it]).expect("a token"))
        .collect();
    let mut bytes = Bytes {
        rest: script[1..].iter(),
        tokens: &tokens,
    };
    let mut runner = Runner::new(script[0] % 2 == 1, &tokens);
    while bytes.rest.len() > 0 {
        runner.step(&mut bytes);
        runner.text.push('\n');
    }
    fronts_twin::HEARD.set(None);
    runner.text
}

/// Goes on with a script that is mostly about what judges.
fn judged(mut script: Vec<u8>, path: u8, below: &mut dyn FnMut(u64) -> u64) -> Vec<u8> {
    let any = |below: &mut dyn FnMut(u64) -> u64| below(256) as u8;
    // A stream, which a session or a broadcast serves wholly, and which costs nothing to look at.
    let route = |script: &mut Vec<u8>, stream: u8, price: u8, below: &mut dyn FnMut(u64) -> u64| {
        script.extend([
            0,
            path,
            stream,
            0,
            0,
            price,
            5 * below(4) as u8,
            1 + below(2) as u8,
            0,
            0,
        ]);
        script.extend([[8, 24, 24, 32][below(4) as usize], 0]);
    };
    let what = below(4);
    let stream = below(3) as u8;
    if what > 1 {
        route(&mut script, stream, 0, below);
        for _ in 0..1 + below(3) {
            route(
                &mut script,
                (stream + 1 + below(3) as u8) % 5,
                1 + below(3) as u8,
                below,
            );
        }
        script.extend([
            15,
            0,
            path,
            stream,
            15,
            1,
            0,
            0,
            0,
            any(below),
            15,
            3,
            0,
            1,
            15,
            4,
            0,
            0,
            13,
            0,
            200,
        ]);
    } else {
        script.extend([15, 8, any(below), any(below), 15, 13, 15, 14, 15, 16, 0]);
    }
    let steps: &[u8] = match what {
        0 => &[
            6, 6, 6, 8, 9, 9, 9, 9, 9, 10, 10, 10, 11, 11, 12, 13, 14, 15, 15, 15,
        ],
        1 => &[16, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18, 18],
        // The rival goes on, and the stream doesn't.
        2 => &[4, 4, 4, 4, 4, 4, 5, 5, 6, 6, 6, 6, 6],
        _ => &[0, 1, 1, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 6, 6, 6],
    };
    for _ in 0..4 + below(60) {
        match below(if what == 2 { 40 } else { 10 }) {
            0 if what > 1 => match below(8) {
                0..=2 => route(&mut script, below(5) as u8, below(4) as u8, below),
                3 | 4 => script.extend([5, any(below), any(below)]),
                5 => script.extend([4, any(below)]),
                6 => script.extend([14, any(below)]),
                _ => script.extend([6, path, any(below), any(below)]),
            },
            1 | 2 if what > 1 => script.extend([13, any(below), 64 + below(128) as u8]),
            _ => {
                let step = steps[below(steps.len() as u64) as usize];
                script.extend([15, step]);
                match step {
                    0 => script.extend([path, below(5) as u8]),
                    1 => script.extend([
                        any(below),
                        if below(4) == 0 { any(below) } else { 0 },
                        0,
                        any(below),
                    ]),
                    3 => script.extend([any(below), if below(3) == 0 { any(below) } else { 0 }]),
                    4 | 5 if what == 2 => script.extend([0, 1].iter().take(6 - usize::from(step))),
                    6 if what == 2 => script.push(3 + below(3) as u8),
                    2 | 5 | 6 | 11 | 16 => script.push(any(below)),
                    4 | 8 | 10 | 12 | 17 | 18 => script.extend([any(below), any(below)]),
                    9 => script.extend([any(below), any(below), any(below)]),
                    15 => script.extend([any(below), any(below), any(below), any(below)]),
                    _ => {}
                }
            }
        }
    }
    script
}

/// Makes up a script. `below` gives a random number.
pub fn script(below: &mut dyn FnMut(u64) -> u64) -> Vec<u8> {
    let mut script = vec![128 + below(2) as u8];
    // Few paths, or none of the routes would meet.
    let paths: Vec<u8> = (0..1 + below(3)).map(|_| below(8) as u8).collect();
    let is_tame = below(2) == 0;
    // Some have many listings, and others many fronts.
    let ops: &[u8] = match below(3) {
        0 => &[0, 0, 0, 0, 0, 3, 3, 3, 4, 5, 5, 6, 7, 8, 9, 9, 9, 10],
        1 => &[0, 0, 0, 3, 3, 4, 5, 6, 11, 11, 11, 11, 12, 13, 13, 13, 14],
        _ => &[
            0, 0, 0, 0, 3, 3, 3, 4, 5, 5, 6, 7, 8, 9, 9, 10, 11, 11, 11, 12, 13, 13, 14,
        ],
    };
    if below(4) == 0 {
        return judged(script, paths[0], below);
    }
    for _ in 0..4 + below(50) {
        let op = ops[below(ops.len() as u64) as usize];
        script.push(op);
        let any = |below: &mut dyn FnMut(u64) -> u64| below(256) as u8;
        if matches!(op, 0 | 6 | 7 | 10 | 11) {
            script.push(paths[below(paths.len() as u64) as usize]);
        }
        let left = match op {
            0 => 10,
            3 => 8,
            4 | 10 | 12 | 14 => 1,
            5 | 6 | 9 | 13 => 2,
            8 => 8,
            11 => 4,
            _ => 5,
        };
        let from = script.len();
        for _ in 0..left {
            script.push(any(below));
        }
        // Most listings show much.
        if op == 8 && is_tame {
            script[from] = [0, 0, 1, paths[0]][below(4) as usize];
            script[from + 1] |= 1 << paths[0];
            script[from + 3] = 0;
            script[from + 4] = [0, 0, 0, 48][below(4) as usize];
            script[from + 6] = 0;
            script[from + 7] %= 64;
        }
        // Most requests see all routes, and name no stream.
        if op == 11 && below(3) > 0 {
            script[from] = 0;
            script[from + 1] = 0;
            script[from + 3] |= if is_tame { 8 } else { 0 };
        }
        // Most sessions serve all that they announce.
        if op == 0 && is_tame {
            script[from + 7] = 0;
            script[from + 8] = [8, 16, 24, 24][below(4) as usize];
            script[from + 9] = 0;
        }
    }
    script
}
