//! What our port decides about fronts, beside moq-net's own: which one serves a request, what each reads of the table, and which answers
//! count. `patch.sh` adds this to moq-net's module `origin`, calls it from `lookup_inner`, and renames what this file has by the old name.

use std::cell::RefCell;

use ::port::{Miss, Seat, Way};

use super::table_twin::{link, named, open, sight};
use super::*;

thread_local! {
    /// The other routes that each front of a script has heard of last.
    pub(super) static HEARD: RefCell<Option<Vec<(kio::Consumer<PendingFront>, Vec<u64>)>>> = const { RefCell::new(None) };
}

/// The other routes that this front of a script has heard of last.
pub(super) fn heard(request: &kio::Consumer<PendingFront>) -> Vec<u64> {
    HEARD.with_borrow(|all| {
        let it = all.iter().flatten().find(|(it, _)| it.is_clone(request));
        it.map_or_else(Vec::new, |(_, routes)| routes.clone())
    })
}

fn number(
    fronts: &[(u64, kio::Weak<PendingFront>)],
    request: &kio::Producer<PendingFront>,
) -> Option<u64> {
    let is_it = |it: &kio::Weak<PendingFront>| it.upgrade().is_some_and(|it| it.is_clone(request));
    Some(fronts.iter().find(|(_, it)| is_it(it))?.0)
}

/// Whether nothing here can serve the path, which decides how a request misses.
pub(super) fn missed(ours: &Option<Seat>, is_absent: bool) -> bool {
    let theirs = Seat::Nobody(if is_absent {
        Miss::Absent
    } else {
        Miss::Unroutable
    });
    assert_eq!(
        ours.unwrap_or(theirs),
        theirs,
        "why nothing serves a request"
    );
    is_absent
}

pub(super) fn refused(ours: &Option<Seat>) {
    let theirs = Seat::Nobody(Miss::Refused);
    assert_eq!(
        ours.unwrap_or(theirs),
        theirs,
        "a request that a handler refuses"
    );
}

impl RouteTable {
    /// Which front the port has for a request.
    pub(super) fn seat(
        &self,
        path: &Path,
        by: &Consumer,
        identity: Option<&Identity>,
        is_peer: bool,
    ) -> Option<Seat> {
        let mut port = self.port()?;
        let seat = port.routes.as_mut()?.request(
            path.as_str(),
            sight(by.horizon),
            link(by.link),
            identity.map(named),
            is_peer,
        );
        Some(seat.expect("a path"))
    }

    /// The request joined this front.
    pub(super) fn shared(&self, ours: &Option<Seat>, request: &kio::Producer<PendingFront>) {
        let port = &mut *open(&self.twin.port);
        match (number(&port.fronts, request), ours) {
            (Some(theirs), Some(ours)) => assert_eq!(
                *ours,
                Seat::Shared(theirs),
                "the front that a request joins"
            ),
            // It is from before the port heard of every change.
            (None, Some(Seat::New(ours))) => port
                .routes
                .as_mut()
                .expect("it answered")
                .front_ended(*ours),
            _ => {}
        }
    }

    pub(super) fn minted(&self, ours: &Option<Seat>, request: &kio::Producer<PendingFront>) {
        match ours {
            Some(Seat::New(id)) => open(&self.twin.port)
                .fronts
                .push((*id, request.downgrade())),
            Some(ours) => panic!("moq has a new front, and the port {ours:?}"),
            None => {}
        }
    }
}

impl FrontServe {
    /// What the port answers about this front, if it knows it and has heard of every change.
    fn ask_port<T>(&self, ask: impl FnOnce(&mut ::port::Routes, u64, &[u64]) -> T) -> Option<T> {
        let table = self.shared.read();
        let mut port = table.routes.port()?;
        let id = number(&port.fronts, &self.request)?;
        let excluded: Vec<u64> = self.front.excluded_routes().iter().copied().collect();
        Some(ask(port.routes.as_mut()?, id, &excluded))
    }

    fn left(&self) {
        let table = self.shared.read();
        let port = &mut *open(&table.routes.twin.port);
        if let Some(id) = number(&port.fronts, &self.request) {
            port.fronts.retain(|(it, _)| *it != id);
            port.routes
                .as_mut()
                .expect("it has a front")
                .front_ended(id);
        }
    }

    /// The front hears of its other routes.
    pub(super) fn heard_there(&self) {
        HEARD.with_borrow_mut(|all| {
            let Some(all) = all else {
                return;
            };
            let request = self.request.consume();
            all.retain(|(it, _)| !it.is_clone(&request));
            all.push((
                request,
                self.alternates.0.iter().map(|it| it.route).collect(),
            ));
        });
    }

    pub(super) fn ended_there(&self) {
        self.left();
    }

    /// Another source serves the front, or none.
    pub(super) fn serves_there(&self, source: Option<u64>) {
        let run = source.and_then(|it| self.identities.get(&it));
        let table = self.shared.read();
        let port = &mut *open(&table.routes.twin.port);
        if let Some(id) = number(&port.fronts, &self.request) {
            let run =
                run.map(|(identity, epoch)| (identity.as_str(), identity.is_minted(), *epoch));
            assert!(
                port.routes
                    .as_mut()
                    .expect("it has a front")
                    .serves(id, run)
            );
        }
    }

    pub(super) fn select(&mut self) -> Event {
        let before = self.front.excluded_routes().clone();
        let ours =
            self.ask_port(|routes, id, excluded| routes.read(id, excluded).expect("a front"));
        let event = self.select_alone();
        let Event::Selected {
            best, superseded, ..
        } = &event
        else {
            return event;
        };
        if let Some(ours) = ours {
            let plain = |it: &Candidate| (it.route, it.local, it.carried, it.claim, it.draining);
            let our = |it: &::port::Candidate| {
                (
                    it.route,
                    it.is_local,
                    it.is_carried,
                    it.is_claim,
                    it.is_draining,
                )
            };
            assert_eq!(
                ours.best.as_ref().map(our),
                best.as_ref().map(plain),
                "the best route of {}",
                self.path
            );
            assert_eq!(
                ours.is_superseded, *superseded,
                "whether another stream has {}",
                self.path
            );
            let after = self.front.excluded_routes();
            let gone: BTreeSet<u64> = before
                .iter()
                .filter(|it| !after.contains(it))
                .copied()
                .collect();
            assert_eq!(
                ours.gone.into_iter().collect::<BTreeSet<_>>(),
                gone,
                "the routes gone from {}",
                self.path
            );
            if self.front.standby() {
                let theirs = self
                    .alternates
                    .1
                    .as_ref()
                    .map(|it| it.iter().map(plain).collect::<Vec<_>>());
                let ours = ours.others.map(|it| it.iter().map(our).collect::<Vec<_>>());
                // moq says so again until the front has heard of it, which it has by its next reading.
                assert_eq!(ours, theirs, "the other routes of {}", self.path);
            }
        }
        if best.is_none() && !self.front.waiting() {
            self.left();
        }
        event
    }

    pub(super) fn standing(&self, route: u64) -> bool {
        let theirs = self.standing_alone(route);
        let ours = self.ask_port(|routes, id, excluded| routes.is_best(id, route, excluded));
        assert_eq!(
            ours.unwrap_or(theirs),
            theirs,
            "whether {route} is the best for {}",
            self.path
        );
        theirs
    }

    pub(super) fn stale(&self, route: u64, asked: &(Identity, u64)) -> bool {
        let theirs = self.stale_alone(route, asked);
        let ours = self.ask_port(|routes, id, excluded| {
            routes.is_late(id, route, named(&asked.0), asked.1, excluded)
        });
        assert_eq!(
            ours.map_or(theirs, |it| it.expect("an identity")),
            theirs,
            "whether {route} answers {} late",
            self.path
        );
        theirs
    }

    pub(super) fn alternate_stale(&self, route: u64, asked: &(Identity, u64)) -> bool {
        let theirs = self.alternate_stale_alone(route, asked);
        let ours = self.ask_port(|routes, id, _| routes.is_other_late(id, route, named(&asked.0)));
        assert_eq!(
            ours.map_or(theirs, |it| it.expect("an identity")),
            theirs,
            "whether {route} answers {} late",
            self.path
        );
        theirs
    }

    pub(super) fn ask(&self, route: u64) -> Ask {
        let ours = self
            .ask_port(|routes, id, _| routes.ask(id, route))
            .flatten();
        let theirs = self.ask_alone(route);
        if let Some(ours) = ours {
            // A session or a handler that has gone refuses for itself.
            let is_same = match &theirs {
                Ask::Missing => ours == Way::Gone,
                Ask::Source(..) => matches!(ours, Way::Broadcast | Way::Server),
                Ask::Pending(_) => ours == Way::Server,
                Ask::Refused => matches!(ours, Way::Refused | Way::Server),
            };
            assert!(is_same, "how {} asks {route}: {ours:?}", self.path);
        }
        theirs
    }
}
