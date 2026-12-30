//! Operations on bit strings, regardless of the operands' signedness.

use super::{Code, Kind, Scalar, U32, U64};

impl Code<'_> {
    /// The rank of a selected bit is the number of selected places below it.
    /// At every step rank is at most the position, so both shifts are in range.
    pub(super) fn move_bits(
        &mut self,
        it: Scalar,
        source: &str,
        mask: &str,
        deposit: bool,
    ) -> String {
        if it.lanes.is_none() && self.options.has_bmi2() {
            let op = if deposit { "pdep" } else { "pext" };
            if it.bits() == 128 {
                let low_source = self.resize(it, U64, source);
                let low_mask = self.resize(it, U64, mask);
                let low = self.move_bits(U64, &low_source, &low_mask, deposit);
                let low = self.resize(U64, it, &low);
                let rank = self.intrinsic("ctpop", U64, &[&low_mask]);
                let rank = self.resize(U64, it, &rank);
                let (from, to) = if deposit {
                    (rank.as_str(), "64")
                } else {
                    ("64", rank.as_str())
                };
                let high_source = self.value(format_args!("lshr i128 {source}, {from}"));
                let high_mask = self.value(format_args!("lshr i128 {mask}, 64"));
                let high_source = self.resize(it, U64, &high_source);
                let high_mask = self.resize(it, U64, &high_mask);
                let high = self.move_bits(U64, &high_source, &high_mask, deposit);
                let high = self.resize(U64, it, &high);
                let high = self.value(format_args!("shl i128 {high}, {to}"));
                return self.value(format_args!("or i128 {low}, {high}"));
            }
            let word = if it.bits() <= 32 { U32 } else { U64 };
            let unsigned = Scalar::integer(it.bits(), false);
            let source = self.resize(unsigned, word, source);
            let mask = self.resize(unsigned, word, mask);
            let ty = word.text();
            let result = self.value(format_args!(
                "call {ty} @llvm.x86.bmi.{op}.{}({ty} {source}, {ty} {mask})",
                word.bits()
            ));
            return self.resize(word, it, &result);
        }
        let ty = it.text();
        let (mut rank, mut result) = (it.zero(), it.zero());
        for position in 0..it.bits() {
            let place = it.number(position);
            let selected = self.value(format_args!("lshr {ty} {mask}, {place}"));
            let selected = self.value(format_args!("and {ty} {selected}, {}", it.number(1)));
            let (from, to) = if deposit {
                (&rank, &place)
            } else {
                (&place, &rank)
            };
            let bit = self.value(format_args!("lshr {ty} {source}, {from}"));
            let bit = self.value(format_args!("and {ty} {bit}, {selected}"));
            let moved = self.value(format_args!("shl {ty} {bit}, {to}"));
            result = self.value(format_args!("or {ty} {result}, {moved}"));
            rank = self.value(format_args!("add {ty} {rank}, {selected}"));
        }
        result
    }

    /// Each set coefficient of `b` contributes a shifted copy of `a`, without
    /// carries. The second result is the upper half for the widening operation.
    pub fn carryless(&mut self, it: Scalar, a: &str, b: &str, wide: bool) -> [String; 2] {
        let bits = it.bits();
        if it.lanes.is_none() && self.options.has_carryless() {
            let unsigned = Scalar::integer(bits, false);
            let x = self.resize(unsigned, U64, a);
            let y = self.resize(unsigned, U64, b);
            let low_product = self.product64(&x, &y);
            if bits <= 64 {
                let high = self.value(format_args!("lshr i128 {low_product}, {bits}"));
                return [low_product, high]
                    .map(|value| self.resize(Scalar::integer(128, false), it, &value));
            }
            let high_a = self.value(format_args!("lshr i128 {a}, 64"));
            let high_b = self.value(format_args!("lshr i128 {b}, 64"));
            let high_a = self.resize(it, U64, &high_a);
            let high_b = self.resize(it, U64, &high_b);
            let p = self.product64(&x, &high_b);
            let q = self.product64(&high_a, &y);
            let middle = self.value(format_args!("xor i128 {p}, {q}"));
            let left = self.value(format_args!("shl i128 {middle}, 64"));
            let low = self.value(format_args!("xor i128 {low_product}, {left}"));
            let high = if wide {
                let right = self.value(format_args!("lshr i128 {middle}, 64"));
                let high = self.product64(&high_a, &high_b);
                self.value(format_args!("xor i128 {high}, {right}"))
            } else {
                it.zero()
            };
            return [low, high];
        }
        let ty = it.text();
        let flag = it.with(Kind::Bool).text();
        let (mut low, mut high) = (it.zero(), it.zero());
        for position in 0..bits {
            let bit = self.value(format_args!(
                "and {ty} {b}, {}",
                it.number(1u128 << position)
            ));
            let set = self.value(format_args!("icmp ne {ty} {bit}, {}", it.zero()));
            let term = self.value(format_args!(
                "select {flag} {set}, {ty} {a}, {ty} {}",
                it.zero()
            ));
            let part = self.value(format_args!("shl {ty} {term}, {}", it.number(position)));
            low = self.value(format_args!("xor {ty} {low}, {part}"));
            if wide && position != 0 {
                let part = self.value(format_args!(
                    "lshr {ty} {term}, {}",
                    it.number(bits - position)
                ));
                high = self.value(format_args!("xor {ty} {high}, {part}"));
            }
        }
        [low, high]
    }

    fn product64(&mut self, a: &str, b: &str) -> String {
        let (ty, product) = if self.options.target().is_arm() {
            (
                "<16 x i8>",
                self.value(format_args!(
                    "call <16 x i8> @llvm.aarch64.neon.pmull64(i64 {a}, i64 {b})"
                )),
            )
        } else {
            let a = self.value(format_args!(
                "insertelement <2 x i64> zeroinitializer, i64 {a}, i64 0"
            ));
            let b = self.value(format_args!(
                "insertelement <2 x i64> zeroinitializer, i64 {b}, i64 0"
            ));
            (
                "<2 x i64>",
                self.value(format_args!(
                    "call <2 x i64> @llvm.x86.pclmulqdq(<2 x i64> {a}, <2 x i64> {b}, i8 0)"
                )),
            )
        };
        self.value(format_args!("bitcast {ty} {product} to i128"))
    }
}
