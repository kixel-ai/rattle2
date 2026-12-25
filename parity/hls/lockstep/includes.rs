//! The port's includes beside those of a broadcast: they hear of the same events, and have to give the same answers to every request.
//! A child of moq-hls's `export/include.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Poll;

use hang::catalog::Include;

use super::super::log::{count, same};
use super::{Current, Entry, Kind, Lookup, Producer, Rendition};

#[path = "random_includes.rs"]
mod random;

/// The includes that a follower or a rendition is of. One that starts anew under the same name is another.
#[derive(Clone, Default)]
pub(super) struct Name {
    name: String,
    start: u64,
}

#[derive(Default)]
pub(super) struct Beside(Mutex<Port>);

struct Port {
    includes: port::Includes,
    starts: u64,
    /// The include that is being followed, for its follower to know.
    starting: Name,
    held: BTreeMap<String, Held>,
}

/// What the port was told of an include.
#[derive(Default)]
struct Held {
    start: u64,
    reading: Option<port::Reading>,
    shares: BTreeMap<Vec<u8>, port::Share>,
}

impl Default for Port {
    fn default() -> Self {
        Self::new(false)
    }
}

/// How the port names a rendition of an include. Any name of its own does.
fn key(kind: Kind, name: &str) -> Vec<u8> {
    format!("{}/{name}", kind.as_str()).into()
}

fn share(rendition: &Rendition, catalog: port::Phase) -> port::Share {
    let has_media = match rendition.poll_resolved(&kio::Waiter::noop()) {
        Poll::Ready(has_media) => Some(has_media),
        Poll::Pending => None,
    };
    let offer = rendition.port_offer(catalog);
    let share = offer.share(has_media);
    let what = match (share, has_media) {
        (port::Share::In, _) => "it can be listed",
        (port::Share::Asked, _) => "that isn't known",
        (port::Share::Out, Some(false)) if offer.is_awaited() => "its broadcast can't be had",
        (port::Share::Out, _) => "it can't be listed",
    };
    count("what a rendition is to those that include it", what);
    share
}

impl Port {
    fn new(is_named: bool) -> Self {
        Self {
            includes: port::Includes::new(is_named),
            starts: 0,
            starting: Name::default(),
            held: BTreeMap::new(),
        }
    }

    fn on(&mut self, at: &Name, event: port::Event) {
        // moq-hls stops the follower of an include that is gone, which the port leaves to its caller.
        if let Some(held) = self.held.get_mut(&at.name)
            && held.start == at.start
        {
            if let port::Event::Online { .. } = event {
                held.reading = None;
                held.shares.clear();
            }
            self.includes.on(at.name.as_bytes(), event);
        }
    }

    /// Tells the port what changed about the catalogs of the includes and their renditions, one by one.
    fn go_on(&mut self, entries: &BTreeMap<String, Entry>) {
        for (name, entry) in entries {
            let current = entry.current.read();
            let Current::Online(identity) = &*current else {
                continue;
            };
            let held = self.held.get_mut(name).expect("the port has it");
            let (reading, renditions) = identity.renditions.port_reading();
            if held.reading != Some(reading) {
                held.reading = Some(reading);
                self.includes
                    .on(name.as_bytes(), port::Event::Reads(reading));
            }
            let catalog = identity.renditions.port_catalog();
            let mut shares = BTreeMap::new();
            for it in renditions {
                shares.insert(key(it.kind, &it.name), share(&it, catalog));
            }
            let all: BTreeSet<_> = held.shares.keys().chain(shares.keys()).cloned().collect();
            for key in all {
                let share = shares.get(&key).copied();
                if share != held.shares.get(&key).copied() {
                    let event = port::Event::Offers { key, share };
                    self.includes.on(name.as_bytes(), event);
                }
            }
            held.shares = shares;
        }
    }
}

pub(super) fn is_minted(broadcast: &moq_net::broadcast::Consumer) -> bool {
    let identity = broadcast.info().identity.as_ref();
    identity.is_none_or(|it| it.is_minted())
}

fn online(is_minted: bool, current: &Current) -> port::Event {
    let token = match current {
        Current::Online(identity) => identity.id.as_bytes().to_vec(),
        // It was refused, so nothing names it.
        _ => Vec::new(),
    };
    port::Event::Online { token, is_minted }
}

impl Beside {
    pub(super) fn new(is_named: bool) -> Arc<Self> {
        Arc::new(Self(Mutex::new(Port::new(is_named))))
    }

    fn port(&self) -> MutexGuard<'_, Port> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn sync(
        &self,
        includes: &BTreeMap<String, Include>,
        entries: &BTreeMap<String, Entry>,
    ) {
        let mut listing = port::Listing::new();
        let mut kept = BTreeSet::new();
        for (name, include) in includes {
            listing.add(name.clone().into(), include.broadcast.to_string().into());
            if entries.get(name).is_some_and(|it| it.reference == *include) {
                kept.insert(name.clone());
            }
        }
        let port = &mut *self.port();
        let fresh = port.includes.sync(listing);
        let fresh = fresh
            .into_iter()
            .map(|it| String::from_utf8(it).expect("a name"));
        let fresh: BTreeSet<_> = fresh.collect();
        port.held.retain(|name, _| kept.contains(name));
        for name in fresh {
            assert!(!kept.contains(&name), "the port starts {name:?} anew");
            port.starts += 1;
            let start = port.starts;
            let held = Held {
                start,
                ..Default::default()
            };
            port.held.insert(name, held);
        }
    }

    /// moq-hls starts to follow this one.
    pub(super) fn start(&self, name: &str) {
        let port = &mut *self.port();
        let held = port.held.get(name);
        port.starting = Name {
            name: name.to_string(),
            start: held.expect("the port starts it too").start,
        };
    }

    pub(super) fn starting(&self) -> Name {
        self.port().starting.clone()
    }

    /// How it starts, which is without a follower if it needs none.
    pub(super) fn started(&self, current: &Current, source: &moq_mux::Source) {
        let port = &mut *self.port();
        let at = port.starting.clone();
        match current {
            Current::Pending => {}
            Current::Failed(_) => port.on(&at, port::Event::Refused),
            _ => port.on(&at, online(is_minted(&source.broadcast()), current)),
        }
    }

    /// A follower heard this.
    pub(super) fn hear(
        &self,
        at: &Name,
        heard: &Poll<Result<Option<moq_net::broadcast::Consumer>, moq_net::Error>>,
        is_synced: impl FnOnce() -> bool,
    ) {
        let unauthorized = moq_net::Error::Stream(moq_net::StreamError::Unauthorized);
        let event = match heard {
            Poll::Pending if is_synced() => port::Event::Unannounced,
            Poll::Pending => port::Event::Asked,
            // `online` has it.
            Poll::Ready(Ok(Some(_))) => return,
            Poll::Ready(Ok(None)) | Poll::Ready(Err(moq_net::Error::Closed)) => {
                port::Event::Offline
            }
            Poll::Ready(Err(err)) if err.to_string() == unauthorized.to_string() => {
                port::Event::Refused
            }
            Poll::Ready(Err(_)) => port::Event::Unrouted,
        };
        let what = match event {
            port::Event::Unannounced => "nothing serves it",
            port::Event::Asked => "asked again",
            port::Event::Offline => "its publisher left",
            port::Event::Refused => "refused",
            _ => "not routed",
        };
        count("an include", what);
        self.port().on(at, event);
    }

    pub(super) fn online(&self, at: &Name, is_minted: bool, current: &Current) {
        count("an include", "a publisher");
        self.port().on(at, online(is_minted, current));
    }

    pub(super) fn end(&self) {
        let port = &mut *self.port();
        port.includes.end();
        port.held.clear();
    }
}

impl Producer {
    /// How many includes are how far, which both have to say.
    pub(in super::super) fn port_counts(&self) -> port::Included {
        let state = self.state.read();
        let port = &mut *self.context.beside.port();
        port.go_on(&state.entries);
        let counts = port.includes.counts();
        let real = state.settling.poll(&kio::Waiter::noop());
        let real = port::Included {
            all: state.entries.len() as u64,
            pending: real.pending as u64,
            offline: real.offline as u64,
            listable: real.listable as u64,
        };
        same("how many includes are how far", &real, &counts);
        counts
    }

    pub(super) fn same_advertised(&self, listable: bool, real: &Poll<bool>) {
        let counts = self.port_counts();
        let port = match counts.is_awaited(listable) {
            true => Poll::Pending,
            false => Poll::Ready(counts.all > 0),
        };
        same("whether the includes are settled", real, &port);
        count(
            "whether the includes are settled",
            match real {
                Poll::Pending if counts.pending > 0 => "one isn't known",
                Poll::Pending => "one may come",
                Poll::Ready(false) => "there are none",
                Poll::Ready(true) if counts.listable > 0 => "one can be listed",
                Poll::Ready(true) => "none can be listed",
            },
        );
    }

    pub(super) fn same_listed(&self, real: &[(Arc<Rendition>, String, String)]) {
        let state = self.state.read();
        let port = &mut *self.context.beside.port();
        port.go_on(&state.entries);
        let mut listed = Vec::new();
        for (name, held) in &port.held {
            let lists = |key: &&Vec<u8>| port.includes.lists(name.as_bytes(), key);
            let all = held.shares.keys().filter(lists);
            listed.extend(all.map(|it| (name.clone(), it.clone())));
        }
        let real = real.iter();
        let mut real: Vec<_> = real
            .map(|(it, _, id)| (id.clone(), key(it.kind, &it.name)))
            .collect();
        real.sort();
        same("which renditions of includes are listed", &real, &listed);
        let any = if real.is_empty() { "none" } else { "some" };
        count("which renditions of includes are listed", any);
    }

    pub(super) fn same_lookup(
        &self,
        at: &super::super::route::Include,
        kind: Kind,
        name: &str,
        real: &Poll<crate::Result<Lookup>>,
    ) {
        let state = self.state.read();
        let port = &mut *self.context.beside.port();
        port.go_on(&state.entries);
        let (id, token) = (at.id.as_bytes(), at.token.as_bytes());
        let port = port.includes.look_up(id, token, &key(kind, name));
        let (real, end) = match real {
            Poll::Pending => (port::Lookup::Wait, "nothing yet"),
            Poll::Ready(Err(_)) => (port::Lookup::Refused, "refused"),
            Poll::Ready(Ok(Lookup::Ended)) => (port::Lookup::Ended, "over"),
            Poll::Ready(Ok(Lookup::Unknown)) => (port::Lookup::Unknown, "unknown"),
            Poll::Ready(Ok(Lookup::Found(_))) => (port::Lookup::Found, "found"),
        };
        same("a rendition of an include", &real, &port);
        count("a rendition of an include", end);
    }
}
