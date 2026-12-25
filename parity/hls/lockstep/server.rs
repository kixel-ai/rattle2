//! Players that ask a whole server for a random broadcast: for what its answers name, and for what they don't. The port answers each
//! request too, with the same status and the same text or bytes. It has no timers, so how long a request may wait is moq-hls's
//! to say. A child of moq-hls's `server/routes.rs`.

use std::collections::VecDeque;
use std::sync::Arc;

use axum::http::{HeaderMap, HeaderValue};
use kio::clock::Instant;
use rand::RngExt;
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;

use super::super::{Config, Followed, Serving};
use super::*;
use crate::export::answers::Answer;
use crate::export::log::{count, same, same_text};

/// How many URLs of answers there are to ask for again, and how many requests at once.
const KNOWN: usize = 64;
const ASKED: usize = 6;

type Later<T> = Pin<Box<dyn Future<Output = T> + Send>>;

struct Asked {
    path: String,
    query: Option<String>,
    range: Option<&'static str>,
    since: Instant,
    response: Later<Response>,
    /// The rendition that it is of, which it keeps from when moq-hls found it, even if the catalog drops it.
    rendition: Option<Arc<Rendition>>,
    is_found: bool,
    /// Whether the catalog gave that another track. moq-hls may still answer for the one that it found, while the port has one playlist
    /// for both.
    is_replaced: bool,
    /// The run of the playlist as the request found it, for a reload.
    epoch: Option<port::Epoch>,
}

pub(crate) struct Players {
    server: Server,
    broadcaster: Broadcaster,
    followed: Arc<Followed>,
    asked: Vec<Asked>,
    /// Segments that are still being sent.
    bodies: Vec<Later<Result<Bytes, axum::Error>>>,
    known: VecDeque<String>,
}

fn poll<T>(it: &mut Later<T>) -> Poll<T> {
    it.as_mut()
        .poll(&mut Context::from_waker(std::task::Waker::noop()))
}

/// The path of what a file in the folder of `path` names.
fn resolve(path: &str, uri: &str) -> String {
    let uri = uri.split('?').next().unwrap_or_default();
    let mut parts: Vec<_> = path.split('/').collect();
    parts.pop();
    for part in uri.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// What a playlist or a manifest names.
fn uris(text: &str) -> Vec<String> {
    let quoted = |text: &str, name: &str| -> Vec<String> {
        let start = format!("{name}=\"");
        let all = text.split(&start).skip(1);
        all.filter_map(|it| Some(it.split_once('"')?.0.to_string()))
            .collect()
    };
    if !text.starts_with("<?xml") {
        let lines = text.lines().filter(|it| !it.starts_with('#'));
        let mut all: Vec<_> = lines.map(str::to_string).collect();
        all.extend(quoted(text, "URI"));
        return all;
    }
    let text = text.replace("&amp;", "&");
    let mut all = quoted(&text, "initialization");
    for it in text.split(" media=\"").skip(1) {
        let Some((template, rest)) = it.split_once('"') else {
            continue;
        };
        let times = quoted(rest, " t");
        all.extend(times.iter().map(|it| template.replace("$Time$", it)));
    }
    all
}

/// Another path, which may name nothing.
fn altered(path: &str, random: &mut StdRng) -> String {
    let digits: Vec<_> = path
        .char_indices()
        .filter(|it| it.1.is_ascii_digit())
        .collect();
    match (digits.choose(random), random.random_range(0..4)) {
        (Some(&(at, digit)), 0..3) => {
            let other = [b'0', b'9', digit as u8 ^ 1, digit as u8 ^ 2][random.random_range(0..4)];
            format!("{}{}{}", &path[..at], other as char, &path[at + 1..])
        }
        _ => path.replacen(
            &["seg/", "/video", "@", "live"][random.random_range(0..4)],
            "",
            1,
        ),
    }
}

impl Players {
    pub(crate) fn new(
        origin: moq_net::origin::Consumer,
        broadcaster: Broadcaster,
        export: crate::export::Config,
    ) -> Self {
        let server = Server::new(origin, Config::from(export));
        let followed = Arc::new(Followed::new(broadcaster.clone()));
        let mut broadcasts = server.inner.broadcasts.lock().expect("no other has it");
        broadcasts.insert("live".to_string(), followed.clone());
        drop(broadcasts);
        Self {
            server,
            broadcaster,
            followed,
            asked: Vec::new(),
            bodies: Vec::new(),
            known: VecDeque::new(),
        }
    }

    pub(crate) fn ask(&mut self, random: &mut StdRng) {
        if self.asked.len() == ASKED {
            return;
        }
        let count = self.known.len();
        let mut path = match random.random_range(0..8) {
            0 => "/live/manifest.mpd".to_string(),
            2.. if count > 0 => {
                // Mostly one that isn't old.
                let any = |random: &mut StdRng| random.random_range(0..count);
                self.known[any(random).max(any(random))].clone()
            }
            _ => "/live/master.m3u8".to_string(),
        };
        if random.random_bool(0.1) {
            path = altered(&path, random);
        }
        let mut query = None;
        if path.ends_with("media.m3u8") && random.random_bool(0.6) {
            let last = self.rendition(&path).and_then(|it| it.last_part());
            let last = last.unwrap_or_default();
            let segment = last.0 + [0, 0, 1, 1, 2, 9][random.random_range(0..6)];
            let part = [0, last.1, last.1 + 1, last.1 + 99][random.random_range(0..4)];
            query = Some(match random.random_range(0..12) {
                0 => "a=b".to_string(),
                1 => "_HLS_part=1".to_string(),
                2 => "_HLS_msn=x&a=b".to_string(),
                3 => "_HLS_skip=YES&a".to_string(),
                4..7 => format!("_HLS_msn={segment}&a=b"),
                7..10 => format!("_HLS_msn={segment}&_HLS_part={part}"),
                _ => format!("_HLS_msn={segment}&_HLS_part={part}&_HLS_skip=v2"),
            });
        } else if random.random_bool(0.1) {
            // Only a media playlist takes the directives, and the URLs of a multivariant one's playlists don't have them.
            let queries = ["a=b&c", "a=b&_HLS_skip=YES&_HLS_msn=1"];
            query = queries.choose(random).map(|it| it.to_string());
        }
        let ranges = [
            "bytes=0-",
            "bytes=0-0",
            "bytes=5-20",
            "bytes=-7",
            "bytes=30-9007199254740991",
            "bytes=99999999-",
            "bytes=3-2",
            "bytes=0-1,4-5",
        ];
        let range = ranges.choose(random).copied();
        let range = range.filter(|_| random.random_bool(0.4));

        let mut headers = HeaderMap::new();
        headers.extend(range.map(|it| (header::RANGE, HeaderValue::from_static(it))));
        let uri = Uri::try_from(&path).expect("a path that a playlist had");
        let state = State(self.server.clone());
        let response = Box::pin(request(state, uri, RawQuery(query.clone()), headers));
        self.asked.push(Asked {
            path,
            query,
            range,
            since: kio::clock::now(),
            response,
            rendition: None,
            is_found: false,
            is_replaced: false,
            epoch: None,
        });
        self.go_on();
    }

    /// The rendition that a path is of.
    fn rendition(&self, path: &str) -> Option<Arc<Rendition>> {
        let (Resource::Media {
            kind, rendition, ..
        }
        | Resource::Init {
            kind, rendition, ..
        }
        | Resource::Segment {
            kind, rendition, ..
        }) = Route::parse(path)?.resource
        else {
            return None;
        };
        self.broadcaster.rendition(kind, &rendition)
    }

    /// Answers what can be by now.
    pub(crate) fn go_on(&mut self) {
        if self.broadcaster.is_closed() {
            // As the task does that follows a broadcast.
            self.followed.serve(Serving::Nothing);
        }
        self.bodies.retain_mut(|it| poll(it).is_pending());
        for mut asked in std::mem::take(&mut self.asked) {
            let rendition = self.rendition(&asked.path);
            let ready = || self.broadcaster.poll_ready(&kio::Waiter::noop());
            if asked.is_found {
                if let (Some(old), Some(new)) = (&asked.rendition, &rendition) {
                    asked.is_replaced |= !Arc::ptr_eq(old, new);
                }
            } else {
                // moq-hls looks for the rendition of a segment until it is there, and for others once there is any playlist.
                let is_segment = asked.path.contains("/seg/");
                asked.is_found = is_segment && rendition.is_some() || ready().is_ready();
                asked.rendition = rendition;
            }
            if asked.epoch.is_none()
                && let Some(it) = &asked.rendition
                && ready().is_ready()
            {
                asked.epoch = it.ask_port(port::Rendition::epoch);
            }
            match poll(&mut asked.response) {
                Poll::Ready(response) => self.same(&asked, response),
                Poll::Pending => self.asked.push(asked),
            }
        }
    }

    fn same(&mut self, asked: &Asked, response: Response) {
        let status = response.status().as_u16();
        let range = response.headers().get(header::CONTENT_RANGE);
        let range = range.map(|it| it.to_str().expect("text").to_string());
        let mut body: Later<_> = Box::pin(axum::body::to_bytes(response.into_body(), usize::MAX));
        let body = match poll(&mut body) {
            // It breaks off if its track no longer has the rest.
            Poll::Ready(body) => body.ok(),
            Poll::Pending => {
                self.bodies.push(body);
                None
            }
        };
        let Asked {
            path, query, since, ..
        } = asked;
        let waited = kio::clock::now().duration_since(*since);
        let what = format!("{path}?{query:?} {:?} after {waited:?}", asked.range);
        let target = asked.rendition.as_ref().map(|it| it.target_duration());
        let longest = Duration::from_secs(3 * target.unwrap_or_default());
        let found = asked.rendition.as_deref().map(|it| (it, asked.epoch));
        let answer = self
            .broadcaster
            .port_answer(path, query.as_deref(), asked.range, found);
        let end = match (&answer, status) {
            _ if asked.is_replaced => "of a track that was replaced while it waited",
            (Answer::Apart, _) => "without its port",
            // Only a timer says so.
            (_, 503) if waited >= longest => "a reload that waited too long",
            (Answer::TooFar, 400) => "a segment or part too far ahead",
            (Answer::Text(port), 200) => {
                let body = body.as_ref().expect("text comes at once");
                let real = std::str::from_utf8(body).expect("text");
                same_text(&what, real, port);
                for uri in uris(real) {
                    let path = resolve(path, &uri);
                    if !self.known.contains(&path) {
                        self.known.push_back(path);
                    }
                }
                self.known.drain(..self.known.len().saturating_sub(KNOWN));
                match real {
                    _ if real.starts_with("<?xml") => "a manifest",
                    _ if real.contains("#EXT-X-STREAM-INF") => "a multivariant playlist",
                    _ if real.contains("#EXT-X-RENDITION-REPORT") => "a playlist with reports",
                    _ => "a playlist",
                }
            }
            (Answer::Init(port), 200) => {
                same(&what, &body.as_ref(), &Some(port));
                "an init segment"
            }
            (Answer::Media(None), 200) if body.is_some() => "a segment",
            (Answer::Media(None), 200) => "a segment as it grows",
            (Answer::Media(Some(range_of)), 206 | 416) => {
                let range = range.expect("the answer to a range says which");
                let of = range.strip_prefix("bytes ").expect("a range of bytes");
                let (span, total) = of.split_once('/').expect("a range of all");
                let total = total.parse::<u64>().ok();
                let span = span.split_once('-').map(|(first, last)| {
                    let number = |it: &str| it.parse::<u64>().expect("a number");
                    (number(first), number(last))
                });
                let port = match (total, span) {
                    (Some(total), _) => range_of.within(total),
                    // All that there was reaches as far as this does.
                    (None, Some((_, last))) => range_of.so_far(last + 1),
                    (None, None) => panic!("{what} is of nothing"),
                };
                same(&what, &span, &port);
                if let Some((first, last)) = span {
                    let length = body.expect("a range comes at once").len() as u64;
                    same(&what, &(last - first + 1), &length);
                }
                match (total, span) {
                    (Some(_), Some(_)) => "a range",
                    (_, None) => "no range",
                    (None, _) => "a range as it grows",
                }
            }
            // The track may no longer have it.
            (Answer::Media(_), 404) => "a segment whose media is gone",
            (Answer::Refused(port), _) => {
                same(&what, &status, port);
                match status {
                    400 => "refused, as it makes no sense",
                    404 => "refused, as it isn't there",
                    _ => "refused, as something failed",
                }
            }
            _ => {
                let port = match answer {
                    Answer::Text(text) => String::from_utf8(text).expect("text"),
                    Answer::Init(_) => "an init segment".to_string(),
                    Answer::Media(_) => "a segment".to_string(),
                    _ => "too far ahead".to_string(),
                };
                panic!("{what} differs\nmoq-hls: {status} {body:?}\nthe port: {port}");
            }
        };
        count("an answer", end);
    }
}
