//! What the cases call, by the names that `rattle/moq_auth/src/api.rt` has for the port. `../fetch.sh` makes this a module of
//! moq-auth. Documents go through its serde, as a token or a grant does.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::time::Duration;

use kio::clock::Wall;
use serde_json::{Map, Value, json};

use crate::refusal::{Detail, Refusal};
use crate::{Access, InvalidPrefix, Link, Publish, Rate, TokenId};

pub use crate::lease::held::Held;
pub use crate::{Claims, Grant, Prefix, Prefixes, Scope};

pub fn shown<T: Display>(it: &T) -> String {
    it.to_string()
}

pub fn parse(text: &str) -> Result<Prefix, InvalidPrefix> {
    text.parse()
}

pub fn set(prefixes: Vec<Prefix>) -> Prefixes {
    prefixes.into_iter().collect()
}

pub fn texts(prefixes: &Prefixes) -> Vec<String> {
    prefixes.iter().map(Prefix::to_string).collect()
}

pub fn access(path: Prefixes) -> Access {
    Access::new(path)
}

pub fn publish(path: Prefixes) -> Publish {
    Publish::new(path)
}

pub fn wall(nanos: u64) -> Wall {
    Wall::UNIX_EPOCH.saturating_add(Duration::from_nanos(nanos))
}

fn checked(text: &str, result: crate::Result<()>) -> Result<String, String> {
    match result {
        Ok(()) => Ok(text.to_string()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn valid_root(text: &str) -> Result<String, String> {
    checked(text, crate::path::validate(text))
}

pub fn signable(text: &str) -> Result<String, String> {
    checked(text, crate::path::signable(text))
}

pub fn tier(text: &str) -> Result<String, String> {
    checked(text, crate::tier::validate(text))
}

pub fn token_id(text: &str) -> Result<String, String> {
    let id = TokenId::decode(text).map_err(|it| it.to_string())?;
    Ok(id.to_string())
}

pub fn detail(text: &str) -> Result<String, String> {
    let detail = Detail::new(text).map_err(|it| it.to_string())?;
    Ok(detail.to_string())
}

pub fn link(text: &str) -> Result<String, String> {
    let link: Link = text.parse().map_err(|it: &str| it.to_string())?;
    Ok(link.to_string())
}

pub fn reason(text: &str) -> String {
    crate::lease::Reason::from(text).to_string()
}

pub fn patterns(text: &str) -> Result<String, String> {
    let scope: Scope =
        serde_json::from_value(json!({ "publish": [text] })).map_err(|it| it.to_string())?;
    let written = serde_json::to_value(scope).expect("JSON");
    Ok(written["publish"][0].as_str().expect("text").to_string())
}

pub fn rooted(text: &str) -> Option<String> {
    let refusal: Refusal =
        serde_json::from_value(json!({ "reason": "refused", "root": text })).expect("a refusal");
    refusal.root
}

pub fn metadata(items: &[&str]) -> BTreeMap<String, String> {
    let pairs = items.iter().filter_map(|it| it.split_once('='));
    pairs
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

/// It reads the time itself.
pub fn validated(grant: &Grant, now: u64) -> Result<String, String> {
    let queue = kio::clock::Deadlines::with_wall(kio::clock::Instant::ZERO, wall(now));
    let _entered = queue.enter();
    match grant.validate() {
        Ok(()) => Ok(String::new()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn decoded(
    put: Option<Vec<&str>>,
    get: Option<Vec<&str>>,
    publish: Option<Vec<&str>>,
    subscribe: Option<Vec<&str>>,
) -> Result<(Prefixes, Prefixes), String> {
    let mut fields = Map::new();
    for (name, list) in [
        ("put", put),
        ("get", get),
        ("publish", publish),
        ("subscribe", subscribe),
    ] {
        if let Some(list) = list {
            fields.insert(name.to_string(), json!(list));
        }
    }
    let claims: Claims =
        serde_json::from_value(Value::Object(fields)).map_err(|it| it.to_string())?;
    Ok((claims.publish.path, claims.subscribe.path))
}

pub fn read(link: &str, peer: Option<bool>) -> Result<String, String> {
    let mut fields = Map::new();
    // Any other text isn't a grant's, so a case has none then.
    if link.parse::<Link>().is_ok() {
        fields.insert("link".to_string(), json!(link));
    }
    if let Some(peer) = peer {
        fields.insert("peer".to_string(), json!(peer));
    }
    let grant: Grant =
        serde_json::from_value(Value::Object(fields)).map_err(|it| it.to_string())?;
    Ok(grant.link.map_or(String::new(), |it| it.to_string()))
}

fn nanos(at: Wall) -> u64 {
    at.saturating_duration_since(Wall::UNIX_EPOCH).as_nanos() as u64
}

pub fn claims_seconds(seconds: u64) -> Option<u64> {
    let claims: Claims = serde_json::from_value(json!({ "exp": seconds })).ok()?;
    claims.expires.map(nanos)
}

pub fn written_seconds(nanos: u64) -> (u64, u64) {
    let claims = Claims {
        expires: Some(wall(nanos)),
        not_before: Some(wall(nanos)),
        ..Default::default()
    };
    let written = serde_json::to_value(claims).expect("JSON");
    let number = |name: &str| written[name].as_u64().expect("a number");
    (number("exp"), number("nbf"))
}

pub fn cadence(cadence: Duration) -> u64 {
    let grant = Grant {
        revalidate: Some(cadence),
        ..Default::default()
    };
    let written = serde_json::to_value(grant).expect("JSON");
    written["revalidate"].as_u64().expect("a number")
}

pub fn bps(bps: u64) -> Result<String, String> {
    let rate = Rate::from_bps(bps).map_err(|it| it.to_string())?;
    Ok(rate.to_string())
}
