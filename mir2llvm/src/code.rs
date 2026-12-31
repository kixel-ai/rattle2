//! Instructions of LLVM for the operators on scalars, and on vectors of them. `logic/semantics/language/src/Operators.antt`
//! in Rattle says what each computes.
//!
//! LLVM has one operator for a number and for a vector, so a [`Scalar`] here may be either.

mod bits;

use crate::debug::{Node, Scope};
use crate::{Facts, Options};
use rattle_ir::layout::Width;
use rattle_ir::syntax::{Binary, Cast, Format, Int, Mode, Rounding, Unary};
use rattle_ir::types::{Id, Result, Type};
use rattle_lower::mono::TypeTable;
use std::fmt::{Arguments, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bool,
    Int { bits: u32, is_signed: bool },
    Float(Format),
    Pointer,
}

/// What one register of LLVM's holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scalar {
    pub kind: Kind,
    /// `None` if it isn't a vector.
    pub lanes: Option<u64>,
}

pub const U8: Scalar = Scalar::integer(8, false);
pub const U32: Scalar = Scalar::integer(32, false);
pub const U64: Scalar = Scalar::integer(64, false);
pub const BOOL: Scalar = Scalar::one(Kind::Bool);
pub const POINTER: Scalar = Scalar::one(Kind::Pointer);

/// A `usize`.
pub const fn word(width: Width) -> Scalar {
    match width {
        Width::Bits32 => U32,
        Width::Bits64 => U64,
    }
}

impl Scalar {
    pub const fn one(kind: Kind) -> Scalar {
        Scalar { kind, lanes: None }
    }

    pub const fn integer(bits: u32, is_signed: bool) -> Scalar {
        Scalar::one(Kind::Int { bits, is_signed })
    }

    pub fn of(types: &TypeTable, id: Id, width: Width) -> Option<Scalar> {
        let int = |it: Int| Scalar::integer(it.bits(), it.is_signed());
        Some(match types.get(id) {
            Type::Bool => BOOL,
            Type::Usize => word(width),
            Type::Isize => Scalar::integer(word(width).bits(), true),
            Type::Int(it) => int(*it),
            Type::Float(it) | Type::MaybeNan(it) => Scalar::one(Kind::Float(*it)),
            Type::RawPointer | Type::NonNull => POINTER,
            Type::Simd(lane, count) => Scalar {
                lanes: Some(*count),
                ..Scalar::of(types, *lane, width)?
            },
            _ => return None,
        })
    }

    pub fn with(self, kind: Kind) -> Scalar {
        Scalar { kind, ..self }
    }

    pub fn lane(self) -> Scalar {
        Scalar::one(self.kind)
    }

    /// The bits of one lane in memory, where a pointer has the most that any target's has.
    pub fn bits(self) -> u32 {
        match self.kind {
            Kind::Bool => 8,
            Kind::Int { bits, .. } => bits,
            Kind::Float(Format::F32) => 32,
            Kind::Float(Format::F64) | Kind::Pointer => 64,
        }
    }

    pub fn bytes(self, width: Width) -> u64 {
        let lane = match self.kind {
            Kind::Pointer => width.bytes(),
            _ => u64::from(self.bits() / 8),
        };
        lane * self.lanes.unwrap_or(1)
    }

    fn is_signed(self) -> bool {
        matches!(
            self.kind,
            Kind::Int {
                is_signed: true,
                ..
            }
        )
    }

    fn lane_text(self) -> String {
        match self.kind {
            Kind::Bool => "i1".into(),
            Kind::Int { bits, .. } => format!("i{bits}"),
            Kind::Float(Format::F32) => "float".into(),
            Kind::Float(Format::F64) => "double".into(),
            Kind::Pointer => "ptr".into(),
        }
    }

    /// Its type in a register.
    pub fn text(self) -> String {
        match self.lanes {
            None => self.lane_text(),
            Some(count) => format!("<{count} x {}>", self.lane_text()),
        }
    }

    /// Its type in memory, where a `bool` is a byte.
    pub fn stored(self) -> Scalar {
        match self.kind {
            Kind::Bool => self.with(Kind::Int {
                bits: 8,
                is_signed: false,
            }),
            _ => self,
        }
    }

    /// What ends the name of an intrinsic for it.
    pub fn suffix(self) -> String {
        let lane = match self.kind {
            Kind::Float(Format::F32) => "f32".into(),
            Kind::Float(Format::F64) => "f64".into(),
            Kind::Pointer => "p0".into(),
            _ => self.lane_text(),
        };
        match self.lanes {
            None => lane,
            Some(count) => format!("v{count}{lane}"),
        }
    }

    /// This number in each lane.
    pub fn number(self, number: impl std::fmt::Display) -> String {
        match self.lanes {
            None => number.to_string(),
            Some(_) => format!("splat ({} {number})", self.lane_text()),
        }
    }

    pub fn zero(self) -> String {
        match (self.lanes, self.kind) {
            (Some(_), _) | (None, Kind::Float(_)) => "zeroinitializer".into(),
            (None, Kind::Pointer) => "null".into(),
            (None, Kind::Bool) => "false".into(),
            (None, Kind::Int { .. }) => "0".into(),
        }
    }

    /// The first and the last number of an integer.
    fn ends(self) -> (i128, u128) {
        let bits = self.bits();
        match self.is_signed() {
            true => (
                i128::MIN >> (128 - bits),
                (i128::MAX >> (128 - bits)) as u128,
            ),
            false => (0, u128::MAX >> (128 - bits)),
        }
    }

    fn name(self) -> String {
        let sign = if self.is_signed() { "signed " } else { "" };
        format!("{sign}{}", self.text())
    }
}

/// A function's instructions so far.
pub struct Code<'o> {
    pub options: &'o Options,
    /// Each `alloca`. They go first in the entry block, so that LLVM makes room for each only once.
    allocas: String,
    pub text: String,
    next: usize,
    /// The label of the block that the next instruction goes to.
    pub block: String,
    /// The function for debuggers, if someone asked for that.
    pub scope: Option<Scope<'o>>,
    /// Where the next instruction is written. There is one for each if there is a scope.
    pub place: Option<Node>,
    /// Whether LLVM may call a function of the proven wide helper crate for an instruction.
    pub needs_wide: bool,
    /// Whether a test leads to the block that traps.
    has_trap: bool,
}

/// The one block of a function that traps. No other label is without a number but the entry's and the allocator's.
const TRAP: &str = "trap";

fn no_rule<T>(what: &str, op: impl std::fmt::Debug, scalar: Scalar) -> Result<T> {
    Err(format!(
        "no translation for {what} `{op:?}` on `{}`",
        scalar.name()
    ))
}

impl<'o> Code<'o> {
    /// What has no place of its own gets that of the scope, which is in no line.
    pub fn new(options: &'o Options, scope: Option<Scope<'o>>) -> Self {
        Code {
            options,
            allocas: String::new(),
            text: String::new(),
            next: 0,
            block: "entry".into(),
            scope,
            place: scope.map(|it| it.nowhere),
            needs_wide: false,
            has_trap: false,
        }
    }

    pub fn width(&self) -> Width {
        self.options.target().width()
    }

    /// The type of a `usize`.
    pub fn word(&self) -> Scalar {
        word(self.width())
    }

    /// The function's whole definition, after its head and up to its last brace.
    pub fn body(&self) -> String {
        let debug = self.scope.map(|it| format!("!dbg !{} ", it.node));
        let trap = match self.has_trap {
            true => format!("{TRAP}:\n  call void @llvm.trap()\n  unreachable\n"),
            false => String::new(),
        };
        format!(
            "{}{{\nentry:\n{}{}{trap}}}\n",
            debug.unwrap_or_default(),
            self.allocas,
            self.text
        )
    }

    fn ends_line(&mut self) {
        if let Some(it) = self.place {
            let _ = write!(self.text, ", !dbg !{it}");
        }
        self.text.push('\n');
    }

    pub fn facts(&self) -> Facts {
        self.options.facts()
    }

    pub fn number(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    pub fn line(&mut self, text: Arguments) {
        let _ = write!(self.text, "  {text}");
        self.ends_line();
    }

    /// What only debuggers read, which is written nowhere.
    pub fn record(&mut self, text: Arguments) {
        let _ = writeln!(self.text, "  {text}");
    }

    /// New memory of the function's own, whose address this gives. It is a part of the function's head, so it is written nowhere.
    pub fn alloca(&mut self, what: &str, align: u64) -> String {
        let number = self.number();
        let _ = writeln!(self.allocas, "  %v{number} = alloca {what}, align {align}");
        format!("%v{number}")
    }

    /// An instruction with a result, whose name this gives.
    pub fn value(&mut self, text: Arguments) -> String {
        let number = self.number();
        let _ = write!(self.text, "  %v{number} = {text}");
        self.ends_line();
        format!("%v{number}")
    }

    pub fn starts(&mut self, label: String) {
        let _ = writeln!(self.text, "{label}:");
        self.block = label;
    }

    pub fn goes_to(&mut self, label: &str) {
        self.line(format_args!("br label %{label}"));
    }

    // ---- Facts that Rattle proved

    /// Whether to tell LLVM a fact of a kind that is on. With `is_checked` the program tests it instead.
    pub fn trusts(&self, is_on: bool) -> bool {
        is_on && !self.options.is_checked()
    }

    fn tests(&self, is_on: bool) -> bool {
        is_on && self.options.is_checked() || self.options.is_guarded()
    }

    /// Stops the program if the condition doesn't hold in a lane.
    pub(crate) fn test(&mut self, condition: &str, lanes: Option<u64>) {
        let condition = match lanes {
            None => condition.to_string(),
            Some(count) => self.value(format_args!(
                "call i1 @llvm.vector.reduce.and.v{count}i1(<{count} x i1> {condition})"
            )),
        };
        if self.options.is_guarded() {
            // It goes on only if the condition holds, so what comes after it may count on that, unlike what comes after a call.
            let holds = format!("holds{}", self.number());
            self.has_trap = true;
            self.line(format_args!(
                "br i1 {condition}, label %{holds}, label %{TRAP}"
            ));
            self.starts(holds);
            return;
        }
        self.line(format_args!(
            "call void @mir2llvm_holds(i1 zeroext {condition})"
        ));
    }

    /// With `is_checked`, stops the program if the condition doesn't hold.
    pub fn checks(&mut self, condition: Arguments) {
        if self.options.is_checked() {
            let condition = self.value(condition);
            self.test(&condition, None);
        }
    }

    /// Tells LLVM a condition of the kind that is on, or tests it. Without either, nothing is said.
    fn assume(&mut self, is_on: bool, scalar: Scalar, condition: Arguments) {
        let is_tested = self.tests(is_on);
        if !is_on && !is_tested {
            return;
        }
        let condition = self.value(condition);
        if is_tested {
            self.test(&condition, scalar.lanes);
        } else if scalar.lanes.is_none() {
            self.line(format_args!("call void @llvm.assume(i1 {condition})"));
        }
    }

    /// The program never gets here.
    pub fn never(&mut self) {
        if !self.facts().values {
            self.line(format_args!("call void @llvm.trap()"));
        } else if self.options.is_checked() {
            self.line(format_args!("call void @mir2llvm_holds(i1 zeroext false)"));
        }
        self.line(format_args!("unreachable"));
    }

    // ---- Lanes

    /// The same in each lane.
    pub fn splat(&mut self, scalar: Scalar, value: &str, count: u64) -> String {
        let vector = Scalar {
            lanes: Some(count),
            ..scalar
        };
        let is_name = value.starts_with(['%', '@']);
        if value == "undef" {
            return value.into();
        }
        if !is_name && matches!(scalar.kind, Kind::Int { .. } | Kind::Bool) {
            return vector.number(value);
        }
        let (whole, lane) = (vector.text(), scalar.text());
        let first = self.value(format_args!(
            "insertelement {whole} poison, {lane} {value}, i64 0"
        ));
        self.value(format_args!(
            "shufflevector {whole} {first}, {whole} poison, <{count} x i32> zeroinitializer"
        ))
    }

    // ---- Integers

    /// An integer at another width, by its low bits or with its sign.
    pub fn resize(&mut self, from: Scalar, to: Scalar, a: &str) -> String {
        let to = Scalar {
            lanes: from.lanes,
            ..to
        };
        let how = match (from.bits(), to.bits()) {
            (own, other) if own == other => return a.into(),
            (own, other) if own > other => "trunc",
            _ if from.is_signed() => "sext",
            _ => "zext",
        };
        self.value(format_args!("{how} {} {a} to {}", from.text(), to.text()))
    }

    /// Calls an intrinsic whose operands and result are of one type.
    fn intrinsic(&mut self, name: &str, scalar: Scalar, operands: &[&str]) -> String {
        let ty = scalar.text();
        let operands: Vec<String> = operands
            .iter()
            .map(|it| match *it {
                // A flag.
                "i1 false" | "i1 true" => it.to_string(),
                _ => format!("{ty} {it}"),
            })
            .collect();
        self.value(format_args!(
            "call {ty} @llvm.{name}.{}({})",
            scalar.suffix(),
            operands.join(", ")
        ))
    }

    /// The low bits of the result, and whether that isn't all of it.
    pub fn overflowing(
        &mut self,
        name: &str,
        scalar: Scalar,
        a: &str,
        b: &str,
    ) -> Result<[String; 2]> {
        self.check_product(name, scalar)?;
        let sign = if scalar.is_signed() { "s" } else { "u" };
        let ty = scalar.text();
        let flag = scalar.with(Kind::Bool).text();
        let pair = format!("{{ {ty}, {flag} }}");
        let both = self.value(format_args!(
            "call {pair} @llvm.{sign}{name}.with.overflow.{}({ty} {a}, {ty} {b})",
            scalar.suffix()
        ));
        Ok([0, 1].map(|it| self.value(format_args!("extractvalue {pair} {both}, {it}"))))
    }

    /// Refuses a product of two `i128` that has to say whether it fits. LLVM may call `__muloti4` for that, which only wasm32's
    /// helpers have. It would come from the host's `libgcc` or `compiler-rt`, of which nothing is proven.
    fn check_product(&self, name: &str, scalar: Scalar) -> Result<()> {
        let is_called = name == "mul" && scalar.is_signed() && scalar.bits() == 128;
        match is_called && !self.options.target().is_wasm() {
            true => Err(format!(
                "no translation for a product of `i128` that is checked for overflow on {}, whose helpers have no `__muloti4`",
                self.options.target().name()
            )),
            false => Ok(()),
        }
    }

    /// Refuses a cast that no target has an instruction or a helper for.
    fn check_float_cast(&self, to: Scalar) -> Result<()> {
        match to.bits() == 128 {
            true => Err(format!(
                "no translation for a cast from a float to 128 bits on {}, whose helpers have no `__fixdfti` or its like",
                self.options.target().name()
            )),
            false => Ok(()),
        }
    }

    /// `add`, `sub` or `mul` that stays in range.
    ///
    /// `nuw` and `nsw` make the result poison if the exact one doesn't fit the type, unsigned or signed. `Operators.antt` has
    /// `fitted` for each strict operator, which is undefined just then. So a proven program never gives that poison, whatever
    /// uses the result. Only the flag for the type's own sign follows.
    fn strict(&mut self, name: &str, scalar: Scalar, a: &str, b: &str) -> Result<String> {
        if self.tests(self.facts().wraps) {
            let [result, overflows] = self.overflowing(name, scalar, a, b)?;
            let flags = scalar.with(Kind::Bool);
            let ty = flags.text();
            let fits = self.value(format_args!(
                "xor {ty} {overflows}, {}",
                flags.number("true")
            ));
            self.test(&fits, scalar.lanes);
            return Ok(result);
        }
        let flag = match (self.trusts(self.facts().wraps), scalar.is_signed()) {
            (false, _) => "",
            (true, false) => "nuw ",
            (true, true) => "nsw ",
        };
        Ok(self.value(format_args!("{name} {flag}{} {a}, {b}", scalar.text())))
    }

    fn arithmetic(
        &mut self,
        name: &str,
        mode: Mode,
        scalar: Scalar,
        a: &str,
        b: &str,
    ) -> Result<String> {
        let sign = if scalar.is_signed() { 's' } else { 'u' };
        Ok(match mode {
            Mode::Strict => self.strict(name, scalar, a, b)?,
            // LLVM 23's `llc -O0` aborts on `ssub.sat.i128` and `sadd.sat.i128` in a block that a branch on `x <= x` leaves out.
            Mode::Saturating if name != "mul" && !(scalar.is_signed() && scalar.bits() == 128) => {
                self.intrinsic(&format!("{sign}{name}.sat"), scalar, &[a, b])
            }
            Mode::Saturating => {
                let [low, overflows] = self.overflowing(name, scalar, a, b)?;
                let (first, last) = scalar.ends();
                let (ty, flag) = (scalar.text(), scalar.with(Kind::Bool).text());
                let last = scalar.number(last);
                let limit = if scalar.is_signed() {
                    // A sum or difference that doesn't fit is on the side of `a`.
                    let signs = match name {
                        "mul" => self.value(format_args!("xor {ty} {a}, {b}")),
                        _ => a.to_string(),
                    };
                    let zero = scalar.zero();
                    let is_below = self.value(format_args!("icmp slt {ty} {signs}, {zero}"));
                    let first = scalar.number(first);
                    self.value(format_args!(
                        "select {flag} {is_below}, {ty} {first}, {ty} {last}"
                    ))
                } else {
                    last
                };
                self.value(format_args!(
                    "select {flag} {overflows}, {ty} {limit}, {ty} {low}"
                ))
            }
            // Nothing is said of a wrapping operator, as it may overflow.
            Mode::Wrapping | Mode::AnyNan => {
                self.value(format_args!("{name} {} {a}, {b}", scalar.text()))
            }
        })
    }

    /// `div` or `rem`, by what isn't zero in any mode.
    ///
    /// LLVM's own are undefined for a divisor of zero, and for the least number by -1, just as MIR's strict ones. They aren't
    /// `exact`: a strict division may have a remainder.
    fn division(&mut self, is_rem: bool, mode: Mode, scalar: Scalar, a: &str, b: &str) -> String {
        let ty = scalar.text();
        self.calls_wide(scalar);
        self.assume(
            self.facts().values,
            scalar,
            format_args!("icmp ne {ty} {b}, {}", scalar.zero()),
        );
        let name = if is_rem { "rem" } else { "div" };
        if !scalar.is_signed() {
            return self.value(format_args!("u{name} {ty} {a}, {b}"));
        }
        let (first, last) = scalar.ends();
        let (first, last) = (scalar.number(first), scalar.number(last));
        if mode == Mode::Strict {
            if self.tests(self.facts().values) {
                let flag = scalar.with(Kind::Bool).text();
                let is_first = self.value(format_args!("icmp eq {ty} {a}, {first}"));
                let is_last = self.value(format_args!("icmp eq {ty} {b}, {}", scalar.number(-1)));
                let both = self.value(format_args!("and {flag} {is_first}, {is_last}"));
                let fits = self.value(format_args!(
                    "xor {flag} {both}, {}",
                    scalar.with(Kind::Bool).number("true")
                ));
                self.test(&fits, scalar.lanes);
            }
            return self.value(format_args!("s{name} {ty} {a}, {b}"));
        }
        // Dividing by 1 in place of -1 can't overflow, and the result is put right after it.
        let flag = scalar.with(Kind::Bool).text();
        let is_negation = self.value(format_args!("icmp eq {ty} {b}, {}", scalar.number(-1)));
        let safe = self.value(format_args!(
            "select {flag} {is_negation}, {ty} {}, {ty} {b}",
            scalar.number(1)
        ));
        let result = self.value(format_args!("s{name} {ty} {a}, {safe}"));
        if is_rem {
            return result;
        }
        let zero = scalar.zero();
        let mut negated = self.value(format_args!("sub {ty} {zero}, {a}"));
        if mode == Mode::Saturating {
            let is_first = self.value(format_args!("icmp eq {ty} {a}, {first}"));
            negated = self.value(format_args!(
                "select {flag} {is_first}, {ty} {last}, {ty} {negated}"
            ));
        }
        self.value(format_args!(
            "select {flag} {is_negation}, {ty} {negated}, {ty} {result}"
        ))
    }

    /// `shl`, or a shift to the right that keeps the sign.
    ///
    /// LLVM's give poison for an amount of the width or more, which a strict one never has. They get no `nuw`, `nsw` or
    /// `exact`: a strict shift may push bits out.
    fn shift(&mut self, is_left: bool, mode: Mode, scalar: Scalar, a: &str, b: &str) -> String {
        let ty = scalar.text();
        let last = scalar.number(scalar.bits() - 1);
        let amount = match mode {
            Mode::Strict => {
                if self.tests(self.facts().values) {
                    let fits = self.value(format_args!("icmp ule {ty} {b}, {last}"));
                    self.test(&fits, scalar.lanes);
                }
                b.to_string()
            }
            _ => self.value(format_args!("and {ty} {b}, {last}")),
        };
        let name = match (is_left, scalar.is_signed()) {
            (true, _) => "shl",
            (false, true) => "ashr",
            (false, false) => "lshr",
        };
        self.value(format_args!("{name} {ty} {a}, {amount}"))
    }

    /// LLVM's take the amount modulo the width, and MIR has none of the width or more.
    pub fn funnel(
        &mut self,
        is_left: bool,
        scalar: Scalar,
        [high, low]: [&str; 2],
        (amount, own): (&str, Scalar),
    ) -> String {
        if self.tests(self.facts().values) {
            // Before a cast could cut it off to one that fits. A negative one is a large one here.
            let last = own.number(scalar.bits() - 1);
            let fits = self.value(format_args!("icmp ule {} {amount}, {last}", own.text()));
            self.test(&fits, own.lanes);
        }
        let amount = self.resize(own, scalar, amount);
        let name = if is_left { "fshl" } else { "fshr" };
        self.intrinsic(name, scalar, &[high, low, &amount])
    }

    /// The low half of a product, which is unsigned, and the high one. It takes two more numbers to add.
    pub fn widening(&mut self, it: Scalar, a: &str, b: &str, more: &[&str]) -> Result<[String; 2]> {
        let Kind::Int {
            bits: bits @ 8..=64,
            is_signed,
        } = it.kind
        else {
            return no_rule("the operator", "widening_mul", it);
        };
        let wide = it.with(Kind::Int {
            bits: 2 * bits,
            is_signed,
        });
        let ty = wide.text();
        let [a, b] = [a, b].map(|a| self.resize(it, wide, a));
        let mut sum = self.value(format_args!("mul {ty} {a}, {b}"));
        for one in more {
            let one = self.resize(it, wide, one);
            sum = self.value(format_args!("add {ty} {sum}, {one}"));
        }
        let high = self.value(format_args!("lshr {ty} {sum}, {}", wide.number(bits)));
        Ok([sum, high].map(|half| self.resize(wide, it, &half)))
    }

    // ---- Operators

    pub fn unary(&mut self, op: Unary, scalar: Scalar, a: &str) -> Result<String> {
        let ty = scalar.text();
        Ok(match (scalar.kind, op) {
            (Kind::Bool, Unary::Not) => {
                self.value(format_args!("xor {ty} {a}, {}", scalar.number("true")))
            }
            (Kind::Int { .. }, Unary::Not) => {
                self.value(format_args!("xor {ty} {a}, {}", scalar.number(-1)))
            }
            (Kind::Int { is_signed, .. }, Unary::Neg) if is_signed => {
                self.strict("sub", scalar, &scalar.zero(), a)?
            }
            (Kind::Int { is_signed, .. }, Unary::Abs(mode)) if is_signed => match mode {
                Mode::Saturating => {
                    let negated =
                        self.arithmetic("sub", Mode::Saturating, scalar, &scalar.zero(), a)?;
                    self.intrinsic("smax", scalar, &[a, &negated])
                }
                // The least number stays itself.
                Mode::Wrapping => self.intrinsic("abs", scalar, &[a, "i1 false"]),
                Mode::Strict => {
                    let (first, _) = scalar.ends();
                    if self.tests(self.facts().wraps) {
                        let first = scalar.number(first);
                        let fits = self.value(format_args!("icmp ne {ty} {a}, {first}"));
                        self.test(&fits, scalar.lanes);
                    }
                    // The flag makes the least number poison, for which a strict one is undefined.
                    let flag = match self.trusts(self.facts().wraps) {
                        true => "i1 true",
                        false => "i1 false",
                    };
                    self.intrinsic("abs", scalar, &[a, flag])
                }
                Mode::AnyNan => return no_rule("the operator", op, scalar),
            },
            (Kind::Int { .. }, Unary::LeadingZeros) => {
                self.intrinsic("ctlz", scalar, &[a, "i1 false"])
            }
            (Kind::Int { .. }, Unary::TrailingZeros) => {
                self.intrinsic("cttz", scalar, &[a, "i1 false"])
            }
            (Kind::Int { .. }, Unary::CountOnes) => self.intrinsic("ctpop", scalar, &[a]),
            (Kind::Int { bits: 8, .. }, Unary::SwapBytes) => a.into(),
            (Kind::Int { .. }, Unary::SwapBytes) => self.intrinsic("bswap", scalar, &[a]),
            (Kind::Int { .. }, Unary::ReverseBits) => self.intrinsic("bitreverse", scalar, &[a]),
            (Kind::Float(_), Unary::Neg) => self.value(format_args!("fneg {ty} {a}")),
            (Kind::Float(_), Unary::Abs(Mode::Strict)) => self.intrinsic("fabs", scalar, &[a]),
            (Kind::Float(_), Unary::IsNan) => self.is_nan(scalar, a),
            (Kind::Float(_), Unary::Canonical) => {
                let is_nan = self.is_nan(scalar, a);
                let flag = scalar.with(Kind::Bool).text();
                let nan = self.nan(scalar);
                self.value(format_args!("select {flag} {is_nan}, {ty} {nan}, {ty} {a}"))
            }
            (Kind::Float(_), Unary::Sqrt) => self.intrinsic("sqrt", scalar, &[a]),
            // WebAssembly has an instruction for each but this one, and there LLVM would call C.
            (Kind::Float(_), Unary::ToWhole(Rounding::TiesAway))
                if self.options.target().is_wasm() =>
            {
                self.rounded_away(scalar, a)
            }
            (Kind::Float(_), Unary::ToWhole(way)) => {
                let name = match way {
                    Rounding::TowardZero => "trunc",
                    Rounding::TowardNegative => "floor",
                    Rounding::TowardPositive => "ceil",
                    Rounding::TiesAway => "round",
                    Rounding::TiesEven => "roundeven",
                };
                // ARM64 has an instruction for each. For x86-64 LLVM may call C, and not each system has a `roundeven`.
                self.needs_wide |= way == Rounding::TiesEven && self.options.target().is_x86();
                self.intrinsic(name, scalar, &[a])
            }
            _ => return no_rule("the operator", op, scalar),
        })
    }

    /// The nearest whole number, with ties away from zero, of instructions that WebAssembly has. Adding a half first would round
    /// twice. A zero keeps its sign, and an infinity and a NaN stay, as their difference is no number.
    fn rounded_away(&mut self, scalar: Scalar, a: &str) -> String {
        let (ty, flag) = (scalar.text(), scalar.with(Kind::Bool).text());
        let whole = self.intrinsic("trunc", scalar, &[a]);
        // The difference is exact.
        let rest = self.value(format_args!("fsub {ty} {a}, {whole}"));
        let rest = self.intrinsic("fabs", scalar, &[&rest]);
        let half = scalar.number("0x3FE0000000000000");
        let is_up = self.value(format_args!("fcmp oge {ty} {rest}, {half}"));
        let one = self.intrinsic("copysign", scalar, &[&scalar.number("1.0"), a]);
        let more = self.value(format_args!("fadd {ty} {whole}, {one}"));
        self.value(format_args!(
            "select {flag} {is_up}, {ty} {more}, {ty} {whole}"
        ))
    }

    fn is_nan(&mut self, scalar: Scalar, a: &str) -> String {
        self.value(format_args!("fcmp uno {} {a}, {a}", scalar.text()))
    }

    /// The one that Rattle picks.
    fn nan(&self, scalar: Scalar) -> String {
        // LLVM writes an `f32` as the `f64` of its value.
        scalar.number("0x7FF8000000000000")
    }

    /// The amount's type may be another, and `b` is then of that type.
    pub fn binary(
        &mut self,
        op: Binary,
        left: Scalar,
        right: Scalar,
        a: &str,
        b: &str,
    ) -> Result<String> {
        let is_shift = matches!(
            op,
            Binary::Shl(_) | Binary::Shr(_) | Binary::RotateLeft | Binary::RotateRight
        );
        let is_integer = |it: Scalar| matches!(it.kind, Kind::Int { .. });
        if left != right && !(is_shift && is_integer(right) && left.lanes == right.lanes) {
            return no_rule("an operand of", op, right);
        }
        let ty = left.text();
        let comparison = match op {
            Binary::Eq => Some(("eq", "oeq")),
            Binary::Ne => Some(("ne", "une")),
            Binary::Lt => Some(("lt", "olt")),
            Binary::Le => Some(("le", "ole")),
            Binary::Gt => Some(("gt", "ogt")),
            Binary::Ge => Some(("ge", "oge")),
            _ => None,
        };
        if let Some((name, of_floats)) = comparison {
            let sign = match (name, left.is_signed()) {
                ("eq" | "ne", _) => "",
                (_, true) => "s",
                (_, false) => "u",
            };
            return Ok(match left.kind {
                Kind::Float(_) => self.value(format_args!("fcmp {of_floats} {ty} {a}, {b}")),
                _ => self.value(format_args!("icmp {sign}{name} {ty} {a}, {b}")),
            });
        }
        match left.kind {
            Kind::Int { .. } => {
                if !is_shift {
                    return self.integer_binary(op, left, a, b);
                }
                if let Binary::Shl(Mode::Strict) | Binary::Shr(Mode::Strict) = op
                    && self.tests(self.facts().values)
                    && right.bits() > left.bits()
                {
                    // Before the amount loses its high bits.
                    let own = right.text();
                    let last = right.number(left.bits() - 1);
                    let fits = self.value(format_args!("icmp ule {own} {b}, {last}"));
                    self.test(&fits, left.lanes);
                }
                // Each width is a power of two, so the low bits have the amount modulo it.
                let amount = self.resize(right, left, b);
                self.integer_binary(op, left, a, &amount)
            }
            Kind::Float(_) => self.float_binary(op, left, a, b),
            Kind::Bool => {
                let name = match op {
                    Binary::BitAnd | Binary::BitNand => "and",
                    Binary::BitOr => "or",
                    Binary::BitXor => "xor",
                    _ => return no_rule("the operator", op, left),
                };
                let result = self.value(format_args!("{name} {ty} {a}, {b}"));
                match op {
                    Binary::BitNand => self.unary(Unary::Not, left, &result),
                    _ => Ok(result),
                }
            }
            Kind::Pointer if op == Binary::ThreeWay => Ok(self.three_way(left, a, b)),
            Kind::Pointer => no_rule("the operator", op, left),
        }
    }

    /// -1, 0 or 1 as an `i8`.
    pub fn three_way(&mut self, scalar: Scalar, a: &str, b: &str) -> String {
        let sign = if scalar.is_signed() { "s" } else { "u" };
        let result = scalar.with(Kind::Int {
            bits: 8,
            is_signed: true,
        });
        // `ucmp` takes no pointers.
        let own = match scalar.kind {
            Kind::Pointer => scalar.with(self.word().kind),
            _ => scalar,
        };
        let [a, b] = [a, b].map(|it| match scalar.kind {
            Kind::Pointer => self.address(it),
            _ => it.into(),
        });
        let ty = own.text();
        self.value(format_args!(
            "call {} @llvm.{sign}cmp.{}.{}({ty} {a}, {ty} {b})",
            result.text(),
            result.suffix(),
            own.suffix()
        ))
    }

    /// A pointer's address, which doesn't expose it.
    pub fn address(&mut self, pointer: &str) -> String {
        let word = self.word().text();
        self.value(format_args!("ptrtoaddr ptr {pointer} to {word}"))
    }

    /// Refuses what LLVM has only as a call of C's own library, which a module of WebAssembly doesn't have.
    fn check_calls(&self, what: &str) -> Result<()> {
        match self.options.target().is_wasm() {
            true => Err(format!(
                "no translation for {what} on wasm32, which has no instruction for it"
            )),
            false => Ok(()),
        }
    }

    fn integer_binary(&mut self, op: Binary, it: Scalar, a: &str, b: &str) -> Result<String> {
        let ty = it.text();
        let sign = if it.is_signed() { 's' } else { 'u' };
        Ok(match op {
            Binary::Add(Mode::AnyNan)
            | Binary::Sub(Mode::AnyNan)
            | Binary::Mul(Mode::AnyNan)
            | Binary::Div(Mode::AnyNan)
            | Binary::Rem(Mode::AnyNan) => return no_rule("the operator", op, it),
            Binary::Add(mode) => self.arithmetic("add", mode, it, a, b)?,
            Binary::Sub(mode) => self.arithmetic("sub", mode, it, a, b)?,
            Binary::Mul(mode) => self.arithmetic("mul", mode, it, a, b)?,
            Binary::Div(mode) => self.division(false, mode, it, a, b),
            Binary::Rem(mode) => self.division(true, mode, it, a, b),
            Binary::Min => self.intrinsic(&format!("{sign}min"), it, &[a, b]),
            Binary::Max => self.intrinsic(&format!("{sign}max"), it, &[a, b]),
            Binary::BitAnd => self.value(format_args!("and {ty} {a}, {b}")),
            Binary::BitOr => self.value(format_args!("or {ty} {a}, {b}")),
            Binary::BitXor => self.value(format_args!("xor {ty} {a}, {b}")),
            Binary::BitNand => {
                let both = self.value(format_args!("and {ty} {a}, {b}"));
                self.unary(Unary::Not, it, &both)?
            }
            Binary::Shl(mode @ (Mode::Strict | Mode::Wrapping)) => self.shift(true, mode, it, a, b),
            Binary::Shr(mode @ (Mode::Strict | Mode::Wrapping)) => {
                self.shift(false, mode, it, a, b)
            }
            // These take the amount modulo the width.
            Binary::RotateLeft => self.intrinsic("fshl", it, &[a, a, b]),
            Binary::RotateRight => self.intrinsic("fshr", it, &[a, a, b]),
            Binary::BitDeposit => self.move_bits(it, a, b, true),
            Binary::BitExtract => self.move_bits(it, a, b, false),
            Binary::CarrylessMul => {
                let [low, _] = self.carryless(it, a, b, false);
                low
            }
            Binary::ThreeWay => self.three_way(it, a, b),
            _ => return no_rule("the operator", op, it),
        })
    }

    fn float_binary(&mut self, op: Binary, it: Scalar, a: &str, b: &str) -> Result<String> {
        let ty = it.text();
        let flag = it.with(Kind::Bool).text();
        let has_rule = |mode| matches!(mode, Mode::Strict | Mode::AnyNan);
        Ok(match op {
            Binary::Add(mode) if has_rule(mode) => self.value(format_args!("fadd {ty} {a}, {b}")),
            Binary::Sub(mode) if has_rule(mode) => self.value(format_args!("fsub {ty} {a}, {b}")),
            Binary::Mul(mode) if has_rule(mode) => self.value(format_args!("fmul {ty} {a}, {b}")),
            Binary::Div(mode) if has_rule(mode) => self.value(format_args!("fdiv {ty} {a}, {b}")),
            Binary::Rem(mode) if has_rule(mode) => {
                self.check_calls("the remainder of floats")?;
                self.value(format_args!("frem {ty} {a}, {b}"))
            }
            // A tie gives the first, and a NaN gives way to a number.
            Binary::Min | Binary::Max => {
                let is_nan = self.is_nan(it, a);
                let test = if op == Binary::Min { "ogt" } else { "olt" };
                let is_better = self.value(format_args!("fcmp {test} {ty} {a}, {b}"));
                let takes_second = self.value(format_args!("or {flag} {is_nan}, {is_better}"));
                self.value(format_args!(
                    "select {flag} {takes_second}, {ty} {b}, {ty} {a}"
                ))
            }
            // A NaN wins, and -0 is below +0.
            Binary::Minimum | Binary::Maximum => {
                let name = if op == Binary::Minimum {
                    "minimum"
                } else {
                    "maximum"
                };
                let result = self.intrinsic(name, it, &[a, b]);
                self.unary(Unary::Canonical, it, &result)?
            }
            Binary::CopySign => self.intrinsic("copysign", it, &[a, b]),
            _ => return no_rule("the operator", op, it),
        })
    }

    pub fn mul_add(&mut self, scalar: Scalar, [a, b, c]: [&str; 3]) -> Result<String> {
        match scalar.kind {
            Kind::Float(_) => {
                self.check_calls("`mul_add`")?;
                Ok(self.intrinsic("fma", scalar, &[a, b, c]))
            }
            _ => Err("no translation for `mul_add` on an integer".into()),
        }
    }

    /// Notes that LLVM has no instruction for a division, or a cast to a float, of this type if it has 128 bits.
    fn calls_wide(&mut self, scalar: Scalar) {
        self.needs_wide |= matches!(scalar.kind, Kind::Int { bits: 128, .. });
    }

    pub fn cast(&mut self, kind: Cast, from: Scalar, to: Scalar, a: &str) -> Result<String> {
        let (own, ty) = (from.text(), to.text());
        let wrong = || {
            Err(format!(
                "no translation for the cast `{kind:?}` from `{}` to `{}`",
                from.name(),
                to.name()
            ))
        };
        if from.lanes != to.lanes {
            return wrong();
        }
        Ok(match (kind, from.kind, to.kind) {
            (Cast::Exact | Cast::Truncating, Kind::Bool, Kind::Int { .. }) => {
                self.value(format_args!("zext {own} {a} to {ty}"))
            }
            (Cast::Exact, Kind::Int { .. }, Kind::Int { .. }) => self.exact_cast(from, to, a),
            (Cast::Truncating, Kind::Int { .. }, Kind::Int { .. }) => self.resize(from, to, a),
            // What is left without the fraction has to fit, and LLVM's give poison just where it doesn't.
            (Cast::Exact | Cast::Truncating, Kind::Float(_), Kind::Int { is_signed, .. }) => {
                self.check_float_cast(to)?;
                self.fits(from, to, a);
                let name = if is_signed { "fptosi" } else { "fptoui" };
                self.value(format_args!("{name} {own} {a} to {ty}"))
            }
            (Cast::Saturating, Kind::Int { .. }, Kind::Int { .. }) => {
                self.saturating_cast(from, to, a)
            }
            // LLVM's stop at the ends of the range too, and give 0 for a NaN.
            (Cast::Saturating, Kind::Float(_), Kind::Int { is_signed, .. }) => {
                self.check_float_cast(to)?;
                let name = if is_signed { "fptosi" } else { "fptoui" };
                self.value(format_args!(
                    "call {ty} @llvm.{name}.sat.{}.{}({own} {a})",
                    to.suffix(),
                    from.suffix()
                ))
            }
            // To the nearest, and to an even one if two are.
            (Cast::Exact | Cast::Rounding, Kind::Int { is_signed, .. }, Kind::Float(_)) => {
                self.calls_wide(from);
                let name = if is_signed { "sitofp" } else { "uitofp" };
                self.value(format_args!("{name} {own} {a} to {ty}"))
            }
            (Cast::Exact | Cast::Rounding, Kind::Float(own_format), Kind::Float(format)) => {
                match (own_format, format) {
                    (Format::F32, Format::F64) => {
                        self.value(format_args!("fpext {own} {a} to {ty}"))
                    }
                    (Format::F64, Format::F32) => {
                        self.value(format_args!("fptrunc {own} {a} to {ty}"))
                    }
                    _ => a.into(),
                }
            }
            (Cast::Bits, Kind::Float(_), Kind::Int { bits, is_signed })
            | (Cast::Bits, Kind::Int { bits, is_signed }, Kind::Float(_))
                if !is_signed && bits == from.bits() && bits == to.bits() =>
            {
                self.value(format_args!("bitcast {own} {a} to {ty}"))
            }
            _ => return wrong(),
        })
    }

    /// On a target that checks, stops the program if a float without its fraction isn't in the range of an integer.
    fn fits(&mut self, from: Scalar, to: Scalar, a: &str) {
        if !self.options.is_guarded() {
            return;
        }
        // Each end is a power of two, or 0, so both formats have it just as it is. LLVM writes an `f32` as the `f64` of its value.
        let power = |exponent: u32| (1023 + u64::from(exponent)) << 52;
        let (first, end) = match to.is_signed() {
            true => (power(to.bits() - 1) | 1 << 63, power(to.bits() - 1)),
            false => (0, power(to.bits())),
        };
        let ty = from.text();
        let whole = self.intrinsic("trunc", from, &[a]);
        let bound = |bits: u64| from.number(format!("0x{bits:016X}"));
        let (first, end) = (bound(first), bound(end));
        // Neither holds for a NaN.
        let first = self.value(format_args!("fcmp oge {ty} {whole}, {first}"));
        self.test(&first, from.lanes);
        let end = self.value(format_args!("fcmp olt {ty} {whole}, {end}"));
        self.test(&end, from.lanes);
    }

    /// A cast that never changes the number.
    ///
    /// `trunc nuw` gives poison if a bit that it drops is set, and `trunc nsw` if one isn't the result's sign. `zext nneg` does
    /// for a negative number. `Operators.antt` has a plain cast undefined if the number changes. So the first holds between
    /// unsigned types, the second between signed ones, and the third if only the source has a sign.
    fn exact_cast(&mut self, from: Scalar, to: Scalar, a: &str) -> String {
        let (own, ty) = (from.text(), to.text());
        let is_on = self.facts().casts;
        if self.tests(is_on) {
            let cast = self.resize(from, to, a);
            let back = self.resize(to, from, &cast);
            let is_same = self.value(format_args!("icmp eq {own} {back}, {a}"));
            self.test(&is_same, from.lanes);
            if from.is_signed() != to.is_signed() && from.bits() == to.bits()
                || from.is_signed() && !to.is_signed()
            {
                let has_no_sign = self.value(format_args!("icmp sge {own} {a}, {}", from.zero()));
                self.test(&has_no_sign, from.lanes);
            }
            if !from.is_signed() && to.is_signed() && from.bits() > to.bits() {
                let has_no_sign = self.value(format_args!("icmp sge {ty} {cast}, {}", to.zero()));
                self.test(&has_no_sign, from.lanes);
            }
            return cast;
        }
        if !self.trusts(is_on) {
            return self.resize(from, to, a);
        }
        let how = match (from.is_signed(), to.is_signed()) {
            _ if from.bits() == to.bits() => return a.into(),
            (own, other) if from.bits() > to.bits() => match (own, other) {
                (false, false) => "trunc nuw",
                (true, true) => "trunc nsw",
                // The number is below half of the narrower range, or at least isn't negative.
                (false, true) => "trunc nuw nsw",
                (true, false) => "trunc nuw",
            },
            (true, false) => "zext nneg",
            _ => return self.resize(from, to, a),
        };
        self.value(format_args!("{how} {own} {a} to {ty}"))
    }

    fn saturating_cast(&mut self, from: Scalar, to: Scalar, a: &str) -> String {
        let sign = if from.is_signed() { 's' } else { 'u' };
        let ((first, last), (to_first, to_last)) = (from.ends(), to.ends());
        let mut value = a.to_string();
        if last > to_last {
            let last = from.number(to_last);
            value = self.intrinsic(&format!("{sign}min"), from, &[&value, &last]);
        }
        if first < to_first {
            let first = from.number(to_first);
            value = self.intrinsic(&format!("{sign}max"), from, &[&value, &first]);
        }
        self.resize(from, to, &value)
    }
}

/// The bits of a constant of a `usize` or an `isize`, which MIR has with 64, in a word of this width. One that doesn't fit is refused.
pub fn narrowed(bits: u128, is_signed: bool, width: Width) -> Result<u128> {
    let name = if is_signed { "isize" } else { "usize" };
    let number = bits as u64 as i64;
    match width {
        Width::Bits64 => Ok(bits),
        _ if bits >> 64 != 0 => Err(format!("{bits} isn't a {name}")),
        Width::Bits32 if is_signed && i32::try_from(number).is_ok() => {
            Ok(u128::from(number as i32 as u32))
        }
        Width::Bits32 if !is_signed && bits >> 32 == 0 => Ok(bits),
        Width::Bits32 if is_signed => Err(format!(
            "the constant {number} doesn't fit in the 32 bits of wasm32's isize"
        )),
        Width::Bits32 => Err(format!(
            "the constant {bits} doesn't fit in the 32 bits of wasm32's usize"
        )),
    }
}

/// An integer's literal, from its bits.
pub fn literal(scalar: Scalar, bits: u128) -> Result<String> {
    let width = scalar.bits();
    if width < 128 && bits >> width != 0 {
        return Err(format!("{bits} doesn't fit in `{}`", scalar.name()));
    }
    Ok(bits.to_string())
}
