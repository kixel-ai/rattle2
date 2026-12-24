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

use crate::coding::{Decode, Decoder, Encode, Encoder};
use crate::ietf::cluster::{self, Peer};
use crate::ietf::error::request;
use crate::ietf::{Message, Negotiated, ParameterBytes, ParameterVarInt, object, properties};
use crate::lite::{ControlType, DataType, Framing, PathRef};
use crate::model::object::{Properties, TrackProperties};

pub use kio::clock::{Instant, Wall};
pub use kixel_net::auth::{Grant, Token as Credential};
pub use kixel_net::path::Relative;
pub use kixel_net::{Identity, NodeId, Path, Prefix, Prefixes, Rate};

pub(crate) use crate::coding::{DecodeError, EncodeError};
pub(crate) use crate::ietf::active_count::{
    from_setup as active_count, into_setup as set_active_count,
};
pub(crate) use crate::ietf::cluster::{Advert, link_cost, peer_into_setup as set_peer};
pub(crate) use crate::ietf::error::{
    from_session_code as ietf_session_error, from_stream_code as ietf_stream_error,
    to_session_code as ietf_session_code, to_stream_code as ietf_stream_code, token_expired,
};
pub(crate) use crate::ietf::flate::{egress_object, from_setup as flate, into_setup as set_flate};
pub(crate) use crate::ietf::object::{
    check_status, compression, inflated as check_inflated, own_properties, status_defined,
    timestamp_object_id, write, write_with_tie,
};
pub(crate) use crate::ietf::priority::from_wire as model_priority;
pub(crate) use crate::ietf::token::{
    RequestToken, from_setup as token, into_setup as set_token, reason, refuses_request,
};
pub(crate) use crate::ietf::{
    AdvertParams, GroupOrder, Location, Namespace, Parameters, PublishDoneStatus, PublishNamespace,
    PublishNamespaceUpdate, RequestId, TrackStatusOk, Version as Draft,
};
pub(crate) use crate::lite::ietf::{decode_object, decode_state, encode_object};
pub(crate) use crate::lite::{
    Anchor, AnnounceBroadcast, AnnounceDecoder, AnnounceEncoder, Applied, Clock, LiveRanges,
    Policy, Range, RangeEdit, RequestSize, Retune, Role, Setup, encode_target, request_parts,
};
pub(crate) use crate::model::{Hop, Hops, InvalidHop};
pub(crate) use crate::origin::Cost;
pub(crate) use crate::setup::Token;
pub(crate) use crate::track::{Order, Position};
pub(crate) use crate::{
    Error, SessionError, StreamError, TimeOverflow, Timescale, Timestamp, Version, Versions,
};
pub(crate) use request::{Kind, token_refusal};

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

pub(crate) fn body<'a, M: Message<'a>>(message: &M, draft: Draft) -> Result<Vec<u8>, EncodeError> {
    let mut bytes = Vec::new();
    message.encode_msg(&mut Encoder::new(&mut bytes, draft.into()), draft)?;
    Ok(bytes)
}

type Again = Result<(Result<Vec<u8>, EncodeError>, usize), DecodeError>;

fn again<'a, M: Message<'a>>(
    bytes: &'a [u8],
    draft: Draft,
    decode: impl FnOnce(&mut Decoder<'a>) -> Result<M, DecodeError>,
) -> Again {
    let mut r = Decoder::new(bytes, draft.into());
    let message = decode(&mut r)?;
    Ok((body(&message, draft), r.remaining()))
}

pub(crate) fn read_publish_namespace(bytes: &[u8], draft: Draft, cluster: bool) -> Again {
    again(bytes, draft, |r| {
        PublishNamespace::decode_body(r, draft, Negotiated { cluster })
    })
}

pub(crate) fn read_namespace(bytes: &[u8], draft: Draft, cluster: bool) -> Again {
    again(bytes, draft, |r| {
        Namespace::decode_body(r, draft, Negotiated { cluster })
    })
}

pub(crate) fn read_update(bytes: &[u8], draft: Draft) -> Again {
    again(bytes, draft, |r| {
        PublishNamespaceUpdate::decode_msg(r, draft)
    })
}

pub(crate) fn read_status(bytes: &[u8], draft: Draft) -> Again {
    again(bytes, draft, |r| TrackStatusOk::decode_msg(r, draft))
}

pub(crate) fn track_properties(
    bytes: &[u8],
    draft: Draft,
) -> Result<properties::Properties, DecodeError> {
    properties::Properties::decode(&mut Decoder::new(bytes, draft.into()), draft)
}

pub(crate) fn read_order(bytes: &[u8], draft: Draft) -> Result<GroupOrder, DecodeError> {
    GroupOrder::decode(&mut Decoder::new(bytes, draft.into()), draft)
}

/// moq-net's overflows where the port has no next one.
pub(crate) fn increment(id: &mut RequestId) -> Option<RequestId> {
    id.0.checked_add(2)?;
    Some(id.increment())
}

pub(crate) fn is_reserved(namespace: &Path, draft: Draft) -> bool {
    crate::ietf::namespace::refusal(namespace, draft).is_some()
}

pub(crate) fn object_delta_bias(draft: Draft) -> u64 {
    crate::ietf::FetchObject::object_delta_bias(draft)
}

pub(crate) fn track_refusal_code(extension: bool, kind: Kind) -> u64 {
    let refused = match extension {
        true => properties::Refused::Extension,
        false => properties::Refused::Unsupported,
    };
    request::to_refused_code(refused, kind, Draft::Draft22)
}

pub(crate) fn refuse(error: &Error, kind: Kind, reason: &str, draft: Draft) -> (u64, String, u64) {
    let refusal = crate::ietf::RequestError::refuse(error, kind, reason, draft);
    (
        refusal.error_code,
        refusal.reason_phrase.into_owned(),
        refusal.retry_interval,
    )
}

pub(crate) fn done(status_code: u64, draft: Draft) -> Result<(), Error> {
    let done = crate::ietf::PublishDone {
        status_code,
        stream_count: 0,
        reason_phrase: "".into(),
    };
    done.end(draft)
}

/// moq-net picks these three where it uses them.
pub fn session_error(version: Version, code: u32) -> SessionError {
    match version.is_lite() {
        true => SessionError::from_code(code),
        false => ietf_session_error(code),
    }
}

pub fn stream_code(version: Version, error: &StreamError) -> u32 {
    match version.is_lite() {
        true => error.to_code(),
        false => ietf_stream_code(error),
    }
}

pub fn stream_error(version: Version, code: u32) -> StreamError {
    match version.is_lite() {
        true => StreamError::from_code(code),
        false => ietf_stream_error(code),
    }
}

pub(crate) fn version_bytes(version: Version) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = version.encode(&mut Encoder::new(&mut bytes, version.into()), version);
    bytes
}

pub(crate) fn read_version(bytes: &[u8], form: Version) -> Result<Version, DecodeError> {
    Version::decode(&mut Decoder::new(bytes, form.into()), form)
}

pub fn slice(versions: &Versions) -> Vec<Version> {
    versions.iter().copied().collect()
}

pub fn has(versions: &Versions, version: Version) -> bool {
    versions.contains(&version)
}

pub(crate) fn codes(versions: &Versions) -> Vec<u64> {
    let codes = crate::coding::Versions::from(versions.clone());
    codes.iter().map(|it| it.0).collect()
}

fn offer(codes: &[u64]) -> crate::coding::Versions {
    let codes: Vec<_> = codes.iter().copied().map(crate::coding::Version).collect();
    codes.into()
}

pub(crate) fn select(offered: &[u64], supported: &Versions) -> Result<crate::lite::Version, Error> {
    let client = crate::setup::Client {
        versions: offer(offered),
        parameters: bytes::Bytes::new(),
    };
    client.select(supported)
}

pub fn credential(text: &str) -> Result<Credential, kixel_net::auth::EmptyToken> {
    text.parse()
}

/// The three that follow are what moq-net makes of these random bits, which it draws by itself.
pub fn random_identity(bits: u128) -> Identity {
    format!("{bits:032x}").parse().expect("32 digits")
}

pub fn minted(bits: u128) -> Identity {
    decoded(&format!("{bits:032x}"), true).expect("32 digits")
}

pub fn random_node(bits: u64) -> NodeId {
    NodeId::new(bits % ((1 << 53) - 1) + 1).expect("not 0")
}

pub(crate) fn closing_messages(token: &[u8], uri: &str, number: u64) -> String {
    let parameters = bytes::Bytes::copy_from_slice(token);
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        crate::lite::Auth {
            token: parameters.clone()
        },
        crate::lite::Goaway { uri: uri.into() },
        crate::ietf::GoAway {
            new_session_uri: uri.into(),
            timeout: number,
            request_id: None
        },
        crate::setup::Setup {
            parameters: parameters.clone()
        },
        crate::setup::Client {
            versions: offer(&[number, 1]),
            parameters: parameters.clone()
        },
        crate::setup::Server {
            version: crate::coding::Version(number),
            parameters
        },
    )
}

fn rewritten<'a, K>(
    bytes: &'a [u8],
    form: Version,
    lite: crate::lite::Version,
) -> Result<Vec<u8>, DecodeError>
where
    K: Decode<'a, crate::lite::Version> + Encode<crate::lite::Version>,
{
    let kind = K::decode(&mut Decoder::new(bytes, form.into()), lite)?;
    let mut written = Vec::new();
    let done = kind.encode(&mut Encoder::new(&mut written, form.into()), lite);
    Ok(if done.is_ok() { written } else { Vec::new() })
}

fn numbers(version: Version) -> crate::lite::Version {
    match version.0 {
        crate::version::Draft::Lite(it) => it,
        crate::version::Draft::Ietf(_) => crate::lite::Version::Lite07,
    }
}

pub(crate) fn control(bytes: &[u8], version: Version) -> Result<Vec<u8>, DecodeError> {
    rewritten::<ControlType>(bytes, version, numbers(version))
}

pub(crate) fn data(bytes: &[u8], version: Version) -> Result<Vec<u8>, DecodeError> {
    rewritten::<DataType>(bytes, version, numbers(version))
}

pub(crate) fn kixel() -> crate::lite::Version {
    crate::lite::Version::Kixel
}

pub(crate) fn link(
    kind: u8,
    bytes: &[u8],
    lite: crate::lite::Version,
) -> Result<Vec<u8>, DecodeError> {
    let form = lite.into();
    match kind % 6 {
        0 => rewritten::<crate::lite::SubscribeResponse>(bytes, form, lite),
        1 => rewritten::<crate::lite::DatagramsResponse>(bytes, form, lite),
        2 => {
            let body = bytes::Bytes::copy_from_slice(bytes);
            let it = crate::lite::Datagram::decode(body, lite)?;
            Ok(it.encode_bytes(lite).map_or(Vec::new(), |it| it.to_vec()))
        }
        3 => rewritten::<ControlType>(bytes, form, lite),
        4 => rewritten::<DataType>(bytes, form, lite),
        _ => rewritten::<crate::lite::Group>(bytes, form, lite),
    }
}

pub(crate) fn need(bytes: &[u8], version: Version) -> (usize, usize) {
    let mut r = Decoder::new(bytes, version.into());
    let _ = r.varint();
    let _ = r.bytes();
    (r.need(), r.remaining())
}

pub(crate) fn undecided(code: u64) -> bool {
    let error = crate::lite::AuthError {
        code,
        reason: String::new(),
    };
    error.undecided()
}

pub(crate) fn framed(
    timescale: Option<Timescale>,
    compressed: bool,
    version: crate::lite::Version,
) -> (Option<Timescale>, bool, bool, bool) {
    let mut info = crate::track::Info::default();
    info.timescale = timescale;
    if compressed {
        info.compression = crate::track::Compression::Deflate;
    }
    let framing = Framing::new(&info, version);
    (
        framing.timescale,
        framing.compressed,
        framing.length_first,
        framing.stamped(),
    )
}

pub(crate) fn init(
    bytes: &[u8],
    version: crate::lite::Version,
    budget: usize,
) -> Result<Vec<Path>, DecodeError> {
    let mut r = Decoder::new(bytes, version.into());
    Ok(crate::lite::AnnounceInit::decode_within(&mut r, version, budget)?.suffixes)
}

pub(crate) fn path_ref(base: u64, keep: u64, rest: Path) -> PathRef {
    PathRef { base, keep, rest }
}
