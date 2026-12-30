//! SHA-256 as four rounds with W + K already added, or four more words of the schedule.
use crate::body::Body;
use crate::code::{Scalar, U32};
use rattle_ir::syntax::Operand;
use rattle_ir::types::Result;

impl Body<'_, '_> {
    pub(super) fn sha_words(&mut self, input: &Operand, count: u64) -> Result<String> {
        let (value, scalar, _) = self.whole(input)?;
        if scalar.lane() != U32 || scalar.lanes != Some(count) {
            return Err(format!("SHA-256 expects {count} u32 lanes"));
        }
        Ok(value)
    }

    fn unpack<const N: usize>(&mut self, value: &str) -> [String; N] {
        let ty = Scalar {
            lanes: Some(N as u64),
            ..U32
        };
        std::array::from_fn(|i| self.lane(ty, value, i as u64))
    }

    fn pack_words(&mut self, values: &[String]) -> String {
        let count = values.len();
        let mut result = "poison".to_string();
        for (index, value) in values.iter().enumerate() {
            result = self.code.value(format_args!(
                "insertelement <{count} x i32> {result}, i32 {value}, i64 {index}"
            ));
        }
        result
    }

    fn sigma(&mut self, value: &str, [a, b, c]: [u32; 3], small: bool) -> String {
        let rotate = |n| format!("call i32 @llvm.fshr.i32(i32 {value}, i32 {value}, i32 {n})");
        let x = self.code.value(format_args!("{}", rotate(a)));
        let y = self.code.value(format_args!("{}", rotate(b)));
        let z = if small {
            self.code.value(format_args!("lshr i32 {value}, {c}"))
        } else {
            self.code.value(format_args!("{}", rotate(c)))
        };
        let xy = self.code.value(format_args!("xor i32 {x}, {y}"));
        self.code.value(format_args!("xor i32 {xy}, {z}"))
    }

    pub(super) fn sha_rounds_scalar(&mut self, state: &str, sums: &str) -> String {
        let mut words = self.unpack::<8>(state);
        for sum in self.unpack::<4>(sums) {
            let [a, b, c, d, e, f, g, h] = words;
            let sigma0 = self.sigma(&a, [2, 13, 22], false);
            let sigma1 = self.sigma(&e, [6, 11, 25], false);
            let ef = self.code.value(format_args!("and i32 {e}, {f}"));
            let not_e = self.code.value(format_args!("xor i32 {e}, -1"));
            let not_eg = self.code.value(format_args!("and i32 {not_e}, {g}"));
            let choice = self.code.value(format_args!("xor i32 {ef}, {not_eg}"));
            let ab = self.code.value(format_args!("and i32 {a}, {b}"));
            let ac = self.code.value(format_args!("and i32 {a}, {c}"));
            let bc = self.code.value(format_args!("and i32 {b}, {c}"));
            let majority = self.code.value(format_args!("xor i32 {ab}, {ac}"));
            let majority = self.code.value(format_args!("xor i32 {majority}, {bc}"));
            let t1 = self.code.value(format_args!("add i32 {h}, {sigma1}"));
            let t1 = self.code.value(format_args!("add i32 {t1}, {choice}"));
            let t1 = self.code.value(format_args!("add i32 {t1}, {sum}"));
            let t2 = self
                .code
                .value(format_args!("add i32 {sigma0}, {majority}"));
            let next_a = self.code.value(format_args!("add i32 {t1}, {t2}"));
            let next_e = self.code.value(format_args!("add i32 {d}, {t1}"));
            words = [next_a, a, b, c, next_e, e, f, g];
        }
        self.pack_words(&words)
    }

    pub(super) fn sha_schedule_scalar(&mut self, words: &str) -> String {
        let mut w = Vec::from(self.unpack::<16>(words));
        // The last two words already depend on the first two just produced.
        for i in 0..4 {
            let s0 = self.sigma(&w[i + 1], [7, 18, 3], true);
            let s1 = self.sigma(&w[i + 14], [17, 19, 10], true);
            let start = self.code.value(format_args!("add i32 {}, {s0}", w[i]));
            let partial = self
                .code
                .value(format_args!("add i32 {start}, {}", w[i + 9]));
            w.push(self.code.value(format_args!("add i32 {partial}, {s1}")));
        }
        self.pack_words(&w[16..])
    }

    /// Select four words of one vector, in hardware lane order.
    fn words(&mut self, lanes: u32, value: &str, indices: [u32; 4]) -> String {
        let [a, b, c, d] = indices;
        self.code.value(format_args!("shufflevector <{lanes} x i32> {value}, <{lanes} x i32> poison, <4 x i32> <i32 {a}, i32 {b}, i32 {c}, i32 {d}>"))
    }

    fn sha_instruction(&mut self, name: &str, operands: &[&str]) -> String {
        let args = operands
            .iter()
            .map(|it| format!("<4 x i32> {it}"))
            .collect::<Vec<_>>();
        self.code.value(format_args!(
            "call <4 x i32> @llvm.{name}({})",
            args.join(", ")
        ))
    }

    pub(super) fn sha_rounds_hardware(&mut self, state: &str, sums: &str) -> String {
        let (a, b, indices) = if self.code.options.target().is_arm() {
            let abcd = self.words(8, state, [0, 1, 2, 3]);
            let efgh = self.words(8, state, [4, 5, 6, 7]);
            let a = self.sha_instruction("aarch64.crypto.sha256h", &[&abcd, &efgh, sums]);
            let b = self.sha_instruction("aarch64.crypto.sha256h2", &[&efgh, &abcd, sums]);
            (a, b, [0, 1, 2, 3, 4, 5, 6, 7])
        } else {
            // SHA-NI numbers state words from the high end, sums from the low end.
            let abef = self.words(8, state, [5, 4, 1, 0]);
            let cdgh = self.words(8, state, [7, 6, 3, 2]);
            let next = self.words(4, sums, [2, 3, 0, 1]);
            let b = self.sha_instruction("x86.sha256rnds2", &[&cdgh, &abef, sums]);
            let a = self.sha_instruction("x86.sha256rnds2", &[&abef, &b, &next]);
            (a, b, [3, 2, 7, 6, 1, 0, 5, 4])
        };
        let picked = indices.map(|i| format!("i32 {i}")).join(", ");
        self.code.value(format_args!(
            "shufflevector <4 x i32> {a}, <4 x i32> {b}, <8 x i32> <{picked}>"
        ))
    }

    pub(super) fn sha_schedule_hardware(&mut self, words: &str) -> String {
        let a = self.words(16, words, [0, 1, 2, 3]);
        let b = self.words(16, words, [4, 5, 6, 7]);
        let d = self.words(16, words, [12, 13, 14, 15]);
        if self.code.options.target().is_arm() {
            let c = self.words(16, words, [8, 9, 10, 11]);
            let start = self.sha_instruction("aarch64.crypto.sha256su0", &[&a, &b]);
            self.sha_instruction("aarch64.crypto.sha256su1", &[&start, &c, &d])
        } else {
            let w7 = self.words(16, words, [9, 10, 11, 12]);
            let start = self.sha_instruction("x86.sha256msg1", &[&a, &b]);
            let sum = self.code.value(format_args!("add <4 x i32> {start}, {w7}"));
            self.sha_instruction("x86.sha256msg2", &[&sum, &d])
        }
    }
}
