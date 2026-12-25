//! What a few bytes ask of an engine, as `cases.rt` reads them. `parity/h264_decoder` asks kodecs-h264 the same.

use h264_cabac_spike::{Context, Engine, Terminated};

/// How many contexts a script has.
const CONTEXTS: usize = 16;

/// What both engines do.
pub trait Bins<'a>: Sized {
    type Context;

    fn context(state: u8) -> Self::Context;
    fn state(context: &Self::Context) -> u8;
    fn start(data: &'a [u8], at: usize) -> Option<Self>;
    fn resume(data: &'a [u8], consumed: u64, offset: u64, range: u64) -> Option<Self>;
    fn consumed(&self) -> u64;
    fn offset(&self) -> u64;
    fn range(&self) -> u64;
    fn decision(&mut self, ctx: &mut Self::Context) -> bool;
    fn bypass(&mut self) -> bool;
    /// How many bits were taken, if it ended.
    fn terminate(self) -> Result<Self, u64>;
    fn exp_golomb(&mut self, k: u32) -> Option<u32>;
}

impl<'a> Bins<'a> for Engine<'a> {
    type Context = Context;

    fn context(state: u8) -> Context {
        Context::new(state)
    }

    fn state(context: &Context) -> u8 {
        context.state()
    }

    fn start(data: &'a [u8], at: usize) -> Option<Self> {
        Self::start(data, at)
    }

    fn resume(data: &'a [u8], consumed: u64, offset: u64, range: u64) -> Option<Self> {
        Self::resume(data, consumed, offset, range)
    }

    fn consumed(&self) -> u64 {
        self.consumed()
    }

    fn offset(&self) -> u64 {
        self.offset()
    }

    fn range(&self) -> u64 {
        self.range()
    }

    fn decision(&mut self, ctx: &mut Context) -> bool {
        self.decision(ctx)
    }

    fn bypass(&mut self) -> bool {
        self.bypass()
    }

    fn terminate(self) -> Result<Self, u64> {
        match self.terminate() {
            Terminated::Next(it) => Ok(it),
            Terminated::End(consumed) => Err(consumed),
        }
    }

    fn exp_golomb(&mut self, k: u32) -> Option<u32> {
        self.exp_golomb(k)
    }
}

/// Everything that can be seen of an engine after each step. It is `None` for a script that is cut short.
pub fn answers<'a, E: Bins<'a>>(script: &'a [u8]) -> Option<Vec<u8>> {
    let (&count, rest) = script.split_first()?;
    let (steps, rest) = rest.split_at_checked(usize::from(count))?;
    let (first, data) = rest.split_first_chunk::<CONTEXTS>()?;
    let mut contexts = first.map(E::context);
    let mut said = Vec::new();
    let mut engine = E::start(data, 0)?;
    for step in steps.iter().cycle().take(4 * steps.len()) {
        let which = step >> 3;
        match step & 7 {
            5 => said.push(engine.bypass().into()),
            6 => {
                let value = engine.exp_golomb(u32::from(which % 4));
                said.extend(value.unwrap_or(u32::MAX).to_le_bytes());
            }
            7 if which % 4 == 3 => {
                let (consumed, offset, range) =
                    (engine.consumed(), engine.offset(), engine.range());
                engine = E::resume(data, consumed, offset, range).expect("it was an engine's");
            }
            7 => match engine.terminate() {
                Ok(next) => {
                    said.push(0);
                    engine = next;
                }
                Err(consumed) => {
                    said.push(1);
                    said.extend(consumed.to_le_bytes());
                    // As after an `I_PCM`, at the next byte.
                    let at = consumed.div_ceil(8).min(data.len() as u64) as usize;
                    let Some(next) = E::start(data, at) else {
                        said.push(2);
                        return Some(said);
                    };
                    engine = next;
                }
            },
            _ => {
                let context = &mut contexts[usize::from(which) % CONTEXTS];
                said.push(engine.decision(context).into());
                said.push(E::state(context));
            }
        }
        for it in [engine.offset(), engine.range()] {
            said.extend((it as u16).to_le_bytes());
        }
        said.extend(engine.consumed().to_le_bytes());
    }
    Some(said)
}
