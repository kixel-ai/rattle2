//! Reads the text that `mirtext print` writes, and refuses the constructs that have no translation.

use crate::syntax::*;

type Result<T> = std::result::Result<T, String>;

pub fn parse(text: &str) -> Result<Program> {
    let mut parser = Parser {
        tokens: lex(text)?,
        at: 0,
    };
    let mut program = Program::default();
    while parser.at < parser.tokens.len() {
        let is_new = if parser.takes("fn") {
            let (name, function) = parser.function()?;
            program.functions.insert(name, function).is_none()
        } else {
            parser.expect("type")?;
            let (name, definition) = parser.definition()?;
            program.structs.insert(name, definition).is_none()
        };
        if !is_new {
            return Err(parser.error("this item is defined twice"));
        }
    }
    Ok(program)
}

struct Token {
    text: String,
    line: usize,
}

/// Words, quoted names, and single characters.
fn lex(text: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        let mut rest = line.trim_start();
        while let Some(first) = rest.chars().next() {
            let len = if first == '"' {
                rest[1..]
                    .find('"')
                    .ok_or(format!("line {line_number}: a name has no end"))?
                    + 2
            } else if rest.starts_with("->") || rest.starts_with("=>") {
                2
            } else if is_word(first) {
                word_len(rest)
            } else {
                first.len_utf8()
            };
            tokens.push(Token {
                text: rest[..len].to_string(),
                line: line_number,
            });
            rest = rest[len..].trim_start();
        }
    }
    Ok(tokens)
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '#'
}

/// A path's `::` is part of it, unlike the `:` before a type.
fn word_len(text: &str) -> usize {
    let mut len = 0;
    loop {
        len += text[len..]
            .find(|c| !is_word(c))
            .unwrap_or(text.len() - len);
        if !text[len..].starts_with("::") {
            return len;
        }
        len += 2;
    }
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn error(&self, message: &str) -> String {
        let line = self.tokens[..self.at.min(self.tokens.len())]
            .last()
            .map_or(1, |it| it.line);
        format!("line {line}: {message}")
    }

    fn refuse<T>(&self, construct: &str) -> Result<T> {
        Err(self.error(&format!("no translation for `{construct}`")))
    }

    fn peek(&self) -> &str {
        self.tokens.get(self.at).map_or("", |it| &it.text)
    }

    fn next(&mut self) -> Result<String> {
        let token = self.tokens.get(self.at).ok_or("the text ends early")?;
        self.at += 1;
        Ok(token.text.clone())
    }

    fn takes(&mut self, text: &str) -> bool {
        let is_next = self.peek() == text;
        self.at += is_next as usize;
        is_next
    }

    fn expect(&mut self, text: &str) -> Result<()> {
        let found = self.next()?;
        if found == text {
            Ok(())
        } else {
            Err(self.error(&format!("expected `{text}`, not `{found}`")))
        }
    }

    fn list<T>(
        &mut self,
        end: &str,
        mut item: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let mut items = Vec::new();
        while !self.takes(end) {
            if !items.is_empty() {
                self.expect(",")?;
            }
            items.push(item(self)?);
        }
        Ok(items)
    }

    fn number<T: std::str::FromStr>(&mut self) -> Result<T> {
        let word = self.next()?;
        word.parse()
            .map_err(|_| self.error(&format!("`{word}` isn't a number that fits")))
    }

    /// The number in a name such as `_1` or `t1`.
    fn index(&mut self, prefix: &str) -> Result<usize> {
        let word = self.next()?;
        let number = word.strip_prefix(prefix).and_then(|it| it.parse().ok());
        number.ok_or_else(|| self.error(&format!("expected `{prefix}` and a number, not `{word}`")))
    }

    fn name(&mut self) -> Result<String> {
        Ok(self.next()?.trim_matches('"').to_string())
    }

    fn arguments(&mut self) -> Result<Vec<usize>> {
        if self.takes("<") {
            self.list(">", |it| it.index("t"))
        } else {
            Ok(Vec::new())
        }
    }

    fn ty(&mut self) -> Result<Ty> {
        let word = self.next()?;
        Ok(match word.as_str() {
            "unit" => Ty::Unit,
            "bool" => Ty::Bool,
            "usize" => Ty::Usize,
            "non_null" | "raw_pointer" => Ty::Pointer,
            "u8" => Ty::Int(8),
            "u16" => Ty::Int(16),
            "u32" => Ty::Int(32),
            "u64" => Ty::Int(64),
            _ => match word.strip_prefix('t').and_then(|it| it.parse().ok()) {
                Some(index) => Ty::Term(index),
                None => return self.refuse(&word),
            },
        })
    }

    fn generics(&mut self, parameters: Vec<usize>) -> Result<Generics> {
        let mut terms = Vec::new();
        while self.takes("term") {
            if self.index("t")? != parameters.len() + terms.len() {
                return Err(self.error("the terms aren't in order"));
            }
            self.expect("=")?;
            terms.push(self.term()?);
        }
        Ok(Generics {
            parameters: parameters.len(),
            terms,
        })
    }

    fn term(&mut self) -> Result<Term> {
        let word = self.peek().to_string();
        if matches!(word.as_str(), "impl" | "part" | "other") {
            self.at += 1;
            return self.refuse(&word);
        }
        if self.takes("const") {
            return Ok(Term::Const(self.number()?));
        }
        if self.takes("[") {
            let element = self.ty()?;
            self.expect(";")?;
            let length = if self.peek().starts_with('t') {
                Length::Term(self.index("t")?)
            } else {
                Length::Known(self.number()?)
            };
            self.expect("]")?;
            return Ok(Term::Array(element, length));
        }
        if word.contains("::") || word.starts_with('"') {
            return Ok(Term::Named(self.name()?, self.arguments()?));
        }
        Ok(Term::Type(self.ty()?))
    }

    fn definition(&mut self) -> Result<(String, Struct)> {
        let name = self.name()?;
        let parameters = self.arguments()?;
        self.expect("{")?;
        let generics = self.generics(parameters)?;
        self.expect("variant")?;
        self.expect("(")?;
        let fields = self.list(")", Self::ty)?;
        let mut order: Vec<usize> = (0..fields.len()).collect();
        if self.takes("order") {
            self.expect("[")?;
            let given = self.list("]", Self::number)?;
            let mut sorted = given.clone();
            sorted.sort();
            // An empty one stands for the fields' own order.
            if !given.is_empty() && sorted != order {
                return Err(self.error("the order doesn't have each field once"));
            }
            if !given.is_empty() {
                order = given;
            }
        }
        if !self.takes("}") {
            let word = self.next()?;
            return self.refuse(if word == "variant" { "an enum" } else { &word });
        }
        let definition = Struct {
            generics,
            fields,
            order,
        };
        Ok((name, definition))
    }

    fn function(&mut self) -> Result<(String, Function)> {
        let name = self.name()?;
        let parameters = self.arguments()?;
        self.expect("(")?;
        let mut locals = self.list(")", Self::local)?;
        self.expect("->")?;
        let result = self.ty()?;
        self.expect("{")?;
        let generics = self.generics(parameters)?;
        let parameters = locals.len();
        while self.takes("let") {
            locals.push(self.local()?);
        }
        if locals
            .iter()
            .enumerate()
            .any(|(index, local)| local.0 != index)
        {
            return Err(self.error("the locals aren't in order"));
        }
        let locals = locals.into_iter().map(|local| local.1).collect();
        let body = self.body()?;
        Ok((
            name,
            Function {
                generics,
                locals,
                parameters,
                result,
                body,
            },
        ))
    }

    fn local(&mut self) -> Result<(usize, Ty)> {
        let index = self.index("_")?;
        self.expect(":")?;
        Ok((index, self.ty()?))
    }

    /// What follows a `{`, with its `}`.
    fn body(&mut self) -> Result<Vec<Statement>> {
        let mut body = Vec::new();
        while !self.takes("}") {
            body.push(self.statement()?);
        }
        Ok(body)
    }

    fn statement(&mut self) -> Result<Statement> {
        if self.peek().starts_with('_') {
            let local = self.index("_")?;
            self.expect("=")?;
            if self.takes("call") {
                return self.call(local);
            }
            return Ok(Statement::Assign(local, self.rvalue()?));
        }
        let word = self.next()?;
        Ok(match word.as_str() {
            "store" => {
                let place = self.place()?;
                self.expect("=")?;
                Statement::Store(place, self.operand()?)
            }
            "with_storage" => {
                let (local, ty) = self.local()?;
                self.expect("{")?;
                Statement::Storage(local, ty, self.body()?)
            }
            "cond" => {
                let condition = self.operand()?;
                self.expect("{")?;
                let on_true = self.body()?;
                let on_false = if self.takes("else") {
                    self.expect("{")?;
                    self.body()?
                } else {
                    Vec::new()
                };
                Statement::Cond(condition, on_true, on_false)
            }
            "switch" => self.switch()?,
            "block" => {
                self.expect("{")?;
                Statement::Block(self.body()?)
            }
            "loop" => {
                self.expect("{")?;
                Statement::Loop(self.body()?)
            }
            "exit" => Statement::Exit(self.number()?),
            "return" => Statement::Return(self.operand()?),
            "other" => {
                let construct = self.next()?;
                return self.refuse(&construct);
            }
            _ => return self.refuse(&word),
        })
    }

    fn call(&mut self, local: usize) -> Result<Statement> {
        let name = self.name()?;
        if matches!(name.as_str(), "method" | "indirect" | "indirect_c") {
            return self.refuse(&format!("call {name}"));
        }
        let arguments = self.arguments()?;
        self.expect("(")?;
        Ok(Statement::Call(
            local,
            name,
            arguments,
            self.list(")", Self::operand)?,
        ))
    }

    fn switch(&mut self) -> Result<Statement> {
        let operand = self.operand()?;
        self.expect("{")?;
        let mut arms = Vec::new();
        while !self.takes("otherwise") {
            let keys = self.list("=>", Self::number)?;
            self.expect("{")?;
            arms.push((keys, self.body()?));
        }
        self.expect("=>")?;
        self.expect("{")?;
        let otherwise = self.body()?;
        self.expect("}")?;
        Ok(Statement::Switch(operand, arms, otherwise))
    }

    fn operand(&mut self) -> Result<Operand> {
        if self.peek().starts_with('_') {
            return Ok(Operand::Copy(self.index("_")?));
        }
        let bits = self.number()?;
        self.expect(":")?;
        Ok(Operand::Constant(bits, self.ty()?))
    }

    fn place(&mut self) -> Result<Place> {
        self.expect("*")?;
        self.expect("(")?;
        let pointer = self.operand()?;
        self.expect(":")?;
        let ty = self.ty()?;
        self.expect(")")?;
        let mut projections = Vec::new();
        loop {
            if self.takes("[") {
                projections.push(Projection::Element(self.operand()?));
                self.expect("]")?;
                continue;
            }
            if !self.takes(".") {
                return Ok(Place {
                    pointer,
                    ty,
                    projections,
                });
            }
            if self.takes("further") {
                self.expect("(")?;
                projections.push(Projection::Further(self.operand()?));
                self.expect(")")?;
            } else if self.takes("unaligned") {
                return self.refuse("unaligned");
            } else {
                projections.push(Projection::Field(self.field()?));
            }
        }
    }

    /// What follows the first `.` of `.VARIANT.INDEX`.
    fn field(&mut self) -> Result<usize> {
        self.variant()?;
        self.expect(".")?;
        self.number()
    }

    fn variant(&mut self) -> Result<()> {
        if self.number::<u32>()? == 0 {
            Ok(())
        } else {
            self.refuse("an enum")
        }
    }

    fn rvalue(&mut self) -> Result<Rvalue> {
        if self
            .peek()
            .starts_with(|c: char| c == '_' || c.is_ascii_digit())
        {
            return Ok(Rvalue::Operand(self.operand()?));
        }
        let mut word = self.next()?;
        while self.takes(".") {
            word = format!("{word}.{}", self.next()?);
        }
        let op = match word.as_str() {
            "load" => return Ok(Rvalue::Load(self.place()?)),
            "address_of" => return Ok(Rvalue::AddressOf(self.place()?)),
            // `intrinsic repeat.term.4(_6)` has the type t4.
            "intrinsic" => {
                let name = self.next()?;
                if name != "repeat" {
                    return self.refuse(&format!("intrinsic {name}"));
                }
                for word in [".", "term", "."] {
                    self.expect(word)?;
                }
                let ty = Ty::Term(self.number()?);
                self.expect("(")?;
                let operand = self.operand()?;
                self.expect(")")?;
                return Ok(Rvalue::Repeat(ty, operand));
            }
            "extract" => {
                let operand = self.operand()?;
                self.expect(".")?;
                return Ok(Rvalue::Extract(operand, self.field()?));
            }
            "construct" => {
                let ty = self.ty()?;
                self.expect(".")?;
                self.variant()?;
                self.expect("(")?;
                return Ok(Rvalue::Construct(ty, self.list(")", Self::operand)?));
            }
            "cast" => {
                let from = self.ty()?;
                self.expect("->")?;
                let to = self.ty()?;
                return Ok(Rvalue::Cast(from, to, self.operand()?));
            }
            // Dividing by zero is undefined in both, and Rattle's proof rules it out.
            "div.strict" => BinaryOp::Div,
            "rem.strict" => BinaryOp::Rem,
            "add.strict" | "add.wrapping" => BinaryOp::Add,
            "sub.strict" | "sub.wrapping" => BinaryOp::Sub,
            "mul.strict" | "mul.wrapping" => BinaryOp::Mul,
            "bit_and" => BinaryOp::BitAnd,
            "bit_or" => BinaryOp::BitOr,
            "bit_xor" => BinaryOp::BitXor,
            "eq" => BinaryOp::Eq,
            "ne" => BinaryOp::Ne,
            "lt" => BinaryOp::Lt,
            "le" => BinaryOp::Le,
            "gt" => BinaryOp::Gt,
            "ge" => BinaryOp::Ge,
            _ => return self.refuse(&word),
        };
        let ty = self.ty()?;
        let left = self.operand()?;
        self.expect(",")?;
        Ok(Rvalue::Binary(op, ty, left, self.operand()?))
    }
}
