//! moq-auth's scripts on the generated `moq_auth` crate.

use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::time::Duration;

use moq_auth::{self as auth, Closed, Due, Fields, Lease, Link, Reason};
use serde_json::{Value, json};

use super::calls::{Given, call, give, int, maybe, result, variant};

pub type Prefix = String;
pub type Prefixes = Vec<String>;
pub use auth::Permissions;

pub struct Refused(auth::Refused);

impl Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.message)
    }
}

/// The code that a message of moq-auth belongs to, which the scripts don't tell.
fn code(message: &str) -> &'static str {
    let codes = [
        ("no publish or subscribe allowed; token", "UselessToken"),
        ("no publish or subscribe allowed; key", "UselessScope"),
        ("invalid root ", "InvalidRoot"),
        ("token grants no access ", "NoAccess"),
        ("token capabilities exceed ", "ScopeExceeded"),
        ("grant names nothing", "UselessGrant"),
        ("grant asks to be revalidated but ", "UnboundedRevalidate"),
        ("grant asks to be revalidated more ", "ShortRevalidate"),
        ("grant has already expired", "GrantExpired"),
        ("auth server answered a grant ", "InvalidGrant"),
        ("invalid stats label: ", "InvalidLabel"),
        ("invalid stats tier ", "InvalidTier"),
        ("invalid grant metadata: ", "InvalidMetadata"),
        ("invalid refusal detail ", "InvalidDetail"),
        ("token ID ", "InvalidTokenId"),
        ("expected peer or upstream", "InvalidLink"),
        ("rate must be ", "InvalidRate"),
        ("mixes the legacy ", "Conflict"),
        ("`link` is ", "Conflict"),
        ("more than 1024 prefixes", "TooManyPrefixes"),
    ];
    if message.ends_with(" does not overlap the token root") {
        return "RootMismatch";
    }
    let found = codes.iter().find(|(start, _)| message.starts_with(start));
    found.map_or("InvalidPrefix", |it| it.1)
}

/// Keeps a call that may refuse.
fn checked<T, const N: usize>(
    name: &str,
    args: [(&str, Value); N],
    answer: Result<T, auth::Refused>,
    ok: fn(&T) -> Value,
) -> Result<T, Refused> {
    let error =
        |it: &auth::Refused| json!({ "code": format!("{:?}", it.code), "message": it.message });
    call(name, args, result(&answer, ok, error));
    answer.map_err(|it| {
        assert_eq!(format!("{:?}", it.code), code(&it.message), "{it:?}");
        Refused(it)
    })
}

/// As `checked`, of a text that comes back if it is good.
fn same(
    name: &str,
    argument: &str,
    text: &str,
    check: fn(&str) -> Result<(), auth::Refused>,
) -> Result<String, String> {
    let answer = checked(name, [(argument, json!(text))], check(text), |()| {
        Value::Null
    });
    answer
        .map(|()| text.to_string())
        .map_err(|it| it.to_string())
}

pub fn shown<T: Display>(it: &T) -> String {
    it.to_string()
}

pub fn parse(text: &str) -> Result<Prefix, Refused> {
    let args = [("prefix", json!(text))];
    checked("auth.check_prefix", args, auth::check_prefix(text), |()| {
        Value::Null
    })?;
    Ok(text.to_string())
}

pub fn set(prefixes: Vec<Prefix>) -> Prefixes {
    prefixes
}

pub fn texts(prefixes: &Prefixes) -> Vec<String> {
    prefixes.clone()
}

pub fn access(path: Prefixes) -> Prefixes {
    path
}

pub fn publish(path: Prefixes) -> Prefixes {
    path
}

/// Nanoseconds since 1970.
pub fn wall(nanos: u64) -> u64 {
    nanos
}

fn permissions(it: &Permissions) -> Value {
    json!({ "publish": it.publish, "subscribe": it.subscribe })
}

#[derive(Clone)]
pub struct Scope {
    pub root: String,
    pub publish: Prefixes,
    pub subscribe: Prefixes,
}

impl Scope {
    fn whole(&self) -> auth::Scope {
        let Scope {
            root,
            publish,
            subscribe,
        } = self.clone();
        auth::Scope {
            root,
            publish,
            subscribe,
        }
    }

    fn json(&self) -> Value {
        json!({ "record": ["auth.Scope",
            { "root": self.root, "publish": self.publish, "subscribe": self.subscribe }] })
    }

    pub fn validate(&self) -> Result<(), Refused> {
        let args = [("self", self.json())];
        checked("auth.Scope.validate", args, self.whole().validate(), |()| {
            Value::Null
        })
    }

    pub fn allows(&self, claims: &Claims) -> bool {
        let answer = self.whole().allows(claims.whole());
        let args = [("self", self.json()), ("claims", claims.json())];
        call("auth.Scope.allows", args, answer.into());

        // The scripts don't ask what a scoped key's token may do. It is what the token may, if the scope allows that.
        for path in [&claims.root, &self.root] {
            let scoped = self.whole().authorize(claims.whole(), path);
            let args = [
                ("self", self.json()),
                ("claims", claims.json()),
                ("path", json!(path)),
            ];
            let scoped = checked("auth.Scope.authorize", args, scoped, permissions);
            let free = claims.whole().authorize(path);
            match (answer, scoped, free) {
                (false, Err(it), _) => assert_eq!(code(&it.0.message), "ScopeExceeded"),
                (true, Err(it), Err(free)) => assert_eq!(it.0, free),
                (true, Ok(it), Ok(free)) => assert_eq!(it, free),
                _ => panic!("the scope and the token don't agree on {path:?}"),
            }
        }
        answer
    }
}

#[derive(Clone, Default)]
pub struct Claims {
    pub root: String,
    pub publish: Prefixes,
    pub subscribe: Prefixes,
}

impl Claims {
    fn whole(&self) -> auth::Claims {
        let Claims {
            root,
            publish,
            subscribe,
        } = self.clone();
        auth::Claims {
            root,
            publish,
            subscribe,
        }
    }

    fn json(&self) -> Value {
        json!({ "record": ["auth.Claims",
            { "root": self.root, "publish": self.publish, "subscribe": self.subscribe }] })
    }

    pub fn validate(&self) -> Result<(), Refused> {
        let args = [("self", self.json())];
        checked(
            "auth.Claims.validate",
            args,
            self.whole().validate(),
            |()| Value::Null,
        )
    }

    pub fn authorize(&self, path: &str) -> Result<Permissions, Refused> {
        let args = [("self", self.json()), ("path", json!(path))];
        checked(
            "auth.Claims.authorize",
            args,
            self.whole().authorize(path),
            permissions,
        )
    }
}

/// As `auth::Grant`, with maps.
#[derive(Default)]
pub struct Grant {
    pub publish: Prefixes,
    pub subscribe: Prefixes,
    pub dial: Prefixes,
    pub accept: Prefixes,
    pub root: Option<String>,
    pub mounts: BTreeMap<String, String>,
    pub expires: Option<u64>,
    pub revalidate: Option<Duration>,
    pub tier: Option<String>,
    pub label: Option<String>,
    pub metadata: BTreeMap<String, String>,
}

pub fn validated(grant: &Grant, now: u64) -> Result<String, String> {
    let pairs = |map: &BTreeMap<String, String>| map.clone().into_iter().collect::<Vec<_>>();
    let revalidate = grant.revalidate.map(|it| it.as_nanos() as u64);
    let whole = auth::Grant {
        publish: grant.publish.clone(),
        subscribe: grant.subscribe.clone(),
        dial: grant.dial.clone(),
        accept: grant.accept.clone(),
        root: grant.root.clone(),
        mounts: pairs(&grant.mounts),
        expires: grant.expires,
        revalidate,
        tier: grant.tier.clone(),
        label: grant.label.clone(),
        metadata: pairs(&grant.metadata),
    };
    let pairs = |all: &[(String, String)]| -> Value {
        all.iter()
            .map(|(one, other)| json!({ "pair": [one, other] }))
            .collect()
    };
    let json = json!({ "record": ["auth.Grant", {
        "publish": whole.publish, "subscribe": whole.subscribe, "dial": whole.dial, "accept": whole.accept,
        "root": whole.root, "mounts": pairs(&whole.mounts), "expires": maybe(whole.expires),
        "revalidate": maybe(whole.revalidate), "tier": whole.tier, "label": whole.label,
        "metadata": pairs(&whole.metadata) }] });
    let args = [("self", json), ("wall", int(now))];
    let answer = checked("auth.Grant.validate", args, whole.validate(now), |()| {
        Value::Null
    });
    answer.map(|()| String::new()).map_err(|it| it.to_string())
}

pub fn valid_root(text: &str) -> Result<String, String> {
    same("auth.check_root", "root", text, auth::check_root)
}

pub fn signable(text: &str) -> Result<String, String> {
    same("auth.check_signable", "root", text, auth::check_signable)
}

pub fn tier(text: &str) -> Result<String, String> {
    same("auth.check_tier", "tier", text, auth::check_tier)
}

pub fn token_id(text: &str) -> Result<String, String> {
    same("auth.check_token_id", "id", text, auth::check_token_id)
}

pub fn detail(text: &str) -> Result<String, String> {
    same("auth.check_detail", "detail", text, auth::check_detail)
}

fn link_name(link: &Link) -> &'static str {
    match link {
        Link::Peer => "peer",
        Link::Upstream => "upstream",
    }
}

fn parse_link(text: &str) -> Result<Link, Refused> {
    let args = [("link", json!(text))];
    checked("auth.parse_link", args, auth::parse_link(text), |it| {
        json!(format!("{it:?}"))
    })
}

pub fn link(text: &str) -> Result<String, String> {
    let link = parse_link(text).map_err(|it| it.to_string())?;
    Ok(link_name(&link).to_string())
}

pub fn read(link: &str, peer: Option<bool>) -> Result<String, String> {
    let link = parse_link(link).ok();
    let args = [
        (
            "link",
            link.as_ref()
                .map_or(Value::Null, |it| variant("auth.Link", it)),
        ),
        ("peer", json!(peer)),
    ];
    let answer = checked("auth.read_link", args, auth::read_link(link, peer), |it| {
        it.as_ref()
            .map_or(Value::Null, |it| json!(format!("{it:?}")))
    });
    let link = answer.map_err(|it| it.to_string())?;
    Ok(link.map_or(String::new(), |it| link_name(&it).to_string()))
}

pub fn reason(text: &str) -> String {
    let mut lease = Held::new(None, None, 0, 0);
    lease.close(text, 0)
}

/// The pattern that a grant writes for what it read.
pub fn patterns(text: &str) -> Result<String, String> {
    let ok = |it: &String| json!(it);
    let args = [("pattern", json!(text))];
    let prefix = checked("auth.read_pattern", args, auth::read_pattern(text), ok)
        .map_err(|it| it.to_string())?;
    let args = [("prefix", json!(prefix))];
    checked("auth.write_pattern", args, auth::write_pattern(&prefix), ok)
        .map_err(|it| it.to_string())
}

/// Prefixes as someone may spell them, where the scripts only have those that `check_prefix` takes. moq's TypeScript has a
/// parsed key's as patterns, such as `foo/**`.
pub fn spelled() {
    let texts = [
        "", "a", "/a/", "a/b", "a//b", "**", "a/**", "a/b/**", "/**", "*", "a/*", "a*", "**/a",
    ];
    for one in texts {
        let args = [("prefix", json!(one))];
        let _ = checked("auth.write_pattern", args, auth::write_pattern(one), |it| {
            json!(it)
        });
        let _ = parse(one);
        let publish = vec![one.to_string()];
        let grant = Grant {
            publish: publish.clone(),
            ..Grant::default()
        };
        let _ = validated(&grant, 0);
        let scope = Scope {
            root: String::new(),
            publish,
            subscribe: Vec::new(),
        };
        let _ = scope.validate();
        for other in texts {
            let claims = Claims {
                publish: vec![other.to_string()],
                ..Claims::default()
            };
            let _ = claims.validate();
            let _ = claims.authorize("a");
            let answer = scope.whole().allows(claims.whole());
            let is_pattern = one.contains('*') || other.contains('*');
            assert!(!(answer && is_pattern), "{one} allows {other}");
            let args = [("self", scope.json()), ("claims", claims.json())];
            call("auth.Scope.allows", args, answer.into());
        }
    }
}

/// The root that a refusal keeps.
pub fn rooted(text: &str) -> Option<String> {
    let answer = auth::refused_root(text);
    call("auth.refused_root", [("root", json!(text))], json!(answer));
    answer
}

pub fn metadata(items: &[&str]) -> BTreeMap<String, String> {
    items
        .iter()
        .filter_map(|it| it.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

pub fn decoded(
    put: Option<Vec<&str>>,
    get: Option<Vec<&str>>,
    publish: Option<Vec<&str>>,
    subscribe: Option<Vec<&str>>,
) -> Result<(Prefixes, Prefixes), String> {
    let owned =
        |it: Option<Vec<&str>>| it.map(|it| it.into_iter().map(str::to_string).collect::<Vec<_>>());
    let [put, get, publish, subscribe] = [put, get, publish, subscribe].map(owned);
    let json = json!({ "record": ["auth.Fields",
        { "put": put, "get": get, "publish": publish, "subscribe": subscribe }] });
    let fields = Fields {
        put,
        get,
        publish,
        subscribe,
    };
    let answer = checked(
        "auth.Fields.read",
        [("self", json)],
        fields.read(),
        permissions,
    );
    let it = answer.map_err(|it| it.to_string())?;
    Ok((it.publish, it.subscribe))
}

pub fn claims_seconds(seconds: u64) -> Option<u64> {
    let answer = auth::from_seconds(seconds);
    call(
        "auth.from_seconds",
        [("seconds", int(seconds))],
        maybe(answer),
    );
    answer
}

pub fn written_seconds(nanos: u64) -> (u64, u64) {
    let expiry = auth::expiry_seconds(nanos);
    call(
        "auth.expiry_seconds",
        [("expires", int(nanos))],
        int(expiry),
    );
    let not_before = auth::not_before_seconds(nanos);
    call(
        "auth.not_before_seconds",
        [("not_before", int(nanos))],
        int(not_before),
    );
    (expiry, not_before)
}

pub fn cadence(cadence: Duration) -> u64 {
    let nanos = cadence.as_nanos() as u64;
    let answer = auth::cadence_seconds(nanos);
    call(
        "auth.cadence_seconds",
        [("cadence", int(nanos))],
        int(answer),
    );
    answer
}

pub fn bps(bps: u64) -> Result<String, String> {
    let args = [("bits_per_second", int(bps))];
    let answer = checked("auth.check_rate", args, auth::check_rate(bps), |()| {
        Value::Null
    });
    answer
        .map(|()| format!("{bps}bps"))
        .map_err(|it| it.to_string())
}

/// A lease and the clocks it is judged by.
pub struct Held {
    lease: Given<Lease>,
    now: u64,
    wall: u64,
}

fn closed(it: &Closed) -> Value {
    json!({ "reason": it.reason, "sent": int(it.sent), "received": int(it.received), "detail": it.detail })
}

impl Held {
    pub fn new(expires: Option<u64>, revalidate: Option<u64>, now: u64, wall: u64) -> Held {
        let args = [
            ("expires", maybe(expires)),
            ("revalidate", maybe(revalidate)),
            ("now", int(now)),
            ("wall", int(wall)),
        ];
        let lease = Lease::new(expires, revalidate, now, wall);
        let lease = give("auth.Lease.new", args, Some(lease)).expect("a lease");
        Held { lease, now, wall }
    }

    pub fn advance(&mut self, now: u64, wall: u64) {
        self.now = now;
        self.wall = wall;
    }

    pub fn due(&mut self) -> &'static str {
        let answer = self.lease.it.due(self.now);
        let json = answer
            .as_ref()
            .map_or(Value::Null, |it| json!(format!("{it:?}")));
        call(
            "auth.Lease.due",
            [("self", self.lease.on()), ("now", int(self.now))],
            json,
        );
        match answer {
            Some(Due::Expired) => "expired",
            Some(Due::Revalidate) => "revalidate",
            None => "nothing",
        }
    }

    pub fn failed(&mut self, jitter: u32) -> u64 {
        // moq-auth draws from this range.
        let jitter = 750 + jitter % 501;
        let answer = self.lease.it.failed(self.now, jitter);
        let args = [
            ("self", self.lease.on()),
            ("now", int(self.now)),
            ("jitter", int(jitter)),
        ];
        call("auth.Lease.failed", args, int(answer));
        answer
    }

    pub fn ask(&mut self) {
        self.lease.it.revalidate();
        call(
            "auth.Lease.revalidate",
            [("self", self.lease.on())],
            Value::Null,
        );
    }

    pub fn immediate(&mut self) {
        self.lease.it.immediate();
        call(
            "auth.Lease.immediate",
            [("self", self.lease.on())],
            Value::Null,
        );
    }

    pub fn renew(&mut self, expires: Option<u64>, revalidate: Option<u64>) {
        self.lease
            .it
            .renew(expires, revalidate, self.now, self.wall);
        let args = [
            ("self", self.lease.on()),
            ("expires", maybe(expires)),
            ("revalidate", maybe(revalidate)),
            ("now", int(self.now)),
            ("wall", int(self.wall)),
        ];
        call("auth.Lease.renew", args, Value::Null);
    }

    /// The session ends it. The scripts have no bytes received, so here they are one more.
    pub fn close(&mut self, reason: &str, sent: u64) -> String {
        let received = sent.wrapping_add(1);
        let first = self.lease.it.closed();
        let answer = self.lease.it.close(reason, sent, received);
        if first.is_none() {
            assert_eq!(answer.received, received);
        }
        let args = [
            ("self", self.lease.on()),
            ("reason", json!(reason)),
            ("sent", int(sent)),
            ("received", int(received)),
        ];
        call("auth.Lease.close", args, closed(&answer));
        answer.reason
    }

    fn end(&mut self, reason: Reason, detail: &str) -> Closed {
        let json = variant("auth.Reason", reason);
        let answer = self.lease.it.refuse(reason, Some(detail));
        let args = [
            ("self", self.lease.on()),
            ("reason", json),
            ("detail", json!(detail)),
        ];
        call("auth.Lease.refuse", args, closed(&answer));
        answer
    }

    pub fn forbid(&mut self, detail: &str) -> String {
        self.end(Reason::Forbidden, detail).reason
    }

    pub fn refuse(&mut self, reason: &str, detail: &str) -> String {
        let reason = match reason {
            "forbidden" => Reason::Forbidden,
            "expired" => Reason::Expired,
            "malformed" => Reason::Malformed,
            _ => Reason::Refused,
        };
        let it = self.end(reason, detail);
        format!("{} {}", it.reason, it.sent)
    }

    pub fn next(&self) -> Option<u64> {
        let answer = self.lease.it.next();
        call(
            "auth.Lease.next",
            [("self", self.lease.on())],
            maybe(answer),
        );
        answer
    }

    pub fn expires(&self) -> Option<u64> {
        let answer = self.lease.it.expires();
        call(
            "auth.Lease.expires",
            [("self", self.lease.on())],
            maybe(answer),
        );
        answer
    }

    pub fn epoch(&self) -> u64 {
        let answer = self.lease.it.epoch();
        call("auth.Lease.epoch", [("self", self.lease.on())], int(answer));
        answer
    }

    pub fn closed(&self) -> String {
        let answer = self.lease.it.closed();
        let json = answer.as_ref().map_or(Value::Null, closed);
        call("auth.Lease.closed", [("self", self.lease.on())], json);
        let Some(it) = answer else {
            return "no".to_string();
        };
        let detail = it.detail.map_or(String::new(), |it| format!(" {it}"));
        format!("{} {}{detail}", it.reason, it.sent)
    }
}
