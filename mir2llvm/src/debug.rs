//! What a debugger and a crash report know of the code: LLVM's nodes for each function, and for where each instruction is written.
//!
//! MIR has no lines, so they come from [`Lines`], and no proof covers them. An instruction whose line isn't known has the line 0, which
//! is how DWARF and CodeView say that there is none. A debugger then shows the function alone.

use crate::{Options, planted};
use rattle_ir::lines::{Lines, Written};
use std::collections::HashMap;
use std::fmt::Write;

/// The number of the first node, after those that a module has anyway.
const FIRST: usize = 2;
/// What stands for the file of code that nobody wrote. It is no path.
const NO_FILE: &str = "mir2llvm";

/// A node's number in LLVM's text.
pub type Node = usize;

/// The nodes of a module.
pub struct Debug<'t> {
    options: &'t Options,
    lines: Option<&'t Lines>,
    nodes: Vec<String>,
    /// The number of each, so that a function that is written again has the same.
    numbers: HashMap<String, Node>,
    unit: Node,
}

/// A function of ours.
#[derive(Clone, Copy)]
pub struct Scope<'t> {
    node: Node,
    written: Option<&'t Written>,
}

impl<'t> Debug<'t> {
    pub fn new(options: &'t Options, lines: Option<&'t Lines>) -> Self {
        let mut debug = Debug {
            options,
            lines,
            nodes: Vec::new(),
            numbers: HashMap::new(),
            unit: 0,
        };
        let file = debug.file(NO_FILE);
        // No debugger knows Rattle. To them C has all that our types need, and nothing that looks for more in a name.
        debug.unit = debug.node(format!(
            "distinct !DICompileUnit(language: DW_LANG_C11, file: !{file}, producer: \"mir2llvm\", isOptimized: true, \
             runtimeVersion: 0, emissionKind: FullDebug)"
        ));
        debug
    }

    fn node(&mut self, text: String) -> Node {
        self.named(text.clone(), text)
    }

    /// The node that has this key, or a new one.
    fn named(&mut self, key: String, text: String) -> Node {
        let next = FIRST + self.nodes.len();
        let nodes = &mut self.nodes;
        *self.numbers.entry(key).or_insert_with(|| {
            nodes.push(text);
            next
        })
    }

    /// A path in this repository, or below Rattle's folder. None is absolute, so that each host writes the same.
    fn file(&mut self, path: &str) -> Node {
        self.node(format!(
            "!DIFile(filename: {}, directory: \"\")",
            quoted(path)
        ))
    }

    /// Where the function with this path in MIR is written, if that is known.
    pub fn written(&self, path: &str) -> Option<&'t Written> {
        self.lines?.0.get(path)
    }

    /// The function with this symbol in LLVM's text, which two with one name differ in. Debuggers see it only as a symbol, since they
    /// would show it in place of the name.
    pub fn function(
        &mut self,
        symbol: &str,
        name: &str,
        written: Option<&'t Written>,
    ) -> Scope<'t> {
        let path = written.map_or(NO_FILE, |it| it.file.as_str());
        let path = planted!(self.options, OtherFile if written.is_some() => "rattle/other/src/lib.rt", path);
        let file = self.file(path);
        let line = self.line(written.and_then(|it| it.line));
        let types = self.node("!{null}".into());
        let ty = self.node(format!("!DISubroutineType(types: !{types})"));
        let flags = match written {
            Some(_) => "",
            None => ", flags: DIFlagArtificial",
        };
        let text = format!(
            "distinct !DISubprogram(name: {}, scope: !{file}, file: !{file}, line: {line}, type: !{ty}, \
             scopeLine: {line}{flags}, spFlags: DISPFlagDefinition | DISPFlagOptimized, unit: !{})",
            quoted(name),
            self.unit
        );
        let node = self.named(format!("@{symbol}"), text);
        Scope { node, written }
    }

    fn line(&self, line: Option<usize>) -> usize {
        let line = line.unwrap_or(0);
        planted!(self.options, NextLine if line > 0 => line + 1, line)
    }

    /// Where a statement of a function is written, by its number there. Without one it is none that somebody wrote.
    pub fn location(&mut self, scope: Scope, statement: Option<usize>) -> Node {
        let line = || *scope.written?.statements.get(statement?)?;
        let line = self.line(line());
        self.node(format!("!DILocation(line: {line}, scope: !{})", scope.node))
    }

    /// Adds the function to its definition, and a place to each instruction that has none yet.
    pub fn define(&mut self, scope: Scope, definition: &str) -> String {
        const START: &str = "{\nentry:\n";
        let (head, body) = definition.split_once(START).unwrap_or((definition, ""));
        let nowhere = self.location(scope, None);
        let mut text = format!("{head}!dbg !{} {START}", scope.node);
        for line in body.lines() {
            text += line;
            // The others are labels and the end. An `alloca` runs as part of the function's head.
            let is_instruction = line.starts_with("  ") && !line.contains(" = alloca ");
            if is_instruction && !line.contains(", !dbg !") {
                let _ = write!(text, ", !dbg !{nowhere}");
            }
            text.push('\n');
        }
        text
    }

    /// All nodes, and what tells LLVM of them.
    pub fn text(&self) -> String {
        let format = match self.options.target.is_windows() {
            true => "!{i32 2, !\"CodeView\", i32 1}",
            false => "!{i32 7, !\"Dwarf Version\", i32 5}",
        };
        let after = FIRST + self.nodes.len();
        let mut text = format!(
            "!llvm.dbg.cu = !{{!{}}}\n!llvm.module.flags = !{{!{after}, !{}}}\n",
            self.unit,
            after + 1
        );
        let version = "!{i32 2, !\"Debug Info Version\", i32 3}";
        let all = self.nodes.iter().map(String::as_str);
        for (number, node) in all.chain([format, version]).enumerate() {
            let _ = writeln!(text, "!{} = {node}", FIRST + number);
        }
        text
    }
}

/// A string as LLVM's text has it.
pub fn quoted(text: &str) -> String {
    let mut quoted = "\"".to_string();
    for it in text.bytes() {
        match it {
            b'"' | b'\\' | 0..0x20 | 0x7f.. => {
                let _ = write!(quoted, "\\{it:02X}");
            }
            _ => quoted.push(char::from(it)),
        }
    }
    quoted + "\""
}
