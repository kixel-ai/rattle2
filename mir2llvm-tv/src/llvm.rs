//! Reads LLVM's IR, as far as `mir2llvm` writes it. The independent text parser
//! shares nothing with `mir2llvm`; the optional typed handoff shares only the
//! syntax types and still refuses by name whatever it cannot model.

mod features;
mod units;

use std::collections::{HashMap, HashSet};
pub use units::parse_units;

use mir2llvm_ir::{
    BinaryOp as TypedBinaryOp, Instruction as TypedInstruction, Type as TypedType,
    Value as TypedValue,
};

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

#[derive(Clone, Debug, PartialEq, Eq)]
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

#[derive(Clone, Debug)]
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

    /// The same rule as [`Self::attributes`] for a typed set.
    fn typed_attributes(&mut self, set: &mir2llvm_ir::AttributeSet) -> Result<()> {
        let mut rest = set.attributes.iter().peekable();
        let is_bare =
            |it: &mir2llvm_ir::Attribute, name: &str| it.name == name && it.value.is_none();
        rest.next_if(|it| is_bare(it, "nounwind"))
            .ok_or("typed IR attribute set #0 is missing nounwind")?;
        rest.next_if(|it| is_bare(it, "no-builtins"));
        if self.target != Target::Wasm32 {
            for name in ["malloc", "calloc", "realloc", "free"] {
                let name = format!("no-builtin-{name}");
                rest.next_if(|it| is_bare(it, &name))
                    .ok_or_else(|| format!("typed IR attribute set #0 is missing {name}"))?;
            }
        }
        if let Some(it) = rest.next_if(|it| it.name == "target-cpu") {
            let cpu = it.value.as_deref().unwrap_or_default();
            if !valid_name(cpu) {
                return Err(format!("invalid target-cpu {cpu}"));
            }
            self.target_cpu = Some(cpu.into());
        }
        let mut flags = None;
        if let Some(it) = rest.next_if(|it| it.name == "target-features") {
            let list = it.value.as_deref().ok_or("target-features has no value")?;
            flags = Some(list);
            self.features = list.into();
        }
        if let Some(it) = rest.next() {
            return Err(format!("typed IR attribute `{}` has no tv rule", it.name));
        }
        self.effective_features = self.target.features(self.target_cpu.as_deref(), flags)?;
        Ok(())
    }

    /// Checks every call against the target, its declaration and the attributes that it may have.
    fn check_calls(&self, imports: &HashSet<&str>) -> Result<()> {
        for function in &self.functions {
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
                            self.check_intrinsic(name)?;
                        } else if !self.names.contains_key(name) || imports.contains(name.as_str())
                        {
                            let decl = self.declarations.get(name).ok_or_else(|| {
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
                        ("mir2llvm_wait" | "mir2llvm_holds", Ty::Int(1)) => {
                            vec![Attribute::ZeroExt]
                        }
                        (n, Ty::Pointer)
                            if n.starts_with("llvm.mem") && !arg.attributes.is_empty() =>
                        {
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
            nounwind: self.takes("nounwind"),
            is_fast,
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
    module.check_calls(&imports)?;
    Ok(module)
}

/// Converts the shared typed syntax directly into the validator's internal
/// representation. This path intentionally does not call [`parse`] or inspect
/// a formatted `.ll` string. The validator retains its own instruction and
/// target semantics after this syntax-only handoff.
pub fn from_ir(input: &mir2llvm_ir::Module) -> Result<Module> {
    let target = Target::of(&format!(
        "target datalayout = \"{}\"\ntarget triple = \"{}\"",
        input.datalayout, input.triple
    ))?;
    if !input.declarations.is_empty() {
        return Err("typed IR declarations are not supported by the direct adapter".into());
    }
    if !input.module_flags.is_empty() {
        return Err("typed IR module flags are not supported by the direct adapter".into());
    }
    let [(0, attributes)] = input.attributes.as_slice() else {
        return Err("typed IR needs exactly one attribute set, #0".into());
    };
    let mut module = Module {
        target,
        ..Module::default()
    };
    module.typed_attributes(attributes)?;
    for function in &input.functions {
        let (function, labels) = typed_function(function)?;
        let name = function.name.clone();
        if module
            .names
            .insert(name.clone(), module.functions.len())
            .is_some()
        {
            return Err(format!("two functions are called {name}"));
        }
        module.functions.push(function);
        let _ = labels;
    }
    module.check_calls(&HashSet::new())?;
    Ok(module)
}

fn typed_type(ty: &TypedType) -> Result<Ty> {
    Ok(match ty {
        TypedType::Void => Ty::Void,
        TypedType::Integer(bits) if (1..=128).contains(bits) => Ty::Int(u32::from(*bits)),
        TypedType::Integer(bits) => {
            return Err(format!("typed IR integer width {bits} is invalid"));
        }
        TypedType::Pointer => Ty::Pointer,
        TypedType::Float => Ty::Float,
        TypedType::Double => Ty::Double,
        TypedType::Vector { lanes, element } if *lanes > 0 => {
            Ty::Vector(*lanes, Box::new(typed_type(element)?))
        }
        TypedType::Vector { lanes, .. } => {
            return Err(format!("typed IR vector has {lanes} lanes"));
        }
        TypedType::Array { elements, element } if **element == TypedType::Integer(8) => {
            Ty::Bytes(*elements)
        }
        TypedType::Struct {
            packed: false,
            fields,
        } => Ty::Struct(fields.iter().map(typed_type).collect::<Result<_>>()?),
        other => return Err(format!("typed IR type {other:?} has no tv representation")),
    })
}

fn typed_value(
    value: &TypedValue,
    registers: &mut HashMap<String, usize>,
) -> Result<(Ty, Operand)> {
    let ty = typed_type(value.ty())?;
    let operand = match value {
        TypedValue::Register { name, .. } => Operand::Register(register(name, registers)),
        TypedValue::Global { name, .. } => Operand::Global(name.clone(), 0),
        TypedValue::Integer { value, .. } => {
            Operand::Number(u128::from_ne_bytes(value.to_ne_bytes()))
        }
        TypedValue::Boolean(value) => Operand::Number(u128::from(*value)),
        TypedValue::Null(_) => Operand::Number(0),
        TypedValue::Undef(_) => Operand::Undef,
        TypedValue::Poison(_) => Operand::Poison,
    };
    Ok((ty, operand))
}

fn register(name: &str, registers: &mut HashMap<String, usize>) -> usize {
    let next = registers.len();
    *registers.entry(name.into()).or_insert(next)
}

fn typed_instruction(
    instruction: &TypedInstruction,
    registers: &mut HashMap<String, usize>,
) -> Result<(Option<usize>, Instruction)> {
    let line = match instruction {
        TypedInstruction::Alloca { result, ty, align } => {
            let ty = typed_type(ty)?;
            let (bytes, bits) = match ty {
                Ty::Bytes(bytes) => (bytes, None),
                Ty::Int(bits) => (u64::from(bits.div_ceil(8)), (bits % 8 != 0).then_some(bits)),
                other => return Err(format!("typed IR alloca type {other:?} has no tv layout")),
            };
            let result = register(result, registers);
            (Some(result), Instruction::Alloca(bytes, *align, bits))
        }
        TypedInstruction::GetElementPtr {
            result,
            element_type,
            pointer,
            indices,
        } => {
            let size = match typed_type(element_type)? {
                Ty::Int(8) => 1,
                Ty::Bytes(size) => size,
                other => return Err(format!("typed IR GEP element {other:?} has no tv stride")),
            };
            let result = register(result, registers);
            let (_, pointer) = typed_value(pointer, registers)?;
            let [index] = indices.as_slice() else {
                return Err("typed IR GEP needs exactly one index".into());
            };
            let (index_ty, index) = typed_value(index, registers)?;
            (
                Some(result),
                Instruction::Step(size, pointer, (index_ty, index)),
            )
        }
        TypedInstruction::Icmp {
            result,
            predicate,
            ty,
            lhs,
            rhs,
        } => {
            let predicate = match predicate.as_str() {
                "eq" => Compare::Eq,
                "ne" => Compare::Ne,
                "ult" => Compare::Ult,
                "ule" => Compare::Ule,
                "ugt" => Compare::Ugt,
                "uge" => Compare::Uge,
                "slt" => Compare::Slt,
                "sle" => Compare::Sle,
                "sgt" => Compare::Sgt,
                "sge" => Compare::Sge,
                other => return Err(format!("typed IR icmp predicate `{other}` has no tv rule")),
            };
            let ty = typed_type(ty)?;
            let (_, lhs) = typed_value(lhs, registers)?;
            let (_, rhs) = typed_value(rhs, registers)?;
            let result = register(result, registers);
            (Some(result), Instruction::Compare(predicate, ty, lhs, rhs))
        }
        TypedInstruction::Binary {
            result,
            op,
            ty,
            lhs,
            rhs,
            nuw,
            nsw,
        } => {
            let ty = typed_type(ty)?;
            let (_, lhs) = typed_value(lhs, registers)?;
            let (_, rhs) = typed_value(rhs, registers)?;
            let result = register(result, registers);
            if ty.is_float() {
                let op = match op {
                    TypedBinaryOp::FAdd => Floating::Add,
                    TypedBinaryOp::FSub => Floating::Sub,
                    TypedBinaryOp::FMul => Floating::Mul,
                    TypedBinaryOp::FDiv => Floating::Div,
                    TypedBinaryOp::FRem => Floating::Rem,
                    other => return Err(format!("integer operation {other:?} on a float")),
                };
                (Some(result), Instruction::BinaryFloats(op, ty, lhs, rhs))
            } else {
                let op = match op {
                    TypedBinaryOp::Add => Integer::Add,
                    TypedBinaryOp::Sub => Integer::Sub,
                    TypedBinaryOp::Mul => Integer::Mul,
                    TypedBinaryOp::UDiv => Integer::UDiv,
                    TypedBinaryOp::SDiv => Integer::SDiv,
                    TypedBinaryOp::URem => Integer::URem,
                    TypedBinaryOp::SRem => Integer::SRem,
                    TypedBinaryOp::And => Integer::And,
                    TypedBinaryOp::Or => Integer::Or,
                    TypedBinaryOp::Xor => Integer::Xor,
                    TypedBinaryOp::Shl => Integer::Shl,
                    TypedBinaryOp::LShr => Integer::LShr,
                    TypedBinaryOp::AShr => Integer::AShr,
                    other => return Err(format!("float operation {other:?} on an integer")),
                };
                (
                    Some(result),
                    Instruction::Binary(
                        op,
                        Flags {
                            nuw: *nuw,
                            nsw: *nsw,
                            ..Flags::default()
                        },
                        ty,
                        lhs,
                        rhs,
                    ),
                )
            }
        }
        TypedInstruction::Load {
            result,
            ty,
            pointer,
            align,
        } => {
            let result = register(result, registers);
            let ty = typed_type(ty)?;
            let (_, pointer) = typed_value(pointer, registers)?;
            (
                Some(result),
                Instruction::Load {
                    ty,
                    from: pointer,
                    align: Some(*align),
                    order: None,
                    range: None,
                    nonnull: false,
                },
            )
        }
        TypedInstruction::Store {
            value,
            pointer,
            align,
        } => {
            let value = typed_value(value, registers)?;
            let (_, pointer) = typed_value(pointer, registers)?;
            (
                None,
                Instruction::Store {
                    value,
                    to: pointer,
                    align: Some(*align),
                    order: None,
                },
            )
        }
        TypedInstruction::Call {
            result,
            return_type,
            callee,
            arguments,
            is_fast,
        } => {
            let result = result.as_deref().map(|name| register(name, registers));
            let return_type = typed_type(return_type)?;
            let (_, callee) = typed_value(callee, registers)?;
            let arguments = arguments
                .iter()
                .map(|argument| {
                    Ok(Argument {
                        value: typed_value(argument, registers)?,
                        align: 1,
                        attributes: Vec::new(),
                    })
                })
                .collect::<Result<_>>()?;
            (
                result,
                Instruction::Call {
                    is_fast: *is_fast,
                    nounwind: false,
                    result_attributes: Vec::new(),
                    result: return_type,
                    callee,
                    arguments,
                },
            )
        }
        TypedInstruction::Return(value) => {
            let value = value
                .as_ref()
                .map(|value| typed_value(value, registers))
                .transpose()?;
            (None, Instruction::Return(value))
        }
        TypedInstruction::Branch { condition, yes, no } => {
            let (_, condition) = typed_value(condition, registers)?;
            (
                None,
                Instruction::Branch(condition, yes.clone(), no.clone()),
            )
        }
        TypedInstruction::Jump(label) => (None, Instruction::Jump(label.clone())),
        TypedInstruction::Unreachable => (None, Instruction::Unreachable),
    };
    Ok(line)
}

fn typed_function(function: &mir2llvm_ir::Function) -> Result<(Function, HashMap<String, usize>)> {
    if function.blocks.is_empty() {
        return Err(format!("function {} has no basic blocks", function.name));
    }
    let mut registers = HashMap::new();
    let parameters = function
        .parameters
        .iter()
        .map(|parameter| {
            for attribute in &parameter.attributes {
                if !matches!(attribute.as_str(), "noalias" | "zeroext" | "signext") {
                    return Err(format!(
                        "typed IR parameter attribute `{attribute}` has no tv rule"
                    ));
                }
            }
            Ok(Parameter {
                ty: typed_type(&parameter.ty)?,
                register: register(&parameter.name, &mut registers),
                noalias: parameter
                    .attributes
                    .iter()
                    .any(|attribute| attribute == "noalias"),
                extension: parameter
                    .attributes
                    .iter()
                    .find(|attribute| matches!(attribute.as_str(), "zeroext" | "signext"))
                    .cloned(),
                attributes: Vec::new(),
            })
        })
        .collect::<Result<_>>()?;
    for attribute in &function.return_attributes {
        if !matches!(attribute.as_str(), "zeroext" | "signext") {
            return Err(format!(
                "typed IR return attribute `{attribute}` has no tv rule"
            ));
        }
    }
    for attribute in &function.attributes {
        if !matches!(
            attribute.as_str(),
            "#0" | "alwaysinline" | "inlinehint" | "noinline" | "cold"
        ) {
            return Err(format!(
                "typed IR function attribute `{attribute}` has no tv rule"
            ));
        }
    }
    if !function.attributes.iter().any(|it| it == "#0") {
        return Err(format!("typed IR function {} is missing #0", function.name));
    }
    if matches!(
        function.linkage,
        mir2llvm_ir::Linkage::Private | mir2llvm_ir::Linkage::Weak | mir2llvm_ir::Linkage::LinkOnce
    ) {
        return Err(format!(
            "typed IR linkage {:?} has no tv rule",
            function.linkage
        ));
    }
    let mut labels = HashMap::new();
    for (index, block) in function.blocks.iter().enumerate() {
        if labels.insert(block.label.clone(), index).is_some() {
            return Err(format!("two blocks are called {}", block.label));
        }
    }
    let mut blocks = Vec::new();
    let mut defined = registers
        .values()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    for block in &function.blocks {
        if block.instructions.is_empty() {
            return Err(format!("block {} has no instructions", block.label));
        }
        for instruction in &block.instructions {
            let targets: Vec<&str> = match instruction {
                TypedInstruction::Branch { yes, no, .. } => {
                    vec![yes.as_str(), no.as_str()]
                }
                TypedInstruction::Jump(label) => vec![label.as_str()],
                _ => Vec::new(),
            };
            for label in targets {
                if !labels.contains_key(label) {
                    return Err(format!(
                        "branch from {} targets missing block {label}",
                        block.label
                    ));
                }
            }
        }
        if !block.instructions.last().is_some_and(|instruction| {
            matches!(
                instruction,
                TypedInstruction::Branch { .. }
                    | TypedInstruction::Jump(_)
                    | TypedInstruction::Return(_)
                    | TypedInstruction::Unreachable
            )
        }) {
            return Err(format!("block {} has no terminator", block.label));
        }
        let mut terminated = false;
        let lines = block
            .instructions
            .iter()
            .map(|instruction| {
                if terminated {
                    return Err(format!(
                        "block {} has an instruction after its terminator",
                        block.label
                    ));
                }
                let (result, does) = typed_instruction(instruction, &mut registers)?;
                if let Some(result) = result
                    && !defined.insert(result)
                {
                    return Err(format!("register {result} is set twice in {}", block.label));
                }
                terminated = matches!(
                    instruction,
                    TypedInstruction::Branch { .. }
                        | TypedInstruction::Jump(_)
                        | TypedInstruction::Return(_)
                        | TypedInstruction::Unreachable
                );
                Ok(Line {
                    result,
                    does,
                    text: "typed IR instruction".into(),
                })
            })
            .collect::<Result<_>>()?;
        blocks.push(lines);
    }
    let result = Function {
        name: function.name.clone(),
        path: None,
        export_name: None,
        is_internal: function.linkage == mir2llvm_ir::Linkage::Internal,
        is_fast: function.is_fast,
        parameters,
        result: typed_type(&function.return_type)?,
        extension: function
            .return_attributes
            .iter()
            .find(|attribute| matches!(attribute.as_str(), "zeroext" | "signext"))
            .cloned(),
        attributes: Vec::new(),
        registers: registers.len(),
        blocks,
        labels: labels.clone(),
    };
    Ok((result, labels))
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

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod typed_tests {
    use super::*;
    use mir2llvm_ir::{
        Attribute, AttributeSet, BasicBlock, BinaryOp, Function as TypedFunction,
        Instruction as TypedInstruction, Module as TypedModule, Parameter, Type, Value,
    };

    fn settled_kinds(
        program: &rattle_ir::syntax::Program,
        module: &Module,
        exports: &[&str],
    ) -> Result<Vec<(String, crate::verdict::Kind)>> {
        let exports = exports
            .iter()
            .map(|path| (*path).to_owned())
            .collect::<Vec<_>>();
        let reports = crate::module::Module::new(rattle_ir::types::Types::new(program), module)
            .check(&exports);
        let (verdicts, _) = crate::verdict::settle(&[reports], 20, None)?;
        Ok(verdicts
            .into_iter()
            .flatten()
            .map(|verdict| (verdict.path, verdict.kind))
            .collect())
    }

    fn with_facts() -> mir2llvm::NativeOptions {
        mir2llvm::NativeOptions {
            facts: mir2llvm::Facts::ALL,
            ..mir2llvm::NativeOptions::new(mir2llvm::NativeTarget::LinuxX64)
        }
    }

    fn proven(program: &rattle_ir::syntax::Program) -> mir2llvm::ProvenProgram<'_> {
        mir2llvm::UnprovedProgram::new(program).assume_proven_for_testing()
    }

    /// Parses the complete independent text translation, then replaces its
    /// internal function with the direct typed-adapter result. Both modules
    /// retain the ordinary export wrapper and are checked through `Module::check`.
    fn full_pair(
        program: &rattle_ir::syntax::Program,
        path: &str,
        options: &mir2llvm::NativeOptions,
        typed: &TypedModule,
    ) -> Result<(Module, Module)> {
        let exports = [path.to_owned()];
        let request = mir2llvm::Request {
            exports: &exports,
            ..mir2llvm::Request::default()
        };
        let text = mir2llvm::translate_text(proven(program), &request, options)?.text;
        let mut direct = parse(&text)?;
        let parsed = parse(&text)?;
        let typed = from_ir(typed)?;
        assert_eq!(typed.target, direct.target);
        assert_eq!(typed.target_cpu, direct.target_cpu);
        assert_eq!(typed.effective_features, direct.effective_features);
        assert_eq!(typed.features, direct.features);
        let function = typed
            .functions
            .into_iter()
            .next()
            .ok_or("typed module has no function")?;
        let index = *direct
            .names
            .get(&function.name)
            .ok_or_else(|| format!("text module has no internal {}", function.name))?;
        direct.functions[index] = function;
        Ok((direct, parsed))
    }

    fn assert_validated(kinds: &[(String, crate::verdict::Kind)], path: &str) {
        assert!(
            kinds
                .iter()
                .any(|(function_path, kind)| function_path == path
                    && *kind == crate::verdict::Kind::Validated),
            "{path} was not validated: {kinds:?}"
        );
    }

    fn assert_failed(kinds: &[(String, crate::verdict::Kind)], path: &str) {
        assert!(
            kinds
                .iter()
                .any(|(function_path, kind)| function_path == path
                    && *kind == crate::verdict::Kind::Failed),
            "{path} was not refuted: {kinds:?}"
        );
    }

    /// A well-typed but wrong typed module must pass the adapter, and then fail
    /// in the ordinary checker.
    fn assert_refuted(
        program: &rattle_ir::syntax::Program,
        path: &str,
        options: &mir2llvm::NativeOptions,
        wrong: &TypedModule,
    ) {
        let (direct, _) = full_pair(program, path, options, wrong).expect("adapted wrong module");
        let kinds = settled_kinds(program, &direct, &[path]).expect("negative verdicts");
        assert_failed(&kinds, path);
    }

    fn assert_function_parity(direct: &Module, text: &Module, name: &str) {
        let direct_function = direct
            .functions
            .iter()
            .find(|function| function.name == name)
            .unwrap_or_else(|| panic!("direct function {name} missing"));
        let text_function = text
            .functions
            .iter()
            .find(|function| function.name == name)
            .unwrap_or_else(|| panic!("text function {name} missing"));
        assert_eq!(direct.target, text.target);
        assert_eq!(direct_function.parameters, text_function.parameters);
        assert_eq!(direct_function.result, text_function.result);
        assert_eq!(direct_function.is_internal, text_function.is_internal);
        assert_eq!(direct_function.is_fast, text_function.is_fast);
        assert_eq!(direct_function.attributes, text_function.attributes);
        assert_eq!(direct_function.blocks.len(), text_function.blocks.len());
        for (direct_block, text_block) in direct_function.blocks.iter().zip(&text_function.blocks) {
            assert_eq!(direct_block.len(), text_block.len());
            for (direct_line, text_line) in direct_block.iter().zip(text_block) {
                assert_eq!(direct_line.does, text_line.does);
            }
        }
    }

    fn typed_add() -> TypedModule {
        let mut module = TypedModule::new(
            "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128",
            "x86_64-unknown-linux-gnu",
        );
        module.attributes.push((
            0,
            AttributeSet::new(
                [
                    "nounwind",
                    "no-builtin-malloc",
                    "no-builtin-calloc",
                    "no-builtin-realloc",
                    "no-builtin-free",
                ]
                .map(Attribute::bare),
            ),
        ));
        let mut function = TypedFunction::new("add", Type::Integer(32));
        function.attributes.push("#0".into());
        function.parameters = vec![
            Parameter {
                ty: Type::Integer(32),
                name: "a".into(),
                attributes: vec![],
            },
            Parameter {
                ty: Type::Integer(32),
                name: "b".into(),
                attributes: vec![],
            },
        ];
        let mut block = BasicBlock::new("entry");
        block.push(TypedInstruction::Binary {
            result: "sum".into(),
            op: BinaryOp::Add,
            ty: Type::Integer(32),
            lhs: Value::register("a", Type::Integer(32)),
            rhs: Value::register("b", Type::Integer(32)),
            nuw: false,
            nsw: false,
        });
        block.push(TypedInstruction::Return(Some(Value::register(
            "sum",
            Type::Integer(32),
        ))));
        function.blocks.push(block);
        module.functions.push(function);
        module
    }

    #[test]
    fn typed_adapter_matches_text_parser_for_a_vertical_slice() {
        let typed = typed_add();
        let direct = from_ir(&typed).expect("typed adapter");
        let parsed = parse(&typed.to_ll()).expect("canonical text parser");
        assert_eq!(direct.target, parsed.target);
        assert_eq!(direct.functions.len(), parsed.functions.len());
        assert_eq!(direct.functions[0].name, parsed.functions[0].name);
        assert_eq!(
            direct.functions[0].parameters,
            parsed.functions[0].parameters
        );
        assert_eq!(
            direct.functions[0].blocks[0].len(),
            parsed.functions[0].blocks[0].len()
        );
        assert_eq!(
            direct.functions[0].blocks[0][0].does,
            parsed.functions[0].blocks[0][0].does
        );
        assert_eq!(
            direct.functions[0].blocks[0][1].does,
            parsed.functions[0].blocks[0][1].does
        );
    }

    #[test]
    fn typed_adapter_refuses_an_unsupported_construct() {
        let mut typed = typed_add();
        typed.functions[0].return_type = Type::Named("opaque".into());
        let error = from_ir(&typed).expect_err("named return type was accepted");
        assert!(error.contains("typed IR type"), "{error}");
    }

    #[test]
    fn typed_adapter_keeps_the_module_contract_of_the_text_parser() {
        let refuses = |change: &dyn Fn(&mut TypedModule), wants: &str| {
            let mut typed = typed_add();
            change(&mut typed);
            let error = from_ir(&typed).expect_err(wants);
            assert!(error.contains(wants), "{error}");
            assert!(parse(&typed.to_ll()).is_err(), "text parser: {wants}");
        };
        let call = |typed: &mut TypedModule, callee: &str| {
            typed.functions[0].blocks[0].instructions.insert(
                0,
                TypedInstruction::Call {
                    result: None,
                    return_type: Type::Void,
                    callee: Value::global(callee, Type::Pointer),
                    arguments: vec![],
                    is_fast: false,
                },
            );
        };
        refuses(&|it| it.attributes.clear(), "exactly one attribute set");
        refuses(
            &|it| {
                it.attributes[0].1.attributes.remove(0);
            },
            "missing nounwind",
        );
        refuses(
            &|it| {
                it.attributes[0].1.attributes.pop();
            },
            "missing no-builtin-free",
        );
        refuses(
            &|it| {
                it.attributes[0]
                    .1
                    .push(Attribute::valued("target-features", "bmi2"));
            },
            "invalid target-features token",
        );
        refuses(&|it| it.functions[0].attributes.clear(), "missing #0");
        refuses(&|it| call(it, "unknown"), "missing declaration");
        refuses(&|it| call(it, "llvm.x86.ssse3.pshuf.b.128"), "+ssse3");
    }

    #[test]
    fn typed_adapter_matches_text_parser_for_moq_wire_return_slice() {
        let program =
            rattle_ir::parse::parse(include_str!("../tests/fixtures/moq_wire_hop_id.mir"))
                .expect("moq_wire fixture MIR");
        let options = with_facts();
        let path = "moq_coding::hop::impl-Hop::id";
        let typed = mir2llvm::typed_vertical_slice(proven(&program), path, options)
            .expect("typed moq_wire slice");
        let name = typed.functions[0].name.clone();
        let (direct, text) =
            full_pair(&program, path, &options, &typed).expect("full moq_wire pair");
        assert_function_parity(&direct, &text, &name);
        let direct_kinds = settled_kinds(&program, &direct, &[path]).expect("direct verdicts");
        let text_kinds = settled_kinds(&program, &text, &[path]).expect("text verdicts");
        assert_validated(&direct_kinds, path);
        assert_validated(&text_kinds, path);
        assert_eq!(direct_kinds, text_kinds);

        let mut wrong = typed;
        let last = wrong.functions[0].blocks[0].instructions.last_mut();
        *last.expect("typed return") = TypedInstruction::Return(Some(
            Value::integer(Type::Integer(64), 1).expect("i64 constant"),
        ));
        assert_refuted(&program, path, &options, &wrong);
    }

    #[test]
    fn typed_adapter_matches_text_parser_for_moq_wire_nonzero_field_slice() {
        let program = rattle_ir::parse::parse(include_str!("../tests/fixtures/nonzero_field.mir"))
            .expect("nonzero fixture MIR");
        let options = with_facts();
        let path = "typed_fixture::impl-Record::second";
        let typed = mir2llvm::typed_vertical_slice(proven(&program), path, options)
            .expect("typed nonzero fixture slice");
        assert!(
            typed.to_ll().contains("getelementptr"),
            "nonzero field did not produce GEP"
        );
        let name = typed.functions[0].name.clone();
        let (direct, text) =
            full_pair(&program, path, &options, &typed).expect("full nonzero pair");
        assert_function_parity(&direct, &text, &name);
        let direct_kinds = settled_kinds(&program, &direct, &[path]).expect("direct verdicts");
        let text_kinds = settled_kinds(&program, &text, &[path]).expect("text verdicts");
        assert_validated(&direct_kinds, path);
        assert_validated(&text_kinds, path);
        assert_eq!(direct_kinds, text_kinds);

        // Load the first field instead of the second.
        let mut wrong = typed;
        let indices = wrong.functions[0].blocks[0]
            .instructions
            .iter_mut()
            .find_map(|instruction| match instruction {
                TypedInstruction::GetElementPtr { indices, .. } => Some(indices),
                _ => None,
            })
            .expect("typed field address");
        *indices = vec![Value::integer(Type::Integer(64), 0).expect("i64 constant")];
        assert_refuted(&program, path, &options, &wrong);
    }

    #[test]
    fn typed_adapter_matches_text_parser_for_production_spike_width() {
        let program = rattle_ir::parse::parse(include_str!("../../rattle/spike/mir/shown.mir"))
            .expect("spike MIR");
        let options = with_facts();
        let path = "spike::impl-Rect::width";
        let typed = mir2llvm::typed_vertical_slice(proven(&program), path, options)
            .expect("typed production slice");
        let name = typed.functions[0].name.clone();
        let (direct, text) = full_pair(&program, path, &options, &typed).expect("full spike pair");
        assert_function_parity(&direct, &text, &name);
        let direct_kinds = settled_kinds(&program, &direct, &[path]).expect("direct verdicts");
        let text_kinds = settled_kinds(&program, &text, &[path]).expect("text verdicts");
        assert_validated(&direct_kinds, path);
        assert_validated(&text_kinds, path);
        assert_eq!(direct_kinds, text_kinds);

        // Load the height, which is the other `u32`, instead of the width.
        let mut wrong = typed;
        let instructions = &mut wrong.functions[0].blocks[0].instructions;
        let load = instructions
            .iter()
            .position(|instruction| matches!(instruction, TypedInstruction::Load { .. }))
            .expect("typed load");
        let TypedInstruction::Load { pointer, .. } = &mut instructions[load] else {
            unreachable!("found a load above");
        };
        let field = Value::register("height", Type::Pointer);
        let base = std::mem::replace(pointer, field);
        instructions.insert(
            load,
            TypedInstruction::GetElementPtr {
                result: "height".into(),
                element_type: Type::Integer(8),
                pointer: base,
                indices: vec![Value::integer(Type::Integer(64), 4).expect("i64 constant")],
            },
        );
        assert_refuted(&program, path, &options, &wrong);
    }
}
