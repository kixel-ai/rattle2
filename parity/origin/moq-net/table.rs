//! Our table of routes and its listings beside moq-net's own, whatever changes those: moq's tests or our scripts. `patch.sh` adds this to
//! moq-net's module `origin`, gives `RouteTable` and `OriginConsumerState` a twin, and renames what this file has by the old name.
//!
//! Each change goes to the port too, and leaves both with the same routes. Whatever moq asks its table, the port is asked as well, and
//! whatever a listing hands out, so does the port's.

use std::cell::Cell;

use ::port::{
    Bounds, Change, End, Limits, Origin, Phase, Reach, Routes, Server, Sight, State, Told,
};

use super::*;

thread_local! {
    /// Whether the port runs on this thread. Not while we record what moq does by itself.
    pub static IS_ON: Cell<bool> = const { Cell::new(true) };

    /// Whether moq lets a claim of moq-lite-07 take the place of a route over older links. Our scripts turn that off.
    pub static IS_MIGRATING: Cell<bool> = const { Cell::new(true) };
}

pub(super) fn is_migrating() -> bool {
    IS_MIGRATING.get()
}

/// The port, which one origin shares with its listings.
#[derive(Default)]
pub(super) struct Port {
    /// Some of moq's tests change a table by hand, which the port knows nothing of. There it isn't, or has another number of routes.
    pub(super) routes: Option<Routes>,
    /// Each credential's number.
    credentials: Vec<crate::auth::CredentialRef>,
    /// The port's number for each snapshot.
    awaited: HashMap<u64, u64>,
    /// The port's number for each front.
    pub(super) fronts: Vec<(u64, kio::Weak<PendingFront>)>,
}

pub(super) type Shared = Arc<std::sync::Mutex<Port>>;

/// The port, and whether moq is in the middle of a change.
#[derive(Default)]
pub struct Twin {
    pub(super) port: Shared,
    is_paused: bool,
}

/// The port's listing beside a listing.
pub struct ListTwin {
    port: Shared,
    list: u64,
}

/// No limit is in moq's way.
fn new() -> Routes {
    Routes::new(Bounds {
        fronts: usize::MAX,
        has_standby: true,
    })
}

pub(super) fn open(port: &Shared) -> std::sync::MutexGuard<'_, Port> {
    port.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Port {
    fn number(&mut self, credential: Option<&crate::auth::Credential>) -> Option<u64> {
        let credential = credential?;
        let index = self
            .credentials
            .iter()
            .position(|it| it.is(credential))
            .unwrap_or_else(|| {
                self.credentials.push(credential.downgrade());
                self.credentials.len() - 1
            });
        Some(index as u64)
    }
}

fn node(of: Option<crate::route::NodeName>) -> Option<(u64, bool)> {
    of.map(|it| (it.relay.get(), it.marked))
}

pub(super) fn sight(of: Horizon) -> Sight {
    Sight {
        exclude: of.exclude.map(Hop::id),
        is_local: of.local,
        is_upstream: of.upstream,
        max_hops: of.max_hops.map(NonZeroUsize::get),
        is_own: of.node == NodeFilter::Own,
        node: match of.node {
            NodeFilter::Route { node: it } => node(Some(it)),
            NodeFilter::Any | NodeFilter::Own => None,
        },
    }
}

pub fn named(identity: &Identity) -> (&str, bool) {
    (identity.as_str(), identity.is_minted())
}

fn texts(paths: &[Path]) -> Vec<String> {
    paths.iter().map(|it| it.as_str().to_string()).collect()
}

/// What an update says: the port counts by itself how far below its announcement the route is filed.
fn told(entry: &RouteEntry, auth: Option<u64>) -> Told {
    Told {
        identity: entry.identity.as_str().to_string(),
        is_minted: entry.identity.is_minted(),
        epoch: entry.epoch,
        hops: entry.hops.iter().map(|it| it.id()).collect(),
        cost: entry.cost.value(),
        auth,
        via: entry.via.id(),
        peer: entry.peer_node.map(|it| it.get()),
        node: node(entry.node),
        is_primary: entry.lane.primary,
        lowest: entry.lane.priority,
        above: usize::from(entry.lane.above.saturating_sub(entry.below)),
        showing: entry.lane.lifecycle,
        is_draining: entry.draining,
        is_available: entry.available,
        is_marked: entry.marked,
    }
}

fn state(entry: &RouteEntry) -> State {
    State {
        id: entry.id,
        since: entry.since,
        is_shown: entry.advertised,
        is_stale: entry.stale,
        is_retired: entry.retired,
    }
}

impl Twin {
    /// moq's table is about to change in several steps, between which it asks itself.
    pub(super) fn pause(&mut self) {
        self.is_paused = true;
    }
}

impl RouteTable {
    /// The port, if it has heard of every change.
    pub(super) fn port(&self) -> Option<std::sync::MutexGuard<'_, Port>> {
        if self.twin.is_paused || !IS_ON.get() {
            return None;
        }
        let port = open(&self.twin.port);
        let is_current = port.routes.as_ref().is_some_and(|it| it.len() == self.len);
        is_current.then_some(port)
    }

    /// What the port answers, if it has heard of every change.
    fn ask<T>(&self, ask: impl FnOnce(&Routes) -> Option<T>) -> Option<T> {
        let port = self.port()?;
        Some(ask(port.routes.as_ref()?).expect("a path"))
    }

    /// Tells the port, if there is one.
    fn tell(&self, tell: impl FnOnce(&mut Routes)) {
        if let Some(routes) = &mut open(&self.twin.port).routes {
            tell(routes);
        }
    }

    /// Both have the same routes at this prefix.
    fn settle(&mut self, prefix: &Path) {
        self.twin.is_paused = false;
        if let Some(ours) = self.ask(|port| port.at(prefix.as_str())) {
            let theirs: Vec<_> = self
                .node(prefix)
                .into_iter()
                .flat_map(Entries::iter)
                .map(state)
                .collect();
            assert_eq!(ours, theirs, "the routes at {prefix}");
        }
    }

    pub(super) fn announced(&mut self, prefix: &Path, id: u64) {
        let port = self.twin.port.clone();
        let mut port = open(&port);
        if IS_ON.get() && (port.routes.is_some() || self.len == 1) {
            let entry = self.entry(prefix, id).expect("a route");
            let server = match (&entry.server, &entry.source) {
                (Some(server), _) if server.lock().publishing => Server::Handler,
                (Some(_), _) => Server::Session,
                (None, Some(_)) => Server::Broadcast,
                (None, None) => Server::Nobody,
            };
            let origin = Origin {
                below: entry.below.into(),
                server,
                link: link(entry.link),
                priority: entry.priority.value(),
                is_local: entry.local,
                is_shown: entry.advertised,
            };
            let limits = Limits {
                closed: texts(&entry.unserved),
                veiled: texts(&entry.hidden),
                exact: entry.exact.paths().map(texts),
                is_alone: entry.alone,
            };
            let told = told(entry, port.number(entry.auth.as_ref()));
            let routes = port.routes.get_or_insert_with(new);
            let ours = routes.announce(prefix.as_str(), told, limits, origin);
            assert_eq!(ours, Some(id), "the route's id");
        }
        drop(port);
        self.settle(prefix);
    }

    pub(super) fn updated(&mut self, prefix: &Path, id: u64) {
        let entry = self.entry(prefix, id).expect("a route");
        let auth = open(&self.twin.port).number(entry.auth.as_ref());
        let told = told(entry, auth);
        self.tell(|port| assert!(port.update(id, told)));
        self.settle(prefix);
    }

    pub(super) fn withdrew(&mut self, prefix: &Path, id: u64) {
        self.tell(|port| assert!(port.withdraw(id)));
        self.settle(prefix);
    }

    pub(super) fn retracted(&mut self, entry: &RouteEntry, how: Retract) {
        let end = match how {
            Retract::Lost => End::Lost,
            Retract::Ended => End::Ended,
            Retract::Withdrawn => End::Withdrawn,
            Retract::Retired { ended } => End::Retired { has_ended: ended },
        };
        self.tell(|port| assert!(port.retract(entry.id, end)));
        self.settle(&entry.prefix);
    }

    pub(super) fn demotes(&mut self, path: &Path, silent: &Identity, live: &Identity) {
        self.tell(|port| {
            assert_eq!(
                port.demote(path.as_str(), named(silent), named(live)),
                Some(true)
            )
        });
    }

    // ---- What moq asks its table

    pub(super) fn best_route(
        &self,
        path: &Path,
        horizon: Horizon,
        excluded: &HashSet<u64>,
        only: impl Fn(&RouteEntry) -> bool,
    ) -> Option<&RouteEntry> {
        // The port has no filter but its own.
        let is_whole = self.covering(path).all(|it| !it.live() || only(it));
        let theirs = self.best_route_alone(path, horizon, excluded, only);
        let excluded: Vec<u64> = excluded.iter().copied().collect();
        let ours =
            is_whole.then(|| self.ask(|port| port.best(path.as_str(), sight(horizon), &excluded)));
        if let Some(ours) = ours.flatten() {
            assert_eq!(
                ours,
                theirs.map(|it| it.id),
                "the best route of {path} for {horizon:?}"
            );
        }
        theirs
    }

    pub(super) fn best_of(
        &self,
        path: &Path,
        horizon: Horizon,
        excluded: &HashSet<u64>,
        identity: &Identity,
    ) -> Option<&RouteEntry> {
        let theirs = self.best_of_alone(path, horizon, excluded, identity);
        let excluded: Vec<u64> = excluded.iter().copied().collect();
        if let Some(ours) =
            self.ask(|port| port.best_of(path.as_str(), sight(horizon), &excluded, named(identity)))
        {
            assert_eq!(
                ours,
                theirs.map(|it| it.id),
                "the best route of {path} by {identity} for {horizon:?}"
            );
        }
        theirs
    }

    pub(super) fn ranked(
        &self,
        path: &Path,
        horizon: Horizon,
        excluded: &HashSet<u64>,
        identity: &Identity,
    ) -> Vec<&RouteEntry> {
        let theirs = self.ranked_alone(path, horizon, excluded, identity);
        let excluded: Vec<u64> = excluded.iter().copied().collect();
        if let Some(ours) =
            self.ask(|port| port.others(path.as_str(), sight(horizon), &excluded, named(identity)))
        {
            let ids: Vec<u64> = theirs.iter().map(|it| it.id).collect();
            assert_eq!(
                ours, ids,
                "the routes of {path} by {identity} for {horizon:?}"
            );
        }
        theirs
    }

    pub(super) fn covers(&self, path: &Path, id: u64) -> bool {
        let theirs = self.covers_alone(path, id);
        if let Some(ours) = self.ask(|port| port.covers(path.as_str(), id)) {
            assert_eq!(ours, theirs, "whether {id} covers {path}");
        }
        theirs
    }

    pub(super) fn absent(
        &self,
        path: &Path,
        horizon: Horizon,
        identity: Option<&Identity>,
    ) -> bool {
        let theirs = self.absent_alone(path, horizon, identity);
        if let Some(ours) =
            self.ask(|port| port.is_absent(path.as_str(), sight(horizon), identity.map(named)))
        {
            assert_eq!(ours, theirs, "whether {path} is absent for {horizon:?}");
        }
        theirs
    }
}

// ---- Listings

pub(super) fn link(of: Link) -> ::port::Link {
    match of {
        Link::Local => ::port::Link::Local,
        Link::Peer => ::port::Link::Peer,
        Link::Upstream => ::port::Link::Upstream,
    }
}

impl OriginState {
    /// A listing starts. One that reads through a mount has several cursors, and then the port has none.
    pub(super) fn listed(&mut self, id: ConsumerId, is_alone: bool) {
        if !is_alone || !IS_ON.get() {
            return;
        }
        let Some(cursor) = self.cursors.get(&id).filter(|it| it.mount.is_none()) else {
            return;
        };
        let shared = self.routes.twin.port.clone();
        let mut port = open(&shared);
        if self.routes.len == 0 {
            port.routes.get_or_insert_with(new);
        }
        let Some(routes) = port
            .routes
            .as_mut()
            .filter(|it| it.len() == self.routes.len)
        else {
            return;
        };
        let veils = match (&cursor.hidden.include, &cursor.hidden.from) {
            (true, _) => None,
            (false, Some(from)) => Some(vec![from.as_str().to_string()]),
            (false, None) => Some(texts(&cursor.heads)),
        };
        let view = Reach {
            root: cursor.root.as_str().to_string(),
            allowed: cursor
                .allowed
                .iter()
                .map(|it| it.as_str().to_string())
                .collect(),
            sight: sight(cursor.horizon),
            veils,
            is_covering: cursor.covering,
            holes: texts(&cursor.holes),
            exact: cursor.exact.paths().map(texts),
            is_ranked: cursor.ranked,
            is_lookup: cursor.lookup,
        };
        let list = routes.open_list(view).expect("a scope");
        drop(port);
        if let Ok(mut state) = cursor.state.write() {
            state.twin = Some(ListTwin { port: shared, list });
        }
    }

    pub(super) fn unlisted(&self, cursor: &TableCursor) {
        if let Ok(mut state) = cursor.state.write()
            && let Some(ListTwin { port, list }) = state.twin.take()
            && let Some(routes) = &mut open(&port).routes
        {
            routes.close_list(list);
        }
    }

    pub(super) fn awaits(&self, prefix: &Path, snapshot: &SnapshotEntry) {
        let port = &mut *open(&self.routes.twin.port);
        if IS_ON.get() && self.routes.len == 0 {
            port.routes.get_or_insert_with(new);
        }
        if let Some(routes) = &mut port.routes {
            let number = routes
                .await_session(prefix.as_str(), link(snapshot.link))
                .expect("a path");
            port.awaited.insert(snapshot.id, number);
        }
    }

    pub(super) fn landed(&self, id: u64) {
        let port = &mut *open(&self.routes.twin.port);
        if let Some(routes) = &mut port.routes
            && let Some(number) = port.awaited.remove(&id)
        {
            routes.landed(number);
        }
    }
}

impl TableCursor {
    /// moq keeps a claim of moq-lite-07 in the place of a route over older links, until those are gone. The port doesn't, so it leaves
    /// a listing of this node's own claims where that happens.
    pub(super) fn left_where_dominated(&self, routes: &RouteTable, path: &Path) {
        let is_dominated = |entries: &Entries| entries.iter().any(|it| entries.dominated(it));
        if self.horizon.node == NodeFilter::Own
            && routes.nodes(path).any(is_dominated)
            && let Ok(mut state) = self.state.write()
        {
            state.twin = None;
        }
    }
}

impl OriginConsumerState {
    pub(super) fn take_prefix(&mut self, prefix: Path) -> (RouteEvent, bool) {
        let (event, is_lost) = self.take_prefix_alone(prefix);
        if let Some(ListTwin { port, list }) = &self.twin {
            let port = &mut *open(port);
            let RouteEvent {
                kind,
                announce: Announce { prefix, route },
            } = &event;
            let theirs = Change {
                kind: match kind {
                    RouteKind::Start => Phase::Start,
                    RouteKind::Update => Phase::Update,
                    RouteKind::Restart => Phase::Restart,
                    RouteKind::End => Phase::End,
                    RouteKind::Offline => Phase::Offline,
                },
                name: prefix.as_str().to_string(),
                identity: route.identity().as_str().to_string(),
                is_minted: route.identity().is_minted(),
                epoch: route.epoch,
                hops: route.hops.iter().map(|it| it.id()).collect(),
                cost: route.cost.value(),
                auth: port.number(route.auth.as_ref()),
                peer: route.peer_node.map(|it| it.get()),
                node: node(route.node),
                above: route.lane.above.into(),
                is_available: route.available,
                is_draining: route.draining,
                priority: route.lane.priority,
                is_lost,
            };
            let routes = port.routes.as_mut().expect("a listing's port");
            let ours = routes.take(*list, prefix.as_str());
            assert_eq!(ours, Some(theirs), "what the listing says of {prefix}");
            assert_eq!(
                routes.pending(*list),
                self.pending.len(),
                "what is left of the listing"
            );
        }
        (event, is_lost)
    }

    fn is_synced_there(&self) -> Option<(bool, bool)> {
        let ListTwin { port, list } = self.twin.as_ref()?;
        open(port).routes.as_ref()?.is_synced(*list)
    }

    pub(super) fn synced(&self) -> bool {
        let theirs = self.synced_alone();
        assert_eq!(
            self.is_synced_there().map_or(theirs, |(_, it)| it),
            theirs,
            "whether the listing is in sync"
        );
        theirs
    }

    pub(super) fn sources_synced(&self) -> bool {
        let theirs = self.sources_synced_alone();
        assert_eq!(
            self.is_synced_there().map_or(theirs, |(it, _)| it),
            theirs,
            "whether the listing was told all"
        );
        theirs
    }

    pub(super) fn ended_there(&self) {
        if let Some(ListTwin { port, .. }) = &self.twin
            && let Some(routes) = &mut open(port).routes
        {
            routes.end();
        }
    }
}
