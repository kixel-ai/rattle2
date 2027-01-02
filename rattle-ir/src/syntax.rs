//! MIR as the translators have it, from a [package](crate::pkg) or a [text](crate::parse). `logic/semantics/language/src/Syntax.antt` in Rattle says what each part means.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Int {
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
}

impl Int {
    pub fn rust(self) -> &'static str {
        match self {
            Int::U8 => "u8",
            Int::U16 => "u16",
            Int::U32 => "u32",
            Int::U64 => "u64",
            Int::U128 => "u128",
            Int::I8 => "i8",
            Int::I16 => "i16",
            Int::I32 => "i32",
            Int::I64 => "i64",
            Int::I128 => "i128",
        }
    }

    pub fn bits(self) -> u32 {
        match self {
            Int::U8 | Int::I8 => 8,
            Int::U16 | Int::I16 => 16,
            Int::U32 | Int::I32 => 32,
            Int::U64 | Int::I64 => 64,
            Int::U128 | Int::I128 => 128,
        }
    }

    pub fn is_signed(self) -> bool {
        matches!(self, Int::I8 | Int::I16 | Int::I32 | Int::I64 | Int::I128)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    F32,
    F64,
}

impl Format {
    pub fn rust(self) -> &'static str {
        match self {
            Format::F32 => "f32",
            Format::F64 => "f64",
        }
    }
}

/// A type as one item writes it, where `Term` is a parameter or a term of that item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ty {
    Unit,
    Bool,
    Usize,
    Isize,
    RawPointer,
    NonNull,
    Int(Int),
    Float(Format),
    /// A float whose NaN has no bits.
    MaybeNan(Format),
    Term(usize),
}

/// A type, a number, or a witness that a type implements a trait.
#[derive(Clone, Debug, PartialEq)]
pub enum Term {
    Type(Ty),
    Named(String, Vec<usize>),
    FixedArray(Ty, u64),
    Array(usize, usize),
    MaybeUninit(Ty),
    FixedSimd(Ty, u64),
    Simd(usize, usize),
    Const(u64),
    Impl(String, Vec<usize>),
    /// A witness's `Self`, associated type or supertrait.
    Part(usize, usize),
    /// A witness with more arguments.
    Apply(usize, Vec<usize>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Generics {
    pub parameters: usize,
    pub terms: Vec<Term>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Repr {
    /// Each variant's field numbers as they lie in memory. One that is missing or empty is in order.
    pub orders: Vec<Vec<usize>>,
    pub discriminants: Vec<i64>,
    pub tag: Option<Int>,
    pub align: u64,
    /// The first and last valid value of a struct of one integer.
    pub valid: Option<(u64, u64)>,
    pub hides_niche: bool,
}

/// The unsigned numbers allowed by a `repr.valid` on a layout of this many bytes.
/// The layout has already checked that the interval is nonempty and fits in eight bytes.
pub fn valid_interval((first, last): (u64, u64), size: u64) -> std::ops::Range<u128> {
    u128::from(first)..(u128::from(last) + 1).min(1u128 << (8 * size))
}

/// An enum, or a struct, which has one variant.
#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    pub generics: Generics,
    pub variants: Vec<Vec<Ty>>,
    pub repr: Repr,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operand {
    Copy(usize),
    Constant(u128, Ty),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Projection {
    Field(usize, usize),
    /// The place of the same type that is this many further on.
    Further(Operand),
    Element(Operand),
    Unaligned,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub pointer: Operand,
    pub ty: Ty,
    pub projections: Vec<Projection>,
}

/// A term, or a witness that a `dyn`'s table stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Generic {
    Known(usize),
    Table(Operand),
    TablePart(Operand, usize),
}

/// Dense, function-local site numbers, preserved by cloning the MIR. They are
/// assigned in source order by both readers and never written to the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CalleeId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StmtId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpenedId(usize);

#[derive(Default)]
pub(crate) struct Sites {
    calls: usize,
    constants: usize,
    opened: usize,
}

impl Sites {
    pub fn call(&mut self) -> CalleeId {
        let id = CalleeId(self.calls);
        self.calls += 1;
        id
    }
    pub fn constant(&mut self) -> StmtId {
        let id = StmtId(self.constants);
        self.constants += 1;
        id
    }
    pub fn open(&mut self) -> OpenedId {
        let id = OpenedId(self.opened);
        self.opened += 1;
        id
    }
}

impl Callee {
    pub fn id(&self) -> CalleeId {
        match self {
            Self::Function(.., id) | Self::Method(.., id) | Self::Indirect(_, id) => *id,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Callee {
    Function(String, Vec<Generic>, CalleeId),
    /// A witness, its trait, the method's index there, and the method's own arguments.
    Method(Generic, String, usize, Vec<Generic>, CalleeId),
    Indirect(Operand, CalleeId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Strict,
    Wrapping,
    Saturating,
    AnyNan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rounding {
    TowardZero,
    TowardNegative,
    TowardPositive,
    TiesAway,
    TiesEven,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unary {
    Neg,
    Not,
    Abs(Mode),
    LeadingZeros,
    TrailingZeros,
    CountOnes,
    SwapBytes,
    ReverseBits,
    IsNan,
    Canonical,
    Sqrt,
    ToWhole(Rounding),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Binary {
    Add(Mode),
    Sub(Mode),
    Mul(Mode),
    Div(Mode),
    Rem(Mode),
    Min,
    Max,
    Minimum,
    Maximum,
    CopySign,
    BitAnd,
    BitOr,
    BitXor,
    BitNand,
    Shl(Mode),
    Shr(Mode),
    RotateLeft,
    RotateRight,
    BitDeposit,
    BitExtract,
    CarrylessMul,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    ThreeWay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cast {
    /// It never changes the number.
    Exact,
    Truncating,
    Saturating,
    Rounding,
    Bits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Order {
    AcquireRelease,
    SeqCst,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Intrinsic {
    OverflowingAdd,
    OverflowingSub,
    OverflowingMul,
    WideningMul,
    WideningCarrylessMul,
    FunnelShl,
    FunnelShr,
    Select,
    Repeat,
    BlackBox,
    Transmute,
    Prefetch,
    SpinLoop,
    Offset,
    Distance,
    Addr,
    WithAddr,
    ExposeProvenance,
    WithExposedProvenance,
    MapPages,
    UnmapPages,
    RemapPages,
    Spawn,
    AtomicLoad(Order),
    AtomicStore(Order),
    Swap(Order),
    CompareExchange(Order),
    Fetch(Binary, Order),
    Fence,
    Wait,
    Wake,
    SystemCall(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Rvalue {
    Operand(Operand),
    Unary(Unary, Ty, Operand),
    Binary(Binary, Ty, Operand, Operand),
    MulAdd(Ty, [Operand; 3]),
    Cast(Cast, Ty, Ty, Operand),
    ChooseBits(Format, Operand),
    Construct(Ty, usize, Vec<Operand>),
    Extract(Operand, usize, usize),
    VariantOf(Operand),
    Load(Place),
    AddressOf(Place),
    VariantAt(Place),
    SizeOf(Ty),
    AlignOf(Ty),
    SizeFrom(Generic),
    AlignFrom(Generic),
    ConstValue(usize),
    IsSame(Generic, Generic),
    FunctionPointer(Callee),
    TablePointer(usize),
    StaticPointer(String),
    ThreadLocalPointer(String),
    Intrinsic(Intrinsic, Vec<Ty>, Vec<Operand>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bulk {
    Copy,
    CopyNonoverlapping,
    Fill,
    Compare,
}

/// A scalar operand stands for itself in every lane.
#[derive(Clone, Debug, PartialEq)]
pub enum Vector {
    EachLane(Rvalue),
    /// A test in each lane, as an integer of all ones or zero.
    AllOnesIf(Rvalue),
    FromArray(Operand),
    ToArray(Operand),
    /// A bit for each lane, from its top bit or its `bool`.
    ToBitmask(Operand),
    /// Each lane of the first vector where the mask has it, and of the second elsewhere.
    Select(Mask, Operand, Operand, Operand),
    /// Combines a scalar with the first lane, that with the second, and so on.
    Fold(Binary, Operand, Operand),
    /// The lanes with these numbers, which go on from the first vector to the second.
    Shuffle(Operand, Operand, Vec<usize>),
    /// The lane of the first vector at each index in the second, or 0 past its end.
    Swizzle(Operand, Operand),
    /// Four SHA-256 rounds over eight state words and four schedule words.
    Sha256Rounds(Operand, Operand),
    /// Four SHA-256 schedule words from sixteen existing words.
    Sha256Schedule(Operand),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mask {
    /// The top bit of each lane.
    TopBits,
    /// The bits of an integer, with the first lane's lowest.
    SetBits,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    Assign(usize, Rvalue),
    Store(Place, Operand),
    Bulk(usize, Bulk, Vec<Operand>),
    Vector(usize, Vector),
    Call(usize, Callee, Vec<Operand>),
    /// Loads a constant of a witness, by its trait and its index there.
    ReadConstant(usize, Generic, String, usize, StmtId),
    /// Sets a local to the address of memory for a value of this type, which lasts as long as the body.
    Storage(usize, Ty, Vec<Statement>),
    /// Opens a table of this trait. The body has its witness, and then more terms and variables.
    WithWitness(Box<Opened>),
    Cond(Operand, Vec<Statement>, Vec<Statement>),
    Switch(Operand, Vec<(Vec<u128>, Vec<Statement>)>, Vec<Statement>),
    Block(Vec<Statement>),
    Loop(Vec<Statement>),
    /// Jumps to the end of an enclosing block or the top of an enclosing loop. The innermost is 0.
    Exit(usize),
    Return(Operand),
    Abort,
    Unreachable,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    pub id: OpenedId,
    pub table: Operand,
    pub trait_name: String,
    pub witness: usize,
    pub terms: Vec<Term>,
    /// The number of the first, and their types.
    pub variables: (usize, Vec<Ty>),
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub hint: Hint,
    pub generics: Generics,
    /// The parameters, and then the variables.
    pub locals: Vec<Ty>,
    pub parameters: usize,
    pub result: Ty,
    /// The construct that has no translation, if there is one. The program may not reach this function.
    pub body: Result<Vec<Statement>, String>,
}

/// What a function's attributes ask of the optimizer. They change nothing that it computes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Hint {
    pub inline: Option<Inline>,
    pub is_cold: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inline {
    Hint,
    Always,
    Never,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImplConstant {
    Static(String),
    /// A constant of a witness parameter, by its trait and its index there.
    Forwarded(usize, String, usize),
    Parameter(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Impl {
    pub trait_name: String,
    pub generics: Generics,
    pub parts: Vec<usize>,
    pub constants: Vec<ImplConstant>,
    pub methods: Vec<(String, Vec<usize>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Constant {
    Scalar(u128, Ty),
    Aggregate(Ty, usize, Vec<Constant>),
    Bytes(Ty, usize, Vec<u8>),
    Repeat(Ty, u64, Box<Constant>),
    Function(String, Vec<usize>),
    Table(usize),
    Static(String, u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Static {
    pub terms: Vec<Term>,
    pub ty: Ty,
    pub initial: Constant,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThreadLocal {
    pub terms: Vec<Term>,
    pub ty: Ty,
}

/// The function of Rust that an `extern "Rust"` function calls, which `rattle shims` writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shim {
    /// Its name for a linker, with a hash of its own text.
    pub symbol: String,
    /// Which parameters are slices or strings, each of which it takes as an address and a length.
    pub slices: Vec<bool>,
}

#[derive(Clone, Debug, Default)]
pub struct Program {
    /// What the MIR file attests. Synthetic and hand-written programs start unproved.
    pub provenance: crate::pkg::Provenance,
    pub functions: BTreeMap<String, Function>,
    pub definitions: BTreeMap<String, Definition>,
    pub impls: BTreeMap<String, Impl>,
    pub statics: BTreeMap<String, Static>,
    pub thread_locals: BTreeMap<String, ThreadLocal>,
    /// What each `extern "Rust"` function calls, by the function's path. Its body is a call of what has no MIR, so whoever doesn't look
    /// here refuses it. Only a [hosted program](crate::pkg::hosted) has any.
    pub shims: BTreeMap<String, Shim>,
}

/// The operands that a statement reads itself, and not those of the statements inside of it.
pub fn operands(statement: &Statement) -> Vec<&Operand> {
    let mut read = Vec::new();
    match statement {
        Statement::Assign(_, rvalue) => in_rvalue(rvalue, &mut read),
        Statement::Store(place, operand) => {
            in_place(place, &mut read);
            read.push(operand);
        }
        Statement::Bulk(_, _, operands) => read.extend(operands),
        Statement::Vector(_, vector) => in_vector(vector, &mut read),
        Statement::Call(_, callee, operands) => {
            in_callee(callee, &mut read);
            read.extend(operands);
        }
        Statement::Cond(it, ..) | Statement::Switch(it, ..) | Statement::Return(it) => {
            read.push(it);
        }
        Statement::WithWitness(opened) => read.push(&opened.table),
        Statement::ReadConstant(_, witness, ..) => in_generic(witness, &mut read),
        Statement::Storage(..)
        | Statement::Block(_)
        | Statement::Loop(_)
        | Statement::Exit(_)
        | Statement::Abort
        | Statement::Unreachable => {}
    }
    read
}

pub fn in_place<'a>(place: &'a Place, read: &mut Vec<&'a Operand>) {
    read.push(&place.pointer);
    for projection in &place.projections {
        if let Projection::Further(it) | Projection::Element(it) = projection {
            read.push(it);
        }
    }
}

pub fn in_callee<'a>(callee: &'a Callee, read: &mut Vec<&'a Operand>) {
    match callee {
        Callee::Function(_, arguments, _) => arguments.iter().for_each(|it| in_generic(it, read)),
        Callee::Method(witness, _, _, arguments, _) => {
            in_generic(witness, read);
            arguments.iter().for_each(|it| in_generic(it, read));
        }
        Callee::Indirect(it, _) => read.push(it),
    }
}

pub fn in_generic<'a>(generic: &'a Generic, read: &mut Vec<&'a Operand>) {
    match generic {
        Generic::Known(_) => {}
        Generic::Table(it) | Generic::TablePart(it, _) => read.push(it),
    }
}

/// The operands of an operator on vectors.
pub fn in_vector<'a>(vector: &'a Vector, read: &mut Vec<&'a Operand>) {
    match vector {
        Vector::EachLane(it) | Vector::AllOnesIf(it) => in_rvalue(it, read),
        Vector::FromArray(it) | Vector::ToArray(it) | Vector::ToBitmask(it) => read.push(it),
        Vector::Select(_, mask, a, b) => read.extend([mask, a, b]),
        Vector::Fold(_, a, b) | Vector::Shuffle(a, b, _) | Vector::Swizzle(a, b) => {
            read.extend([a, b]);
        }
        Vector::Sha256Rounds(state, words) => read.extend([state, words]),
        Vector::Sha256Schedule(words) => read.push(words),
    }
}

pub fn in_rvalue<'a>(rvalue: &'a Rvalue, read: &mut Vec<&'a Operand>) {
    match rvalue {
        Rvalue::Operand(it)
        | Rvalue::Unary(_, _, it)
        | Rvalue::Cast(_, _, _, it)
        | Rvalue::ChooseBits(_, it)
        | Rvalue::Extract(it, ..)
        | Rvalue::VariantOf(it) => read.push(it),
        Rvalue::Binary(_, _, a, b) => read.extend([a, b]),
        Rvalue::MulAdd(_, it) => read.extend(it),
        Rvalue::Construct(_, _, it) | Rvalue::Intrinsic(_, _, it) => read.extend(it),
        Rvalue::Load(it) | Rvalue::AddressOf(it) | Rvalue::VariantAt(it) => in_place(it, read),
        Rvalue::FunctionPointer(it) => in_callee(it, read),
        Rvalue::SizeOf(_) | Rvalue::AlignOf(_) => {}
        Rvalue::SizeFrom(it) | Rvalue::AlignFrom(it) => in_generic(it, read),
        Rvalue::IsSame(left, right) => {
            in_generic(left, read);
            in_generic(right, read);
        }
        Rvalue::ConstValue(_)
        | Rvalue::TablePointer(_)
        | Rvalue::StaticPointer(_)
        | Rvalue::ThreadLocalPointer(_) => {}
    }
}

impl Program {
    /// Joined bodies contain a forwarding function and an unresolved item ID
    /// for each C import. Give the checked calls the names
    /// expected by the foreign import lowering. Their types come from the MIR.
    pub fn name_import(&mut self, path: &str, item: &str) -> Result<(), String> {
        let name = crate::interface::declared(path);
        if self.functions.contains_key(&name) {
            return Ok(());
        }
        let wrapper = self
            .functions
            .get_mut(path)
            .ok_or_else(|| format!("missing import {path}"))?;
        let Ok(
            [
                Statement::Call(dst, Callee::Function(callee, generics, _), args),
                Statement::Return(Operand::Copy(result)),
            ],
        ) = wrapper.body.as_deref_mut()
        else {
            return Err(format!("unsupported foreign wrapper for {path}"));
        };
        if !(callee == item
            && generics.is_empty()
            && dst == result
            && *dst == wrapper.parameters
            && args
                .iter()
                .copied()
                .eq((0..wrapper.parameters).map(Operand::Copy)))
        {
            return Err(format!("unsupported foreign call in {path}"));
        }
        *callee = name.clone();
        let mut import = wrapper.clone();
        import.body = Err(format!("unbound C import {path}"));
        self.functions.insert(name, import);
        Ok(())
    }
}
