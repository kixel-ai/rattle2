//! Our table of routes beside moq-net's own, whatever changes that one: moq's tests or our scripts. `patch.sh` adds this to moq-net's module
//! `origin`, gives `RouteTable` a `Twin`, and renames what this file has by the old name.
//!
//! Each change goes to the port too, and leaves both with the same routes. Whatever moq asks its table, the port is asked as well.

use std::sync::atomic::{AtomicBool, Ordering};

use ::port::{Limits, Origin, Routes, Server, State, Told, Sight, End};

use super::*;

/// Whether the port runs at all. Not while we record what moq does by itself.
pub static IS_ON: AtomicBool = AtomicBool::new(true);

/// The port, and whether it is up to date. Some of moq's tests change a table by hand, and then the port knows nothing of it.
#[derive(Default)]
pub struct Twin {
	routes: Option<Routes>,
	is_paused: bool,
}

fn node(of: Option<crate::route::NodeName>) -> Option<(u64, bool)> {
	of.map(|it| (it.relay.get(), it.marked))
}

fn sight(of: Horizon) -> Sight {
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

fn named(identity: &Identity) -> (&str, bool) {
	(identity.as_str(), identity.is_minted())
}

fn texts(paths: &[Path]) -> Vec<String> {
	paths.iter().map(|it| it.as_str().to_string()).collect()
}

/// What an update says: the port counts by itself how far below its announcement the route is filed.
fn told(entry: &RouteEntry) -> Told {
	Told {
		identity: entry.identity.as_str().to_string(),
		is_minted: entry.identity.is_minted(),
		epoch: entry.epoch,
		hops: entry.hops.iter().map(|it| it.id()).collect(),
		cost: entry.cost.value(),
		// Only a listing tells this one, and that has its own number for each.
		auth: None,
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
	fn port(&self) -> Option<&Routes> {
		if self.twin.is_paused || !IS_ON.load(Ordering::Relaxed) {
			return None;
		}
		(self.twin.routes.as_ref()).filter(|it| it.len() == self.len)
	}

	/// Both have the same routes at this prefix.
	fn settle(&mut self, prefix: &Path) {
		self.twin.is_paused = false;
		if let Some(port) = self.port() {
			let ours = port.at(prefix.as_str()).expect("a path");
			let theirs: Vec<_> = self.node(prefix).into_iter().flat_map(Entries::iter).map(state).collect();
			assert_eq!(ours, theirs, "the routes at {prefix}");
		}
	}

	pub(super) fn announced(&mut self, prefix: &Path, id: u64) {
		if IS_ON.load(Ordering::Relaxed) && (self.twin.routes.is_some() || self.len == 1) {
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
				link: match entry.link {
					Link::Local => ::port::Link::Local,
					Link::Peer => ::port::Link::Peer,
					Link::Upstream => ::port::Link::Upstream,
				},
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
			let told = told(entry);
			let port = self.twin.routes.get_or_insert_with(Routes::new);
			let ours = port.announce(prefix.as_str(), told, limits, origin);
			assert_eq!(ours, Some(id), "the route's id");
		}
		self.settle(prefix);
	}

	pub(super) fn updated(&mut self, prefix: &Path, id: u64) {
		let told = told(self.entry(prefix, id).expect("a route"));
		if let Some(port) = &mut self.twin.routes {
			assert!(port.update(id, told));
		}
		self.settle(prefix);
	}

	pub(super) fn withdrew(&mut self, prefix: &Path, id: u64) {
		if let Some(port) = &mut self.twin.routes {
			assert!(port.withdraw(id));
		}
		self.settle(prefix);
	}

	pub(super) fn retracted(&mut self, entry: &RouteEntry, how: Retract) {
		if let Some(port) = &mut self.twin.routes {
			let why = match how {
				Retract::Lost => End::Lost,
				Retract::Ended => End::Ended,
				Retract::Withdrawn => End::Withdrawn,
				Retract::Retired { ended } => End::Retired { has_ended: ended },
			};
			assert!(port.retract(entry.id, why));
		}
		self.settle(&entry.prefix);
	}

	pub(super) fn demotes(&mut self, path: &Path, silent: &Identity, live: &Identity) {
		if let Some(port) = &mut self.twin.routes {
			assert_eq!(port.demote(path.as_str(), named(silent), named(live)), Some(true));
		}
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
		if let Some(port) = self.port().filter(|_| is_whole) {
			let excluded: Vec<u64> = excluded.iter().copied().collect();
			let ours = port.best(path.as_str(), sight(horizon), &excluded).expect("a path");
			assert_eq!(ours, theirs.map(|it| it.id), "the best route of {path} for {horizon:?}");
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
		if let Some(port) = self.port() {
			let excluded: Vec<u64> = excluded.iter().copied().collect();
			let ours = port.best_of(path.as_str(), sight(horizon), &excluded, named(identity)).expect("a path");
			assert_eq!(ours, theirs.map(|it| it.id), "the best route of {path} by {identity} for {horizon:?}");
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
		if let Some(port) = self.port() {
			let excluded: Vec<u64> = excluded.iter().copied().collect();
			let ours = port.others(path.as_str(), sight(horizon), &excluded, named(identity)).expect("a path");
			let ids: Vec<u64> = theirs.iter().map(|it| it.id).collect();
			assert_eq!(ours, ids, "the routes of {path} by {identity} for {horizon:?}");
		}
		theirs
	}

	pub(super) fn covers(&self, path: &Path, id: u64) -> bool {
		let theirs = self.covers_alone(path, id);
		if let Some(port) = self.port() {
			assert_eq!(port.covers(path.as_str(), id), Some(theirs), "whether {id} covers {path}");
		}
		theirs
	}

	pub(super) fn absent(&self, path: &Path, horizon: Horizon, identity: Option<&Identity>) -> bool {
		let theirs = self.absent_alone(path, horizon, identity);
		if let Some(port) = self.port() {
			let ours = port.is_absent(path.as_str(), sight(horizon), identity.map(named));
			assert_eq!(ours, Some(theirs), "whether {path} is absent for {horizon:?}");
		}
		theirs
	}
}
