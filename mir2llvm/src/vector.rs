//! Operations on whole vectors. LLVM has a type for them, so the operators on their lanes are the scalars' own.

mod sha256;

use crate::Scalarized;
use crate::body::Body;
use crate::code::{Code, Kind, Scalar, U8, U32};
use crate::form::Leaf;
use crate::value::{self, Value};
use rattle_ir::syntax::*;
use rattle_ir::types::{Id, Result, Type};

/// What LLVM calls an operator on integers that gives the same for its operands in any order.
fn reduction(op: Binary, is_signed: bool) -> Option<&'static str> {
    Some(match (op, is_signed) {
        (Binary::Add(Mode::Wrapping), _) => "add",
        (Binary::Mul(Mode::Wrapping), _) => "mul",
        (Binary::Min, true) => "smin",
        (Binary::Min, false) => "umin",
        (Binary::Max, true) => "smax",
        (Binary::Max, false) => "umax",
        (Binary::BitAnd, _) => "and",
        (Binary::BitOr, _) => "or",
        (Binary::BitXor, _) => "xor",
        _ => return None,
    })
}

impl Body<'_, '_> {
    /// A vector and what it is, which has to be one.
    fn whole(&mut self, operand: &Operand) -> Result<(String, Scalar, Id)> {
        let (value, ty) = self.scalar_operand(operand)?;
        match *self.emitter.types.get(ty) {
            Type::Simd(lane, _) => Ok((value, self.scalar(ty)?, lane)),
            _ => Err("an operand isn't a vector".into()),
        }
    }

    fn whole_as(&mut self, operand: &Operand, ty: Id) -> Result<String> {
        let (value, found) = self.scalar_operand(operand)?;
        self.same(found, ty)?;
        Ok(value)
    }

    /// Notes that the operation goes lane by lane, for who asked for that.
    fn goes_by_lane(&mut self, operation: String, lane: Id, count: u64, why: String) {
        if !self.code.options.has_simd_report() {
            return;
        }
        let line = self.number.and_then(|it| {
            let written = self.written?;
            Some((written.file.clone(), (*written.statements.get(it)?)?))
        });
        self.emitter.scalarized.insert(Scalarized {
            function: self.path.clone(),
            statement: self.number,
            line,
            operation,
            lane: self.emitter.types.name(lane),
            count,
            why,
        });
    }

    /// The caller sets a local of the type `own`.
    pub fn vector(&mut self, vector: &Vector, own: Id) -> Result<Value> {
        let own_type = self.emitter.types.get(own).clone();
        Ok(Value::one(match (vector, own_type) {
            (Vector::EachLane(rvalue), Type::Simd(lane, count)) => {
                self.each_lane(rvalue, lane, count)?
            }
            (Vector::AllOnesIf(rvalue), Type::Simd(_, count)) => {
                let bool = self.emitter.types.known.bool;
                let test = self.each_lane(rvalue, bool, count)?;
                let mask = self.scalar(own)?;
                if !matches!(mask.kind, Kind::Int { .. }) {
                    return Err("a mask's lanes aren't integers".into());
                }
                let flags = mask.with(Kind::Bool).text();
                self.code
                    .value(format_args!("sext {flags} {test} to {}", mask.text()))
            }
            (Vector::FromArray(operand), Type::Simd(lane, count)) => {
                let (value, ty) = self.operand(operand)?;
                let array = self.emitter.types.find(&Type::Array(lane, count))?;
                self.same(ty, array)?;
                match value {
                    Value::Leaves(lanes) => {
                        let why = "the array is in registers, one for each element";
                        self.goes_by_lane("from_array".into(), lane, count, why.into());
                        let lanes: Vec<Value> = lanes.into_iter().map(Value::one).collect();
                        return self.build(own, 0, &lanes);
                    }
                    Value::Memory { pointer, .. } => {
                        // The array may be less aligned than a vector.
                        return self.load(own, &pointer, true);
                    }
                    Value::Any => "undef".into(),
                }
            }
            (Vector::ToArray(operand), Type::Array(lane, count)) => {
                let (value, scalar, found) = self.whole(operand)?;
                self.same(found, lane)?;
                if scalar.lanes != Some(count) {
                    return Err("an array has another length than its vector".into());
                }
                let form = self.emitter.form(own)?;
                if form.leaves.is_some() {
                    let why = "the array is in registers, one for each element";
                    self.goes_by_lane("to_array".into(), lane, count, why.into());
                    let lanes = (0..count).map(|it| self.lane(scalar, &value, it));
                    return Ok(Value::Leaves(lanes.collect()));
                }
                let to = self.target(own)?;
                let leaf = Leaf {
                    offset: 0,
                    scalar,
                    valid: crate::form::Valid::Any,
                };
                value::store_leaf(&mut self.code, leaf, &to, &value, true);
                return Ok(Value::Memory {
                    pointer: to,
                    is_fixed: true,
                });
            }
            (Vector::ToBitmask(operand), Type::Int(Int::U64)) => {
                let (value, scalar, _) = self.whole(operand)?;
                let count = scalar.lanes.unwrap_or(0);
                if count > 64 {
                    return Err("a mask has too many lanes".into());
                }
                let flags = match scalar.kind {
                    Kind::Bool => value,
                    Kind::Int { .. } => top_bits(&mut self.code, scalar, &value),
                    _ => return Err("a mask's lanes have no top bit".into()),
                };
                let bits = self
                    .code
                    .value(format_args!("bitcast <{count} x i1> {flags} to i{count}"));
                match count {
                    64 => bits,
                    _ => self.code.value(format_args!("zext i{count} {bits} to i64")),
                }
            }
            (Vector::Select(mask, chosen, a, b), Type::Simd(_, count)) => {
                let (a, b) = (self.whole_as(a, own)?, self.whole_as(b, own)?);
                let (chosen, ty) = self.scalar_operand(chosen)?;
                let scalar = self.scalar(ty)?;
                let flags = match (mask, scalar.kind, scalar.lanes) {
                    (Mask::TopBits, Kind::Int { .. }, Some(own)) if own == count => {
                        top_bits(&mut self.code, scalar, &chosen)
                    }
                    (Mask::SetBits, Kind::Int { bits, .. }, None) if u64::from(bits) >= count => {
                        let bits = match u64::from(bits) == count {
                            true => chosen,
                            false => self.code.value(format_args!(
                                "trunc {} {chosen} to i{count}",
                                scalar.text()
                            )),
                        };
                        self.code
                            .value(format_args!("bitcast i{count} {bits} to <{count} x i1>"))
                    }
                    _ => return Err("a mask isn't what its kind says".into()),
                };
                let ty = self.scalar(own)?.text();
                self.code.value(format_args!(
                    "select <{count} x i1> {flags}, {ty} {a}, {ty} {b}"
                ))
            }
            (Vector::Fold(op, start, vector), _) => {
                let mut result = self.whole_as(start, own)?;
                let (vector, scalar, lane) = self.whole(vector)?;
                self.same(lane, own)?;
                let one = scalar.lane();
                let is_signed = matches!(
                    scalar.kind,
                    Kind::Int {
                        is_signed: true,
                        ..
                    }
                );
                let is_integer = matches!(scalar.kind, Kind::Int { .. });
                match reduction(*op, is_signed).filter(|_| is_integer) {
                    Some(name) => {
                        let all = self.code.value(format_args!(
                            "call {} @llvm.vector.reduce.{name}.{}({} {vector})",
                            one.text(),
                            scalar.suffix(),
                            scalar.text()
                        ));
                        self.code.binary(*op, one, one, &result, &all)?
                    }
                    None => {
                        let count = scalar.lanes.unwrap_or(0);
                        let why = format!(
                            "no reduction of LLVM's is sure to give what `{op:?}` does in this order"
                        );
                        self.goes_by_lane(format!("fold {op:?}"), own, count, why);
                        for index in 0..scalar.lanes.unwrap_or(0) {
                            let lane = self.lane(scalar, &vector, index);
                            result = self.code.binary(*op, one, one, &result, &lane)?;
                        }
                        result
                    }
                }
            }
            (Vector::Shuffle(a, b, indices), Type::Simd(lane, count)) => {
                let (a, first, found) = self.whole(a)?;
                self.same(found, lane)?;
                let (b, second, found) = self.whole(b)?;
                self.same(found, lane)?;
                if indices.len() as u64 != count {
                    return Err("a shuffle has another number of lanes".into());
                }
                let (left, right) = (first.lanes.unwrap_or(0), second.lanes.unwrap_or(0));
                if indices.iter().any(|&it| it as u64 >= left + right) {
                    return Err("a shuffle has no such lane".into());
                }
                let picked = indices.iter().map(|&it| it as u64);
                if left == right {
                    let picked: Vec<String> = picked.map(|it| format!("i32 {it}")).collect();
                    let ty = first.text();
                    self.code.value(format_args!(
                        "shufflevector {ty} {a}, {ty} {b}, <{count} x i32> <{}>",
                        picked.join(", ")
                    ))
                } else {
                    let why = format!("the vectors have {left} and {right} lanes");
                    self.goes_by_lane("shuffle".into(), lane, count, why);
                    let mut lanes = Vec::new();
                    for index in picked.collect::<Vec<u64>>() {
                        lanes.push(Value::one(match index < left {
                            true => self.lane(first, &a, index),
                            false => self.lane(second, &b, index - left),
                        }));
                    }
                    return self.build(own, 0, &lanes);
                }
            }
            (Vector::Swizzle(table, indices), Type::Simd(..)) => {
                let (table, from, _) = self.whole(table)?;
                let indices = self.whole_as(indices, own)?;
                let own = self.scalar(own)?;
                if own.lane() != U8 || from.lane() != U8 {
                    return Err("no translation for a swizzle of other lanes than `u8`".into());
                }
                self.swizzle(from, &table, own, &indices)?
            }
            (Vector::Sha256Rounds(state, sums), Type::Simd(lane, 8))
                if lane == self.emitter.types.known.u32 =>
            {
                let state = self
                    .sha_words(state, 8)
                    .map_err(|e| format!("sha256_rounds: {e}"))?;
                let sums = self
                    .sha_words(sums, 4)
                    .map_err(|e| format!("sha256_rounds: {e}"))?;
                if self.code.options.has_sha256() {
                    self.sha_rounds_hardware(&state, &sums)
                } else {
                    self.goes_by_lane(
                        "sha256_rounds".into(),
                        lane,
                        8,
                        "the target may lack SHA-256 instructions".into(),
                    );
                    self.sha_rounds_scalar(&state, &sums)
                }
            }
            (Vector::Sha256Schedule(words), Type::Simd(lane, 4))
                if lane == self.emitter.types.known.u32 =>
            {
                let words = self
                    .sha_words(words, 16)
                    .map_err(|e| format!("sha256_schedule: {e}"))?;
                if self.code.options.has_sha256() {
                    self.sha_schedule_hardware(&words)
                } else {
                    self.goes_by_lane(
                        "sha256_schedule".into(),
                        lane,
                        4,
                        "the target may lack SHA-256 instructions".into(),
                    );
                    self.sha_schedule_scalar(&words)
                }
            }
            (Vector::Sha256Rounds(..), _) => {
                return Err("sha256_rounds must give eight u32 lanes".into());
            }
            (Vector::Sha256Schedule(..), _) => {
                return Err("sha256_schedule must give four u32 lanes".into());
            }
            _ => return Err("a vector operation's result has another type".into()),
        }))
    }

    fn each_lane(&mut self, rvalue: &Rvalue, lane: Id, count: u64) -> Result<String> {
        self.lanes = Some(count);
        let value = self.rvalue(rvalue, lane);
        self.lanes = None;
        let (value, ty) = value?;
        self.same(ty, lane)?;
        match value {
            Value::Leaves(mut values) if values.len() == 1 => Ok(values.remove(0)),
            _ => Err("a lane isn't a scalar".into()),
        }
    }

    fn lane(&mut self, scalar: Scalar, value: &str, index: u64) -> String {
        self.code.value(format_args!(
            "extractelement {} {value}, i64 {index}",
            scalar.text()
        ))
    }

    /// Looks each index up in the table. One past its end gives 0.
    fn swizzle(&mut self, from: Scalar, table: &str, own: Scalar, indices: &str) -> Result<String> {
        let (size, count) = (from.lanes.unwrap_or(0), own.lanes.unwrap_or(0));
        let ty = own.text();
        let options = self.code.options;
        let is_arm = options.target().is_arm();
        if size == 16 && is_arm && matches!(count, 8 | 16) {
            return Ok(self.code.value(format_args!(
                "call {ty} @llvm.aarch64.neon.tbl1.v{count}i8(<16 x i8> {table}, {ty} {indices})"
            )));
        }
        if size == 16 && count == 16 && options.has_ssse3() {
            // It gives 0 for an index with its top bit set, and else reads the low four.
            let indices = self.code.value(format_args!(
                "call {ty} @llvm.uadd.sat.v16i8({ty} {indices}, {ty} {})",
                own.number(0x70)
            ));
            return Ok(self.code.value(format_args!(
                "call {ty} @llvm.x86.ssse3.pshuf.b.128({ty} {table}, {ty} {indices})"
            )));
        }
        if size == 16 && count == 16 && options.has_simd128() {
            // It gives 0 for each index past the end.
            return Ok(self.code.value(format_args!(
                "call {ty} @llvm.wasm.swizzle({ty} {table}, {ty} {indices})"
            )));
        }
        let why = match (is_arm, size, count) {
            _ if options.target().is_wasm() => {
                format!(
                    "`i8x16.swizzle` of `simd128` looks up 16 bytes in 16, and these are {count} in {size}"
                )
            }
            (true, ..) => {
                format!("Arm looks up 8 or 16 bytes in 16, and these are {count} in {size}")
            }
            (false, 16, 16) => "the processor may lack `ssse3`, whose `pshufb` does it".into(),
            (false, ..) => {
                format!("`pshufb` looks up 16 bytes in 16, and these are {count} in {size}")
            }
        };
        let byte = self.emitter.types.known.u8;
        self.goes_by_lane("swizzle".into(), byte, count, why);
        let mut lanes = "poison".to_string();
        for lane in 0..count {
            let index = self.lane(own, indices, lane);
            let index = self.code.resize(U8, U32, &index);
            let is_inside = self
                .code
                .value(format_args!("icmp ult i32 {index}, {size}"));
            let byte = self.code.value(format_args!(
                "extractelement {} {table}, i32 {index}",
                from.text()
            ));
            let byte = self
                .code
                .value(format_args!("select i1 {is_inside}, i8 {byte}, i8 0"));
            lanes = self.code.value(format_args!(
                "insertelement {ty} {lanes}, i8 {byte}, i64 {lane}"
            ));
        }
        Ok(lanes)
    }
}

/// Whether each lane's top bit is set.
fn top_bits(code: &mut Code, scalar: Scalar, value: &str) -> String {
    code.value(format_args!(
        "icmp slt {} {value}, zeroinitializer",
        scalar.text()
    ))
}
