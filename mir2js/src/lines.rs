//! The lines of a function, and what becomes of them before they are printed: a variable that nothing reads goes, and so
//! does one that only names a constant, or what the next line uses once.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

pub enum Line {
    Text(String),
    /// Sets a variable to what a text computes, which does nothing else.
    Set(String, String),
    /// Calls something, and sets variables to what it gives.
    Call(Vec<String>, String),
    /// Sets a variable to a new array, and then each of its elements to what the last text computes for the index `i`.
    Lanes(String, String, u64, String),
}

#[derive(Default)]
pub struct Lines {
    lines: Vec<(usize, Line)>,
    pub depth: usize,
    /// The TypeScript type of each variable, and a value that it can start with.
    declared: BTreeMap<String, (String, String)>,
    temporaries: usize,
}

/// The variables in a text, each with where it starts and ends. All of their names start with a `_`.
fn variables(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut quoted = false;
    let mut start = None;
    let mut before = ' ';
    for (at, it) in text.char_indices() {
        if it == '"' && before != '\\' {
            quoted = !quoted;
        }
        let is_word = it.is_ascii_alphanumeric() || it == '_' || it == '$';
        match start {
            None if is_word && !quoted => start = Some(at),
            Some(from) if !is_word => {
                if text[from..].starts_with('_') {
                    found.push((from, at));
                }
                start = None;
            }
            _ => {}
        }
        before = it;
    }
    if let Some(from) = start
        && text[from..].starts_with('_')
    {
        found.push((from, text.len()));
    }
    found
}

/// Whether a text reads one of these variables.
pub fn mentions(text: &str, names: &[String]) -> bool {
    variables(text)
        .into_iter()
        .any(|(from, to)| names.iter().any(|it| *it == text[from..to]))
}

/// The text as an operand of anything, in parentheses if it needs them.
pub fn atom(text: &str) -> String {
    match is_atom(text) {
        true => text.to_string(),
        false => format!("({text})"),
    }
}

/// Whether a text is a name, a number, a list or something in parentheses, or a call or an element of one.
fn is_atom(text: &str) -> bool {
    let mut depth = 0;
    let mut before = None;
    for it in text.chars() {
        let is_word = it.is_ascii_alphanumeric() || matches!(it, '_' | '$' | '.');
        match it {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ if depth > 0 => {}
            _ if !is_word || (before == Some(')') && it != '.') => return false,
            _ => {}
        }
        before = Some(if it == ']' { ')' } else { it });
    }
    before.is_some()
}

impl Lines {
    pub fn push(&mut self, line: Line) {
        self.lines.push((self.depth, line));
    }

    pub fn declare(&mut self, name: &str, ty: String, zero: String) {
        self.declared.insert(name.to_string(), (ty, zero));
    }

    /// Whether TypeScript takes a variable for a `number`.
    pub fn is_number(&self, name: &str) -> bool {
        self.declared.get(name).is_some_and(|it| it.0 == "number")
    }

    pub fn temporary(&mut self) -> String {
        self.temporaries += 1;
        format!("_t{}", self.temporaries)
    }

    /// The function's lines, after a declaration of what they use besides these parameters.
    pub fn print(mut self, parameters: &[String]) -> String {
        self.replace_constants(parameters);
        self.remove_unread();
        self.inline(parameters);
        for (_, line) in &mut self.lines {
            for text in line.texts_mut() {
                *text = without_zeros(text);
            }
        }
        let mut used = HashSet::new();
        for (_, line) in &self.lines {
            for text in line.texts() {
                used.extend(
                    variables(text)
                        .into_iter()
                        .map(|(from, to)| &text[from..to]),
                );
            }
        }
        let mut text = String::new();
        for (name, (ty, zero)) in &self.declared {
            if used.contains(name.as_str()) && !parameters.contains(name) {
                let _ = writeln!(text, "\tlet {name}: {ty} = {zero};");
            }
        }
        for (depth, line) in &self.lines {
            let indent = "\t".repeat(depth + 1);
            let _ = match line {
                Line::Text(it) => writeln!(text, "{indent}{it}"),
                Line::Set(name, value) => writeln!(text, "{indent}{name} = {value};"),
                Line::Call(names, call) => match &names[..] {
                    [] => writeln!(text, "{indent}{call};"),
                    [one] => writeln!(text, "{indent}{one} = {call};"),
                    // An empty name leaves out what nothing reads.
                    all => writeln!(text, "{indent}[{}] = {call};", all.join(", ")),
                },
                Line::Lanes(name, new, count, each) => writeln!(
                    text,
                    "{indent}{name} = {new};\n{indent}for (let i = 0; i < {count}; i++) {name}[i] = {each};"
                ),
            };
        }
        text
    }

    /// How often something sets each variable.
    fn sets(&self) -> HashMap<String, usize> {
        let mut sets = HashMap::new();
        for (_, line) in &self.lines {
            for name in line.names() {
                *sets.entry(name.clone()).or_default() += 1;
            }
        }
        sets
    }

    /// Puts a constant, or a parameter that never changes, in place of each variable that is always that.
    fn replace_constants(&mut self, parameters: &[String]) {
        loop {
            let sets = self.sets();
            let is_fixed = |value: &str| {
                let is_parameter =
                    parameters.iter().any(|it| it == value) && !sets.contains_key(value);
                let is_constant = !value.starts_with('_')
                    && !value.contains('(')
                    && value
                        .chars()
                        .all(|it| it.is_ascii_alphanumeric() || matches!(it, '.' | '_' | '$'));
                is_parameter || is_constant
            };
            let mut fixed = HashMap::new();
            for (_, line) in &self.lines {
                if let Line::Set(name, value) = line
                    && sets.get(name) == Some(&1)
                    && !parameters.contains(name)
                    && is_fixed(value)
                {
                    fixed.insert(name.clone(), value.clone());
                }
            }
            if fixed.is_empty() {
                return;
            }
            self.lines.retain(
                |(_, line)| !matches!(line, Line::Set(name, _) if fixed.contains_key(name)),
            );
            for (_, line) in &mut self.lines {
                for text in line.texts_mut() {
                    *text = without_zeros(&replaced(text, |it| fixed.get(it).cloned()));
                }
            }
        }
    }

    fn remove_unread(&mut self) {
        let mut read: HashSet<String> = HashSet::new();
        loop {
            let before = read.len();
            for (_, line) in &self.lines {
                if let Line::Set(name, _) | Line::Lanes(name, ..) = line
                    && !read.contains(name)
                {
                    continue;
                }
                for text in line.texts() {
                    for (from, to) in variables(text) {
                        read.insert(text[from..to].to_string());
                    }
                }
            }
            if read.len() == before {
                break;
            }
        }
        self.lines.retain(|(_, line)| {
            !matches!(line, Line::Set(name, _) | Line::Lanes(name, ..) if !read.contains(name))
        });
        for (_, line) in &mut self.lines {
            if let Line::Call(names, _) = line {
                for name in names.iter_mut() {
                    if !read.contains(name) {
                        name.clear();
                    }
                }
                if names.iter().all(String::is_empty) {
                    names.clear();
                }
            }
        }
    }

    /// Puts what a variable is set to in its place, if only the next line reads it.
    fn inline(&mut self, parameters: &[String]) {
        let sets = self.sets();
        let mut reads: HashMap<String, usize> = HashMap::new();
        for (_, line) in &self.lines {
            for text in line.texts() {
                for (from, to) in variables(text) {
                    *reads.entry(text[from..to].to_string()).or_default() += 1;
                }
            }
        }
        let is_once = |name: &String| {
            sets.get(name) == Some(&1) && reads.get(name) == Some(&1) && !parameters.contains(name)
        };
        let mut lines: Vec<(usize, Line)> = Vec::new();
        for (depth, mut line) in std::mem::take(&mut self.lines) {
            while let Some((above, Line::Set(name, value))) = lines.last() {
                // A loop would compute it for each lane.
                if *above != depth
                    || matches!(line, Line::Lanes(..))
                    || !is_once(name)
                    || !line
                        .texts()
                        .iter()
                        .any(|it| mentions(it, std::slice::from_ref(name)))
                {
                    break;
                }
                for text in line.texts_mut() {
                    *text = match text == name {
                        true => value.clone(),
                        false => replaced(text, |it| (it == name).then(|| value.clone())),
                    };
                }
                lines.pop();
            }
            lines.push((depth, line));
        }
        self.lines = lines;
    }
}

/// Leaves out each 0 that a sum starts with, as an index does into a block of its own.
fn without_zeros(text: &str) -> String {
    let mut text = text.to_string();
    for before in ["[", "(", ", ", " = "] {
        text = text.replace(&format!("{before}0 + "), before);
    }
    text = with_constant_indexes(text);
    match text.strip_prefix("0 + ") {
        Some(rest) => rest.to_string(),
        None => text,
    }
}

/// An index that is a constant needs no call, and one of 0 no sum. Only indexes are in these calls, so this leaves each other
/// `+ 0` alone, which makes a -0 a 0.
fn with_constant_indexes(mut text: String) -> String {
    let call = "rs.index(";
    let mut from = 0;
    while let Some(at) = text[from..].find(call).map(|it| from + it) {
        from = at + call.len();
        let rest = &text[from..];
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let (index, Some(after)) = (&rest[..digits], rest[digits..].strip_prefix(')')) else {
            continue;
        };
        if digits == 0 {
            continue;
        }
        let before = &text[..at];
        let ends = after.is_empty() || after.starts_with([']', ',', ')', ';']);
        text = match before.strip_suffix(" + ") {
            Some(sum) if index == "0" && ends => format!("{sum}{after}"),
            _ => format!("{before}{index}{after}"),
        };
        from = 0;
    }
    text
}

/// The text with something else in place of some variables, in parentheses where it needs them.
fn replaced(text: &str, with: impl Fn(&str) -> Option<String>) -> String {
    let mut result = String::new();
    let mut done = 0;
    for (from, to) in variables(text) {
        if let Some(it) = with(&text[from..to]) {
            result += &text[done..from];
            // No operator is between these and what is there.
            let before = &text[..from];
            let starts = before.is_empty()
                || ["(", "[", ", ", " = ", "return "]
                    .iter()
                    .any(|it| before.ends_with(it));
            let ends = matches!(
                text[to..].chars().next(),
                Some(')' | ']' | ',' | ';') | None
            );
            result += &match starts && ends {
                true => it,
                false => atom(&it),
            };
            done = to;
        }
    }
    result + &text[done..]
}

impl Line {
    /// What it reads. A line of text can also set what is on its left, but only in memory.
    fn texts(&self) -> [&String; 1] {
        match self {
            Line::Text(it) | Line::Set(_, it) | Line::Call(_, it) | Line::Lanes(.., it) => [it],
        }
    }

    fn texts_mut(&mut self) -> [&mut String; 1] {
        match self {
            Line::Text(it) | Line::Set(_, it) | Line::Call(_, it) | Line::Lanes(.., it) => [it],
        }
    }

    fn names(&self) -> &[String] {
        match self {
            Line::Text(_) => &[],
            Line::Set(name, _) | Line::Lanes(name, ..) => std::slice::from_ref(name),
            Line::Call(names, _) => names,
        }
    }
}
