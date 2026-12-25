/// What `generated/h264_cabac_spike/kodecs.sh` puts in place of the engine in `kodecs-h264/src/decode/cabac.rs`, so that its
/// callers stay as they are, but for the copies that they make of it.
struct Arith<'a> {
    data: &'a [u8],
    state: Phase<'a>,
}

/// kodecs saves the registers of an engine also once it has ended. It decodes nothing more with it.
enum Phase<'a> {
    Decodes(h264_cabac_spike::Engine<'a>),
    Ended {
        consumed: u64,
        offset: u64,
        range: u64,
    },
}

impl<'a> Arith<'a> {
    fn start(data: &'a [u8], at: usize) -> Result<Self, Error> {
        let engine = h264_cabac_spike::Engine::start(data, at).ok_or(Error::Range)?;
        Ok(Self {
            data,
            state: Phase::Decodes(engine),
        })
    }

    fn at(data: &'a [u8], consumed: usize, offset: u64, range: u64) -> Self {
        let engine = h264_cabac_spike::Engine::resume(data, consumed as u64, offset, range)
            .expect("the registers are an engine's");
        Self {
            data,
            state: Phase::Decodes(engine),
        }
    }

    #[inline(always)]
    fn engine(&mut self) -> &mut h264_cabac_spike::Engine<'a> {
        match &mut self.state {
            Phase::Decodes(engine) => engine,
            Phase::Ended { .. } => panic!("the engine has ended"),
        }
    }

    fn consumed(&self) -> usize {
        match &self.state {
            Phase::Decodes(engine) => engine.consumed() as usize,
            Phase::Ended { consumed, .. } => *consumed as usize,
        }
    }

    fn offset(&self) -> u64 {
        match &self.state {
            Phase::Decodes(engine) => engine.offset(),
            Phase::Ended { offset, .. } => *offset,
        }
    }

    fn range(&self) -> u64 {
        match &self.state {
            Phase::Decodes(engine) => engine.range(),
            Phase::Ended { range, .. } => *range,
        }
    }

    #[inline(always)]
    fn decision(&mut self, ctx: &mut u8) -> bool {
        let mut context = h264_cabac_spike::Context::new(*ctx);
        let bin = self.engine().decision(&mut context);
        *ctx = context.state();
        bin
    }

    #[inline(always)]
    fn bypass(&mut self) -> bool {
        self.engine().bypass()
    }

    #[inline(always)]
    fn sign(&mut self, abs: i32) -> i32 {
        select_unpredictable(self.engine().bypass(), -abs, abs)
    }

    fn terminate(&mut self) -> bool {
        let last = Phase::Ended {
            consumed: self.consumed() as u64,
            offset: self.offset(),
            range: self.range(),
        };
        let Phase::Decodes(engine) = std::mem::replace(&mut self.state, last) else {
            panic!("the engine has ended");
        };
        match engine.terminate() {
            h264_cabac_spike::Terminated::Next(next) => {
                self.state = Phase::Decodes(next);
                false
            }
            h264_cabac_spike::Terminated::End(consumed) => {
                assert_eq!(consumed as usize, self.consumed());
                true
            }
        }
    }

    fn exp_golomb(&mut self, k: u32) -> Result<u32, Error> {
        self.engine().exp_golomb(k).ok_or(Error::Range)
    }
}
