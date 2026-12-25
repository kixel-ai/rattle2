/// What `generated/h264_cabac_spike/kodecs.sh` puts in place of the engine in `kodecs-h264/src/decode/cabac.rs`, so that its
/// callers stay as they are.
#[derive(Clone, Copy)]
struct Arith<'a> {
    data: &'a [u8],
    engine: h264_cabac_spike::Engine<'a>,
}

impl<'a> Arith<'a> {
    fn start(data: &'a [u8], at: usize) -> Result<Self, Error> {
        let engine = h264_cabac_spike::Engine::start(data, at).ok_or(Error::Range)?;
        Ok(Self { data, engine })
    }

    fn at(data: &'a [u8], consumed: usize, offset: u64, range: u64) -> Self {
        let engine = h264_cabac_spike::Engine::resume(data, consumed as u64, offset, range)
            .expect("the registers are an engine's");
        Self { data, engine }
    }

    fn consumed(&self) -> usize {
        self.engine.consumed() as usize
    }

    fn offset(&self) -> u64 {
        self.engine.offset()
    }

    fn range(&self) -> u64 {
        self.engine.range()
    }

    #[inline(always)]
    fn decision(&mut self, ctx: &mut u8) -> bool {
        let mut context = h264_cabac_spike::Context::new(*ctx);
        let bin = self.engine.decision(&mut context);
        *ctx = context.state();
        bin
    }

    #[inline(always)]
    fn bypass(&mut self) -> bool {
        self.engine.bypass()
    }

    #[inline(always)]
    fn sign(&mut self, abs: i32) -> i32 {
        select_unpredictable(self.engine.bypass(), -abs, abs)
    }

    fn terminate(&mut self) -> bool {
        match self.engine.terminate() {
            h264_cabac_spike::Terminated::Next(next) => {
                self.engine = next;
                false
            }
            // This engine has taken as many bits, which is all that is asked of it from here on.
            h264_cabac_spike::Terminated::End(_) => true,
        }
    }

    fn exp_golomb(&mut self, k: u32) -> Result<u32, Error> {
        self.engine.exp_golomb(k).ok_or(Error::Range)
    }
}
