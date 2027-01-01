//! What a debugger and a crash report know of the code: LLVM's nodes for each function, and for where each instruction is written.
//!
//! MIR has no lines, so they come from [`Lines`], and no proof covers them. An instruction whose line isn't known has the line 0, which
//! is how DWARF and CodeView say that there is none. A debugger then shows the function alone.
//!
//! MIR has a parameter's type, but no names of fields, and of a pointer not what it leads to. An enum is only as large as it is.

use crate::Options;
use crate::code::BOOL;
use crate::emit::Emitter;
use crate::form::Form;
use rattle_ir::layout::Width;
use rattle_ir::marks;
use rattle_ir::syntax::{Operand, Statement};
use rattle_ir::types::{Id, Result, Type};
use rattle_lower::lines::{Parameter, Written};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

/// The number of the first node, after those that a module has anyway.
const FIRST: usize = 4;
/// What stands for the file of code that nobody wrote. It is no path.
const NO_FILE: &str = "mir2llvm";

/// A node's number in LLVM's text.
pub type Node = usize;

/// The nodes of a module.
pub struct Debug<'t> {
    options: &'t Options,
    nodes: Vec<String>,
    /// The number of each, so that a function that is written again has the same.
    numbers: HashMap<String, Node>,
    /// The parameters of each function that has names for them, both by their nodes.
    kept: HashMap<Node, Node>,
    unit: Node,
}

/// A function of ours.
#[derive(Clone, Copy)]
pub struct Scope<'t> {
    pub node: Node,
    /// The place of what nobody wrote in it.
    pub nowhere: Node,
    written: Option<&'t Written>,
}

impl<'t> Scope<'t> {
    /// Its parameters, if there are as many as MIR has. Rattle adds one to some functions.
    pub fn parameters(&self, count: usize) -> &'t [Parameter] {
        let known = self.written.map(|it| it.parameters.as_slice());
        known.filter(|it| it.len() == count).unwrap_or_default()
    }
}

impl<'t> Debug<'t> {
    pub fn new(options: &'t Options) -> Self {
        let mut debug = Debug {
            options,
            nodes: Vec::new(),
            numbers: HashMap::new(),
            kept: HashMap::new(),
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

    /// The function with this symbol in LLVM's text, which two with one name differ in. Debuggers see it only as a symbol, since they
    /// would show it in place of the name.
    pub fn function(
        &mut self,
        symbol: &str,
        name: &str,
        written: Option<&'t Written>,
    ) -> Scope<'t> {
        let path = written.map_or(NO_FILE, |it| it.file.as_str());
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
        let nowhere = self.place(node, None);
        Scope {
            node,
            nowhere,
            written,
        }
    }

    fn place(&mut self, function: Node, line: Option<usize>) -> Node {
        let line = self.line(line);
        self.node(format!("!DILocation(line: {line}, scope: !{function})"))
    }

    fn line(&self, line: Option<usize>) -> usize {
        line.unwrap_or(0)
    }

    /// Where a statement of a function is written, by its number there. Without one it is none that somebody wrote.
    pub fn location(&mut self, scope: Scope, statement: Option<usize>) -> Node {
        let line = || *scope.written?.statements.get(statement?)?;
        self.place(scope.node, line())
    }

    /// A parameter of a function, by its place from 0 on.
    pub fn variable(&mut self, scope: Scope, index: usize, name: &str, ty: Node) -> Node {
        let file = self.file(scope.written.map_or(NO_FILE, |it| it.file.as_str()));
        let line = self.line(scope.written.and_then(|it| it.line));
        self.node(format!(
            "!DILocalVariable(name: {}, arg: {}, scope: !{}, file: !{file}, line: {line}, type: !{ty})",
            quoted(name),
            index + 1,
            scope.node
        ))
    }

    /// Has debuggers name these parameters also where LLVM has no value of them any more.
    pub fn keep(&mut self, scope: Scope, variables: &[Node]) {
        if variables.is_empty() {
            return;
        }
        let all: Vec<String> = variables.iter().map(|it| format!("!{it}")).collect();
        let all = self.node(format!("!{{{}}}", all.join(", ")));
        self.kept.insert(scope.node, all);
    }

    /// The two module flags that follow this unit's debug nodes.
    pub fn flags(&self) -> [Node; 2] {
        let after = FIRST + self.nodes.len();
        [after, after + 1]
    }

    /// All nodes, and what tells LLVM of them.
    pub fn text(&self) -> String {
        let format = match self.options.target().is_windows() {
            true => "!{i32 2, !\"CodeView\", i32 1}",
            false => "!{i32 7, !\"Dwarf Version\", i32 5}",
        };
        let mut text = format!("!llvm.dbg.cu = !{{!{}}}\n", self.unit);
        let version = "!{i32 2, !\"Debug Info Version\", i32 3}";
        let all = self.nodes.iter().map(String::as_str);
        for (number, node) in all.chain([format, version]).enumerate() {
            let number = FIRST + number;
            let _ = match (self.kept.get(&number), node.strip_suffix(')')) {
                (Some(all), Some(node)) => {
                    writeln!(text, "!{number} = {node}, retainedNodes: !{all})")
                }
                _ => writeln!(text, "!{number} = {node}"),
            };
        }
        text
    }
}

impl Emitter<'_> {
    /// The type of a parameter for debuggers. `None` if it takes no room.
    pub fn debug_type(&mut self, id: Id) -> Result<Option<Node>> {
        let layout = self.layout(id)?;
        if layout.size == 0 {
            return Ok(None);
        }
        let bits = 8 * layout.size;
        let name = quoted(&self.types.name(id));
        let basic = |encoding: &str| {
            format!("!DIBasicType(name: {name}, size: {bits}, encoding: DW_ATE_{encoding})")
        };
        let of = |tag: &str, elements: Node, more: &str| {
            format!(
                "!DICompositeType(tag: DW_TAG_{tag}, name: {name}, size: {bits}, elements: !{elements}{more})"
            )
        };
        let text = match self.types.get(id).clone() {
            Type::Bool => basic("boolean"),
            Type::Usize => basic("unsigned"),
            Type::Isize => basic("signed"),
            Type::Int(it) if it.is_signed() => basic("signed"),
            Type::Int(_) => basic("unsigned"),
            Type::Float(_) | Type::MaybeNan(_) => basic("float"),
            Type::RawPointer | Type::NonNull => {
                format!("!DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: {bits})")
            }
            Type::Array(element, count) | Type::Simd(element, count) => {
                let Some(element) = self.debug_type(element)? else {
                    return Ok(None);
                };
                let count = self.nodes(format!("!DISubrange(count: {count})"));
                let elements = self.nodes(format!("!{{!{count}}}"));
                of("array_type", elements, &format!(", baseType: !{element}"))
            }
            Type::Named(..) => {
                let mut fields = Vec::new();
                if self.is_struct(id)? {
                    let own = self.types.variants(id)?;
                    for (index, (field, at)) in own[0].iter().zip(&layout.offsets[0]).enumerate() {
                        let size = 8 * self.layout(*field)?.size;
                        let Some(ty) = self.debug_type(*field)? else {
                            continue;
                        };
                        // C's names start with no digit.
                        let field = self.nodes(format!(
                            "!DIDerivedType(tag: DW_TAG_member, name: \"_{index}\", baseType: !{ty}, size: {size}, offset: {})",
                            8 * at
                        ));
                        fields.push(format!("!{field}"));
                    }
                }
                let fields = self.nodes(format!("!{{{}}}", fields.join(", ")));
                of("structure_type", fields, "")
            }
            Type::MaybeUninit(_) => {
                let none = self.nodes("!{}".into());
                of("structure_type", none, "")
            }
            Type::Unit | Type::Const(_) | Type::Witness(..) => return Ok(None),
        };
        Ok(Some(self.nodes(text)))
    }

    fn nodes(&mut self, text: String) -> Node {
        self.debug.as_mut().map_or(0, |it| it.node(text))
    }

    /// Whether what a value has in it may change where only a shared reference leads to it.
    pub fn has_cell(&mut self, id: Id) -> Result<bool> {
        let mut seen = HashSet::from([id]);
        let mut next = vec![id];
        while let Some(it) = next.pop() {
            let inner = match (self.cells.get(&it).copied(), self.types.get(it)) {
                (Some(false), _) => continue,
                (Some(true), _) => {
                    self.cells.insert(id, true);
                    return Ok(true);
                }
                (None, Type::Named(path, _)) if path == "core::cell::UnsafeCell" => {
                    self.cells.extend([(id, true), (it, true)]);
                    return Ok(true);
                }
                (None, Type::Array(inner, _) | Type::MaybeUninit(inner)) => vec![*inner],
                (None, Type::Named(..)) => self.types.variants(it)?.concat(),
                _ => Vec::new(),
            };
            // The first field comes off first.
            next.extend(inner.into_iter().rev().filter(|it| seen.insert(*it)));
        }
        // All that this leads to was looked at too.
        self.cells.extend(seen.into_iter().map(|it| (it, false)));
        Ok(false)
    }
}

/// How each scalar of a value becomes that part of it, for LLVM's records. In registers a `bool` is a bit.
pub fn parts(form: &Form, is_in_registers: bool) -> Vec<String> {
    let leaves = form.leaves.as_deref().unwrap_or_default();
    let part = |it: &crate::form::Leaf| {
        let mut words = Vec::new();
        if is_in_registers && it.scalar == BOOL {
            // The rest of its register may be anything.
            words.push("DW_OP_LLVM_convert, 1, DW_ATE_unsigned".to_string());
            words.push("DW_OP_LLVM_convert, 8, DW_ATE_unsigned, DW_OP_stack_value".into());
        }
        if it.scalar.bytes(Width::Bits64) != form.layout.size {
            let (offset, bits) = (8 * it.offset, 8 * it.scalar.bytes(Width::Bits64));
            words.push(format!("DW_OP_LLVM_fragment, {offset}, {bits}"));
        }
        format!("!DIExpression({})", words.join(", "))
    };
    leaves.iter().map(part).collect()
}

/// Whether MIR stores this local anywhere. It may live there from then on, if something changes it.
pub fn is_stored(body: &[Statement], local: usize) -> bool {
    let mut is_stored = false;
    marks::walk(body, &mut |it| {
        is_stored |= matches!(it, Statement::Store(_, Operand::Copy(from)) if *from == local);
    });
    is_stored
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
