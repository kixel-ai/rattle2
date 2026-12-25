//! Which statement of MIR each line of the Rust is from.

use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// For each line of the Rust, whose it is.
#[derive(Debug, Default, PartialEq)]
pub struct Map {
    functions: Vec<Function>,
}

#[derive(Debug, PartialEq)]
struct Function {
    /// As MIR has it.
    path: String,
    /// The number of its first line, from 1.
    first: usize,
    /// Which of its statements each line is from, counted in the order in which MIR has them.
    statements: Vec<Option<usize>>,
}

impl Map {
    pub(crate) fn add(&mut self, path: &str, first: usize, statements: &[Option<usize>]) {
        let new = Function {
            path: path.to_owned(),
            first,
            statements: statements.to_vec(),
        };
        // Those that differ only in their generic arguments are at the same place.
        if !self.functions.contains(&new) {
            self.functions.push(new);
        }
    }

    /// The same, if that many lines come before it.
    pub(crate) fn after(mut self, lines: usize) -> Self {
        for it in &mut self.functions {
            it.first += lines;
        }
        self
    }

    /// The functions that this line is of, which are several if they were folded, and the statement in each.
    pub fn at(&self, line: usize) -> Vec<(&str, Option<usize>)> {
        let functions = self.functions.iter().filter_map(|it| {
            let statement = it.statements.get(line.checked_sub(it.first)?)?;
            Some((it.path.as_str(), *statement))
        });
        functions.collect()
    }

    /// Two lines for each function: where it starts and its path, and then the statement of each line.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for it in &self.functions {
            let _ = writeln!(text, "{} {}", it.first, it.path);
            let statements = it.statements.iter();
            let statements = statements.map(|it| it.map_or("-".to_owned(), |it| it.to_string()));
            text += &statements.collect::<Vec<_>>().join(" ");
            text.push('\n');
        }
        text
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        let mut functions = Vec::new();
        while let Some(head) = lines.next() {
            let refused = || format!("this isn't what `mir2rs` writes for a function: {head}");
            let (first, path) = head.split_once(' ').ok_or_else(refused)?;
            let statements = lines.next().ok_or_else(refused)?.split_whitespace();
            let statements = statements.map(|it| match it {
                "-" => Ok(None),
                _ => it.parse().map(Some).map_err(|_| refused()),
            });
            functions.push(Function {
                path: path.to_owned(),
                first: first.parse().map_err(|_| refused())?,
                statements: statements.collect::<Result<_>>()?,
            });
        }
        Ok(Map { functions })
    }
}
