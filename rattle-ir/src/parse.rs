//! Reads the text that `mirtext program` writes.
//!
//! A program's text has more functions than its exports can reach. So a construct with no translation is remembered in
//! its function, and only refuses a program that reaches it.

use crate::syntax::*;

type Result<T> = std::result::Result<T, String>;

pub fn parse(text: &str) -> Result<Program> {
    let mut parser = Parser {
        tokens: lex(text)?,
        at: 0,
        refused: None,
    };
    let mut program = Program::default();
    while parser.at < parser.tokens.len() {
        let word = parser.next()?;
        // A function with no MIR.
        if word == "missing" {
            parser.name()?;
            continue;
        }
        let name = parser.name()?;
        let is_new = match word.as_str() {
            "fn" => {
                let function = parser.function()?;
                program.functions.insert(name, function).is_none()
            }
            "type" => {
                let definition = parser.definition()?;
                program.definitions.insert(name, definition).is_none()
            }
            "impl" => {
                let implementation = parser.implementation()?;
                program.impls.insert(name, implementation).is_none()
            }
            "static" => {
                let item = parser.static_item()?;
                program.statics.insert(name, item).is_none()
            }
            "thread_local" => {
                let item = parser.thread_local()?;
                program.thread_locals.insert(name, item).is_none()
            }
            _ => return Err(parser.error(&format!("`{word}` isn't an item"))),
        };
        if !is_new {
            return Err(parser.error("this item is defined twice"));
        }
    }
    Ok(program)
}

/// The name that this text starts with.
pub fn name(text: &str) -> Result<String> {
    let mut parser = Parser {
        tokens: lex(text)?,
        at: 0,
        refused: None,
    };
    parser.name()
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
    /// The last error, if it was a construct with no translation and not malformed text.
    refused: Option<String>,
}

impl Parser {
    fn error(&self, message: &str) -> String {
        let line = self.tokens[..self.at.min(self.tokens.len())]
            .last()
            .map_or(1, |it| it.line);
        format!("line {line}: {message}")
    }

    fn refuse<T>(&mut self, construct: &str) -> Result<T> {
        let error = self.error(&format!("no translation for `{construct}`"));
        self.refused = Some(error.clone());
        Err(error)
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
        match primitive(&word) {
            Some(ty) => Ok(ty),
            None => self.refuse(&word),
        }
    }

    fn quoted(&mut self) -> Result<String> {
        let word = self.next()?;
        let text = word.strip_prefix('"').and_then(|it| it.strip_suffix('"'));
        text.map(str::to_string)
            .ok_or_else(|| self.error(&format!("`{word}` isn't in quotes")))
    }

    fn generics(&mut self, parameters: Vec<usize>) -> Result<Generics> {
        Ok(Generics {
            parameters: parameters.len(),
            terms: self.terms(parameters.len())?,
        })
    }

    fn terms(&mut self, first: usize) -> Result<Vec<Term>> {
        let mut terms = Vec::new();
        while self.takes("term") {
            if self.index("t")? != first + terms.len() {
                return Err(self.error("the terms aren't in order"));
            }
            self.expect("=")?;
            terms.push(self.term()?);
        }
        Ok(terms)
    }

    fn term(&mut self) -> Result<Term> {
        let word = self.peek().to_string();
        match word.as_str() {
            "const" => {
                self.at += 1;
                Ok(Term::Const(self.number()?))
            }
            "impl" => {
                self.at += 1;
                Ok(Term::Impl(self.name()?, self.arguments()?))
            }
            "part" => {
                self.at += 1;
                let witness = self.index("t")?;
                self.expect(".")?;
                Ok(Term::Part(witness, self.number()?))
            }
            "apply" => {
                self.at += 1;
                Ok(Term::Apply(self.index("t")?, self.arguments()?))
            }
            "maybe_uninit" => {
                self.at += 1;
                Ok(Term::MaybeUninit(self.ty()?))
            }
            "simd" => {
                self.at += 1;
                Ok(match self.array()? {
                    Term::Array(lane, count) => Term::Simd(lane, count),
                    Term::FixedArray(lane, count) => Term::FixedSimd(lane, count),
                    other => other,
                })
            }
            "[" => self.array(),
            _ => Ok(match primitive(&word) {
                Some(ty) => {
                    self.at += 1;
                    Term::Type(ty)
                }
                None => Term::Named(self.name()?, self.arguments()?),
            }),
        }
    }

    fn array(&mut self) -> Result<Term> {
        self.expect("[")?;
        let element = self.ty()?;
        self.expect(";")?;
        let term = if self.peek().starts_with('t') {
            let Ty::Term(element) = element else {
                return Err(self.error("the element isn't a term"));
            };
            Term::Array(element, self.index("t")?)
        } else {
            Term::FixedArray(element, self.number()?)
        };
        self.expect("]")?;
        Ok(term)
    }

    fn definition(&mut self) -> Result<Definition> {
        let parameters = self.arguments()?;
        self.expect("{")?;
        let generics = self.generics(parameters)?;
        let mut variants = Vec::new();
        while self.takes("variant") {
            self.expect("(")?;
            variants.push(self.list(")", Self::ty)?);
        }
        let mut repr = Repr {
            align: 1,
            ..Repr::default()
        };
        while self.takes("order") {
            self.expect("[")?;
            let order = self.list("]", Self::number::<usize>)?;
            let count = variants.get(repr.orders.len()).map_or(0, Vec::len);
            let mut sorted = order.clone();
            sorted.sort();
            // An empty one stands for the fields' own order.
            if !order.is_empty() && !sorted.into_iter().eq(0..count) {
                return Err(self.error("the order doesn't have each field once"));
            }
            repr.orders.push(order);
        }
        if self.takes("discriminants") {
            self.expect("[")?;
            repr.discriminants = self.list("]", |it| {
                let is_negative = it.takes("-");
                let word = it.next()?;
                let number = format!("{}{word}", if is_negative { "-" } else { "" });
                number
                    .parse()
                    .map_err(|_| it.error(&format!("`{number}` isn't a discriminant")))
            })?;
        }
        if self.takes("tag") {
            let word = self.next()?;
            repr.tag = Some(int(&word).ok_or_else(|| self.error("the tag isn't an integer"))?);
        }
        if self.takes("align") {
            repr.align = self.number()?;
        }
        if self.takes("valid") {
            repr.valid = Some((self.number()?, self.number()?));
        }
        repr.hides_niche = self.takes("hides_niche");
        self.expect("}")?;
        Ok(Definition {
            generics,
            variants,
            repr,
        })
    }

    fn implementation(&mut self) -> Result<Impl> {
        let parameters = self.arguments()?;
        self.expect("{")?;
        self.expect("trait")?;
        let trait_name = self.name()?;
        let mut it = Impl {
            trait_name,
            generics: self.generics(parameters)?,
            parts: Vec::new(),
            constants: Vec::new(),
            methods: Vec::new(),
        };
        while self.takes("part") {
            it.parts.push(self.index("t")?);
        }
        while self.takes("constant") {
            let kind = self.next()?;
            it.constants.push(match kind.as_str() {
                "static" => ImplConstant::Static(self.name()?),
                "parameter" => ImplConstant::Parameter(self.index("t")?),
                "forwarded" => {
                    let parameter = self.index("t")?;
                    self.expect(".")?;
                    let trait_name = self.name()?;
                    self.expect(".")?;
                    ImplConstant::Forwarded(parameter, trait_name, self.number()?)
                }
                _ => return Err(self.error(&format!("`{kind}` isn't a kind of constant"))),
            });
        }
        while self.takes("method") {
            it.methods.push((self.name()?, self.arguments()?));
        }
        self.expect("}")?;
        Ok(it)
    }

    fn static_item(&mut self) -> Result<Static> {
        self.expect(":")?;
        let ty = self.ty()?;
        self.expect("{")?;
        let terms = self.terms(0)?;
        self.takes("writable");
        self.expect("initial")?;
        let initial = self.constant()?;
        self.expect("}")?;
        Ok(Static { terms, ty, initial })
    }

    fn thread_local(&mut self) -> Result<ThreadLocal> {
        self.expect(":")?;
        let ty = self.ty()?;
        self.expect("{")?;
        let terms = self.terms(0)?;
        self.expect("}")?;
        Ok(ThreadLocal { terms, ty })
    }

    fn constant(&mut self) -> Result<Constant> {
        if self.peek().starts_with(|c: char| c.is_ascii_digit()) {
            let bits = self.number()?;
            self.expect(":")?;
            return Ok(Constant::Scalar(bits, self.ty()?));
        }
        let word = self.next()?;
        Ok(match word.as_str() {
            "construct" => {
                let ty = self.ty()?;
                self.expect(".")?;
                let variant = self.number()?;
                self.expect("(")?;
                Constant::Aggregate(ty, variant, self.list(")", Self::constant)?)
            }
            "bytes" => {
                let ty = self.ty()?;
                self.expect(".")?;
                let variant = self.number()?;
                let hex = self.quoted()?;
                let digits: Option<Vec<u8>> = hex
                    .bytes()
                    .map(|it| char::from(it).to_digit(16).map(|it| it as u8))
                    .collect();
                match digits {
                    Some(digits) if digits.len() % 2 == 0 => {
                        let bytes = digits.chunks(2).map(|it| it[0] << 4 | it[1]).collect();
                        Constant::Bytes(ty, variant, bytes)
                    }
                    _ => return Err(self.error("the bytes aren't hexadecimal")),
                }
            }
            "repeat" => {
                let ty = self.ty()?;
                let count = self.number()?;
                self.expect("(")?;
                let element = self.constant()?;
                self.expect(")")?;
                Constant::Repeat(ty, count, Box::new(element))
            }
            "function" => Constant::Function(self.name()?, self.arguments()?),
            "table" => Constant::Table(self.index("t")?),
            "static" => Constant::Static(self.name()?, self.number()?),
            _ => return Err(self.error(&format!("`{word}` isn't a constant"))),
        })
    }

    fn function(&mut self) -> Result<Function> {
        let parameters = self.arguments()?;
        self.expect("(")?;
        let mut locals = self.list(")", Self::local)?;
        self.expect("->")?;
        let result = self.ty()?;
        self.expect("{")?;
        let hint = self.hint()?;
        let generics = self.generics(parameters)?;
        let start = self.at;
        let parameters = locals.len();
        let body = self.function_body(&mut locals);
        let body = match (body, self.refused.take()) {
            (Ok(body), _) => Ok(body),
            (Err(_), Some(refusal)) => {
                self.at = start;
                self.skip_body()?;
                Err(refusal)
            }
            (Err(error), None) => return Err(error),
        };
        Ok(Function {
            hint,
            generics,
            locals: locals.into_iter().map(|local| local.1).collect(),
            parameters,
            result,
            body,
        })
    }

    fn hint(&mut self) -> Result<Hint> {
        let mut hint = Hint::default();
        if !self.takes("hint") {
            return Ok(hint);
        }
        hint.inline = if self.takes("inline") {
            Some(Inline::Hint)
        } else if self.takes("inline_always") {
            Some(Inline::Always)
        } else if self.takes("inline_never") {
            Some(Inline::Never)
        } else {
            None
        };
        hint.is_cold = self.takes("cold");
        if hint == Hint::default() {
            return Err(self.error("a hint has no rule"));
        }
        Ok(hint)
    }

    fn function_body(&mut self, locals: &mut Vec<(usize, Ty)>) -> Result<Vec<Statement>> {
        if self.takes("entry") {
            return self.refuse("a coroutine");
        }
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
        self.body()
    }

    /// Goes past the `}` that closes a body.
    fn skip_body(&mut self) -> Result<()> {
        let mut depth = 1;
        while depth > 0 {
            match self.next()?.as_str() {
                "{" => depth += 1,
                "}" => depth -= 1,
                _ => {}
            }
        }
        Ok(())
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
            if self.takes("label") {
                return self.refuse("a coroutine");
            }
            body.push(self.statement()?);
        }
        Ok(body)
    }

    fn statement(&mut self) -> Result<Statement> {
        if self.peek().starts_with('_') {
            let local = self.index("_")?;
            self.expect("=")?;
            if self.takes("call") {
                let callee = self.callee()?;
                self.expect("(")?;
                return Ok(Statement::Call(
                    local,
                    callee,
                    self.list(")", Self::operand)?,
                ));
            }
            if self.takes("bulk") {
                let word = self.next()?;
                let bulk = match word.as_str() {
                    "copy_bytes" => Bulk::Copy,
                    "copy_nonoverlapping" => Bulk::CopyNonoverlapping,
                    "fill_bytes" => Bulk::Fill,
                    "compare_bytes" => Bulk::Compare,
                    _ => return self.refuse(&word),
                };
                self.expect("(")?;
                return Ok(Statement::Bulk(local, bulk, self.list(")", Self::operand)?));
            }
            if self.takes("vector") {
                return Ok(Statement::Vector(local, self.vector()?));
            }
            if self.takes("read_constant") {
                let (witness, trait_name, index) = self.member()?;
                return Ok(Statement::ReadConstant(local, witness, trait_name, index));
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
            "with_witness" => {
                let table = self.operand()?;
                self.expect(":")?;
                let trait_name = self.name()?;
                self.expect("as")?;
                let witness = self.index("t")?;
                self.expect("{")?;
                let terms = self.terms(witness + 1)?;
                let (mut first, mut types) = (0, Vec::new());
                while self.takes("let") {
                    let (index, ty) = self.local()?;
                    if types.is_empty() {
                        first = index;
                    } else if index != first + types.len() {
                        return Err(self.error("the locals aren't in order"));
                    }
                    types.push(ty);
                }
                Statement::WithWitness(Box::new(Opened {
                    table,
                    trait_name,
                    witness,
                    terms,
                    variables: (first, types),
                    body: self.body()?,
                }))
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
            // The reason follows.
            "abort" => {
                self.next()?;
                Statement::Abort
            }
            "unreachable" => Statement::Unreachable,
            _ => return self.refuse(&word),
        })
    }

    fn vector(&mut self) -> Result<Vector> {
        let word = self.next()?;
        Ok(match word.as_str() {
            "each_lane" => Vector::EachLane(self.rvalue()?),
            "all_ones_if" => Vector::AllOnesIf(self.rvalue()?),
            "from_array" => Vector::FromArray(self.operand()?),
            "to_array" => Vector::ToArray(self.operand()?),
            "to_bitmask" => Vector::ToBitmask(self.operand()?),
            "select" => {
                let word = self.next()?;
                let mask = match word.as_str() {
                    "top_bits" => Mask::TopBits,
                    "set_bits" => Mask::SetBits,
                    _ => return self.refuse(&format!("vector select {word}")),
                };
                let chosen = self.operand()?;
                self.expect(",")?;
                let first = self.operand()?;
                self.expect(",")?;
                Vector::Select(mask, chosen, first, self.operand()?)
            }
            "fold" => {
                let word = self.operator()?;
                let Some(op) = binary(&word) else {
                    return self.refuse(&format!("vector fold {word}"));
                };
                let start = self.operand()?;
                self.expect(",")?;
                Vector::Fold(op, start, self.operand()?)
            }
            "shuffle" => {
                let first = self.operand()?;
                self.expect(",")?;
                let second = self.operand()?;
                self.expect(",")?;
                self.expect("[")?;
                Vector::Shuffle(first, second, self.list("]", Self::number)?)
            }
            "swizzle" => {
                let table = self.operand()?;
                self.expect(",")?;
                Vector::Swizzle(table, self.operand()?)
            }
            _ => {
                let construct = self.next()?;
                return self.refuse(&format!("vector {construct}"));
            }
        })
    }

    fn generic(&mut self) -> Result<Generic> {
        if !self.takes("table") {
            return Ok(Generic::Known(self.index("t")?));
        }
        self.expect("(")?;
        let pointer = self.operand()?;
        self.expect(")")?;
        // A trait's name can follow this `.` too.
        let next = self.tokens.get(self.at + 1).map(|it| it.text.parse());
        if let Some(Ok(index)) = next
            && self.takes(".")
        {
            self.at += 1;
            return Ok(Generic::TablePart(pointer, index));
        }
        Ok(Generic::Table(pointer))
    }

    fn generics_of_call(&mut self) -> Result<Vec<Generic>> {
        if self.takes("<") {
            self.list(">", Self::generic)
        } else {
            Ok(Vec::new())
        }
    }

    /// A witness, its trait, and an index there.
    fn member(&mut self) -> Result<(Generic, String, usize)> {
        let witness = self.generic()?;
        self.expect(".")?;
        let trait_name = self.name()?;
        self.expect(".")?;
        Ok((witness, trait_name, self.number()?))
    }

    fn callee(&mut self) -> Result<Callee> {
        if self.takes("method") {
            let (witness, trait_name, index) = self.member()?;
            let arguments = self.generics_of_call()?;
            return Ok(Callee::Method(witness, trait_name, index, arguments));
        }
        if self.takes("indirect") {
            return Ok(Callee::Indirect(self.operand()?));
        }
        if self.takes("indirect_c") {
            return self.refuse("indirect_c");
        }
        Ok(Callee::Function(self.name()?, self.generics_of_call()?))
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
                projections.push(Projection::Unaligned);
            } else {
                let (variant, index) = self.field()?;
                projections.push(Projection::Field(variant, index));
            }
        }
    }

    /// What follows the first `.` of `.VARIANT.INDEX`.
    fn field(&mut self) -> Result<(usize, usize)> {
        let variant = self.number()?;
        self.expect(".")?;
        Ok((variant, self.number()?))
    }

    fn intrinsic(&mut self) -> Result<Rvalue> {
        let mut words = vec![self.next()?];
        while self.takes(".") {
            words.push(self.name()?);
        }
        let types = if self.takes("<") {
            self.list(">", Self::ty)?
        } else {
            Vec::new()
        };
        self.expect("(")?;
        let operands = self.list(")", Self::operand)?;
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let intrinsic = match words[..] {
            ["overflowing_add"] => Intrinsic::OverflowingAdd,
            ["overflowing_sub"] => Intrinsic::OverflowingSub,
            ["overflowing_mul"] => Intrinsic::OverflowingMul,
            ["widening_mul"] => Intrinsic::WideningMul,
            ["funnel_shl"] => Intrinsic::FunnelShl,
            ["funnel_shr"] => Intrinsic::FunnelShr,
            ["select"] => Intrinsic::Select,
            ["repeat"] => Intrinsic::Repeat,
            ["black_box"] => Intrinsic::BlackBox,
            ["transmute"] => Intrinsic::Transmute,
            ["prefetch"] => Intrinsic::Prefetch,
            ["spin_loop"] => Intrinsic::SpinLoop,
            ["offset"] => Intrinsic::Offset,
            ["distance"] => Intrinsic::Distance,
            ["addr"] => Intrinsic::Addr,
            ["with_addr"] => Intrinsic::WithAddr,
            ["expose_provenance"] => Intrinsic::ExposeProvenance,
            ["with_exposed_provenance"] => Intrinsic::WithExposedProvenance,
            ["fence"] => Intrinsic::Fence,
            ["wait"] => Intrinsic::Wait,
            ["wake"] => Intrinsic::Wake,
            ["system_call", name] => Intrinsic::SystemCall(name.to_string()),
            [name, .., order] if order == "seq_cst" || order == "acquire_release" => {
                let order = if order == "seq_cst" {
                    Order::SeqCst
                } else {
                    Order::AcquireRelease
                };
                let op = words[1..words.len() - 1].join(".");
                match (name, binary(&op)) {
                    ("atomic_load", _) => Intrinsic::AtomicLoad(order),
                    ("atomic_store", _) => Intrinsic::AtomicStore(order),
                    ("swap", _) => Intrinsic::Swap(order),
                    ("compare_exchange", _) => Intrinsic::CompareExchange(order),
                    ("fetch", Some(op)) => Intrinsic::Fetch(op, order),
                    _ => return self.refuse(&format!("intrinsic {}", words.join("."))),
                }
            }
            _ => return self.refuse(&format!("intrinsic {}", words.join("."))),
        };
        Ok(Rvalue::Intrinsic(intrinsic, types, operands))
    }

    /// A word such as `add.wrapping`.
    fn operator(&mut self) -> Result<String> {
        let mut word = self.next()?;
        while self.takes(".") {
            word = format!("{word}.{}", self.next()?);
        }
        Ok(word)
    }

    fn rvalue(&mut self) -> Result<Rvalue> {
        if self
            .peek()
            .starts_with(|c: char| c == '_' || c.is_ascii_digit())
        {
            return Ok(Rvalue::Operand(self.operand()?));
        }
        let word = self.operator()?;
        let cast = match word.as_str() {
            "cast" => Some(Cast::Exact),
            "truncating_cast" => Some(Cast::Truncating),
            "saturating_cast" => Some(Cast::Saturating),
            "rounding_cast.strict" | "rounding_cast.any_nan" => Some(Cast::Rounding),
            "bit_cast" => Some(Cast::Bits),
            _ => None,
        };
        if let Some(cast) = cast {
            let from = self.ty()?;
            self.expect("->")?;
            let to = self.ty()?;
            return Ok(Rvalue::Cast(cast, from, to, self.operand()?));
        }
        match word.as_str() {
            "load" => return Ok(Rvalue::Load(self.place()?)),
            "address_of" => return Ok(Rvalue::AddressOf(self.place()?)),
            "variant_at" => return Ok(Rvalue::VariantAt(self.place()?)),
            "intrinsic" => return self.intrinsic(),
            "extract" => {
                let operand = self.operand()?;
                self.expect(".")?;
                let (variant, index) = self.field()?;
                return Ok(Rvalue::Extract(operand, variant, index));
            }
            "variant_of" => return Ok(Rvalue::VariantOf(self.operand()?)),
            "construct" => {
                let ty = self.ty()?;
                self.expect(".")?;
                let variant = self.number()?;
                self.expect("(")?;
                return Ok(Rvalue::Construct(
                    ty,
                    variant,
                    self.list(")", Self::operand)?,
                ));
            }
            "size_of" => return Ok(Rvalue::SizeOf(self.ty()?)),
            "align_of" => return Ok(Rvalue::AlignOf(self.ty()?)),
            "size_from" => return Ok(Rvalue::SizeFrom(self.generic()?)),
            "align_from" => return Ok(Rvalue::AlignFrom(self.generic()?)),
            "const_value" => return Ok(Rvalue::ConstValue(self.index("t")?)),
            "is_same" => {
                let left = self.generic()?;
                self.expect(",")?;
                return Ok(Rvalue::IsSame(left, self.generic()?));
            }
            "function_pointer" => return Ok(Rvalue::FunctionPointer(self.callee()?)),
            "table_pointer" => return Ok(Rvalue::TablePointer(self.index("t")?)),
            "static_pointer" => return Ok(Rvalue::StaticPointer(self.name()?)),
            "thread_local_pointer" => return Ok(Rvalue::ThreadLocalPointer(self.name()?)),
            "choose_bits" => {
                let format = match self.next()?.as_str() {
                    "f32" => Format::F32,
                    "f64" => Format::F64,
                    other => return Err(self.error(&format!("`{other}` isn't a float"))),
                };
                return Ok(Rvalue::ChooseBits(format, self.operand()?));
            }
            "mul_add.strict" | "mul_add.any_nan" => {
                let ty = self.ty()?;
                let first = self.operand()?;
                self.expect(",")?;
                let second = self.operand()?;
                self.expect(",")?;
                return Ok(Rvalue::MulAdd(ty, [first, second, self.operand()?]));
            }
            _ => {}
        }
        if let Some(op) = unary(&word) {
            let ty = self.ty()?;
            return Ok(Rvalue::Unary(op, ty, self.operand()?));
        }
        let Some(op) = binary(&word) else {
            return self.refuse(&word);
        };
        let ty = self.ty()?;
        let left = self.operand()?;
        self.expect(",")?;
        Ok(Rvalue::Binary(op, ty, left, self.operand()?))
    }
}

/// A type in one word, which can be a term.
fn primitive(word: &str) -> Option<Ty> {
    Some(match word {
        "unit" => Ty::Unit,
        "bool" => Ty::Bool,
        "usize" => Ty::Usize,
        "isize" => Ty::Isize,
        "raw_pointer" => Ty::RawPointer,
        "non_null" => Ty::NonNull,
        "f32" => Ty::Float(Format::F32),
        "f64" => Ty::Float(Format::F64),
        "maybe_nan_f32" => Ty::MaybeNan(Format::F32),
        "maybe_nan_f64" => Ty::MaybeNan(Format::F64),
        _ => match int(word) {
            Some(int) => Ty::Int(int),
            None => Ty::Term(word.strip_prefix('t')?.parse().ok()?),
        },
    })
}

fn int(word: &str) -> Option<Int> {
    Some(match word {
        "u8" => Int::U8,
        "u16" => Int::U16,
        "u32" => Int::U32,
        "u64" => Int::U64,
        "u128" => Int::U128,
        "i8" => Int::I8,
        "i16" => Int::I16,
        "i32" => Int::I32,
        "i64" => Int::I64,
        "i128" => Int::I128,
        _ => return None,
    })
}

fn mode(word: &str) -> Option<Mode> {
    Some(match word {
        "strict" => Mode::Strict,
        "wrapping" => Mode::Wrapping,
        "saturating" => Mode::Saturating,
        "any_nan" => Mode::AnyNan,
        _ => return None,
    })
}

fn unary(word: &str) -> Option<Unary> {
    let words: Vec<&str> = word.split('.').collect();
    Some(match words[..] {
        ["neg"] => Unary::Neg,
        ["not"] => Unary::Not,
        ["abs", how] => Unary::Abs(mode(how)?),
        ["leading_zeros"] => Unary::LeadingZeros,
        ["trailing_zeros"] => Unary::TrailingZeros,
        ["count_ones"] => Unary::CountOnes,
        ["swap_bytes"] => Unary::SwapBytes,
        ["reverse_bits"] => Unary::ReverseBits,
        ["is_nan"] => Unary::IsNan,
        ["canonical"] => Unary::Canonical,
        ["sqrt", "strict" | "any_nan"] => Unary::Sqrt,
        ["to_whole", "strict" | "any_nan", way] => Unary::ToWhole(match way {
            "toward_zero" => Rounding::TowardZero,
            "toward_negative" => Rounding::TowardNegative,
            "toward_positive" => Rounding::TowardPositive,
            "ties_away" => Rounding::TiesAway,
            "ties_even" => Rounding::TiesEven,
            _ => return None,
        }),
        _ => return None,
    })
}

fn binary(word: &str) -> Option<Binary> {
    let words: Vec<&str> = word.split('.').collect();
    Some(match words[..] {
        ["add", how] => Binary::Add(mode(how)?),
        ["sub", how] => Binary::Sub(mode(how)?),
        ["mul", how] => Binary::Mul(mode(how)?),
        ["div", how] => Binary::Div(mode(how)?),
        ["rem", how] => Binary::Rem(mode(how)?),
        ["min", "strict" | "any_nan"] => Binary::Min,
        ["max", "strict" | "any_nan"] => Binary::Max,
        ["minimum", "strict" | "any_nan"] => Binary::Minimum,
        ["maximum", "strict" | "any_nan"] => Binary::Maximum,
        ["copy_sign"] => Binary::CopySign,
        ["bit_and"] => Binary::BitAnd,
        ["bit_or"] => Binary::BitOr,
        ["bit_xor"] => Binary::BitXor,
        ["bit_nand"] => Binary::BitNand,
        ["shl", how] => Binary::Shl(mode(how)?),
        ["shr", how] => Binary::Shr(mode(how)?),
        ["rotate_left"] => Binary::RotateLeft,
        ["rotate_right"] => Binary::RotateRight,
        ["eq"] => Binary::Eq,
        ["ne"] => Binary::Ne,
        ["lt"] => Binary::Lt,
        ["le"] => Binary::Le,
        ["gt"] => Binary::Gt,
        ["ge"] => Binary::Ge,
        ["three_way"] => Binary::ThreeWay,
        _ => return None,
    })
}
