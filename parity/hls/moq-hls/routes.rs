//! What a request says, as `cases.rt` has it. A child of moq-hls's `server/routes.rs`, which reads queries by itself.

use super::super::Range;
use super::{child_query, delivery, query_value};
use crate::export::{Kind, Resource, Route, segments};
use crate::open::{put, put_all, put_option};

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("the script gives UTF-8")
}

pub(crate) fn put_query(query: &[u8], out: &mut Vec<u8>) {
    let query = Some(text(query));
    match child_query(query) {
        Some(child) => put_all(format!("child {child}").as_bytes(), out),
        None => put_all(b"no child", out),
    }
    match delivery(query) {
        Ok(None) => put_all(b" now", out),
        Err(_) => put_all(b" invalid", out),
        Ok(Some((segment, part))) => {
            put_all(b" waits ", out);
            put(segment.into(), out);
            put_option(part.map(|it| it as u128), out);
        }
    }
    // As `media` has it.
    if matches!(query_value(query, "_HLS_skip"), Some("YES" | "v2")) {
        put_all(b" delta", out);
    }
}

fn put_span(span: Option<(u64, u64)>, out: &mut Vec<u8>) {
    if let Some((first, last)) = span {
        put(first.into(), out);
        put(last.into(), out);
    }
    out.push(0);
}

pub(crate) fn put_range(header: &[u8], count: u64, out: &mut Vec<u8>) {
    let Some(range) = Range::parse(text(header)) else {
        return put_all(b"all bytes", out);
    };
    put_all(b"bytes ", out);
    for count in [0, 1, 7, count, u64::MAX] {
        put_span(range.within(count), out);
        put_span(range.reached(count).then(|| range.growing(count)), out);
    }
}

pub(crate) fn put_route(path: &[u8], out: &mut Vec<u8>) {
    let Some(route) = Route::parse(text(path)) else {
        return put_all(b"nowhere", out);
    };
    for part in route.broadcast.parts() {
        put_all(moq_net::path::unescape(part).as_bytes(), out);
        out.push(0);
    }
    let mut put_place = |what: &str, token: &str, kind: Kind, name: &str| {
        let mut place = format!("{what} {token} {} {name}", kind.as_str());
        if let Some(it) = &route.include {
            place += &format!(" of {} {}", it.id, it.token);
        }
        put_all(place.as_bytes(), out);
    };
    match &route.resource {
        Resource::Master => put_all(b"master", out),
        Resource::Manifest => put_all(b"manifest", out),
        Resource::Media {
            token,
            kind,
            rendition,
        } => put_place("media", token, *kind, rendition),
        Resource::Init {
            token,
            kind,
            rendition,
            hash,
        } => {
            put_place("init", token, *kind, rendition);
            put_all(format!(" {hash}").as_bytes(), out);
        }
        Resource::Segment {
            token,
            kind,
            rendition,
            segment,
        } => {
            put_place("segment", token, *kind, rendition);
            out.push(b' ');
            if let Some(generation) = &segment.generation {
                put_all(format!("{generation}.").as_bytes(), out);
            }
            put_all(segment.tag.as_bytes(), out);
            match segment.at {
                segments::At::Sequence(number) => {
                    out.push(b'.');
                    put(number.into(), out);
                }
                segments::At::Pts(millis) => {
                    put_all(b".t", out);
                    put(millis.into(), out);
                }
            }
        }
    }
}
