//! A small, dependency-free typed representation of LLVM IR emitted by mir2llvm.
//!
//! The crate intentionally has no LLVM or mir2llvm dependency. It is the
//! syntax boundary shared by the emitter and translation validator.

use std::fmt::{self, Write};

pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Void,
    Integer(u16),
    Pointer,
    Float,
    Double,
    Vector { lanes: u32, element: Box<Type> },
    Array { elements: u64, element: Box<Type> },
    Struct { packed: bool, fields: Vec<Type> },
    Named(String),
}

impl Type {
    pub fn integer(bits: u16) -> Result<Self> {
        if (1..=128).contains(&bits) {
            Ok(Self::Integer(bits))
        } else {
            Err(format!("LLVM integer width {bits} is unsupported"))
        }
    }

    pub fn vector(lanes: u32, element: Type) -> Result<Self> {
        if lanes == 0 {
            return Err("an LLVM vector must have at least one lane".into());
        }
        Ok(Self::Vector {
            lanes,
            element: Box::new(element),
        })
    }

    pub fn array(elements: u64, element: Type) -> Self {
        Self::Array {
            elements,
            element: Box::new(element),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Void => f.write_str("void"),
            Self::Integer(bits) => write!(f, "i{bits}"),
            Self::Pointer => f.write_str("ptr"),
            Self::Float => f.write_str("float"),
            Self::Double => f.write_str("double"),
            Self::Vector { lanes, element } => write!(f, "<{lanes} x {element}>"),
            Self::Array { elements, element } => write!(f, "[{elements} x {element}]"),
            Self::Struct { packed, fields } => {
                if *packed {
                    f.write_str("<")?;
                }
                f.write_str("{")?;
                for (index, field) in fields.iter().enumerate() {
                    if index != 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{field}")?;
                }
                f.write_str("}")?;
                if *packed {
                    f.write_str(">")?;
                }
                Ok(())
            }
            Self::Named(name) => write!(f, "%{name}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Register { name: String, ty: Type },
    Global { name: String, ty: Type },
    Integer { ty: Type, value: u128 },
    Boolean(bool),
    Null(Type),
    Undef(Type),
    Poison(Type),
}

impl Value {
    pub fn register(name: impl Into<String>, ty: Type) -> Self {
        Self::Register {
            name: name.into(),
            ty,
        }
    }

    pub fn global(name: impl Into<String>, ty: Type) -> Self {
        Self::Global {
            name: name.into(),
            ty,
        }
    }

    pub fn integer(ty: Type, value: u128) -> Result<Self> {
        let Type::Integer(bits) = ty else {
            return Err("integer constants need an integer type".into());
        };
        if bits == 0 {
            return Err("integer constants need at least one bit".into());
        }
        if bits < 128 && value >> bits != 0 {
            return Err(format!("{value} does not fit in i{bits}"));
        }
        Ok(Self::Integer {
            ty: Type::Integer(bits),
            value,
        })
    }

    pub fn ty(&self) -> &Type {
        match self {
            Self::Register { ty, .. }
            | Self::Global { ty, .. }
            | Self::Integer { ty, .. }
            | Self::Null(ty)
            | Self::Undef(ty)
            | Self::Poison(ty) => ty,
            Self::Boolean(_) => &Type::Integer(1),
        }
    }

    fn print(&self, f: &mut impl Write) -> fmt::Result {
        match self {
            Self::Register { name, .. } => write!(f, "%{name}"),
            Self::Global { name, .. } => write!(f, "@{name}"),
            Self::Integer { value, .. } => write!(f, "{value}"),
            Self::Boolean(value) => f.write_str(if *value { "true" } else { "false" }),
            Self::Null(_) => f.write_str("null"),
            Self::Undef(_) => f.write_str("undef"),
            Self::Poison(_) => f.write_str("poison"),
        }
    }

    fn print_with_type(&self, f: &mut impl Write) -> fmt::Result {
        write!(f, "{} ", self.ty())?;
        self.print(f)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Linkage {
    #[default]
    External,
    Internal,
    Private,
    LinkOnce,
    Weak,
}

impl fmt::Display for Linkage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::External => Ok(()),
            Self::Internal => f.write_str("internal "),
            Self::Private => f.write_str("private "),
            Self::LinkOnce => f.write_str("linkonce "),
            Self::Weak => f.write_str("weak "),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    UDiv,
    SDiv,
    URem,
    SRem,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
    FAdd,
    FSub,
    FMul,
    FDiv,
    FRem,
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::UDiv => "udiv",
            Self::SDiv => "sdiv",
            Self::URem => "urem",
            Self::SRem => "srem",
            Self::And => "and",
            Self::Or => "or",
            Self::Xor => "xor",
            Self::Shl => "shl",
            Self::LShr => "lshr",
            Self::AShr => "ashr",
            Self::FAdd => "fadd",
            Self::FSub => "fsub",
            Self::FMul => "fmul",
            Self::FDiv => "fdiv",
            Self::FRem => "frem",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Alloca {
        result: String,
        ty: Type,
        align: u64,
    },
    GetElementPtr {
        result: String,
        element_type: Type,
        pointer: Value,
        indices: Vec<Value>,
    },
    Icmp {
        result: String,
        predicate: String,
        ty: Type,
        lhs: Value,
        rhs: Value,
    },
    Binary {
        result: String,
        op: BinaryOp,
        ty: Type,
        lhs: Value,
        rhs: Value,
        nuw: bool,
        nsw: bool,
    },
    Load {
        result: String,
        ty: Type,
        pointer: Value,
        align: u64,
    },
    Store {
        value: Value,
        pointer: Value,
        align: u64,
    },
    Call {
        result: Option<String>,
        return_type: Type,
        callee: Value,
        arguments: Vec<Value>,
        is_fast: bool,
    },
    Return(Option<Value>),
    Branch {
        condition: Value,
        yes: String,
        no: String,
    },
    Jump(String),
    Unreachable,
}

impl Instruction {
    fn print(&self, f: &mut impl Write) -> fmt::Result {
        match self {
            Self::Alloca { result, ty, align } => {
                write!(f, "%{result} = alloca {ty}, align {align}")
            }
            Self::GetElementPtr {
                result,
                element_type,
                pointer,
                indices,
            } => {
                write!(f, "%{result} = getelementptr {element_type}, ")?;
                pointer.print_with_type(f)?;
                for index in indices {
                    f.write_str(", ")?;
                    index.print_with_type(f)?;
                }
                Ok(())
            }
            Self::Icmp {
                result,
                predicate,
                ty,
                lhs,
                rhs,
            } => {
                write!(f, "%{result} = icmp {predicate} {ty} ")?;
                lhs.print(f)?;
                f.write_str(", ")?;
                rhs.print(f)
            }
            Self::Binary {
                result,
                op,
                ty,
                lhs,
                rhs,
                nuw,
                nsw,
            } => {
                write!(f, "%{result} = {op}")?;
                if *nuw {
                    f.write_str(" nuw")?;
                }
                if *nsw {
                    f.write_str(" nsw")?;
                }
                write!(f, " {ty} ")?;
                lhs.print(f)?;
                f.write_str(", ")?;
                rhs.print(f)
            }
            Self::Load {
                result,
                ty,
                pointer,
                align,
            } => {
                write!(f, "%{result} = load {ty}, ")?;
                pointer.print_with_type(f)?;
                write!(f, ", align {align}")
            }
            Self::Store {
                value,
                pointer,
                align,
            } => {
                f.write_str("store ")?;
                value.print_with_type(f)?;
                f.write_str(", ")?;
                pointer.print_with_type(f)?;
                write!(f, ", align {align}")
            }
            Self::Call {
                result,
                return_type,
                callee,
                arguments,
                is_fast,
            } => {
                if let Some(result) = result {
                    write!(f, "%{result} = ")?;
                }
                if *is_fast {
                    f.write_str("call fastcc ")?;
                } else {
                    f.write_str("call ")?;
                }
                write!(f, "{return_type} ")?;
                callee.print(f)?;
                f.write_str("(")?;
                for (index, argument) in arguments.iter().enumerate() {
                    if index != 0 {
                        f.write_str(", ")?;
                    }
                    argument.print_with_type(f)?;
                }
                f.write_str(")")
            }
            Self::Return(value) => match value {
                None => f.write_str("ret void"),
                Some(value) => {
                    f.write_str("ret ")?;
                    value.print_with_type(f)
                }
            },
            Self::Branch { condition, yes, no } => {
                write!(
                    f,
                    "br i1 {}, label %{yes}, label %{no}",
                    DisplayValue(condition)
                )
            }
            Self::Jump(label) => write!(f, "br label %{label}"),
            Self::Unreachable => f.write_str("unreachable"),
        }
    }
}

struct DisplayValue<'a>(&'a Value);

impl fmt::Display for DisplayValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.print(f)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasicBlock {
    pub label: String,
    pub instructions: Vec<Instruction>,
}

impl BasicBlock {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            instructions: Vec::new(),
        }
    }

    pub fn push(&mut self, instruction: Instruction) {
        self.instructions.push(instruction);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub ty: Type,
    pub name: String,
    pub attributes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub linkage: Linkage,
    pub is_fast: bool,
    pub name: String,
    pub return_type: Type,
    pub return_attributes: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub attributes: Vec<String>,
    pub blocks: Vec<BasicBlock>,
}

impl Function {
    pub fn new(name: impl Into<String>, return_type: Type) -> Self {
        Self {
            linkage: Linkage::default(),
            is_fast: false,
            name: name.into(),
            return_type,
            return_attributes: Vec::new(),
            parameters: Vec::new(),
            attributes: Vec::new(),
            blocks: Vec::new(),
        }
    }

    /// Prints only this function, without a module header or declarations.
    pub fn to_ll(&self) -> String {
        let mut output = String::new();
        let _ = write!(
            output,
            "define {}{}{}{} @{}(",
            self.linkage,
            if self.is_fast { "fastcc " } else { "" },
            self.return_attributes
                .iter()
                .map(|attribute| format!("{attribute} "))
                .collect::<String>(),
            self.return_type,
            self.name
        );
        for (index, parameter) in self.parameters.iter().enumerate() {
            if index != 0 {
                output.push_str(", ");
            }
            write!(output, "{}", parameter.ty).expect("String formatting cannot fail");
            for attribute in &parameter.attributes {
                output.push(' ');
                output.push_str(attribute);
            }
            let _ = write!(output, " %{}", parameter.name);
        }
        output.push(')');
        for attribute in &self.attributes {
            output.push(' ');
            output.push_str(attribute);
        }
        output.push(' ');
        output.push_str(&self.body_to_ll());
        output
    }

    /// Prints the function body, including braces, for embedding in another
    /// emitter's definition while keeping the instructions typed here.
    pub fn body_to_ll(&self) -> String {
        let mut output = String::from("{\n");
        for block in &self.blocks {
            let _ = writeln!(output, "{}:", block.label);
            for instruction in &block.instructions {
                output.push_str("  ");
                instruction
                    .print(&mut output)
                    .expect("String formatting cannot fail");
                output.push('\n');
            }
        }
        output.push_str("}\n");
        output
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub linkage: Linkage,
    pub name: String,
    pub return_type: Type,
    pub parameters: Vec<Type>,
    pub attributes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleFlag {
    pub behavior: u32,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub value: Option<String>,
    raw: bool,
}

impl Attribute {
    pub fn bare(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: None,
            raw: false,
        }
    }

    pub fn valued(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: Some(value.into()),
            raw: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributeSet {
    pub attributes: Vec<Attribute>,
}

impl AttributeSet {
    pub fn new(attributes: impl IntoIterator<Item = Attribute>) -> Self {
        Self {
            attributes: attributes.into_iter().collect(),
        }
    }

    pub fn push(&mut self, attribute: Attribute) {
        self.attributes.push(attribute);
    }

    pub fn parse_line(line: &str) -> Result<(u32, Self)> {
        let rest = line
            .strip_prefix("attributes #")
            .ok_or("an attribute line must start with attributes #")?;
        let (id, rest) = rest
            .split_once(" = {")
            .ok_or("an attribute line has no = {")?;
        let id = id
            .parse()
            .map_err(|_| format!("{id} is not an attribute id"))?;
        let body = rest
            .strip_suffix(" }")
            .ok_or("an attribute line has no closing }")?;
        let mut attributes = Vec::new();
        let mut at = 0;
        while at < body.len() {
            while body.as_bytes().get(at) == Some(&b' ') {
                at += 1;
            }
            if at == body.len() {
                break;
            }
            if body.as_bytes()[at] == b'"' {
                let (name, next) = quoted(body, at)?;
                at = next;
                let value = if body.as_bytes().get(at) == Some(&b'=') {
                    let (value, next) = quoted(body, at + 1)?;
                    at = next;
                    Some(value)
                } else {
                    None
                };
                attributes.push(Attribute {
                    name,
                    value,
                    raw: false,
                });
            } else {
                let start = at;
                let mut depth = 0_u32;
                let mut quoted = false;
                while at < body.len() {
                    match body.as_bytes()[at] {
                        b'"' if at == 0 || body.as_bytes()[at - 1] != b'\\' => {
                            quoted = !quoted;
                        }
                        b'(' if !quoted => depth += 1,
                        b')' if !quoted => depth = depth.saturating_sub(1),
                        b' ' if !quoted && depth == 0 => break,
                        _ => {}
                    }
                    at += 1;
                }
                if depth != 0 || quoted {
                    return Err(format!(
                        "an attribute `{}` has an unclosed argument list or quote",
                        &body[start..at]
                    ));
                }
                attributes.push(Attribute {
                    name: body[start..at].into(),
                    value: None,
                    raw: true,
                });
            }
        }
        Ok((id, Self { attributes }))
    }

    pub fn without_processor(&self) -> Self {
        Self::new(
            self.attributes
                .iter()
                .filter(|attribute| {
                    !matches!(
                        attribute.name.as_str(),
                        "target-cpu" | "target-features" | "tune-cpu"
                    )
                })
                .cloned(),
        )
    }

    pub fn render(&self) -> String {
        let mut output = String::from("{");
        for attribute in &self.attributes {
            output.push(' ');
            if attribute.raw {
                output.push_str(&attribute.name);
            } else if needs_quotes(&attribute.name) {
                output.push_str(&quote(&attribute.name));
            } else {
                output.push_str(&attribute.name);
            }
            if let Some(value) = &attribute.value {
                output.push('=');
                output.push_str(&quote(value));
            }
        }
        output.push_str(" }");
        output
    }

    pub fn render_line(&self, id: u32) -> String {
        format!("attributes #{id} = {}", self.render())
    }
}

fn needs_quotes(value: &str) -> bool {
    value.is_empty()
        || value
            .bytes()
            .any(|byte| !(byte.is_ascii_alphanumeric() || b"._".contains(&byte)))
}

fn quote(value: &str) -> String {
    let mut output = String::from("\"");
    for byte in value.bytes() {
        if byte.is_ascii_graphic() && !matches!(byte, b'"' | b'\\') {
            output.push(byte as char);
        } else {
            let _ = write!(output, "\\{byte:02X}");
        }
    }
    output.push('"');
    output
}

fn quoted(input: &str, start: usize) -> Result<(String, usize)> {
    if input.as_bytes().get(start) != Some(&b'"') {
        return Err(format!("a quoted attribute is missing at byte {start}"));
    }
    let mut value = Vec::new();
    let mut at = start + 1;
    while at < input.len() {
        match input.as_bytes()[at] {
            b'"' => {
                return String::from_utf8(value)
                    .map(|value| (value, at + 1))
                    .map_err(|error| error.to_string());
            }
            b'\\' => {
                let digits = input
                    .as_bytes()
                    .get(at + 1..at + 3)
                    .ok_or("an attribute escape has no two hex digits")?;
                let digits = std::str::from_utf8(digits).map_err(|error| error.to_string())?;
                value.push(u8::from_str_radix(digits, 16).map_err(|error| error.to_string())?);
                at += 3;
            }
            byte => {
                value.push(byte);
                at += 1;
            }
        }
    }
    Err("a quoted attribute has no closing quote".into())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub datalayout: String,
    pub triple: String,
    pub declarations: Vec<Declaration>,
    pub functions: Vec<Function>,
    pub module_flags: Vec<ModuleFlag>,
    pub attributes: Vec<(u32, AttributeSet)>,
}

impl Module {
    pub fn new(datalayout: impl Into<String>, triple: impl Into<String>) -> Self {
        Self {
            datalayout: datalayout.into(),
            triple: triple.into(),
            declarations: Vec::new(),
            functions: Vec::new(),
            module_flags: Vec::new(),
            attributes: Vec::new(),
        }
    }

    pub fn to_ll(&self) -> String {
        let mut output = String::new();
        let _ = writeln!(output, "target datalayout = \"{}\"", self.datalayout);
        let _ = writeln!(output, "target triple = \"{}\"", self.triple);
        for declaration in &self.declarations {
            let _ = write!(
                output,
                "declare {}{} @{}(",
                declaration.linkage, declaration.return_type, declaration.name
            );
            for (index, ty) in declaration.parameters.iter().enumerate() {
                if index != 0 {
                    output.push_str(", ");
                }
                output.push_str(&ty.to_string());
            }
            output.push(')');
            for attribute in &declaration.attributes {
                output.push(' ');
                output.push_str(attribute);
            }
            output.push('\n');
        }
        for function in &self.functions {
            let _ = write!(
                output,
                "define {}{}{}{} @{}(",
                function.linkage,
                if function.is_fast { "fastcc " } else { "" },
                function
                    .return_attributes
                    .iter()
                    .map(|attribute| format!("{attribute} "))
                    .collect::<String>(),
                function.return_type,
                function.name
            );
            for (index, parameter) in function.parameters.iter().enumerate() {
                if index != 0 {
                    output.push_str(", ");
                }
                write!(output, "{}", parameter.ty).expect("String formatting cannot fail");
                for attribute in &parameter.attributes {
                    output.push(' ');
                    output.push_str(attribute);
                }
                let _ = write!(output, " %{}", parameter.name);
            }
            output.push(')');
            for attribute in &function.attributes {
                output.push(' ');
                output.push_str(attribute);
            }
            output.push_str(" {\n");
            for block in &function.blocks {
                let _ = writeln!(output, "{}:", block.label);
                for instruction in &block.instructions {
                    output.push_str("  ");
                    instruction
                        .print(&mut output)
                        .expect("String formatting cannot fail");
                    output.push('\n');
                }
            }
            output.push_str("}\n");
        }
        for (id, attributes) in &self.attributes {
            output.push_str(&attributes.render_line(*id));
            output.push('\n');
        }
        if !self.module_flags.is_empty() {
            output.push_str("!llvm.module.flags = !{");
            for (index, _) in self.module_flags.iter().enumerate() {
                if index != 0 {
                    output.push_str(", ");
                }
                let _ = write!(output, "!{index}");
            }
            output.push_str("}\n");
            for (index, flag) in self.module_flags.iter().enumerate() {
                let _ = writeln!(
                    output,
                    "!{index} = !{{i32 {}, !{}, {}}}",
                    flag.behavior,
                    quote(&flag.name),
                    flag.value
                );
            }
        }
        output
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_ll())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_round_trip_and_strip_only_processor_keys() {
        let (_, attributes) = AttributeSet::parse_line(
            "attributes #0 = { nounwind memory(argmem: read) \"no-builtin-malloc\" \"target-cpu\"=\"generic\" \"target-features\"=\"+sse2\" }",
        ).expect("attributes parse");
        assert_eq!(
            attributes.without_processor().render_line(0),
            "attributes #0 = { nounwind memory(argmem: read) \"no-builtin-malloc\" }"
        );
    }

    #[test]
    fn malformed_attribute_escape_is_rejected() {
        assert!(AttributeSet::parse_line("attributes #0 = { \"target-cpu\"=\"generic }").is_err());
    }

    #[test]
    fn module_print_is_canonical_and_typed() {
        let mut module = Module::new("e-p:64:64", "x86_64-unknown-linux-gnu");
        let mut function = Function::new("add", Type::Integer(32));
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
        block.push(Instruction::Binary {
            result: "sum".into(),
            op: BinaryOp::Add,
            ty: Type::Integer(32),
            lhs: Value::register("a", Type::Integer(32)),
            rhs: Value::register("b", Type::Integer(32)),
            nuw: false,
            nsw: false,
        });
        block.push(Instruction::Return(Some(Value::register(
            "sum",
            Type::Integer(32),
        ))));
        function.blocks.push(block);
        module.functions.push(function);
        assert_eq!(
            module.to_ll(),
            "target datalayout = \"e-p:64:64\"\ntarget triple = \"x86_64-unknown-linux-gnu\"\ndefine i32 @add(i32 %a, i32 %b) {\nentry:\n  %sum = add i32 %a, %b\n  ret i32 %sum\n}\n"
        );
    }

    #[test]
    fn parameter_and_return_attributes_are_in_llvm_order() {
        let mut module = Module::new("e-p:64:64", "x86_64-unknown-linux-gnu");
        let mut function = Function::new("abi", Type::Integer(8));
        function.return_attributes.push("zeroext".into());
        function.parameters.push(Parameter {
            ty: Type::Pointer,
            name: "p".into(),
            attributes: vec!["noalias".into()],
        });
        let mut block = BasicBlock::new("entry");
        block.push(Instruction::Return(Some(Value::Integer {
            ty: Type::Integer(8),
            value: 1,
        })));
        function.blocks.push(block);
        module.functions.push(function);
        assert!(
            module
                .to_ll()
                .contains("define zeroext i8 @abi(ptr noalias %p)")
        );
    }
}
