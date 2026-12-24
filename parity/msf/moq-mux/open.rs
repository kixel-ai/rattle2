//! moq's own reading of an MSF catalog, for `parity/msf` to call.

mod api;
#[path = "../../../rattle/moq_msf/src/cases.rt"]
pub mod cases;

use std::str::FromStr;
use std::time::Duration;

use hang::catalog::Container;
use serde_json::{Map, Value, json};

use crate::catalog::hang::Catalog;
use crate::catalog::msf;

fn millis(it: Option<Duration>) -> Value {
    it.map_or(Value::Null, |it| {
        json!(it.as_nanos().div_ceil(1_000_000) as u64)
    })
}

fn kind(container: &Container) -> Value {
    match container {
        Container::Cmaf { .. } => json!("cmaf"),
        Container::Loc => json!("loc"),
        Container::Legacy => json!("legacy"),
        Container::Raw => json!("raw"),
        Container::Cts => json!("cts"),
        _ => json!("unknown"),
    }
}

/// What both languages can say of each rendition, or why the catalog is refused: as it is read, or as it is made hang's.
pub fn read(text: &str, base: &str) -> Result<Value, (&'static str, String)> {
    let read = moq_msf::Catalog::<()>::from_str(text).map_err(|it| ("decode", it.to_string()))?;
    let base = moq_net::Path::new(base).expect("a base");
    let hang: Catalog<()> = msf::from_msf(&read, &base).map_err(|it| {
        let mut message = it.to_string();
        let mut source = std::error::Error::source(&it);
        while let Some(it) = source {
            message = format!("{message}: {it}");
            source = it.source();
        }
        ("convert", message)
    })?;
    let mut all = Map::new();
    for (name, it) in &hang.video.renditions {
        let broadcast = it.broadcast.as_ref().map(|it| it.to_string());
        all.insert(
            name.clone(),
            json!({"section": "video", "container": kind(&it.container), "broadcast": broadcast, "width": it.coded_width,
                "height": it.coded_height, "framerate": it.framerate, "bitrate": it.bitrate, "jitter": millis(it.jitter),
                "delay": millis(it.delay)}),
        );
    }
    for (name, it) in &hang.audio.renditions {
        let broadcast = it.broadcast.as_ref().map(|it| it.to_string());
        all.insert(
            name.clone(),
            json!({"section": "audio", "container": kind(&it.container), "broadcast": broadcast, "rate": it.sample_rate,
                "channels": it.channel_count, "bitrate": it.bitrate, "jitter": millis(it.jitter), "delay": millis(it.delay)}),
        );
    }
    for (name, it) in &hang.text.renditions {
        let broadcast = it.broadcast.as_ref().map(|it| it.to_string());
        all.insert(
            name.clone(),
            json!({"section": "text", "container": kind(&it.container), "broadcast": broadcast,
                "format": it.format.to_string(), "jitter": millis(it.jitter), "delay": millis(it.delay)}),
        );
    }
    Ok(Value::Object(all))
}

/// Whether what is written is read again as the same, as moq-msf's own fuzz target asks.
pub fn rewrites(text: &str) -> Option<bool> {
    let read = moq_msf::Catalog::<()>::from_str(text).ok()?;
    let written = serde_json::to_string(&read).ok()?;
    Some(serde_json::from_str::<moq_msf::Catalog<()>>(&written).is_ok_and(|it| it == read))
}
