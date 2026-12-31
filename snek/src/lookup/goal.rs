//! Advisory comparison of the syntax of conclusions. No elaboration or type checking.

use super::antt::{self, Item};
use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

// Leave room for context beyond the largest goal line in tests/refused (514 bytes, depth 12).
// Bound both the stdin allocation and the parser stack, including on invalid UTF-8 or missing EOF.
pub(super) const BYTES: usize = 64 * 1024;
const DEPTH: usize = 64;

#[derive(Debug, PartialEq, Eq)]
enum Part<'a> {
    Word(&'a str),
    Group(char, Vec<Part<'a>>),
}
use Part::{Group, Word};

fn declaration<'s, 'a>(parts: &'s [Part<'a>]) -> Option<(&'s [Part<'a>], &'s [Part<'a>])> {
    let mut sides = parts.splitn(2, |it| *it == Word(":"));
    Some((sides.next()?, sides.next()?))
}

fn parts(text: &str) -> Result<Vec<Part<'_>>> {
    let mut rest = text;
    group(&mut rest, None, 0)
}

fn group<'a>(rest: &mut &'a str, end: Option<char>, depth: usize) -> Result<Vec<Part<'a>>> {
    ensure!(depth <= DEPTH, "nesting exceeds {DEPTH} levels");
    let mut out = Vec::new();
    loop {
        *rest = rest.trim_start();
        let Some(ch) = rest.chars().next() else {
            if let Some(close) = end {
                bail!("unclosed delimiter, expected {close}")
            }
            break;
        };
        if ")}⦄]⟧".contains(ch) {
            ensure!(Some(ch) == end, "unmatched {ch}");
            *rest = rest.split_at(ch.len_utf8()).1;
            break;
        }
        let close = match ch {
            '(' => ')',
            '{' => '}',
            '⦃' => '⦄',
            '[' => ']',
            '⟦' => '⟧',
            _ => {
                if let Some(next) = rest.strip_prefix("->").or_else(|| rest.strip_prefix('→')) {
                    *rest = next;
                    out.push(Word("→"));
                    continue;
                }
                if matches!(ch, ':' | ',') {
                    let (punctuation, next) = rest.split_at(1);
                    *rest = next;
                    out.push(Word(punctuation));
                    continue;
                }
                let at = rest.char_indices().skip(1).find(|&(i, c)| {
                    c.is_whitespace()
                        || "(){}⦃⦄[]⟦⟧→:,".contains(c)
                        || (c == '-' && rest.split_at(i).1.starts_with("->"))
                });
                let len = at.map_or(rest.len(), |it| it.0);
                let (word, next) = rest.split_at(len);
                *rest = next;
                out.push(Word(word));
                continue;
            }
        };
        *rest = rest.split_at(ch.len_utf8()).1;
        let inner = group(rest, Some(close), depth.saturating_add(1))?;
        // Rattle prints both the empty list and the empty record in goals.
        ensure!(
            matches!(ch, '[' | '{') || !inner.is_empty(),
            "empty {ch}{close}"
        );
        out.push(Group(ch, inner));
    }
    if !out.is_empty() {
        for expr in out.split(|it| *it == Word("→")) {
            ensure!(!expr.is_empty(), "missing expression beside arrow");
            let mut operand = false;
            for part in expr {
                if let Word(word) = part
                    && precedence(word).is_some()
                {
                    ensure!(operand, "missing operand before {word}");
                    operand = false;
                } else {
                    operand = !matches!(part, Word("¬"));
                }
            }
            ensure!(operand, "missing operand after operator");
        }
    }
    Ok(out)
}

/// Lower precedence first, following the infix declarations in pinned std and native.
/// Only operators outside groups compete for the head.
fn precedence(word: &str) -> Option<u8> {
    Some(match word {
        "↔" | "≃" => 0,
        "⊎" | "∨" | "∨₁" => 1,
        "×" | "∧" => 2,
        "≡" | "≢" | "~" => 4,
        "∙" | "||" => 30,
        "&&" => 35,
        "≤" | "<" | "≥" | ">" | "≤ℤ" | "<ℤ" | "≥ℤ" | ">ℤ" => 50,
        "++" | "+" | "-" | "+ℤ" | "-ℤ" => 65,
        "∷" => 67,
        "*" | "/" | "%" | "*ℤ" => 70,
        "^" => 75,
        _ => return None,
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Symbol {
    Name(String),
    Variable(usize),
    Binder,
    Local(usize, String),
    Open(char),
    Close,
}

#[derive(Debug)]
pub(super) struct Conclusion {
    head: Option<String>,
    skeleton: Vec<Symbol>,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(char::is_whitespace)
        && !name.contains([
            '(', ')', '{', '}', '⦃', '⦄', '[', ']', '⟦', '⟧', ',', ':', '=', ';',
        ])
        && !matches!(name, "→" | "¬" | "|")
        && precedence(name).is_none()
}

fn binder_names<'a>(names: &[Part<'a>], ty: &[Part<'_>]) -> Result<Vec<&'a str>> {
    ensure!(
        !names.is_empty() && !ty.is_empty() && !ty.contains(&Word(":")),
        "incomplete binder"
    );
    names
        .iter()
        .map(|part| {
            let Word(name) = part else {
                bail!("malformed binder")
            };
            ensure!(valid_name(name), "invalid binder name {name}");
            Ok(*name)
        })
        .collect()
}

#[derive(Default)]
struct Scope<'a> {
    bound: BTreeSet<&'a str>,
    variables: BTreeMap<&'a str, usize>,
    // Inner binders point to their position in the skeleton, scoped to the enclosing group.
    locals: Vec<BTreeMap<&'a str, usize>>,
}

impl<'a> Scope<'a> {
    /// Only typed binder groups introduce names. (A → B) in (A → B) → C does not.
    fn bind(&mut self, parts: &[Part<'a>]) -> Result<()> {
        for part in parts {
            let Group('(' | '{' | '⦃', inner) = part else {
                continue;
            };
            let Some((names, ty)) = declaration(inner) else {
                continue;
            };
            for name in binder_names(names, ty)? {
                self.bound.insert(name);
            }
        }
        Ok(())
    }

    fn is_variable(&self, name: &str) -> bool {
        let root = name.split('.').next().unwrap_or_default();
        self.bound.contains(name)
            || self.bound.contains(root)
            || matches!(root, "known" | "args" | "self") && name.contains('.')
    }

    fn local(&mut self, name: &'a str, out: &mut Vec<Symbol>) -> Result<()> {
        ensure!(
            valid_name(name) && !name.contains('.'),
            "invalid local binder {name}"
        );
        if name != "_" {
            self.locals
                .last_mut()
                .context("missing local scope")?
                .insert(name, out.len());
        }
        out.push(Symbol::Binder);
        Ok(())
    }

    // Names enter scope only after their type. Keep the type and tuple structure
    // so that renaming does not erase a different domain or pattern.
    fn local_group(&mut self, inner: &[Part<'a>], out: &mut Vec<Symbol>) -> Result<()> {
        if let Some((names, ty)) = declaration(inner) {
            let names = binder_names(names, ty)?;
            self.normalize(ty, out)?;
            for name in names {
                self.local(name, out)?;
            }
        } else {
            ensure!(!inner.is_empty(), "empty lambda binder");
            for item in inner.split(|it| *it == Word(",")) {
                match item {
                    [Word(name)] => self.local(name, out)?,
                    [Group('(', tuple)] => {
                        out.push(Symbol::Open('('));
                        self.local_group(tuple, out)?;
                        out.push(Symbol::Close);
                    }
                    _ => bail!("expected lambda name or tuple"),
                }
            }
        }
        Ok(())
    }

    fn normalize(&mut self, parts: &[Part<'a>], out: &mut Vec<Symbol>) -> Result<()> {
        self.locals.push(BTreeMap::new());
        let mut parts = parts.iter().peekable();
        while let Some(part) = parts.next() {
            match part {
                Group(ch, inner) => {
                    out.push(Symbol::Open(*ch));
                    if matches!(ch, '(' | '{' | '⦃')
                        && matches!(
                            parts.peek(),
                            Some(Word("×" | "→") | Group('(' | '{' | '⦃', _))
                        )
                        && declaration(inner).is_some()
                    {
                        self.local_group(inner, out)?;
                    } else {
                        self.normalize(inner, out)?;
                    }
                    out.push(Symbol::Close);
                }
                Word("λ") => {
                    out.push(Symbol::Name("λ".to_owned()));
                    let start = out.len();
                    loop {
                        match parts.next() {
                            Some(Word(".")) => break,
                            Some(Word(word)) => {
                                if let Some(name) = word.strip_suffix('.') {
                                    self.local(name, out)?;
                                    break;
                                }
                                self.local(word, out)?;
                            }
                            Some(Group(ch @ ('(' | '{' | '⦃'), inner)) => {
                                out.push(Symbol::Open(*ch));
                                self.local_group(inner, out)?;
                                out.push(Symbol::Close);
                            }
                            _ => bail!("expected λ NAME. BODY"),
                        }
                    }
                    ensure!(out.len() > start, "missing lambda binder");
                    ensure!(parts.peek().is_some(), "missing lambda body");
                }
                Word(name) => {
                    // Number by first use, so unused hypotheses and binder order don't affect matches.
                    // Keep distinct projections distinct, including old vs new values of the same field.
                    let (root, field) = name.split_once('.').unwrap_or((name, ""));
                    if let Some(slot) = self.locals.iter().rev().find_map(|frame| frame.get(root)) {
                        out.push(Symbol::Local(*slot, field.to_owned()));
                    } else if self.is_variable(name) {
                        let next = self.variables.len();
                        out.push(Symbol::Variable(
                            *self.variables.entry(name).or_insert(next),
                        ));
                    } else {
                        out.push(Symbol::Name((*name).to_owned()));
                    }
                }
            }
        }
        self.locals.pop();
        Ok(())
    }

    fn conclusion(mut self, mut parts: &[Part<'a>]) -> Result<Conclusion> {
        loop {
            let mut domains = parts.rsplit(|it| *it == Word("→"));
            parts = domains.next().unwrap_or_default();
            for domain in domains {
                ensure!(
                    !domain.contains(&Word(":")),
                    "expected a grouped binder before arrow"
                );
                self.bind(domain)?;
            }
            if let [Group('(', inner)] = parts {
                parts = inner;
            } else {
                break;
            }
        }
        let mut head = None;
        for part in parts {
            if let Word(word) = part {
                ensure!(
                    !matches!(
                        *word,
                        ":" | "=" | "," | ";" | "⊢" | "|-" | "where" | "…" | "|" | "↦" | "--"
                    ) && !word.starts_with("??")
                        && !word.contains('"'),
                    "unexpected {word} in conclusion"
                );
                if let Some(priority) = precedence(word)
                    && head.is_none_or(|(best, _)| priority < best)
                {
                    head = Some((priority, *word));
                }
            }
        }
        let head = match (head, parts.first()) {
            (Some((_, op)), _) => op,
            (_, Some(Word(word))) => word,
            _ => bail!("expected a conclusion with a named head or operator"),
        };
        let mut skeleton = Vec::new();
        self.normalize(parts, &mut skeleton)?;
        let head = (!self.is_variable(head)).then(|| head.to_owned());
        Ok(Conclusion { head, skeleton })
    }
}

impl Conclusion {
    pub(super) fn query(query: &super::Lookup, stdin: impl Read) -> Result<Option<Self>> {
        let mut buffer = String::new();
        let (text, block) = match (&query.goal, &query.conclusion) {
            (None, None) => return Ok(None),
            (Some(goal), _) if goal == "-" => {
                stdin
                    .take(BYTES.saturating_add(1) as u64)
                    .read_to_string(&mut buffer)
                    .context("reading --goal as UTF-8")?;
                (buffer.as_str(), true)
            }
            (Some(goal), _) => (goal.as_str(), true),
            (_, Some(pattern)) => (pattern.as_str(), false),
        };
        Self::parse(text, block).map(Some)
    }

    fn parse(text: &str, block: bool) -> Result<Self> {
        ensure!(text.len() <= BYTES, "lookup input exceeds {BYTES} bytes");
        ensure!(!text.trim().is_empty(), "empty lookup input");
        ensure!(
            !text.chars().any(|c| c.is_control() && !c.is_whitespace()),
            "invalid control character"
        );
        let markers = text
            .matches('⊢')
            .chain(text.matches("|-"))
            .chain(
                text.lines()
                    .filter(|line| line.trim_start().starts_with("goal ")),
            )
            .count();
        ensure!(markers <= 1, "pass one goal at a time");
        let mut scope = Scope::default();
        let claim = if block {
            ensure!(markers == 1, "expected ⊢, |- or goal NAME, line N : CLAIM");
            scope.block(text)?
        } else {
            ensure!(markers == 0, "pass a goal block with --goal");
            text
        };
        let claim = parts(claim)?;
        let parts = match claim.as_slice() {
            [Group('⟦', inner), Word("where"), aliases @ ..] => {
                for alias in aliases.split(|it| *it == Word(",")) {
                    let [Word(name), Word("="), _, ..] = alias else {
                        bail!("expected NAME = VALUE after where")
                    };
                    scope.bound.insert(name);
                }
                inner.as_slice()
            }
            [Group('⟦', inner)] => inner,
            [original @ .., Group('(', note)]
                if block
                    && matches!(
                        note.as_slice(),
                        [Word("computed" | "unfolded"), Word(":"), _, ..]
                            | [Word("computed"), Word("from"), Word(":"), _, ..]
                    ) =>
            {
                original
            }
            other => other,
        };
        scope.conclusion(parts)
    }

    fn lemma(item: &Item) -> Result<Self> {
        let mut scope = Scope::default();
        for section in &item.sections {
            scope.bind(&parts(section)?)?;
        }
        let signature = antt::without_comments(&item.text).join(" ");
        let signature = parts(&signature)?;
        let (header, ty) = declaration(&signature).context("no signature")?;
        scope.bind(header)?;
        scope.conclusion(ty)
    }

    pub(super) fn rank(&self, item: &Item) -> Option<usize> {
        let other = Self::lemma(item).ok()?;
        if self.head != other.head {
            return None;
        }
        let same_shape = |(a, b): (&Symbol, &Symbol)| {
            use Symbol::{Name, Variable};
            match (a, b) {
                (Variable(_), Variable(_)) => true,
                // A free argument in a pattern may fill a lemma variable. A fixed
                // constructor in the lemma cannot stand for a bound variable in the goal.
                (Name(s), Variable(_)) => precedence(s).is_none() && s != "¬",
                _ => a == b,
            }
        };
        Some(if self.skeleton == other.skeleton {
            0
        } else if self.skeleton.len() == other.skeleton.len()
            && self.skeleton.iter().zip(&other.skeleton).all(same_shape)
        {
            1
        } else {
            2
        })
    }
}

impl<'a> Scope<'a> {
    fn block(&mut self, text: &'a str) -> Result<&'a str> {
        let mut lines = text.lines().peekable();
        while let Some(line) = lines.next() {
            let indent = line.len().saturating_sub(line.trim_start().len());
            let line = line.trim();
            if line.is_empty() || line.starts_with("-- ") || line.contains(": goal ? in ") {
                continue;
            }
            if line.starts_with('⊢') || line.starts_with("|-") {
                let (_, rest) = text
                    .split_once('⊢')
                    .or_else(|| text.split_once("|-"))
                    .context("missing turnstile")?;
                return Ok(rest
                    .split_once("\n  the term in the hole does not fit:")
                    .map_or(rest, |it| it.0));
            }
            if let Some(goal) = line.strip_prefix("goal ") {
                let (header, claim) = goal
                    .split_once(" : ")
                    .context("expected goal NAME, line N : CLAIM")?;
                let name = if let Some((name, number)) = header.split_once(", line ") {
                    ensure!(
                        number.bytes().all(|b| b.is_ascii_digit())
                            && number.parse::<usize>().is_ok_and(|n| n > 0),
                        "invalid goal line number"
                    );
                    name
                } else {
                    header
                };
                ensure!(valid_name(name), "invalid goal name");
                ensure!(
                    lines
                        .map(str::trim)
                        .all(|it| it.is_empty() || it.starts_with("-- ") || it.starts_with("| ")),
                    "unexpected text after goal"
                );
                return Ok(claim);
            }
            let (names, ty) = line
                .split_once(':')
                .context("expected NAME : TYPE before goal")?;
            // Like goals::take_inside, keep every branch and its nested facts in
            // the preceding hypothesis. Check balance once across the entire type.
            let mut ty = ty.to_owned();
            while let Some(continuation) = lines.next_if(|next| {
                let trimmed = next.trim_start();
                let deeper = next.len().saturating_sub(trimmed.len()) > indent;
                (deeper || trimmed.starts_with(['|', '}']))
                    && !trimmed.starts_with("goal ")
                    && !trimmed.starts_with('⊢')
                    && !trimmed.starts_with("|-")
            }) {
                ty.push(' ');
                ty.push_str(continuation);
            }
            ensure!(
                !names.trim().is_empty() && !ty.trim().is_empty(),
                "incomplete hypothesis"
            );
            parts(&ty)?;
            for name in names.split_whitespace() {
                ensure!(valid_name(name), "invalid hypothesis name {name}");
                self.bound.insert(name);
            }
        }
        bail!("expected a goal marker at the start of a line")
    }
}
