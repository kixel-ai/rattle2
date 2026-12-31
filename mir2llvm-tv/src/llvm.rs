//! Reads LLVM's IR, as far as `mir2llvm` writes it. It shares nothing with that, and refuses by name whatever it doesn't know: an
//! instruction, a flag, an attribute, metadata or a declaration.

mod features;
mod units;

use std::collections::{HashMap, HashSet};
pub use units::parse_units;

/// What a binding imports in place of a symbol, to call the function that the first argument leads to.
pub(crate) const CALLED: &str = "*";

pub type Result<T> = std::result::Result<T, String>;

/// What a module is for, by its triple.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    #[default]
    LinuxX64,
    LinuxArm64,
    MacX64,
    MacArm64,
    IosArm64,
    IosSimulatorArm64,
    AndroidX64,
    AndroidArm64,
    WindowsX64,
    WindowsArm64,
    Wasm32,
}

impl Target {
    const ALL: [Target; 11] = [
        Target::LinuxX64,
        Target::LinuxArm64,
        Target::MacX64,
        Target::MacArm64,
        Target::IosArm64,
        Target::IosSimulatorArm64,
        Target::AndroidX64,
        Target::AndroidArm64,
        Target::WindowsX64,
        Target::WindowsArm64,
        Target::Wasm32,
    ];

    pub fn extends(self, ty: &Ty) -> bool {
        match self {
            Target::LinuxArm64 | Target::AndroidArm64 | Target::WindowsArm64 => false,
            Target::WindowsX64 => *ty == Ty::Int(1),
            _ => matches!(ty, Ty::Int(1 | 8 | 16)),
        }
    }

    /// The bits of an address, and of a `usize`.
    pub fn pointer_bits(self) -> u32 {
        match self {
            Target::Wasm32 => 32,
            _ => 64,
        }
    }

    pub fn pointer_bytes(self) -> u64 {
        u64::from(self.pointer_bits() / 8)
    }

    /// The type of a size.
    pub fn word(self) -> Ty {
        Ty::Int(self.pointer_bits())
    }

    /// The lines before the functions and after them that say nothing of one.
    fn header(self) -> [&'static str; 2] {
        match self {
            Target::LinuxX64 => LINUX_X64,
            Target::LinuxArm64 => LINUX_ARM64,
            Target::MacX64 => MAC_X64,
            Target::MacArm64 => MAC_ARM64,
            Target::IosArm64 => IOS_ARM64,
            Target::IosSimulatorArm64 => IOS_SIMULATOR_ARM64,
            Target::AndroidX64 => ANDROID_X64,
            Target::AndroidArm64 => ANDROID_ARM64,
            Target::WindowsX64 => WINDOWS_X64,
            Target::WindowsArm64 => WINDOWS_ARM64,
            Target::Wasm32 => WASM32,
        }
    }

    pub(crate) fn matches(self, requested: mir2llvm::Target) -> bool {
        use mir2llvm::NativeTarget as N;
        let own = match requested {
            mir2llvm::Target::Wasm32 => Self::Wasm32,
            mir2llvm::Target::Native(N::LinuxX64) => Self::LinuxX64,
            mir2llvm::Target::Native(N::LinuxArm64) => Self::LinuxArm64,
            mir2llvm::Target::Native(N::MacArm64) => Self::MacArm64,
            mir2llvm::Target::Native(N::MacX64) => Self::MacX64,
            mir2llvm::Target::Native(N::IosArm64) => Self::IosArm64,
            mir2llvm::Target::Native(N::IosSimulatorArm64) => Self::IosSimulatorArm64,
            mir2llvm::Target::Native(N::AndroidX64) => Self::AndroidX64,
            mir2llvm::Target::Native(N::AndroidArm64) => Self::AndroidArm64,
            mir2llvm::Target::Native(N::WindowsX64) => Self::WindowsX64,
            mir2llvm::Target::Native(N::WindowsArm64) => Self::WindowsArm64,
            _ => return false,
        };
        self == own
    }

    fn of(text: &str) -> Result<Self> {
        let only = |prefix: &str| {
            let mut lines = text.lines().filter(|line| line.starts_with(prefix));
            let line = lines.next().ok_or_else(|| format!("missing {prefix}"))?;
            match lines.next() {
                None => Ok(line),
                Some(_) => Err(format!("duplicate {prefix}")),
            }
        };
        let triple = only("target triple")?;
        let layout = only("target datalayout")?;
        Self::ALL
            .into_iter()
            .find(|it| it.header() == [layout, triple])
            .ok_or_else(|| {
                format!("no rule for the line (unsupported target headers: {layout}, {triple})")
            })
    }

    fn declarations(self) -> &'static [&'static str] {
        match self {
            Target::Wasm32 => &WASM32_DECLARATIONS,
            _ => &DECLARATIONS,
        }
    }

    pub fn is_arm(self) -> bool {
        matches!(
            self,
            Self::LinuxArm64
                | Self::MacArm64
                | Self::IosArm64
                | Self::IosSimulatorArm64
                | Self::AndroidArm64
                | Self::WindowsArm64
        )
    }
    pub fn is_x86(self) -> bool {
        self.is_sysv() || self == Self::WindowsX64
    }
    pub fn is_sysv(self) -> bool {
        matches!(self, Self::LinuxX64 | Self::MacX64 | Self::AndroidX64)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ty {
    Void,
    Int(u32),
    Pointer,
    Float,
    Double,
    Vector(u32, Box<Ty>),
    /// `[n x i8]`
    Bytes(u64),
    Array(u64, Box<Ty>),
    Struct(Vec<Ty>),
}

impl Ty {
    /// The bits of a register of it, or of one lane.
    pub fn lane_bits(&self, target: Target) -> Result<u32> {
        Ok(match self {
            Ty::Int(bits) => *bits,
            Ty::Pointer => target.pointer_bits(),
            Ty::Double => 64,
            Ty::Float => 32,
            Ty::Vector(_, lane) => lane.lane_bits(target)?,
            _ => return Err(format!("{self:?} isn't a register's type")),
        })
    }

    /// The type of a lane, or this one.
    pub fn lane_type(&self) -> &Ty {
        match self {
            Ty::Vector(_, lane) => lane,
            _ => self,
        }
    }

    fn is_float(&self) -> bool {
        matches!(self.lane_type(), Ty::Float | Ty::Double)
    }

    pub fn lanes(&self) -> Option<u32> {
        match self {
            Ty::Vector(count, _) => Some(*count),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Register(usize),
    /// A global's address, and how many bytes after it.
    Global(String, i64),
    /// A number at any width, or a float's bits.
    Number(u128),
    Undef,
    Poison,
    /// This in each lane.
    Splat(Box<Operand>),
}

pub type Typed = (Ty, Operand);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    Acquire,
    Release,
    Both,
    Sequential,
}

/// What `nuw`, `nsw`, `exact` and `nneg` say of a result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub nuw: bool,
    pub nsw: bool,
    pub exact: bool,
    pub nneg: bool,
}

/// An enum of LLVM's words for something. A word that isn't one has no rule.
macro_rules! words {
    ($(#[$about:meta])* $name:ident { $($one:ident = $word:literal,)* }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($one,)*
        }

        impl $name {
            fn of(word: &str) -> Option<$name> {
                match word {
                    $($word => Some($name::$one),)*
                    _ => None,
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
                to.write_str(match self {
                    $($name::$one => $word,)*
                })
            }
        }
    };
}

words! {
    /// What an instruction computes from two integers.
    Integer {
        Add = "add",
        Sub = "sub",
        Mul = "mul",
        UDiv = "udiv",
        SDiv = "sdiv",
        URem = "urem",
        SRem = "srem",
        And = "and",
        Or = "or",
        Xor = "xor",
        Shl = "shl",
        LShr = "lshr",
        AShr = "ashr",
    }
}

words! {
    /// What an instruction computes from two floats.
    Floating {
        Add = "fadd",
        Sub = "fsub",
        Mul = "fmul",
        Div = "fdiv",
        Rem = "frem",
    }
}

words! {
    /// What an `icmp` asks.
    Compare {
        Eq = "eq",
        Ne = "ne",
        Ult = "ult",
        Ule = "ule",
        Ugt = "ugt",
        Uge = "uge",
        Slt = "slt",
        Sle = "sle",
        Sgt = "sgt",
        Sge = "sge",
    }
}

words! {
    /// What an `fcmp` asks. LLVM has more, which `mir2llvm` never writes.
    CompareFloats {
        Equal = "oeq",
        NotEqual = "une",
        Less = "olt",
        LessOrEqual = "ole",
        Greater = "ogt",
        GreaterOrEqual = "oge",
        AnyNan = "uno",
    }
}

words! {
    /// How a value becomes one of another type.
    Cast {
        Trunc = "trunc",
        ZExt = "zext",
        SExt = "sext",
        Bitcast = "bitcast",
        PtrToInt = "ptrtoint",
        PtrToAddr = "ptrtoaddr",
        IntToPtr = "inttoptr",
        SiToFp = "sitofp",
        UiToFp = "uitofp",
        FpToSi = "fptosi",
        FpToUi = "fptoui",
        FpExt = "fpext",
        FpTrunc = "fptrunc",
    }
}

words! {
    /// What an `atomicrmw` does.
    Update {
        Exchange = "xchg",
        Add = "add",
        Sub = "sub",
        And = "and",
        Nand = "nand",
        Or = "or",
        Xor = "xor",
        Min = "min",
        Max = "max",
        UMin = "umin",
        UMax = "umax",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    /// The bytes and the alignment, and how many bits it is for if those are no bytes.
    Alloca(u64, u64, Option<u32>),
    Load {
        ty: Ty,
        from: Operand,
        align: Option<u64>,
        order: Option<Order>,
        /// The first number that it can have, and the one after the last.
        range: Option<(u128, u128)>,
        nonnull: bool,
    },
    Store {
        value: Typed,
        to: Operand,
        align: Option<u64>,
        order: Option<Order>,
    },
    /// How many bytes each step is, from where, and how many steps.
    Step(u64, Operand, Typed),
    Binary(Integer, Flags, Ty, Operand, Operand),
    BinaryFloats(Floating, Ty, Operand, Operand),
    Compare(Compare, Ty, Operand, Operand),
    CompareFloats(CompareFloats, Ty, Operand, Operand),
    Negate(Ty, Operand),
    Cast(Cast, Flags, Typed, Ty),
    Select(Typed, Typed, Typed),
    ExtractValue(Operand, usize),
    InsertValue(Ty, Operand, Typed, usize),
    ExtractElement(Ty, Operand, Typed),
    InsertElement(Ty, Operand, Typed, Typed),
    Shuffle(Ty, Operand, Operand, Vec<u64>),
    Phi(Ty, Vec<(Operand, String)>),
    Call {
        is_fast: bool,
        nounwind: bool,
        result_attributes: Vec<Attribute>,
        result: Ty,
        callee: Operand,
        arguments: Vec<Argument>,
    },
    /// The empty assembly that hides a value from the optimizer.
    Hide(Operand),
    Update(Update, Operand, Typed, Order),
    CompareExchange(Operand, Typed, Typed, Order, Order),
    Fence(Order),
    Jump(String),
    Branch(Operand, String, String),
    Switch(Typed, String, Vec<(u128, String)>),
    Return(Option<Typed>),
    Unreachable,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Argument {
    pub value: Typed,
    pub align: u64,
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub result: Option<usize>,
    pub does: Instruction,
    /// For messages.
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Parameter {
    pub ty: Ty,
    pub register: usize,
    pub noalias: bool,
    pub extension: Option<String>,
    /// ABI attributes that affect how a boundary value is passed.  These are
    /// deliberately represented independently from `mir2llvm`'s ABI code so
    /// this reader remains an independent check of the emitted text.
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attribute {
    SRet(u64),
    ByVal(u64),
    Align(u64),
    AlignStack(u64),
    ZeroExt,
    SignExt,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    /// The path in the comment before it. It is only a hint.
    pub path: Option<String>,
    /// The public WebAssembly export name, when the definition carries one.
    pub export_name: Option<String>,
    pub is_fast: bool,
    pub is_internal: bool,
    pub parameters: Vec<Parameter>,
    pub result: Ty,
    pub extension: Option<String>,
    pub attributes: Vec<Attribute>,
    pub registers: usize,
    pub blocks: Vec<Vec<Line>>,
    pub labels: HashMap<String, usize>,
}

#[derive(Clone, Debug)]
pub struct Declaration {
    pub name: String,
    pub result: Ty,
    pub result_attributes: Vec<Attribute>,
    pub parameters: Vec<Parameter>,
}

/// A part of a global's first bytes.
#[derive(Clone, Debug, PartialEq)]
pub enum Initial {
    Bytes(Vec<u8>),
    Zeros(u64),
    Address(String, i64),
    Number(u32, u128),
}

#[derive(Debug)]
pub struct Global {
    pub is_constant: bool,
    pub is_thread_local: bool,
    pub initial: Vec<Initial>,
    /// LLVM puts each part where its type may be, and not right after the last one.
    pub is_padded: bool,
    pub align: u64,
}

#[derive(Debug, Default)]
pub struct Module {
    pub target_cpu: Option<String>,
    pub effective_features: HashSet<String>,
    pub target: Target,
    /// The raw `target-features`, as `mir2llvm` was asked for them.
    pub features: String,
    pub functions: Vec<Function>,
    pub declarations: HashMap<String, Declaration>,
    pub names: HashMap<String, usize>,
    pub globals: HashMap<String, Global>,
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._".contains(c))
}

impl Module {
    fn attributes(&mut self, text: &str) -> Result<()> {
        let mut rest = text.strip_prefix(" \"no-builtins\"").unwrap_or(text);
        if self.target != Target::Wasm32 {
            for name in ["malloc", "calloc", "realloc", "free"] {
                rest = rest
                    .strip_prefix(&format!(" \"no-builtin-{name}\""))
                    .ok_or_else(|| format!("missing no-builtin-{name}"))?;
            }
        }
        if let Some(value) = rest.strip_prefix(" \"target-cpu\"=\"") {
            let (cpu, tail) = value.split_once('"').ok_or("unterminated target-cpu")?;
            if !valid_name(cpu) {
                return Err(format!("invalid target-cpu {cpu}"));
            }
            self.target_cpu = Some(cpu.into());
            rest = tail;
        }
        let mut flags = None;
        if let Some(value) = rest.strip_prefix(" \"target-features\"=\"") {
            let (list, tail) = value
                .split_once('"')
                .ok_or("unterminated target-features")?;
            flags = Some(list);
            self.features = list.into();
            rest = tail;
        }
        if rest != " }" {
            return Err("no rule for the attributes".into());
        }
        self.effective_features = self.target.features(self.target_cpu.as_deref(), flags)?;
        Ok(())
    }
}

/// What the runtime has. Its attributes are assumed of it, so they have to be just these.
const DECLARATIONS: [&str; 11] = [
    "declare noalias ptr @mir2llvm_allocate(i64, i64 allocalign) nounwind allocsize(0)",
    "declare noalias ptr @mir2llvm_allocate_zeroed(i64, i64 allocalign) nounwind allocsize(0)",
    "declare ptr @mir2llvm_reallocate(ptr, i64, i64, i64) nounwind",
    "declare void @mir2llvm_deallocate(ptr, i64, i64) nounwind",
    "declare void @mir2llvm_abort() noreturn nounwind cold",
    "declare void @mir2llvm_holds(i1 zeroext) nounwind",
    "declare void @mir2llvm_wait(ptr, i32, i64, i1 zeroext) nounwind",
    "declare void @mir2llvm_wake(ptr, i32) nounwind",
    "declare i64 @mir2llvm_write(i32, ptr, i64) nounwind",
    "declare i32 @mir2llvm_compare_bytes(ptr, ptr, i64) nofree nounwind willreturn memory(argmem: read)",
    "declare i32 @memcmp(ptr, ptr, i64) nounwind",
];

/// The same for wasm32, which has no other thread to wait for, and no system to write to.
const WASM32_DECLARATIONS: [&str; 7] = [
    "declare noalias ptr @mir2llvm_allocate(i32, i32 allocalign) nounwind allocsize(0)",
    "declare noalias ptr @mir2llvm_allocate_zeroed(i32, i32 allocalign) nounwind allocsize(0)",
    "declare ptr @mir2llvm_reallocate(ptr, i32, i32, i32) nounwind",
    "declare void @mir2llvm_deallocate(ptr, i32, i32) nounwind",
    "declare void @mir2llvm_abort() noreturn nounwind cold",
    "declare i32 @mir2llvm_compare_bytes(ptr, ptr, i32) nofree nounwind willreturn memory(argmem: read)",
    "declare i32 @memcmp(ptr, ptr, i32) nounwind",
];

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Register(String),
    Global(String),
    Metadata(String),
    /// Its bytes.
    Text(Vec<u8>),
    Mark(char),
}

fn lex(line: &str) -> Result<Vec<Token>> {
    let bytes = line.as_bytes();
    let mut tokens = Vec::new();
    let mut at = 0;
    let is_name = |it: u8| it.is_ascii_alphanumeric() || matches!(it, b'_' | b'.' | b'$' | b'-');
    let take = |at: &mut usize| {
        let start = *at;
        while *at < bytes.len() && is_name(bytes[*at]) {
            *at += 1;
        }
        line[start..*at].to_string()
    };
    while at < bytes.len() {
        match bytes[at] {
            b' ' => at += 1,
            b';' => break,
            sigil @ (b'%' | b'@' | b'!' | b'#') => {
                at += 1;
                let name = if sigil == b'@' && bytes.get(at) == Some(&b'"') {
                    let (text, next) = quoted(bytes, at + 1)?;
                    at = next;
                    String::from_utf8(text).map_err(|it| it.to_string())?
                } else {
                    take(&mut at)
                };
                tokens.push(match sigil {
                    b'%' => Token::Register(name),
                    b'@' => Token::Global(name),
                    _ => Token::Metadata(name),
                });
            }
            b'"' => {
                let (text, next) = quoted(bytes, at + 1)?;
                tokens.push(Token::Text(text));
                at = next;
            }
            b'c' if bytes.get(at + 1) == Some(&b'"') => {
                let (text, next) = quoted(bytes, at + 2)?;
                tokens.push(Token::Text(text));
                at = next;
            }
            it if is_name(it) => tokens.push(Token::Word(take(&mut at))),
            it => {
                tokens.push(Token::Mark(it as char));
                at += 1;
            }
        }
    }
    Ok(tokens)
}

fn quoted(bytes: &[u8], mut at: usize) -> Result<(Vec<u8>, usize)> {
    let mut text = Vec::new();
    loop {
        match bytes.get(at) {
            None => return Err("a string has no end".into()),
            Some(b'"') => return Ok((text, at + 1)),
            Some(b'\\') => {
                let digits = bytes.get(at + 1..at + 3).ok_or("an escape has no digits")?;
                let digits = std::str::from_utf8(digits).map_err(|it| it.to_string())?;
                text.push(u8::from_str_radix(digits, 16).map_err(|it| it.to_string())?);
                at += 3;
            }
            Some(it) => {
                text.push(*it);
                at += 1;
            }
        }
    }
}

struct Reader<'a> {
    target: Target,
    tokens: Vec<Token>,
    at: usize,
    registers: &'a mut HashMap<String, usize>,
}

impl Reader<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Result<Token> {
        let it = self.tokens.get(self.at).cloned();
        self.at += 1;
        it.ok_or("it ends early".into())
    }

    fn takes(&mut self, word: &str) -> bool {
        let is_it = match self.peek() {
            Some(Token::Word(it)) => it == word,
            Some(Token::Mark(it)) => word.len() == 1 && word.starts_with(*it),
            _ => false,
        };
        self.at += usize::from(is_it);
        is_it
    }

    fn wants(&mut self, word: &str) -> Result<()> {
        match self.takes(word) {
            true => Ok(()),
            false => Err(format!("`{word}` is missing before {:?}", self.peek())),
        }
    }

    fn ends(&self) -> Result<()> {
        match self.peek() {
            None => Ok(()),
            Some(it) => Err(format!("no rule for {it:?}")),
        }
    }

    fn word(&mut self) -> Result<String> {
        match self.next()? {
            Token::Word(it) => Ok(it),
            it => Err(format!("{it:?} isn't a word")),
        }
    }

    fn count(&mut self) -> Result<u64> {
        let word = self.word()?;
        word.parse().map_err(|_| format!("{word} isn't a count"))
    }

    fn register(&mut self, name: &str) -> usize {
        let next = self.registers.len();
        *self.registers.entry(name.into()).or_insert(next)
    }

    fn attributes(&mut self) -> Result<Vec<Attribute>> {
        let mut all = Vec::new();
        while let Some(Token::Word(word)) = self.peek().cloned() {
            let attribute = match word.as_str() {
                "zeroext" => {
                    self.at += 1;
                    Attribute::ZeroExt
                }
                "signext" => {
                    self.at += 1;
                    Attribute::SignExt
                }
                "byval" | "sret" => {
                    self.at += 1;
                    self.wants("(")?;
                    self.wants("[")?;
                    let bytes = self.count()?;
                    self.wants("x")?;
                    self.wants("i8")?;
                    self.wants("]")?;
                    self.wants(")")?;
                    if word == "byval" {
                        Attribute::ByVal(bytes)
                    } else {
                        Attribute::SRet(bytes)
                    }
                }
                "align" => {
                    self.at += 1;
                    let value = self.count()?;
                    Attribute::Align(value)
                }
                "alignstack" => {
                    self.at += 1;
                    self.wants("(")?;
                    let value = self.count()?;
                    self.wants(")")?;
                    Attribute::AlignStack(value)
                }
                _ => break,
            };
            all.push(attribute);
        }
        Ok(all)
    }

    fn label(&mut self) -> Result<String> {
        self.wants("label")?;
        match self.next()? {
            Token::Register(it) => Ok(it),
            it => Err(format!("{it:?} isn't a label")),
        }
    }

    fn ty(&mut self) -> Result<Ty> {
        if self.takes("<") {
            let count = self.count()?;
            self.wants("x")?;
            let lane = self.ty()?;
            self.wants(">")?;
            let count = u32::try_from(count).map_err(|it| it.to_string())?;
            return Ok(Ty::Vector(count, Box::new(lane)));
        }
        if self.takes("[") {
            let count = self.count()?;
            self.wants("x")?;
            let element = self.ty()?;
            self.wants("]")?;
            return match element {
                Ty::Int(8) => Ok(Ty::Bytes(count)),
                Ty::Float | Ty::Double if (1..=4).contains(&count) => {
                    Ok(Ty::Array(count, Box::new(element)))
                }
                Ty::Pointer | Ty::Int(64) if count == 2 => Ok(Ty::Array(count, Box::new(element))),
                _ => Err(format!("no rule for [{count} x {element:?}]")),
            };
        }
        if self.takes("{") {
            return Ok(Ty::Struct(self.types("}")?));
        }
        let word = self.word()?;
        Ok(match word.as_str() {
            "void" => Ty::Void,
            "ptr" => Ty::Pointer,
            "float" => Ty::Float,
            "double" => Ty::Double,
            _ => match word.strip_prefix('i').and_then(|it| it.parse().ok()) {
                Some(bits @ 1..=128) => Ty::Int(bits),
                _ => return Err(format!("no rule for the type `{word}`")),
            },
        })
    }

    fn types(&mut self, end: &str) -> Result<Vec<Ty>> {
        let mut types = Vec::new();
        while !self.takes(end) {
            types.push(self.ty()?);
            self.takes(",");
        }
        Ok(types)
    }

    fn number(&self, word: &str) -> Result<u128> {
        let number = match word.strip_prefix('-') {
            Some(it) => it.parse::<u128>().map(|it| it.wrapping_neg()),
            None => word.parse(),
        };
        number.map_err(|_| format!("no rule for the constant `{word}`"))
    }

    fn operand(&mut self, ty: &Ty) -> Result<Operand> {
        Ok(match self.next()? {
            Token::Register(it) => Operand::Register(self.register(&it)),
            Token::Global(it) => Operand::Global(it, 0),
            Token::Word(word) => match (word.as_str(), ty) {
                ("undef", _) => Operand::Undef,
                ("poison", _) => Operand::Poison,
                ("null", Ty::Pointer) => Operand::Number(0),
                ("true", Ty::Int(1)) => Operand::Number(1),
                ("false", Ty::Int(1)) => Operand::Number(0),
                ("zeroinitializer", Ty::Vector(..)) => Operand::Splat(Box::new(Operand::Number(0))),
                ("zeroinitializer", _) => Operand::Number(0),
                ("splat", Ty::Vector(_, lane)) => {
                    self.wants("(")?;
                    let own = self.ty()?;
                    if own != **lane {
                        return Err("a splat of another type".into());
                    }
                    let value = self.operand(&own)?;
                    self.wants(")")?;
                    Operand::Splat(Box::new(value))
                }
                // `bitcast (i32 5 to float)` and `inttoptr (i64 8 to ptr)` keep all bits.
                ("bitcast", Ty::Float | Ty::Double) | ("inttoptr", Ty::Pointer) => {
                    self.wants("(")?;
                    let own = self.ty()?;
                    let value = self.operand(&own)?;
                    self.wants("to")?;
                    if self.ty()? != *ty
                        || own.lane_bits(self.target)? != ty.lane_bits(self.target)?
                    {
                        return Err("a constant of another type".into());
                    }
                    self.wants(")")?;
                    value
                }
                ("1.0", Ty::Float) => Operand::Number(1f32.to_bits().into()),
                ("1.0", Ty::Double) => Operand::Number(1f64.to_bits().into()),
                // A float in hexadecimal is always a `double`.
                (_, Ty::Float | Ty::Double) => {
                    let digits = word
                        .strip_prefix("0x")
                        .ok_or(format!("no rule for the constant `{word}`"))?;
                    let bits = u64::from_str_radix(digits, 16).map_err(|it| it.to_string())?;
                    Operand::Number(match ty {
                        Ty::Float => match bits {
                            // The only NaN there is, whose sign and first bit stay.
                            0x7FF8_0000_0000_0000 => 0x7FC0_0000,
                            _ => {
                                let number = f64::from_bits(bits) as f32;
                                if f64::from(number).to_bits() != bits {
                                    return Err(format!("no rule for the constant `{word}`"));
                                }
                                number.to_bits().into()
                            }
                        },
                        _ => bits.into(),
                    })
                }
                (_, Ty::Int(_)) => Operand::Number(self.number(&word)?),
                _ => return Err(format!("no rule for the constant `{word}`")),
            },
            it => return Err(format!("no rule for the operand {it:?}")),
        })
    }

    fn typed(&mut self) -> Result<Typed> {
        let ty = self.ty()?;
        let value = self.operand(&ty)?;
        Ok((ty, value))
    }

    fn pointer(&mut self) -> Result<Operand> {
        self.wants("ptr")?;
        self.operand(&Ty::Pointer)
    }

    fn order(&mut self) -> Result<Order> {
        let word = self.word()?;
        Ok(match word.as_str() {
            "acquire" => Order::Acquire,
            "release" => Order::Release,
            "acq_rel" => Order::Both,
            "seq_cst" => Order::Sequential,
            _ => return Err(format!("no rule for the ordering `{word}`")),
        })
    }

    fn align(&mut self) -> Result<Option<u64>> {
        if !self.takes(",") {
            return Ok(None);
        }
        self.wants("align")?;
        let align = self.count()?;
        match align.is_power_of_two() {
            true => Ok(Some(align)),
            false => Err(format!("the alignment {align}")),
        }
    }

    fn flags(&mut self, allowed: &[&str]) -> Flags {
        let mut flags = Flags::default();
        loop {
            let Some(Token::Word(word)) = self.peek() else {
                return flags;
            };
            // One that isn't allowed here is no type either, so it is refused next.
            if !allowed.contains(&word.as_str()) {
                return flags;
            }
            match word.as_str() {
                "nuw" => flags.nuw = true,
                "nsw" => flags.nsw = true,
                "exact" => flags.exact = true,
                "nneg" => flags.nneg = true,
                _ => return flags,
            }
            self.at += 1;
        }
    }

    fn metadata(&mut self, name: &str) -> bool {
        let is_it = matches!(self.peek(), Some(Token::Metadata(it)) if it == name);
        self.at += usize::from(is_it);
        is_it
    }

    /// Two operands of one type, which is of floats or isn't, as the instruction asks.
    fn pair(&mut self, word: &str, is_float: bool) -> Result<(Ty, Operand, Operand)> {
        let ty = self.ty()?;
        if ty.is_float() != is_float {
            return Err(format!("no rule for `{word}` of {ty:?}"));
        }
        let a = self.operand(&ty)?;
        self.wants(",")?;
        let b = self.operand(&ty)?;
        Ok((ty, a, b))
    }

    fn instruction(&mut self) -> Result<Instruction> {
        let word = self.word()?;
        if let Some(op) = Integer::of(&word) {
            let flags = self.flags(match op {
                Integer::Add | Integer::Sub | Integer::Mul => &["nuw", "nsw"],
                Integer::UDiv | Integer::SDiv | Integer::LShr | Integer::AShr => &["exact"],
                _ => &[],
            });
            let (ty, a, b) = self.pair(&word, false)?;
            return Ok(Instruction::Binary(op, flags, ty, a, b));
        }
        if let Some(op) = Floating::of(&word) {
            let (ty, a, b) = self.pair(&word, true)?;
            return Ok(Instruction::BinaryFloats(op, ty, a, b));
        }
        if let Some(how) = Cast::of(&word) {
            let flags = self.flags(match how {
                Cast::Trunc => &["nuw", "nsw"],
                Cast::ZExt => &["nneg"],
                _ => &[],
            });
            let from = self.typed()?;
            self.wants("to")?;
            return Ok(Instruction::Cast(how, flags, from, self.ty()?));
        }
        Ok(match word.as_str() {
            "alloca" => {
                let ty = self.ty()?;
                let align = self.align()?.ok_or("an `alloca` without an alignment")?;
                let bits = ty.lane_bits(self.target).ok().filter(|it| it % 8 != 0);
                let bits = bits.map(|it| it * ty.lanes().unwrap_or(1));
                Instruction::Alloca(stored_bytes(&ty, self.target)?, align, bits)
            }
            "load" => {
                let is_atomic = self.takes("atomic");
                let ty = self.ty()?;
                self.wants(",")?;
                let from = self.pointer()?;
                let order = is_atomic.then(|| self.order()).transpose()?;
                let align = match self.tokens.get(self.at + 1) {
                    Some(Token::Metadata(_)) => None,
                    _ => self.align()?,
                };
                let (mut range, mut nonnull) = (None, false);
                while self.takes(",") {
                    if self.metadata("nonnull") {
                        nonnull = self.metadata("0");
                        if !nonnull {
                            return Err("`!nonnull` of other metadata".into());
                        }
                    } else if self.metadata("range") {
                        range = Some(if self.metadata("1") {
                            (0, 2)
                        } else {
                            if !self.metadata("") {
                                return Err("`!range` of other metadata".into());
                            }
                            self.wants("{")?;
                            let first = self.typed()?;
                            self.wants(",")?;
                            let last = self.typed()?;
                            self.wants("}")?;
                            match (first, last) {
                                ((a, Operand::Number(first)), (b, Operand::Number(last)))
                                    if a == ty && b == ty =>
                                {
                                    (first, last)
                                }
                                _ => return Err("a `!range` of another type".into()),
                            }
                        });
                    } else {
                        return Err(format!("no rule for the metadata {:?}", self.peek()));
                    }
                }
                Instruction::Load {
                    ty,
                    from,
                    align,
                    order,
                    range,
                    nonnull,
                }
            }
            "store" => {
                let is_atomic = self.takes("atomic");
                let value = self.typed()?;
                self.wants(",")?;
                let to = self.pointer()?;
                let order = is_atomic.then(|| self.order()).transpose()?;
                let align = self.align()?;
                Instruction::Store {
                    value,
                    to,
                    align,
                    order,
                }
            }
            "getelementptr" => {
                let size = match self.ty()? {
                    Ty::Int(8) => 1,
                    Ty::Bytes(size) => size,
                    Ty::Pointer => self.target.pointer_bytes(),
                    it => return Err(format!("no rule for steps of {it:?}")),
                };
                self.wants(",")?;
                let from = self.pointer()?;
                self.wants(",")?;
                // `mir2llvm` writes known offsets with 64 bits for each target.
                let index = self.typed()?;
                if index.0 != self.target.word() && index.0 != Ty::Int(64) {
                    return Err(format!("no rule for a step by {:?}", index.0));
                }
                Instruction::Step(size, from, index)
            }
            "icmp" | "fcmp" => {
                let how = self.word()?;
                let none = || format!("no rule for `{word} {how}`");
                if word == "icmp" {
                    let how = Compare::of(&how).ok_or_else(none)?;
                    let (ty, a, b) = self.pair(&word, false)?;
                    Instruction::Compare(how, ty, a, b)
                } else {
                    let how = CompareFloats::of(&how).ok_or_else(none)?;
                    let (ty, a, b) = self.pair(&word, true)?;
                    Instruction::CompareFloats(how, ty, a, b)
                }
            }
            "fneg" => {
                let (ty, a) = self.typed()?;
                Instruction::Negate(ty, a)
            }
            "select" => {
                let condition = self.typed()?;
                self.wants(",")?;
                let yes = self.typed()?;
                self.wants(",")?;
                let no = self.typed()?;
                // It only says that no branch predicts it.
                if self.takes(",") && !(self.metadata("unpredictable") && self.metadata("0")) {
                    return Err(format!("no rule for the metadata {:?}", self.peek()));
                }
                Instruction::Select(condition, yes, no)
            }
            "extractvalue" => {
                let (_, from) = self.typed()?;
                self.wants(",")?;
                Instruction::ExtractValue(from, self.count()? as usize)
            }
            "insertvalue" => {
                let (ty, whole) = self.typed()?;
                self.wants(",")?;
                let part = self.typed()?;
                self.wants(",")?;
                Instruction::InsertValue(ty, whole, part, self.count()? as usize)
            }
            "extractelement" => {
                let (ty, whole) = self.typed()?;
                self.wants(",")?;
                let index = self.typed()?;
                Instruction::ExtractElement(ty, whole, index)
            }
            "insertelement" => {
                let (ty, whole) = self.typed()?;
                self.wants(",")?;
                let part = self.typed()?;
                self.wants(",")?;
                let index = self.typed()?;
                Instruction::InsertElement(ty, whole, part, index)
            }
            "shufflevector" => {
                let (ty, a) = self.typed()?;
                self.wants(",")?;
                let (other, b) = self.typed()?;
                if ty != other {
                    return Err("a shuffle of two types".into());
                }
                self.wants(",")?;
                let Ty::Vector(count, _) = self.ty()? else {
                    return Err("a shuffle without a mask".into());
                };
                let mut picked = Vec::new();
                if self.takes("zeroinitializer") {
                    picked = vec![0; count as usize];
                } else {
                    self.wants("<")?;
                    while !self.takes(">") {
                        self.wants("i32")?;
                        picked.push(self.count()?);
                        self.takes(",");
                    }
                }
                if picked.len() != count as usize {
                    return Err("a shuffle's mask has another length".into());
                }
                Instruction::Shuffle(ty, a, b, picked)
            }
            "phi" => {
                let ty = self.ty()?;
                let mut ways = Vec::new();
                loop {
                    self.wants("[")?;
                    let value = self.operand(&ty)?;
                    self.wants(",")?;
                    let Token::Register(from) = self.next()? else {
                        return Err("a `phi` without a label".into());
                    };
                    self.wants("]")?;
                    ways.push((value, from));
                    if !self.takes(",") {
                        break;
                    }
                }
                Instruction::Phi(ty, ways)
            }
            "tail" => {
                self.wants("call")?;
                self.call()?
            }
            "call" => self.call()?,
            "atomicrmw" => {
                let how = self.word()?;
                let how =
                    Update::of(&how).ok_or_else(|| format!("no rule for `atomicrmw {how}`"))?;
                let to = self.pointer()?;
                self.wants(",")?;
                let value = self.typed()?;
                Instruction::Update(how, to, value, self.order()?)
            }
            "cmpxchg" => {
                let to = self.pointer()?;
                self.wants(",")?;
                let old = self.typed()?;
                self.wants(",")?;
                let new = self.typed()?;
                Instruction::CompareExchange(to, old, new, self.order()?, self.order()?)
            }
            "fence" => Instruction::Fence(self.order()?),
            "br" => {
                if !self.takes("i1") {
                    return Ok(Instruction::Jump(self.label()?));
                }
                let condition = self.operand(&Ty::Int(1))?;
                self.wants(",")?;
                let yes = self.label()?;
                self.wants(",")?;
                Instruction::Branch(condition, yes, self.label()?)
            }
            "switch" => {
                let value = self.typed()?;
                self.wants(",")?;
                let other = self.label()?;
                self.wants("[")?;
                let mut cases = Vec::new();
                while !self.takes("]") {
                    let (ty, key) = self.typed()?;
                    let Operand::Number(key) = key else {
                        return Err("a case that isn't a number".into());
                    };
                    if ty != value.0 {
                        return Err("a case of another type".into());
                    }
                    self.wants(",")?;
                    cases.push((key, self.label()?));
                }
                Instruction::Switch(value, other, cases)
            }
            "ret" => match self.takes("void") {
                true => Instruction::Return(None),
                false => Instruction::Return(Some(self.typed()?)),
            },
            "unreachable" => Instruction::Unreachable,
            _ => return Err(format!("no rule for the instruction `{word}`")),
        })
    }

    fn call(&mut self) -> Result<Instruction> {
        let is_fast = self.takes("fastcc");
        let result_attributes = self.attributes()?;
        if is_fast && !result_attributes.is_empty() {
            return Err("a fastcc call has an ABI attribute".into());
        }
        let result = self.ty()?;
        if self.takes("asm") {
            self.wants("sideeffect")?;
            let is_empty = self.next()? == Token::Text(Vec::new());
            self.wants(",")?;
            let is_hiding = self.next()? == Token::Text(b"r,~{memory}".to_vec());
            if !is_empty || !is_hiding || result != Ty::Void {
                return Err("no rule for assembly that does something".into());
            }
            self.wants("(")?;
            let it = self.pointer()?;
            self.wants(")")?;
            return Ok(Instruction::Hide(it));
        }
        let callee = self.operand(&Ty::Pointer)?;
        let name = match &callee {
            Operand::Global(name, 0) => name.as_str(),
            _ => "",
        };
        // Whatever else an argument may say has no rule.
        let is_of_c = !is_fast && !name.starts_with("llvm.");
        self.wants("(")?;
        let mut arguments = Vec::new();
        while !self.takes(")") {
            let ty = self.ty()?;
            let attributes = self.attributes()?;
            if is_fast && !attributes.is_empty() {
                return Err("a fastcc call has an ABI attribute".into());
            }
            let align = attributes
                .iter()
                .find_map(|it| match it {
                    Attribute::Align(value) => Some(*value),
                    _ => None,
                })
                .unwrap_or(1);
            if !align.is_power_of_two() {
                return Err(format!("the alignment {align}"));
            }
            // The runtime is C's, and reads more than the bit.
            if is_of_c
                && self.target.extends(&ty)
                && ty == Ty::Int(1)
                && !attributes.iter().any(|it| matches!(it, Attribute::ZeroExt))
            {
                return Err("a C boolean argument has no zeroext".into());
            }
            let value = self.operand(&ty)?;
            arguments.push(Argument {
                value: (ty, value),
                align,
                attributes,
            });
            self.takes(",");
        }
        Ok(Instruction::Call {
            is_fast,
            nounwind: self.takes("nounwind"),
            result_attributes,
            result,
            callee,
            arguments,
        })
    }

    /// A global's parts, and whether LLVM pads them.
    fn initial(&mut self) -> Result<(Vec<Initial>, bool)> {
        let is_packed = self.takes("<");
        let types = match self.ty()? {
            Ty::Struct(types) => types,
            Ty::Bytes(count) if !is_packed => {
                self.wants("zeroinitializer")?;
                return Ok((vec![Initial::Zeros(count)], false));
            }
            it => return Err(format!("no rule for a global of {it:?}")),
        };
        if is_packed {
            self.wants(">")?;
            self.wants("<")?;
        }
        self.wants("{")?;
        let mut parts = Vec::new();
        for ty in types {
            if self.ty()? != ty {
                return Err("a global's part has another type".into());
            }
            parts.push(match ty {
                Ty::Bytes(count) if self.takes("zeroinitializer") => Initial::Zeros(count),
                Ty::Bytes(count) => match self.next()? {
                    Token::Text(it) if it.len() as u64 == count => Initial::Bytes(it),
                    it => return Err(format!("no rule for the bytes {it:?}")),
                },
                Ty::Pointer if self.takes("getelementptr") => {
                    self.wants("(")?;
                    self.wants("i8")?;
                    self.wants(",")?;
                    let Operand::Global(name, 0) = self.pointer()? else {
                        return Err("an address in no global".into());
                    };
                    self.wants(",")?;
                    if self.ty()? != self.target.word() {
                        return Err("an offset of another type".into());
                    }
                    let offset = self.count()?;
                    self.wants(")")?;
                    Initial::Address(name, offset as i64)
                }
                Ty::Pointer => match self.operand(&ty)? {
                    Operand::Global(name, offset) => Initial::Address(name, offset),
                    it => return Err(format!("no rule for the address {it:?}")),
                },
                Ty::Int(bits) => match self.operand(&ty)? {
                    Operand::Number(it) => Initial::Number(bits, it),
                    it => return Err(format!("no rule for the number {it:?}")),
                },
                it => return Err(format!("no rule for a global of {it:?}")),
            });
            self.takes(",");
        }
        self.wants("}")?;
        if is_packed {
            self.wants(">")?;
        }
        Ok((parts, !is_packed))
    }
}

/// The bytes that a load or a store of a register touches.
pub fn stored_bytes(ty: &Ty, target: Target) -> Result<u64> {
    Ok(match ty {
        Ty::Bytes(count) => *count,
        Ty::Array(count, element) => count * stored_bytes(element, target)?,
        _ => (u64::from(ty.lane_bits(target)?) * u64::from(ty.lanes().unwrap_or(1))).div_ceil(8),
    })
}

/// The alignment that a load or a store has if it names none.
pub fn own_align(ty: &Ty, target: Target) -> Result<u64> {
    let lane = |ty: &Ty| -> Result<u64> {
        let bits = u64::from(ty.lane_bits(target)?);
        Ok(bits.div_ceil(8).next_power_of_two())
    };
    Ok(match ty {
        Ty::Bytes(_) => 1,
        Ty::Array(_, element) => own_align(element, target)?,
        // At least that: LLVM packs lanes of single bits.
        Ty::Vector(count, own) => (lane(own)? * u64::from(*count)).next_power_of_two(),
        _ => lane(ty)?,
    })
}

const LINUX_X64: [&str; 2] = [
    r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128""#,
    r#"target triple = "x86_64-unknown-linux-gnu""#,
];

const WINDOWS_X64: [&str; 2] = [
    r#"target datalayout = "e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128""#,
    r#"target triple = "x86_64-pc-windows-msvc""#,
];

const LINUX_ARM64: [&str; 2] = [
    r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32""#,
    r#"target triple = "aarch64-unknown-linux-gnu""#,
];

const MAC_X64: [&str; 2] = [
    r#"target datalayout = "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128""#,
    r#"target triple = "x86_64-apple-macosx12.3.0""#,
];
const MAC_ARM64: [&str; 2] = [
    r#"target datalayout = "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32""#,
    r#"target triple = "arm64-apple-macosx12.3.0""#,
];
const IOS_ARM64: [&str; 2] = [MAC_ARM64[0], r#"target triple = "arm64-apple-ios16.0.0""#];
const IOS_SIMULATOR_ARM64: [&str; 2] = [
    MAC_ARM64[0],
    r#"target triple = "arm64-apple-ios16.0.0-simulator""#,
];
const ANDROID_X64: [&str; 2] = [
    LINUX_X64[0],
    r#"target triple = "x86_64-unknown-linux-android24""#,
];
const ANDROID_ARM64: [&str; 2] = [
    LINUX_ARM64[0],
    r#"target triple = "aarch64-unknown-linux-android24""#,
];
const WINDOWS_ARM64: [&str; 2] = [
    r#"target datalayout = "e-m:w-p270:32:32-p271:32:32-p272:64:64-p:64:64-i32:32-i64:64-i128:128-n32:64-S128-Fn32""#,
    r#"target triple = "aarch64-pc-windows-msvc""#,
];

const WASM32: [&str; 2] = [
    r#"target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20""#,
    r#"target triple = "wasm32-unknown-unknown""#,
];

pub fn parse(text: &str) -> Result<Module> {
    parse_imports(text, std::iter::empty())
}

/// Only names explicitly provided by the C binding can declare an external function.
pub(crate) fn parse_imports<'a>(
    text: &str,
    imports: impl Iterator<Item = &'a String>,
) -> Result<Module> {
    let imports: std::collections::HashSet<_> = imports.map(String::as_str).collect();
    let target = Target::of(text)?;
    let mut module = Module {
        target,
        ..Module::default()
    };
    let mut attributes = false;
    let mut path = None;
    let mut lines = text.lines().enumerate();
    while let Some((number, line)) = lines.next() {
        let place = |error: String| format!("line {}: {error}: {line}", number + 1);
        if let Some(it) = line.strip_prefix("; ") {
            path = Some(it.to_string());
        } else if line.is_empty() || target.header().contains(&line) {
        } else if line.starts_with("define ") {
            let mut function = header(line, target).map_err(place)?;
            function.0.path = path.take();
            body(&mut function, target, &mut lines)?;
            let name = function.0.name.clone();
            let next = module.functions.len();
            module.functions.push(function.0);
            if module.names.insert(name.clone(), next).is_some() {
                return Err(format!("two functions are called {name}"));
            }
        } else if line.starts_with("declare ") {
            let runtime = target.declarations().contains(&line);
            let kind = if runtime {
                Prototype::Runtime
            } else {
                Prototype::Import
            };
            let declaration = declaration(line, target, kind)
                .map_err(|e| place(format!("no rule for the line ({e})")))?;
            let name = &declaration.name;
            if !runtime && !imports.contains(name.as_str()) {
                return Err(place(format!(
                    "no rule for the line (unbound declaration {name})"
                )));
            }
            if module
                .declarations
                .insert(name.clone(), declaration)
                .is_some()
            {
                return Err(place("duplicate declaration".into()));
            }
        } else if line.starts_with('@') {
            let (name, it) = global(line, target).map_err(place)?;
            if module.globals.insert(name.clone(), it).is_some() {
                return Err(format!("two globals are called {name}"));
            }
        } else if line == "!0 = !{}" || line == "!1 = !{i8 0, i8 2}" {
        } else if let Some(it) = line.strip_prefix("attributes #0 = { nounwind") {
            if attributes {
                return Err(place("duplicate attributes #0".into()));
            }
            attributes = true;
            module.attributes(it).map_err(place)?;
        } else {
            return Err(place("no rule for the line".into()));
        }
    }
    if !attributes {
        return Err("missing attributes #0".into());
    }
    for name in module.names.keys().chain(module.globals.keys()) {
        if module.declarations.contains_key(name)
            || module.names.contains_key(name) && module.globals.contains_key(name)
        {
            return Err(format!("duplicate symbol {name}"));
        }
    }
    for function in &module.functions {
        for line in function.blocks.iter().flatten() {
            let Instruction::Call {
                callee,
                result_attributes,
                arguments,
                result,
                is_fast,
                ..
            } = &line.does
            else {
                continue;
            };
            let name = match callee {
                Operand::Global(name, 0) => {
                    if name.starts_with("llvm.") {
                        module.check_intrinsic(name)?;
                    } else if !module.names.contains_key(name) || imports.contains(name.as_str()) {
                        let decl = module.declarations.get(name).ok_or_else(|| {
                            format!("missing declaration of @{name} in {}", line.text)
                        })?;
                        if *is_fast
                            || &decl.result != result
                            || decl
                                .parameters
                                .iter()
                                .map(|p| &p.ty)
                                .ne(arguments.iter().map(|a| &a.value.0))
                        {
                            return Err(format!(
                                "call differs from declaration of @{name}: {}",
                                line.text
                            ));
                        }
                        if imports.contains(name.as_str()) {
                            continue;
                        }
                    }
                    name.as_str()
                }
                // A binding's `*` calls the C function that a parameter leads to. Only `Module::import` takes such a call, and
                // it compares each attribute. No rule for MIR's own calls takes one that isn't `fastcc`.
                Operand::Register(_) if !is_fast && imports.contains(CALLED) => continue,
                _ => "",
            };
            if !result_attributes.is_empty() {
                return Err(format!("unexpected return attribute in {}", line.text));
            }
            for arg in arguments {
                let expected = match (name, &arg.value.0) {
                    ("mir2llvm_wait" | "mir2llvm_holds", Ty::Int(1)) => vec![Attribute::ZeroExt],
                    (n, Ty::Pointer) if n.starts_with("llvm.mem") && !arg.attributes.is_empty() => {
                        vec![Attribute::Align(arg.align)]
                    }
                    _ => vec![],
                };
                if arg.attributes != expected {
                    return Err(format!("unexpected call attribute in {}", line.text));
                }
            }
        }
    }
    Ok(module)
}

type Names = HashMap<String, usize>;

fn header(line: &str, target: Target) -> Result<(Function, Names)> {
    let mut registers = HashMap::new();
    let mut reader = Reader {
        target,
        tokens: lex(line)?,
        at: 1,
        registers: &mut registers,
    };
    let is_internal = reader.takes("internal");
    let is_fast = reader.takes("fastcc");
    let result_attributes = reader.attributes()?;
    let own = extension(&result_attributes);
    let result = reader.ty()?;
    let Token::Global(name) = reader.next()? else {
        return Err("a function has no name".into());
    };
    reader.wants("(")?;
    let mut parameters = Vec::new();
    while !reader.takes(")") {
        let ty = reader.ty()?;
        let noalias = reader.takes("noalias");
        let attributes = reader.attributes()?;
        let extension = extension(&attributes);
        if extension.is_some() && !matches!(ty, Ty::Int(1 | 8 | 16)) {
            return Err("a scalar extension has another width".into());
        }
        let Token::Register(it) = reader.next()? else {
            return Err(format!(
                "no rule for a parameter's attribute {:?}",
                reader.tokens.get(reader.at.saturating_sub(1))
            ));
        };
        let register = reader.register(&it);
        parameters.push(Parameter {
            ty,
            register,
            noalias,
            extension,
            attributes,
        });
        reader.takes(",");
    }
    if is_fast && parameters.iter().any(|it| it.extension.is_some()) {
        return Err("a fastcc parameter is extended".into());
    }
    if !reader.metadata("0") {
        return Err("a function has other attributes".into());
    }
    // They only say how to optimize.
    for it in ["alwaysinline", "inlinehint", "noinline"] {
        reader.takes(it);
    }
    reader.takes("cold");
    let export_name = match reader.peek().cloned() {
        Some(Token::Text(key)) => {
            if key != b"wasm-export-name" {
                return Err(format!(
                    "no rule for function attribute {:?}",
                    String::from_utf8_lossy(&key)
                ));
            }
            reader.at += 1;
            reader.wants("=")?;
            let Token::Text(name) = reader.next()? else {
                return Err("a wasm export name is not text".into());
            };
            Some(String::from_utf8(name).map_err(|it| it.to_string())?)
        }
        Some(Token::Mark('{')) | None => None,
        Some(token) => return Err(format!("no rule for function attribute {token:?}")),
    };
    reader.wants("{")?;
    reader.ends()?;
    let function = Function {
        name,
        path: None,
        export_name,
        is_fast,
        is_internal,
        parameters,
        result,
        extension: own,
        attributes: result_attributes,
        registers: 0,
        blocks: Vec::new(),
        labels: HashMap::new(),
    };
    Ok((function, registers))
}

fn extension(attributes: &[Attribute]) -> Option<String> {
    attributes.iter().find_map(|it| match it {
        Attribute::ZeroExt => Some("zeroext".to_string()),
        Attribute::SignExt => Some("signext".to_string()),
        _ => None,
    })
}

/// Who defines what a `declare` names.
#[derive(Clone, Copy, PartialEq)]
enum Prototype {
    Import,
    Runtime,
    CrossUnit,
}

fn declaration(line: &str, target: Target, kind: Prototype) -> Result<Declaration> {
    let mut registers = HashMap::new();
    let mut reader = Reader {
        target,
        tokens: lex(line)?,
        at: 1,
        registers: &mut registers,
    };
    match kind {
        Prototype::Import => {}
        // Already matched the exact target allowlist, including function
        // attributes. Read its types for call-site checks.
        Prototype::Runtime => {
            reader.takes("noalias");
        }
        Prototype::CrossUnit => {
            reader.wants("hidden")?;
            reader.wants("fastcc")?;
        }
    }
    let result_attributes = reader.attributes()?;
    let result = reader.ty()?;
    let Token::Global(name) = reader.next()? else {
        return Err("a declaration has no name".into());
    };
    reader.wants("(")?;
    let mut parameters = Vec::new();
    while !reader.takes(")") {
        let ty = reader.ty()?;
        if kind == Prototype::Runtime {
            reader.takes("allocalign");
        }
        let attributes = reader.attributes()?;
        parameters.push(Parameter {
            ty,
            register: parameters.len(),
            noalias: false,
            extension: extension(&attributes),
            attributes,
        });
        if !reader.takes(",") && !matches!(reader.peek(), Some(Token::Mark(')'))) {
            return Err(format!(
                "no rule for declaration parameter attribute {:?}",
                reader.peek()
            ));
        }
    }
    match kind {
        Prototype::Import => {
            reader.wants("nounwind")?;
            reader.ends()?;
        }
        Prototype::Runtime => {}
        Prototype::CrossUnit => {
            if !reader.metadata("0") || !line.ends_with(" #0") {
                return Err("expected cross-unit attributes #0".into());
            }
            reader.ends()?;
        }
    }
    Ok(Declaration {
        name,
        result,
        result_attributes,
        parameters,
    })
}

fn body<'l>(
    (function, registers): &mut (Function, Names),
    target: Target,
    lines: &mut impl Iterator<Item = (usize, &'l str)>,
) -> Result<()> {
    let mut defined: std::collections::HashSet<usize> =
        function.parameters.iter().map(|it| it.register).collect();
    let (mut has_tail, mut has_alloca) = (false, false);
    for (number, line) in lines {
        let place = |error: String| format!("line {}: {error}: {line}", number + 1);
        if line == "}" {
            if has_tail && has_alloca {
                let name = &function.name;
                return Err(format!(
                    "no rule for a `tail` call beside an `alloca`, in {name}"
                ));
            }
            function.registers = registers.len();
            return Ok(());
        }
        if let Some(label) = line.strip_suffix(':') {
            let next = function.blocks.len();
            function.blocks.push(Vec::new());
            if function.labels.insert(label.into(), next).is_some() {
                return Err(place("two blocks have one label".into()));
            }
            continue;
        }
        let mut reader = Reader {
            target,
            tokens: lex(line).map_err(place)?,
            at: 0,
            registers,
        };
        let mut result = None;
        if let Some(Token::Register(it)) = reader.peek().cloned() {
            reader.at += 1;
            reader.wants("=").map_err(place)?;
            let own = reader.register(&it);
            if !defined.insert(own) {
                return Err(place("a register is set twice".into()));
            }
            result = Some(own);
        }
        // It says that the callee touches no `alloca` of this function.
        has_tail |= reader.peek() == Some(&Token::Word("tail".into()));
        let does = reader.instruction().map_err(place)?;
        has_alloca |= matches!(does, Instruction::Alloca(..));
        reader.ends().map_err(place)?;
        let block = function.blocks.last_mut();
        block
            .ok_or_else(|| place("an instruction in no block".into()))?
            .push(Line {
                result,
                does,
                text: line.trim().into(),
            });
    }
    Err(format!("{} has no end", function.name))
}

fn global(line: &str, target: Target) -> Result<(String, Global)> {
    let mut registers = HashMap::new();
    let mut reader = Reader {
        target,
        tokens: lex(line)?,
        at: 0,
        registers: &mut registers,
    };
    let Token::Global(name) = reader.next()? else {
        return Err("a global has no name".into());
    };
    reader.wants("=")?;
    reader.wants("internal")?;
    let is_thread_local = reader.takes("thread_local");
    let is_constant = reader.takes("constant");
    if !is_constant {
        reader.wants("global")?;
    }
    let (initial, is_padded) = reader.initial()?;
    let align = match reader.align()? {
        Some(it) => it,
        // Without one it has its type's own.
        None if is_padded => {
            let mut most = 1;
            for it in &initial {
                most = most.max(match it {
                    Initial::Number(bits, _) => own_align(&Ty::Int(*bits), target)?,
                    Initial::Address(..) => own_align(&Ty::Pointer, target)?,
                    Initial::Bytes(_) | Initial::Zeros(_) => 1,
                });
            }
            most
        }
        None => 1,
    };
    reader.ends()?;
    let global = Global {
        is_constant,
        is_thread_local,
        initial,
        is_padded,
        align,
    };
    Ok((name, global))
}
