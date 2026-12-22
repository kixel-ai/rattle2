//! Writes C. Three of its rules differ from MIR's:
//!
//! - Signed overflow is undefined, and a `uint8_t` becomes an `int` before any arithmetic. So arithmetic is on
//!   `uint64_t`, and the result is cut to its type.
//! - Objects have an effective type, and MIR has no aliasing rules. So every access is a `memcpy`.
//! - A pointer may not leave its object. So a place adds up its offset as a number, and moves the pointer once.

use crate::syntax::{
    BinaryOp, Function, Operand, Place, Program, Projection, Rvalue, Statement, Ty,
};
use crate::types::{Names, Type, pick, resolve};
use std::collections::HashSet;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

const PRELUDE: &str = "\
// Written by mir2c from Rattle's MIR. Rattle's proof covers that MIR. Only tests check this C.
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(void *) == 8, \"the MIR is laid out for 64-bit pointers\");
_Static_assert(__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__, \"the MIR is laid out for little endian\");
";

pub fn emit(program: &Program, exports: &[String]) -> Result<String> {
    let mut emitter = Emitter {
        program,
        names: Names::default(),
        defined: HashSet::new(),
        definitions: String::new(),
        instances: Vec::new(),
    };
    for name in exports {
        emitter.instance(name, Vec::new())?;
    }

    // Each body can add instances to the end.
    let (mut heads, mut bodies, mut next) = (String::new(), String::new(), 0);
    while let Some((name, arguments, c_name)) = emitter.instances.get(next).cloned() {
        let (head, body) = emitter
            .function(&name, arguments, &c_name)
            .map_err(|error| format!("{name}: {error}"))?;
        let linkage = if next < exports.len() { "" } else { "static " };
        writeln!(heads, "{linkage}{head};").unwrap();
        writeln!(bodies, "\n// {name}\n{linkage}{head} {{\n{body}}}").unwrap();
        next += 1;
    }

    let definitions = emitter.definitions;
    Ok(format!("{PRELUDE}{definitions}\n{heads}{bodies}"))
}

fn declare(ty: &Type, name: &str) -> Result<String> {
    let c = ty.c()?;
    let gap = if c.ends_with('*') { "" } else { " " };
    Ok(format!("{c}{gap}{name}"))
}

struct Emitter<'p> {
    program: &'p Program,
    names: Names,
    /// The structs that `definitions` has, which are those that some value has as its type.
    defined: HashSet<String>,
    definitions: String,
    /// Each function in use, with its arguments and its name in C.
    instances: Vec<(String, Vec<Type>, String)>,
}

impl<'p> Emitter<'p> {
    fn lookup(&self, name: &str) -> Result<&'p Function> {
        self.program
            .functions
            .get(name)
            .ok_or(format!("the function {name} isn't in the input"))
    }

    fn instance(&mut self, name: &str, arguments: Vec<Type>) -> Result<String> {
        if self.lookup(name)?.generics.parameters != arguments.len() {
            return Err(format!("{name} has another number of generic arguments"));
        }
        let c_name = self.names.claim(name, &arguments)?;
        let instance = (name.to_string(), arguments, c_name.clone());
        if !self.instances.contains(&instance) {
            self.instances.push(instance);
        }
        Ok(c_name)
    }

    fn terms(&mut self, function: &Function, arguments: Vec<Type>) -> Result<Vec<Type>> {
        self.names
            .terms(self.program, arguments, &function.generics.terms, 0)
    }

    fn define(&mut self, ty: &Type) -> Result<()> {
        let (c_name, members) = match ty {
            Type::Struct(it) => {
                let mut members = String::new();
                for (index, (field, _)) in it.fields.iter().enumerate() {
                    self.define(field)?;
                    members += &format!("    {};\n", declare(field, &format!("f{index}"))?);
                }
                (&it.c_name, members)
            }
            Type::Array(it) => {
                self.define(&it.element)?;
                let member = declare(&it.element, &format!("e[{}]", it.len))?;
                (&it.c_name, format!("    {member};\n"))
            }
            _ => return Ok(()),
        };
        if members.is_empty() {
            return Err(format!(
                "no translation for a struct with no fields, {c_name}"
            ));
        }
        if self.defined.insert(c_name.clone()) {
            self.definitions += &format!("\nstruct {c_name} {{\n{members}}};\n");
        }
        Ok(())
    }

    fn function(
        &mut self,
        name: &str,
        arguments: Vec<Type>,
        c_name: &str,
    ) -> Result<(String, String)> {
        let function = self.lookup(name)?;
        let known = self.terms(function, arguments)?;
        let locals = function
            .locals
            .iter()
            .map(|ty| resolve(*ty, &known))
            .collect::<Result<Vec<Type>>>()?;
        let result = resolve(function.result, &known)?;

        for ty in locals[..function.parameters].iter().chain([&result]) {
            self.define(ty)?;
        }
        let named = |index: usize| declare(&locals[index], &format!("_{index}"));
        let parameters: Vec<String> = (0..function.parameters).map(named).collect::<Result<_>>()?;
        let parameters = if parameters.is_empty() {
            "void".into()
        } else {
            parameters.join(", ")
        };
        let head = format!("{}({parameters})", declare(&result, c_name)?);

        let mut code = Code {
            emitter: self,
            known,
            locals,
            result,
            text: String::new(),
            depth: 1,
            scopes: Vec::new(),
            labels: 0,
        };
        code.body(&function.body)?;
        // MIR faults if a body ends without returning.
        if !matches!(function.body.last(), Some(Statement::Return(_))) {
            code.line("abort();");
        }

        // MIR lists more variables than it uses.
        let body = std::mem::take(&mut code.text);
        let words: HashSet<&str> = body.split(|c: char| !is_word(c)).collect();
        for index in function.parameters..code.locals.len() {
            let name = format!("_{index}");
            if words.contains(name.as_str()) {
                let ty = &code.locals[index];
                code.emitter.define(ty)?;
                let zero = if matches!(ty, Type::Struct(_) | Type::Array(_)) {
                    "{0}"
                } else {
                    "0"
                };
                code.line(&format!("{} = {zero};", declare(ty, &name)?));
            }
        }
        Ok((head, code.text + &body))
    }
}

struct Scope {
    label: usize,
    is_used: bool,
}

struct Code<'e, 'p> {
    emitter: &'e mut Emitter<'p>,
    known: Vec<Type>,
    locals: Vec<Type>,
    result: Type,
    text: String,
    depth: usize,
    scopes: Vec<Scope>,
    labels: usize,
}

impl Code<'_, '_> {
    fn line(&mut self, line: &str) {
        self.text += &"    ".repeat(self.depth);
        self.text += line;
        self.text.push('\n');
    }

    fn resolve(&self, ty: Ty) -> Result<Type> {
        resolve(ty, &self.known)
    }

    fn body(&mut self, body: &[Statement]) -> Result<()> {
        body.iter()
            .try_for_each(|statement| self.statement(statement))
    }

    fn nested(&mut self, body: &[Statement]) -> Result<()> {
        self.depth += 1;
        self.body(body)?;
        self.depth -= 1;
        Ok(())
    }

    /// A body that `exit` can name. The label is where that goes.
    fn scope(&mut self, body: &[Statement]) -> Result<Scope> {
        self.labels += 1;
        self.scopes.push(Scope {
            label: self.labels,
            is_used: false,
        });
        self.nested(body)?;
        Ok(self.scopes.pop().expect("each scope that starts also ends"))
    }

    fn statement(&mut self, statement: &Statement) -> Result<()> {
        match statement {
            Statement::Assign(local, rvalue) => self.assign(*local, rvalue)?,
            Statement::Store(place, operand) => {
                let (ty, pointer, offset) = self.place(place)?;
                let source = self.operand_of(operand, &ty)?;
                self.store(&ty, &pointer, &offset, 0, &source)?;
            }
            Statement::Call(local, name, arguments, operands) => {
                let arguments = pick(arguments, &self.known)?;
                let callee = self.emitter.lookup(name)?;
                let c_name = self.emitter.instance(name, arguments.clone())?;
                let known = self.emitter.terms(callee, arguments)?;
                if operands.len() != callee.parameters {
                    return Err(format!("{name} has another number of parameters"));
                }
                let mut texts = Vec::new();
                for (operand, ty) in operands.iter().zip(&callee.locals) {
                    texts.push(self.operand_of(operand, &resolve(*ty, &known)?)?);
                }
                self.check(*local, &resolve(callee.result, &known)?)?;
                self.line(&format!("_{local} = {c_name}({});", texts.join(", ")));
            }
            Statement::Storage(local, ty, body) => {
                let (size, align) = self.resolve(*ty)?.layout();
                self.check(*local, &Type::Pointer)?;
                self.line("{");
                self.depth += 1;
                self.labels += 1;
                let name = format!("storage{}", self.labels);
                self.line(&format!(
                    "_Alignas({align}) unsigned char {name}[{}];",
                    size.max(1)
                ));
                self.line(&format!("_{local} = {name};"));
                self.body(body)?;
                self.depth -= 1;
                self.line("}");
            }
            Statement::Cond(condition, on_true, on_false) => {
                let condition = self.operand_of(condition, &Type::Bool)?;
                self.line(&format!("if ({condition}) {{"));
                self.nested(on_true)?;
                if !on_false.is_empty() {
                    self.line("} else {");
                    self.nested(on_false)?;
                }
                self.line("}");
            }
            Statement::Switch(operand, arms, otherwise) => self.switch(operand, arms, otherwise)?,
            Statement::Block(body) => {
                self.line("{");
                let scope = self.scope(body)?;
                self.line("}");
                if scope.is_used {
                    self.line(&format!("end{}:;", scope.label));
                }
            }
            Statement::Loop(body) => {
                self.line("for (;;) {");
                let scope = self.scope(body)?;
                if scope.is_used {
                    self.line(&format!("    end{}:;", scope.label));
                }
                self.line("}");
            }
            Statement::Exit(depth) => {
                let index = self.scopes.len().checked_sub(depth + 1);
                let index = index.ok_or(format!("`exit {depth}` leaves the function"))?;
                self.scopes[index].is_used = true;
                self.line(&format!("goto end{};", self.scopes[index].label));
            }
            Statement::Return(operand) => {
                let result = self.result.clone();
                let operand = self.operand_of(operand, &result)?;
                self.line(&format!("return {operand};"));
            }
        }
        Ok(())
    }

    fn switch(
        &mut self,
        operand: &Operand,
        arms: &[(Vec<u64>, Vec<Statement>)],
        otherwise: &[Statement],
    ) -> Result<()> {
        let (operand, ty) = self.operand(operand)?;
        if !ty.is_integer() {
            return Err("no translation for a `switch` on something other than an integer".into());
        }
        // MIR takes the first arm with the key, and C has no two alike.
        let mut keyword = "if";
        for (keys, body) in arms {
            let tests: Vec<String> = keys
                .iter()
                .map(|key| format!("{operand} == {}", bits(*key)))
                .collect();
            let test = if tests.is_empty() {
                "0".into()
            } else {
                tests.join(" || ")
            };
            self.line(&format!("{keyword} ({test}) {{"));
            self.nested(body)?;
            keyword = "} else if";
        }
        if arms.is_empty() {
            self.line("{");
        } else {
            self.line("} else {");
        }
        self.nested(otherwise)?;
        self.line("}");
        Ok(())
    }

    /// That a local has the type of what is assigned to it.
    fn check(&self, local: usize, ty: &Type) -> Result<()> {
        let own = self
            .locals
            .get(local)
            .ok_or(format!("there is no local _{local}"))?;
        if own == ty {
            Ok(())
        } else {
            Err(format!("_{local} is {own:?}, and not {ty:?}"))
        }
    }

    fn operand(&self, operand: &Operand) -> Result<(String, Type)> {
        match operand {
            Operand::Copy(local) => {
                let ty = self
                    .locals
                    .get(*local)
                    .ok_or(format!("there is no local _{local}"))?;
                Ok((format!("_{local}"), ty.clone()))
            }
            Operand::Constant(number, ty) => {
                let ty = self.resolve(*ty)?;
                let fits = match &ty {
                    Type::Unit => *number == 0,
                    Type::Bool => *number <= 1,
                    Type::Usize => true,
                    Type::Int(width) => *width == 64 || *number >> width == 0,
                    other => return Err(format!("no translation for a constant {other:?}")),
                };
                if !fits {
                    return Err(format!("{number} doesn't fit in {ty:?}"));
                }
                Ok((bits(*number), ty))
            }
        }
    }

    fn operand_of(&self, operand: &Operand, wanted: &Type) -> Result<String> {
        let (text, ty) = self.operand(operand)?;
        if ty == *wanted {
            Ok(text)
        } else {
            Err(format!("{text} is {ty:?}, and not {wanted:?}"))
        }
    }

    fn assign(&mut self, local: usize, rvalue: &Rvalue) -> Result<()> {
        let (text, ty) = match rvalue {
            Rvalue::Operand(operand) => self.operand(operand)?,
            Rvalue::Binary(op, ty, left, right) => self.binary(*op, *ty, left, right)?,
            Rvalue::Cast(from, to, operand) => {
                let (from, to) = (self.resolve(*from)?, self.resolve(*to)?);
                if !from.is_integer() || !to.is_integer() {
                    return Err(format!("no translation for a cast from {from:?} to {to:?}"));
                }
                (
                    format!("({}){}", to.c()?, self.operand_of(operand, &from)?),
                    to,
                )
            }
            Rvalue::Construct(ty, operands) => {
                let ty = self.resolve(*ty)?;
                let Type::Struct(it) = &ty else {
                    return Err(format!("{ty:?} isn't a struct"));
                };
                if it.fields.len() != operands.len() {
                    return Err(format!("{} has another number of fields", it.c_name));
                }
                let mut texts = Vec::new();
                for (operand, (field, _)) in operands.iter().zip(&it.fields) {
                    texts.push(self.operand_of(operand, field)?);
                }
                (format!("({}){{{}}}", ty.c()?, texts.join(", ")), ty)
            }
            Rvalue::Extract(operand, index) => {
                let (text, ty) = self.operand(operand)?;
                (format!("{text}.f{index}"), field(&ty, *index)?.0)
            }
            Rvalue::Load(place) => {
                let (ty, pointer, offset) = self.place(place)?;
                self.check(local, &ty)?;
                self.load(&ty, &format!("_{local}"), &pointer, &offset, 0);
                return Ok(());
            }
            Rvalue::Repeat(ty, operand) => {
                let ty = self.resolve(*ty)?;
                let Type::Array(it) = &ty else {
                    return Err(format!("{ty:?} isn't an array"));
                };
                let operand = self.operand_of(operand, &it.element)?;
                self.check(local, &ty)?;
                let index = self.start_loop(it.len);
                self.line(&format!("_{local}.e[{index}] = {operand};"));
                self.end_loop();
                return Ok(());
            }
            // Unlike a load's, this address may be outside any object.
            Rvalue::AddressOf(place) => {
                let (_, pointer, offset) = self.place(place)?;
                (
                    format!("(unsigned char *)((uintptr_t){pointer} + {offset})"),
                    Type::Pointer,
                )
            }
        };
        self.check(local, &ty)?;
        self.line(&format!("_{local} = {text};"));
        Ok(())
    }

    fn binary(
        &self,
        op: BinaryOp,
        ty: Ty,
        left: &Operand,
        right: &Operand,
    ) -> Result<(String, Type)> {
        let ty = self.resolve(ty)?;
        if !ty.is_integer() {
            return Err(format!("no translation for `{op:?}` on {ty:?}"));
        }
        let (left, right) = (self.operand_of(left, &ty)?, self.operand_of(right, &ty)?);
        let c = ty.c()?;
        let wide = |sign: &str| {
            let text = match ty.layout().0 {
                8 => format!("{left} {sign} {right}"),
                _ => format!("({c})((uint64_t){left} {sign} (uint64_t){right})"),
            };
            (text, ty.clone())
        };
        let test = |sign: &str| (format!("{left} {sign} {right}"), Type::Bool);
        Ok(match op {
            BinaryOp::Add => wide("+"),
            BinaryOp::Sub => wide("-"),
            BinaryOp::Mul => wide("*"),
            BinaryOp::Div => wide("/"),
            BinaryOp::Rem => wide("%"),
            BinaryOp::BitAnd => wide("&"),
            BinaryOp::BitOr => wide("|"),
            BinaryOp::BitXor => wide("^"),
            BinaryOp::Eq => test("=="),
            BinaryOp::Ne => test("!="),
            BinaryOp::Lt => test("<"),
            BinaryOp::Le => test("<="),
            BinaryOp::Gt => test(">"),
            BinaryOp::Ge => test(">="),
        })
    }

    /// The place's type, its pointer, and its offset from that as a wrapping `uint64_t`.
    fn place(&self, place: &Place) -> Result<(Type, String, String)> {
        let pointer = self.operand_of(&place.pointer, &Type::Pointer)?;
        let mut ty = self.resolve(place.ty)?;
        let (mut fixed, mut terms) = (0u64, Vec::new());
        for projection in &place.projections {
            match projection {
                Projection::Field(index) => {
                    let (field, offset) = field(&ty, *index)?;
                    ty = field;
                    fixed += offset;
                }
                Projection::Further(count) | Projection::Element(count) => {
                    if let Projection::Element(_) = projection {
                        let Type::Array(it) = &ty else {
                            return Err(format!("{ty:?} isn't an array"));
                        };
                        ty = it.element.clone();
                    }
                    let count = self.operand_of(count, &Type::Usize)?;
                    terms.push(match ty.layout().0 {
                        1 => count,
                        size => format!("{count} * {}", bits(size)),
                    });
                }
            }
        }
        if fixed != 0 || terms.is_empty() {
            terms.push(bits(fixed));
        }
        Ok((ty, pointer, terms.join(" + ")))
    }

    /// Counts through an array, and returns the index's name.
    fn start_loop(&mut self, len: u64) -> String {
        self.labels += 1;
        let index = format!("i{}", self.labels);
        let head = format!("uint64_t {index} = 0; {index} < {}; {index}++", bits(len));
        self.line(&format!("for ({head}) {{"));
        self.depth += 1;
        index
    }

    fn end_loop(&mut self) {
        self.depth -= 1;
        self.line("}");
    }

    /// Each scalar in the type, so that padding is never read.
    fn load(&mut self, ty: &Type, target: &str, pointer: &str, offset: &str, fixed: u64) {
        match ty {
            Type::Unit => self.line(&format!("{target} = 0;")),
            Type::Struct(it) => {
                for (index, (field, at)) in it.fields.iter().enumerate() {
                    self.load(
                        field,
                        &format!("{target}.f{index}"),
                        pointer,
                        offset,
                        fixed + at,
                    );
                }
            }
            Type::Array(it) => {
                let index = self.start_loop(it.len);
                let offset = format!("{offset} + {index} * {}", bits(it.element.layout().0));
                let target = format!("{target}.e[{index}]");
                self.load(&it.element, &target, pointer, &offset, fixed);
                self.end_loop();
            }
            _ => self.line(&format!(
                "memcpy(&{target}, {}, {});",
                at(pointer, offset, fixed),
                ty.layout().0
            )),
        }
    }

    fn store(
        &mut self,
        ty: &Type,
        pointer: &str,
        offset: &str,
        fixed: u64,
        source: &str,
    ) -> Result<()> {
        match ty {
            Type::Unit => {}
            Type::Struct(it) => {
                for (index, (field, at)) in it.fields.iter().enumerate() {
                    self.store(
                        field,
                        pointer,
                        offset,
                        fixed + at,
                        &format!("{source}.f{index}"),
                    )?;
                }
            }
            Type::Array(it) => {
                let index = self.start_loop(it.len);
                let offset = format!("{offset} + {index} * {}", bits(it.element.layout().0));
                let source = format!("{source}.e[{index}]");
                self.store(&it.element, pointer, &offset, fixed, &source)?;
                self.end_loop();
            }
            // A literal has no address.
            _ => {
                let (address, c, size) = (at(pointer, offset, fixed), ty.c()?, ty.layout().0);
                self.line(&format!("memcpy({address}, &({c}){{{source}}}, {size});"));
            }
        }
        Ok(())
    }
}

/// Signed, since a count that wraps moves backwards.
fn at(pointer: &str, offset: &str, fixed: u64) -> String {
    if fixed == 0 && offset == bits(0) {
        return pointer.into();
    }
    let offset = if fixed == 0 {
        offset.into()
    } else {
        format!("{offset} + {}", bits(fixed))
    };
    format!("{pointer} + (int64_t)({offset})")
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn bits(number: u64) -> String {
    format!("UINT64_C({number})")
}

fn field(ty: &Type, index: usize) -> Result<(Type, u64)> {
    let Type::Struct(it) = ty else {
        return Err(format!("{ty:?} isn't a struct"));
    };
    it.fields
        .get(index)
        .cloned()
        .ok_or(format!("{} has no field {index}", it.c_name))
}
