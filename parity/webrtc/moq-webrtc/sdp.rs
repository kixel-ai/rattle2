//! What `cases.rt` calls of the texts, without str0m's parser.

use super::*;

pub(crate) use super::whole;

pub(crate) struct Parsed {
    pub(crate) error: u8,
    inner: Option<(String, Refused, usize)>,
}

/// As `super::parse_offer`, up to what str0m reads.
pub(crate) fn parse_offer(offer: &str, every: bool) -> Parsed {
    let lines = if every {
        Lines::Every
    } else {
        Lines::FirstOfKind
    };
    let sections = offer.split('\n').filter(|it| it.starts_with("m=")).count();
    let failed = |error| Parsed { error, inner: None };
    match refuse(offer, lines) {
        Ok((text, refused)) => match sections.saturating_sub(refused.sections.len()) {
            0 => failed(1),
            it if it > MAX_SECTIONS => failed(2),
            it => Parsed {
                error: 0,
                inner: Some((text.into_owned(), refused, it)),
            },
        },
        Err(Error::InvalidSdp(why)) if why.contains("protocol") => failed(3),
        Err(Error::InvalidSdp(why)) if why.contains("format") => failed(4),
        Err(Error::InvalidSdp(why)) if why.contains("a=mid") => failed(5),
        Err(other) => panic!("{other} is new"),
    }
}

impl Parsed {
    pub(crate) fn text(&self, _: &str) -> (String, u64) {
        let Some((text, _, sections)) = &self.inner else {
            return (String::new(), 0);
        };
        (text.clone(), *sections as u64)
    }

    pub(crate) fn password(&self) -> Option<&str> {
        ice_password(&self.inner.as_ref()?.0)
    }

    pub(crate) fn render_answer(&self, answer: &str) -> Option<String> {
        Some(render(answer, &self.inner.as_ref()?.1))
    }
}

pub(crate) fn cap_answer(answer: &str, bps: u64) -> String {
    super::cap_answer(answer, moq_net::bandwidth::Rate::from_bps(bps))
}
