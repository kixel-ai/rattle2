//! What `generated/opus_range/kodecs.sh` puts in place of `kodecs-opus/src/safe/range/decoder.rs`, so that its callers stay as
//! they are.

use std::ops::Range;

/// Reads range-coded symbols from the front and raw bits from the back of a frame.
pub(crate) struct Decoder<'a>(opus_range::Decoder<'a>);

impl<'a> Decoder<'a> {
    #[inline]
    pub(crate) fn new(buf: &'a [u8]) -> Self {
        Self(opus_range::Decoder::new(buf))
    }

    #[inline]
    pub(crate) fn decode(&mut self, total: u32) -> Symbol<'_, 'a> {
        let symbol = self.0.decode(total).expect("the total is within the range");
        Symbol {
            decoder: self,
            symbol,
        }
    }

    #[inline]
    pub(crate) fn decode_bin(&mut self, bits: u32) -> Symbol<'_, 'a> {
        let symbol = self
            .0
            .decode_bin(bits)
            .expect("the total is within the range");
        Symbol {
            decoder: self,
            symbol,
        }
    }

    #[inline]
    pub(crate) fn bit_logp(&mut self, logp: u32) -> bool {
        self.0.bit_logp(logp)
    }

    #[inline]
    pub(crate) fn icdf(&mut self, table: &[u8], bits: u32) -> usize {
        self.0
            .icdf(table, bits)
            .expect("an inverse CDF ends in zero")
    }

    #[inline]
    pub(crate) fn uint(&mut self, total: u32) -> u32 {
        self.0.uint(total).expect("the total is over 1")
    }

    #[inline]
    pub(crate) fn bits(&mut self, count: u32) -> u32 {
        self.0.bits(count).expect("at most 25 bits")
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn truncate(&mut self, len: usize) {
        self.0.truncate(len);
    }

    #[inline]
    pub(crate) fn range(&self) -> u32 {
        self.0.range()
    }

    #[inline]
    pub(crate) fn tell(&self) -> u32 {
        self.0.tell()
    }

    #[inline]
    pub(crate) fn tell_frac(&self) -> u32 {
        self.0.tell_frac()
    }

    pub(crate) fn skip_to_end(&mut self) {
        self.0.skip_to_end();
    }
}

/// A located symbol, borrowing the decoder until its coding bounds are applied.
pub(crate) struct Symbol<'d, 'a> {
    decoder: &'d mut Decoder<'a>,
    symbol: opus_range::Symbol,
}

impl Symbol<'_, '_> {
    #[inline]
    pub(crate) fn index(&self) -> u32 {
        self.symbol.index()
    }

    #[inline]
    pub(crate) fn update(self, bounds: Range<u32>) {
        assert!(
            self.decoder.0.update(self.symbol, bounds.start, bounds.end),
            "the bounds hold the symbol"
        );
    }
}
