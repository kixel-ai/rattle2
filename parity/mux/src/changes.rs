//! What became of the tracks of a broadcast whose catalog changed, as `catalog` of `rattle/moq_mux_fmp4/src/cases.rt` wrote it.

use std::collections::BTreeMap;

struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        let (own, rest) = self.rest.split_at_checked(count)?;
        self.rest = rest;
        Some(own)
    }

    fn byte(&mut self) -> Option<u8> {
        self.bytes(1).map(|it| it[0])
    }

    fn number(&mut self) -> Option<u64> {
        let own = self.bytes(8)?;
        Some(u64::from_le_bytes(own.try_into().expect("8 bytes")))
    }

    fn counted(&mut self) -> Option<&'a [u8]> {
        let count = self.number()?;
        self.bytes(usize::try_from(count).ok()?)
    }

    fn option(&mut self) -> Option<Option<u64>> {
        Some(if self.byte()? == 1 {
            Some(self.number()?)
        } else {
            None
        })
    }

    fn state(&mut self) -> Option<(u8, State<'a>)> {
        let name = self.counted()?;
        let number = self.byte()?;
        let stage = self.byte()?;
        self.byte()?;
        let skips = self.byte()?;
        self.option()?;
        let numbers = [0, 2, 1][usize::from(self.byte()?)];
        self.bytes(8 * numbers)?;
        let declared = self.option()?;
        Some((
            number,
            State {
                name,
                stage,
                skips,
                declared,
            },
        ))
    }
}

struct State<'a> {
    name: &'a [u8],
    stage: u8,
    skips: u8,
    declared: Option<u64>,
}

/// The rarest thing that a track did, and the error that came of it all.
pub fn outcome(answer: &[u8]) -> String {
    let mut answer = Reader { rest: answer };
    let mut old: BTreeMap<u8, State> = BTreeMap::new();
    let mut is_written = false;
    let mut found = None;
    let mut error = None;
    let mut note = |rank: u8, what| {
        if found.is_none_or(|(other, _)| rank < other) {
            found = Some((rank, what));
        }
    };
    // The error ends an answer in the middle.
    while let Some(kind) = answer.byte() {
        match kind {
            0 | 3 => {}
            1 => {
                answer.counted();
                is_written = true;
                note(9, "written");
            }
            2 => {
                for _ in 0..answer.number().unwrap_or(0) {
                    answer.counted();
                    answer.bytes(17);
                }
            }
            _ => {
                error = Some(kind);
                break;
            }
        }
        let count = answer.byte().unwrap_or(0);
        let now: BTreeMap<u8, State> = (0..count).map_while(|_| answer.state()).collect();
        for (number, it) in &now {
            match old.get(number) {
                Some(was) if was.name != it.name && was.stage == 2 => {
                    note(3, "goes on for one that failed");
                }
                Some(was) if was.name != it.name => note(1, "goes on for one that left"),
                Some(was) if matches!(was.stage, 3 | 5) && it.stage < 3 => note(2, "returns"),
                Some(was) if is_written && was.declared != it.declared => {
                    note(5, "is declared anew")
                }
                Some(was) if it.skips > was.skips => note(4, "reads another track"),
                None if is_written && !old.is_empty() => note(0, "comes late"),
                _ if it.stage == 5 => note(6, "is put aside"),
                _ => {}
            }
        }
        old = now;
    }
    let what = found.map_or("nothing is written", |(_, what)| what);
    match error {
        Some(error) => format!("{what}, error {error}"),
        None => what.into(),
    }
}
