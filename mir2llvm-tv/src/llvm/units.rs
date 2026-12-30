//! Resolve linkage before the ordinary reader and symbolic walk see a single module.
//! Compare copies as text, including optimization hints and even unreached bodies.
//! An import is a cross-unit reference even if the emitter folded away its last use.

use super::{
    Declaration, Initial, Module, Prototype, Result, Target, Token, declaration, lex, parse,
};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Program<'a> {
    // Contents after the linkage, by symbol, with the unit of the strong definition.
    homes: HashMap<String, (usize, &'a str)>,
    hidden: HashSet<String>,
    copies: Vec<(usize, String, &'a str)>,
    declarations: Vec<Declaration>,
    globals: Vec<(String, &'a str)>,
    shared: HashSet<String>,
    common: Vec<&'a str>,
    text: String,
}

fn names(line: &str) -> Result<impl Iterator<Item = String>> {
    Ok(lex(line)?.into_iter().filter_map(|token| match token {
        Token::Global(name) => Some(name),
        _ => None,
    }))
}

impl<'a> Program<'a> {
    fn read(&mut self, unit: usize, text: &'a str, target: Target) -> Result<()> {
        let mut common = Vec::new();
        let mut local = HashSet::new();
        let mut uses = HashSet::new();
        let mut rest = text;
        while !rest.is_empty() {
            let start = rest;
            let (line, next) = rest.split_once('\n').unwrap_or((rest, ""));
            rest = next;
            if line.is_empty() || line.starts_with("; ") {
                self.text.push_str(line);
                self.text.push('\n');
                continue;
            }
            if target.header().contains(&line)
                || target.declarations().contains(&line)
                || line.starts_with("attributes ")
                || line.starts_with('!')
            {
                common.push(line);
                if unit == 0 {
                    self.text.push_str(line);
                    self.text.push('\n');
                }
                if line.starts_with("declare ") {
                    for name in names(line)? {
                        if !local.insert(name.clone()) {
                            return Err(format!("duplicate runtime symbol {name}"));
                        }
                    }
                }
                continue;
            }
            let mut symbols = names(line)?;
            let name = symbols
                .next()
                .ok_or_else(|| format!("no symbol in {line}"))?;
            if name.starts_with("llvm.") || !local.insert(name.clone()) {
                return Err(format!("reserved or duplicate symbol {name}"));
            }
            uses.extend(symbols);
            if line.starts_with("declare ") {
                self.declarations.push(
                    declaration(line, target, Prototype::CrossUnit)
                        .map_err(|why| format!("cross-unit declaration {name}: {why}"))?,
                );
                self.shared.insert(name);
                continue;
            }
            let (prefix, definition) = if let Some(function) = start.strip_prefix("define ") {
                let (body, next) = rest
                    .split_once("\n}\n")
                    .ok_or_else(|| format!("unterminated function {name}"))?;
                for instruction in body.lines().filter(|line| line.contains('@')) {
                    uses.extend(names(instruction)?);
                }
                rest = next;
                ("define ", &function[..function.len() - rest.len() - 1])
            } else if let Some((symbol, value)) =
                line.strip_prefix('@').and_then(|s| s.split_once(" = "))
            {
                if symbol != name {
                    return Err(format!("unsupported global symbol {symbol}"));
                }
                if let Some(decl) = value.strip_prefix("external hidden ") {
                    self.globals.push((name.clone(), decl));
                    self.shared.insert(name);
                    continue;
                }
                (&line[..line.len() - value.len()], value)
            } else {
                return Err(format!("unsupported unit line: {line}"));
            };
            let (link, value) =
                if let Some(value) = definition.strip_prefix("available_externally hidden ") {
                    if prefix != "define "
                        && !(name.starts_with("table.") && value.starts_with("constant "))
                    {
                        return Err(format!("copy of mutable or non-table global {name}"));
                    }
                    self.copies.push((unit, name.clone(), value));
                    self.shared.insert(name);
                    continue;
                } else if let Some(value) = definition.strip_prefix("hidden ") {
                    self.hidden.insert(name.clone());
                    ("internal ", value)
                } else if let Some(value) = definition.strip_prefix("internal ") {
                    ("internal ", value)
                } else if unit == 0 && prefix == "define " && !definition.starts_with("fastcc ") {
                    // Module::check verifies that exactly the requested exports are public.
                    ("", definition)
                } else {
                    return Err(format!("invalid visibility of {name}"));
                };
            if self.homes.insert(name.clone(), (unit, value)).is_some() {
                return Err(format!("duplicate strong definition of {name}"));
            }
            self.text.push_str(prefix);
            self.text.push_str(link);
            self.text.push_str(value);
            self.text.push('\n');
        }
        if unit == 0 {
            for line in target.declarations() {
                if !common.contains(line) {
                    return Err(format!("missing runtime declaration: {line}"));
                }
            }
            self.common = common;
        } else if self.common != common {
            return Err("units have different target, runtime, metadata or attributes".into());
        }
        for name in uses.difference(&local) {
            if !name.starts_with("llvm.") {
                return Err(format!("missing declaration or copy of {name}"));
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<Module> {
        for name in &self.shared {
            if !self.homes.contains_key(name) {
                return Err(format!("missing strong definition of {name}"));
            }
        }
        if let Some(name) = self.hidden.symmetric_difference(&self.shared).next() {
            return Err(format!("wrong hidden linkage for {name}"));
        }
        for (unit, name, copy) in self.copies {
            let (home, strong) = self.homes[&name];
            if copy != strong {
                return Err(format!(
                    "available_externally copy of {name} differs from its definition"
                ));
            }
            if name.starts_with("table.") && home > unit {
                return Err(format!("{name} is not defined in its first unit"));
            }
        }
        let module = parse(&self.text)?;
        for decl in self.declarations {
            let name = decl.name;
            let index = module
                .names
                .get(&name)
                .ok_or_else(|| format!("no function {name}"))?;
            let f = &module.functions[*index];
            if !f.is_fast
                || f.result != decl.result
                || f.attributes != decl.result_attributes
                || f.parameters.len() != decl.parameters.len()
                || f.parameters
                    .iter()
                    .zip(&decl.parameters)
                    .any(|(a, b)| a.ty != b.ty || a.attributes != b.attributes || a.noalias)
            {
                return Err(format!("mismatched cross-unit declaration of {name}"));
            }
        }
        for (name, declaration) in self.globals {
            let global = module
                .globals
                .get(&name)
                .ok_or_else(|| format!("no global {name}"))?;
            let mut bytes = 0u64;
            for field in &global.initial {
                let n = match field {
                    Initial::Bytes(data) => data.len() as u64,
                    Initial::Zeros(n) => *n,
                    Initial::Address(..) => module.target.pointer_bytes(),
                    Initial::Number(bits, _) => u64::from(*bits).div_ceil(8),
                };
                bytes = bytes.checked_add(n).ok_or("global size overflow")?;
            }
            let tls = if global.is_thread_local {
                "thread_local "
            } else {
                ""
            };
            if global.is_constant
                || global.is_padded
                || declaration != format!("{tls}global [{bytes} x i8], align {}", global.align)
            {
                return Err(format!(
                    "mismatched cross-unit global declaration of {name}"
                ));
            }
        }
        Ok(module)
    }
}

/// What each name of the program has in front, such as `p0123456789abcdef.`, so that it is no name of another one in the same image.
fn tag(texts: &[String]) -> Result<&str> {
    let names = texts.iter().flat_map(|it| it.split('@').skip(1));
    let mut tags = names.filter_map(|it| {
        let tag = it.get(..18)?;
        let digits = tag.strip_prefix('p')?.strip_suffix('.')?;
        let is_digit = |it: char| it.is_ascii_digit() || ('a'..='f').contains(&it);
        digits.chars().all(is_digit).then_some(tag)
    });
    tags.next()
        .ok_or_else(|| "no program's name in the units".into())
}

/// The same unit without the tag, as the one module of a program is written. Everything that isn't public has to have it, and it has to
/// be the same one. Bytes between quotes stay as they are.
fn untagged(text: &str, tag: &str) -> Result<String> {
    for line in text.lines() {
        let linkages = [" internal ", " hidden ", " fastcc "];
        let is_own = (line.starts_with(['@', '%'])
            || line.starts_with("define ")
            || line.starts_with("declare "))
            && linkages.iter().any(|it| line.contains(it));
        if is_own {
            let name = names(line)?.next().ok_or("a line without its name")?;
            if !name.starts_with(tag) {
                return Err(format!("{name} isn't in the program's namespace {tag}"));
            }
        }
    }
    let (from, mut all) = (format!("@{tag}"), String::with_capacity(text.len()));
    // LLVM writes a quote within quotes as `\22`.
    for (index, part) in text.split('"').enumerate() {
        if index > 0 {
            all.push('"');
        }
        match index % 2 {
            0 => all.push_str(&part.replace(&from, "@")),
            _ => all.push_str(part),
        }
    }
    Ok(all)
}

/// Read the native units of a plain program. Only the runtime may be external.
pub fn parse_units(texts: &[String]) -> Result<Module> {
    let target = Target::of(texts.first().ok_or("no codegen units")?)?;
    if target == Target::Wasm32 {
        return Err("wasm32 has no codegen units".into());
    }
    let tag = tag(texts)?;
    let texts = texts
        .iter()
        .enumerate()
        .map(|(index, it)| untagged(it, tag).map_err(|why| format!("unit {index}: {why}")));
    let texts: Vec<String> = texts.collect::<Result<_>>()?;
    let mut program = Program::default();
    for (index, text) in texts.iter().enumerate() {
        program
            .read(index, text, target)
            .map_err(|why| format!("unit {index}: {why}"))?;
    }
    program.finish()
}
