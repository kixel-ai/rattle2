//! What the scripts call, by the names that `rattle/moq_wire/src/api.rt` has for the port.
#![allow(
    dead_code,
    unreachable_pub,
    reason = "the port has the same names in public"
)]

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::time::Duration;

use kio::clock::{Deadline, Deadlines};

use crate::coding::{DecodeError, Decoder, Encode, EncodeError, Encoder};
use crate::ietf::cluster::{self, Peer};
use crate::ietf::error::request;
use crate::ietf::{ParameterBytes, ParameterVarInt, object, properties};
use crate::lite::Framing;
use crate::model::object::{Properties, TrackProperties};

pub use kio::clock::{Instant, Wall};
pub use kixel_net::auth::Grant;
pub use kixel_net::path::Relative;
pub use kixel_net::{Identity, NodeId, Path, Prefix, Prefixes, Rate};

pub(crate) use crate::ietf::active_count::{
    from_setup as active_count, into_setup as set_active_count,
};
pub(crate) use crate::ietf::cluster::{link_cost, peer_into_setup as set_peer};
pub(crate) use crate::ietf::error::{
    from_session_code as ietf_session_error, from_stream_code as ietf_stream_error,
    to_session_code as ietf_session_code, to_stream_code as ietf_stream_code,
};
pub(crate) use crate::ietf::flate::{from_setup as flate, into_setup as set_flate};
pub(crate) use crate::ietf::object::{
    check_status, compression, inflated as check_inflated, own_properties, status_defined,
    timestamp_object_id, write, write_with_tie,
};
pub(crate) use crate::ietf::token::{from_setup as token, into_setup as set_token};
pub(crate) use crate::ietf::{Parameters, Version as Draft};
pub(crate) use crate::lite::ietf::{decode_object, decode_state, encode_object};
pub(crate) use crate::lite::{
    Anchor, AnnounceBroadcast, AnnounceEncoder, Applied, Clock, LiveRanges, Policy, Range,
    RangeEdit, RequestSize, Retune, request_parts,
};
pub(crate) use crate::model::{Hop, Hops, InvalidHop};
pub(crate) use crate::setup::Token;
pub(crate) use crate::track::{Order, Position};
pub(crate) use crate::{
    Error, SessionError, StreamError, TimeOverflow, Timescale, Timestamp, Version, Versions,
};
pub(crate) use request::Kind;

pub fn instant(nanos: u64) -> Instant {
    Instant::ZERO.saturating_add(Duration::from_nanos(nanos))
}

pub fn nanos(at: Instant) -> u64 {
    at.saturating_duration_since(Instant::ZERO).as_nanos() as u64
}

pub fn wall(nanos: u64) -> Wall {
    Wall::UNIX_EPOCH.saturating_add(Duration::from_nanos(nanos))
}

pub fn unix_nanos(at: Wall) -> u64 {
    at.saturating_duration_since(Wall::UNIX_EPOCH).as_nanos() as u64
}

pub struct Timers {
    queue: Deadlines,
    all: [Deadline; 3],
}

impl Timers {
    pub fn new(now: Instant) -> Self {
        let queue = Deadlines::new(now);
        let all = std::array::from_fn(|_| Deadline::new(&queue));
        Self { queue, all }
    }

    pub fn now(&self) -> Instant {
        self.queue.now()
    }

    pub fn advance(&mut self, now: Instant) {
        self.queue.advance(now);
    }

    pub fn next(&self) -> Option<Instant> {
        self.queue.next()
    }

    pub fn set(&mut self, index: u8, at: Option<Instant>) {
        self.all[index as usize % 3].set(at);
    }

    pub fn after(&mut self, index: u8, duration: Duration) {
        self.all[index as usize % 3] = Deadline::after(&self.queue, duration);
    }

    pub fn deadline(&self, index: u8) -> Option<Instant> {
        self.all[index as usize].deadline()
    }

    pub fn poll(&mut self, index: u8) -> bool {
        self.all[index as usize]
            .poll(&kio::Waiter::noop())
            .is_ready()
    }

    pub fn finish(self) {}
}

#[derive(Clone, Copy)]
pub struct Keys {
    pub start: u64,
    pub end: u64,
}

impl From<Keys> for std::ops::Range<u64> {
    fn from(keys: Keys) -> Self {
        keys.start..keys.end
    }
}

impl From<std::ops::Range<u64>> for Keys {
    fn from(keys: std::ops::Range<u64>) -> Self {
        Keys {
            start: keys.start,
            end: keys.end,
        }
    }
}

pub struct Gap {
    pub keys: Keys,
    pub since: Option<Instant>,
}

pub struct Change {
    pub revision: u64,
    pub keys: Keys,
}

pub fn grace(max_delay: Duration) -> Duration {
    crate::ledger::grace(max_delay)
}

/// moq-net's, asked as the port is.
pub(crate) struct Ledger(crate::ledger::Ledger);

impl std::ops::Deref for Ledger {
    type Target = crate::ledger::Ledger;

    fn deref(&self) -> &crate::ledger::Ledger {
        &self.0
    }
}

impl std::ops::DerefMut for Ledger {
    fn deref_mut(&mut self) -> &mut crate::ledger::Ledger {
        &mut self.0
    }
}

impl Ledger {
    pub fn new(grace: Duration) -> Self {
        Self(crate::ledger::Ledger::new(grace))
    }

    pub fn proven() -> Self {
        Self(crate::ledger::Ledger::proven())
    }

    pub fn account(&mut self, groups: Keys, now: Instant) {
        self.0.account(groups.into(), now);
    }

    pub fn account_under(&mut self, groups: Keys, began: u64, now: Instant) {
        self.0.account_under(groups.into(), began, now);
    }

    pub fn demand(&mut self, groups: Keys, now: Instant) {
        self.0.demand(groups.into(), now);
    }

    pub fn fold_oldest(&mut self) -> Option<Keys> {
        self.0.fold_oldest().map(Keys::from)
    }

    pub fn covers(&self, groups: Keys) -> bool {
        self.0.covers(groups.into())
    }

    pub fn revision(&self) -> u64 {
        self.0.changes().revision()
    }

    /// The port gives nothing for no keys, where moq-net's iterator may give a range without any.
    pub fn next_accounted(&self, groups: Keys, from: u64) -> Option<Keys> {
        let found = self
            .0
            .accounted(groups.into())
            .find(|it| !it.is_empty() && it.end > from);
        found.map(Keys::from)
    }

    pub fn next_gap(&self, groups: Keys, from: u64) -> Option<Gap> {
        let (keys, since) = self.0.gaps(groups.into()).find(|it| it.0.end > from)?;
        Some(Gap {
            keys: keys.into(),
            since,
        })
    }

    /// moq-net doesn't say at which revision a run changed, so this looks for the last that still gives as many.
    pub fn next_change(&self, revision: u64) -> Option<Change> {
        let changes = self.0.changes();
        let keys = changes.since(revision).next()?;
        let count = changes.since(revision).count();
        let (mut low, mut high) = (revision, changes.revision());
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if changes.since(middle).count() == count {
                low = middle
            } else {
                high = middle
            }
        }
        Some(Change {
            revision: low + 1,
            keys: keys.into(),
        })
    }
}

pub fn texts(prefixes: &Prefixes) -> Vec<String> {
    prefixes.iter().map(|it| it.as_str().to_string()).collect()
}

pub fn escaped(text: &str) -> String {
    kixel_net::path::escape(text).into_owned()
}

pub fn unescaped(text: &str) -> String {
    kixel_net::path::unescape(text).into_owned()
}

pub fn decoded(text: &str, minted: bool) -> Result<Identity, kixel_net::InvalidIdentity> {
    kixel_net::identity::wire::decoded(text, minted)
}

pub fn compare(left: Timestamp, right: Timestamp) -> Option<Ordering> {
    left.partial_cmp(&right)
}

pub fn duration_of(time: Timestamp) -> Result<Duration, TimeOverflow> {
    time.try_into()
}

pub fn of_duration(duration: Duration) -> Result<Timestamp, TimeOverflow> {
    duration.try_into()
}

pub fn version(index: u8) -> Option<Version> {
    Some(match index {
        0..=6 => Version::lite(lite_version(index + 1)?),
        7 => Version::ietf(Draft::Draft18),
        8 => Version::ietf(Draft::Draft20),
        9 => Version::ietf(Draft::Draft22),
        10 => Version::ietf(Draft::Draft23),
        _ => return None,
    })
}

pub(crate) fn lite_version(number: u8) -> Option<crate::lite::Version> {
    use crate::lite::Version::{Lite01, Lite02, Lite03, Lite04, Lite05, Lite06, Lite07};
    [Lite01, Lite02, Lite03, Lite04, Lite05, Lite06, Lite07]
        .get(usize::from(number).checked_sub(1)?)
        .copied()
}

pub(crate) fn ietf_version(draft: u8) -> Option<Draft> {
    Some(match draft {
        18 => Draft::Draft18,
        20 => Draft::Draft20,
        22 => Draft::Draft22,
        23 => Draft::Draft23,
        _ => return None,
    })
}

pub fn named(versions: Vec<Version>) -> Versions {
    versions.into()
}

pub fn lite_session_code(error: &SessionError) -> u32 {
    Version::lite(crate::lite::Version::Lite07).session_code(error)
}

/// The draft makes no difference for these two.
pub(crate) fn refusal_code(error: &Error, kind: Kind) -> u64 {
    request::to_code(error, kind, Draft::Draft22)
}

pub(crate) fn retry_interval(error: &Error, code: u64) -> u64 {
    request::retry_interval(error, code)
}

pub(crate) fn refusal(code: u64, kind: Kind, draft: Draft) -> Error {
    request::from_code(code, kind, draft)
}

pub(crate) fn append_varint(bytes: &mut Vec<u8>, value: u64, draft: Draft) {
    let _ = Encoder::new(bytes, draft.into()).varint(value);
}

pub(crate) fn check(bytes: &[u8], draft: Draft) -> Result<(Option<u64>, bool, Option<u64>), Error> {
    let checked = object::check(&bytes::Bytes::copy_from_slice(bytes), draft)?;
    Ok((checked.fin_tie, checked.immutable, checked.gap))
}

pub(crate) fn read(bytes: &[u8], draft: Draft) -> Result<object::Decoded, Error> {
    object::read(&bytes::Bytes::copy_from_slice(bytes), draft)
}

pub(crate) fn unframed(bytes: &[u8], draft: Draft) -> Result<Properties, Error> {
    object::unframed(&bytes::Bytes::copy_from_slice(bytes), draft)
}

pub(crate) fn relayed(properties: &Properties) -> Vec<u8> {
    properties
        .block
        .as_ref()
        .map_or_else(Vec::new, |it| it.bytes.to_vec())
}

pub(crate) fn group_fin(
    start: u64,
    prior: Option<u64>,
    end: u64,
    draft: Draft,
    gap: Option<u64>,
) -> Result<(u64, Properties), Error> {
    let fields = object::group_fin(start, prior, end, draft, gap)?;
    Ok((fields.id, fields.properties))
}

/// moq-net's has more fields, about frames that a peer didn't send.
pub(crate) struct Wire {
    pub first_object: bool,
    pub first_id: u64,
    pub extensions: bool,
    pub has_end: bool,
}

pub(crate) fn encode_state(wire: Option<&Wire>, whole: bool, capped: bool) -> u64 {
    let wire = wire.map(|it| crate::model::group::Wire {
        sparse: false,
        first_object: it.first_object,
        first_id: it.first_id,
        extensions: it.extensions,
        has_end: it.has_end,
        hole: None,
        last: None,
    });
    crate::lite::ietf::encode_state(wire.as_ref(), whole, capped)
}

pub(crate) fn framing(version: crate::lite::Version, draft: Option<Draft>) -> Framing {
    Framing {
        timescale: None,
        ietf: draft,
        compressed: false,
        length_first: version.has_length_first(),
    }
}

pub(crate) fn record(
    body: &[u8],
    framing: Framing,
) -> Result<(Option<u64>, Properties, Option<u64>), DecodeError> {
    let decoded = crate::lite::ietf::decode_properties(body, framing)?;
    Ok((decoded.fin_tie, decoded.properties, decoded.gap))
}

pub(crate) fn record_end(body: &[u8], framing: Framing) -> Result<(), DecodeError> {
    crate::lite::ietf::decode_end(body, framing).map(drop)
}

pub(crate) fn refused(bytes: &[u8], draft: Draft, info: u8) -> u8 {
    let mut r = Decoder::new(bytes, draft.into());
    let Ok(read) = properties::Properties::decode(&mut r, draft) else {
        return 1;
    };
    let mut own = crate::track::Info::default();
    own.timescale = if info % 2 == 1 {
        Timescale::new(2).ok()
    } else {
        None
    };
    // The wire has it from 0 up, and the other way around.
    own.priority = (info / 2 % 2) as i8 - 127;
    own.refresh.ratio = (info / 4 % 2 == 1).then_some(1);
    if info / 8 % 2 == 1 {
        own.compression = crate::track::Compression::Deflate;
    }
    let track = TrackProperties {
        version: draft,
        values: read.unknown,
    };
    match track.refused(&own) {
        Some(properties::Refused::Extension) => 2,
        Some(properties::Refused::Unsupported) => 3,
        None => 0,
    }
}

pub(crate) fn numbered(live: &LiveRanges) -> Vec<(u64, Range)> {
    live.iter().map(|(id, range)| (id, *range)).collect()
}

pub(crate) fn top(ranges: &[Range]) -> Policy {
    Policy::top(ranges.iter().map(Range::policy))
}

pub(crate) fn edit_keyed(
    live: &mut LiveRanges,
    wanted: &[(u64, Range)],
    keys: &BTreeMap<u64, u64>,
) -> Result<(RangeEdit, Vec<(u64, u64)>), EncodeError> {
    live.edit_keyed(wanted, |id| keys[&id])
}

pub(crate) fn start(encoder: &mut AnnounceEncoder, path: Path) -> (Option<u64>, u64, u64, String) {
    let (id, path) = encoder.start(path);
    (id, path.base, path.keep, path.rest.as_str().to_string())
}

pub(crate) fn wire(message: &AnnounceBroadcast, version: crate::lite::Version) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = message.encode(&mut Encoder::new(&mut bytes, version.into()), version);
    bytes
}

pub(crate) fn hop(id: u64) -> Hop {
    Hop::from_wire(id)
}

pub(crate) fn advert(hops: &Hops, cost: u64, next: Hop) -> Result<(Hops, u64, bool), InvalidHop> {
    let advert = cluster::Advert::forward(hops, cost, next)?;
    Ok((advert.hops.hops().clone(), advert.cost, advert.loops(next)))
}

pub(crate) fn hidden(all: &Parameters) -> bool {
    crate::ietf::hidden::from_setup(all, Draft::Draft22)
}

pub(crate) fn set_hidden(all: &mut Parameters) {
    crate::ietf::hidden::into_setup(all, Draft::Draft22);
}

/// These two never fail.
pub(crate) fn solicit(all: &Parameters) -> Option<bool> {
    crate::ietf::solicit::from_setup(all, Draft::Draft22).expect("any number")
}

pub(crate) fn peer(all: &Parameters) -> Peer {
    cluster::peer_from_setup(all).expect("any numbers")
}

pub(crate) fn set_solicit(all: &mut Parameters) {
    crate::ietf::solicit::into_setup(all, Draft::Draft22);
}

fn option(index: usize) -> ParameterVarInt {
    match index {
        0 => ParameterVarInt::MaxAuthTokenCacheSize,
        1 => ParameterVarInt::HopId,
        2 => ParameterVarInt::RelayCost,
        3 => ParameterVarInt::Solicit,
        4 => ParameterVarInt::Flate,
        _ => ParameterVarInt::Unknown(0x60),
    }
}

pub(crate) fn get_varint(all: &Parameters, index: usize) -> Option<u64> {
    all.get_varint(option(index))
}

pub(crate) fn set_varint(all: &mut Parameters, index: usize, value: u64) {
    all.set_varint(option(index), value);
}

pub(crate) fn get_bytes(all: &Parameters) -> Option<&[u8]> {
    all.get_bytes(ParameterBytes::AuthorizationToken)
}

pub(crate) fn set_bytes(all: &mut Parameters, value: Vec<u8>) {
    all.set_bytes(ParameterBytes::AuthorizationToken, value);
}

pub(crate) fn parameters(all: &Parameters, draft: Draft) -> Result<Vec<u8>, EncodeError> {
    let mut bytes = Vec::new();
    all.encode(&mut Encoder::new(&mut bytes, draft.into()), draft)?;
    Ok(bytes)
}
