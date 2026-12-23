//! Pass 1: resolves each `cfg`, `cfg_attr` and `cfg!` for the one target.
//!
//! What is false goes, with its attributes and comments. What is true loses its condition, and its block's braces
//! where nothing changes without them. `cfg!` becomes its value, and the `if`, `&&` and the like around it go with
//! it. What is only for tests keeps a plain `#[cfg(test)]`.

use crate::cfg::{Conditions, Truth};
use crate::edit::{self, Edit, Part};
use crate::layout::{self, host, removal};
use crate::view::{Element, Source, SyntaxProblem, View, last_name};
use ra_ap_syntax::ast::{self, AstNode, BinaryOp, ElseBranch, HasName, LogicOp, Stmt, UnaryOp};
use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};
use std::ops::Range;

pub struct Options<'a> {
    pub conditions: &'a Conditions,
    /// `debug_assert!` always runs in a `.rt` file, so a build without debug assertions can't have it.
    pub removes_debug_asserts: bool,
}

/// `None` if a `#![cfg]` removes the whole file.
pub fn run(text: &str, options: &Options) -> Result<Option<String>, SyntaxProblem> {
    let mut text = text.to_owned();
    loop {
        let source = Source::parse(&text)?;
        let mut round = Round {
            source: &source,
            options,
            edits: Vec::new(),
            done: Vec::new(),
        };
        // An edit inside another one waits for the next round. What is false goes first, so that a block which is true
        // has nothing but its real neighbors.
        if !round.attributes(Step::Remove)? {
            return Ok(None);
        }
        if round.edits.is_empty() {
            round.attributes(Step::Accept)?;
        }
        if round.edits.is_empty() {
            round.calls()?;
        }
        if round.edits.is_empty() {
            return Ok(Some(text));
        }
        let edits = round.edits;
        text = edit::apply(&text, edits).map_err(|clash| SyntaxProblem {
            position: clash.first.start,
            message: clash.to_string(),
        })?;
    }
}

struct Round<'a> {
    source: &'a Source<'a>,
    options: &'a Options<'a>,
    edits: Vec<Edit>,
    /// What this round already changes.
    done: Vec<Range<usize>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Remove,
    Accept,
}

/// The text of a condition's attribute, `cfg(..)` or `cfg_attr(.., ..)`.
pub enum Condition {
    On(String),
    Attributes(String, Vec<String>),
}

pub fn condition(attribute: &SyntaxNode) -> Option<Condition> {
    match ast::Attr::cast(attribute.clone())?.meta()? {
        ast::Meta::CfgMeta(meta) => Some(Condition::On(
            meta.cfg_predicate()?.syntax().text().to_string(),
        )),
        ast::Meta::CfgAttrMeta(meta) => {
            let predicate = meta.cfg_predicate()?.syntax().text().to_string();
            Some(Condition::Attributes(
                predicate,
                meta.metas()
                    .map(|it| it.syntax().text().to_string())
                    .collect(),
            ))
        }
        _ => None,
    }
}

impl Round<'_> {
    fn truth(&self, position: usize, predicate: &str) -> Result<Truth, SyntaxProblem> {
        self.options
            .conditions
            .truth(predicate)
            .map_err(|message| SyntaxProblem { position, message })
    }

    /// Whether this round doesn't touch it yet.
    fn is_free(&self, range: &Range<usize>) -> bool {
        self.done
            .iter()
            .all(|it| range.end <= it.start || it.end <= range.start)
    }

    fn delete(&mut self, ranges: Vec<Range<usize>>) {
        for range in ranges {
            self.done.push(range.clone());
            self.edits.push(Edit::delete(range).tidy());
        }
    }

    fn replace(&mut self, range: Range<usize>, parts: Vec<Part>) {
        self.done.push(range.clone());
        self.edits.push(Edit {
            range,
            parts,
            is_tidy: false,
        });
    }

    /// Says whether the file is there at all.
    fn attributes(&mut self, step: Step) -> Result<bool, SyntaxProblem> {
        let source = self.source;
        for view in &source.views {
            for node in view.nodes().filter(|it| it.kind() == SyntaxKind::ATTR) {
                let range = view
                    .range_of(&node)
                    .expect("a view gives nodes of the file");
                let Some(condition) = condition(&node).filter(|_| self.is_free(&range)) else {
                    continue;
                };
                let is_inner = source.text[range.start..].starts_with("#!");
                match condition {
                    Condition::On(predicate) => {
                        let truth = self.truth(range.start, &predicate)?;
                        if is_inner && host(&node).kind() != SyntaxKind::SOURCE_FILE {
                            let message = "a condition inside what it is about".to_owned();
                            return Err(SyntaxProblem {
                                position: range.start,
                                message,
                            });
                        }
                        match truth {
                            Truth::False if is_inner => return Ok(false),
                            Truth::False => self.remove(view, &host(&node))?,
                            _ if step == Step::Remove => {}
                            Truth::True => self.accept(view, &node, range),
                            Truth::Test if predicate != "test" => {
                                self.replace(range, vec![Part::Text("#[cfg(test)]".to_owned())]);
                            }
                            Truth::Test | Truth::NotTest => {}
                        }
                    }
                    Condition::Attributes(predicate, attributes) => match self
                        .truth(range.start, &predicate)?
                    {
                        Truth::False => self.delete(vec![layout::lines(source.text, range)]),
                        _ if step == Step::Remove => {}
                        Truth::True => {
                            let open = if is_inner { "#![" } else { "#[" };
                            let between = format!("\n{}", layout::indent(source.text, range.start));
                            let attributes: Vec<String> =
                                attributes.iter().map(|it| format!("{open}{it}]")).collect();
                            self.replace(range, vec![Part::Text(attributes.join(&between))]);
                        }
                        Truth::Test | Truth::NotTest => {}
                    },
                }
            }
        }
        Ok(true)
    }

    /// Takes a condition that holds from its node.
    fn accept(&mut self, view: &View, attribute: &SyntaxNode, range: Range<usize>) {
        let host = host(attribute);
        if let Some(block) = ast::BlockExpr::cast(host.clone()).or_else(|| block_of(&host))
            && block
                .syntax()
                .children()
                .filter(|it| it.kind() == SyntaxKind::ATTR)
                .count()
                == 1
            && self.dissolve(view, &host, &block)
        {
            return;
        }
        self.delete(vec![layout::lines(self.source.text, range)]);
    }

    fn remove(&mut self, view: &View, node: &SyntaxNode) -> Result<(), SyntaxProblem> {
        let is_shared = self.shares_comments(view, node)?;
        let ranges = removal(self.source, view, node, is_shared);
        self.delete(ranges);
        Ok(())
    }

    /// Whether the comments of a node that goes are for the one after it too, the same thing for the other targets.
    fn shares_comments(&self, view: &View, node: &SyntaxNode) -> Result<bool, SyntaxProblem> {
        let has_comments = |it: &SyntaxNode| layout::has_comments(self.source, view, it);
        if !has_comments(node) {
            return Ok(false);
        }
        let mut last = node.clone();
        loop {
            let gap = last.next_sibling_or_token().filter(layout::is_space);
            let is_near = gap.is_some_and(|it| it.to_string().matches('\n').count() == 1);
            let Some(next) = last.next_sibling().filter(|_| is_near) else {
                return Ok(false);
            };
            match self.truth_of(view, &next)? {
                None => return Ok(false),
                Some(Truth::False) if !has_comments(&next) => last = next,
                Some(Truth::False) => return Ok(false),
                Some(_) => {
                    return Ok(!has_comments(&next)
                        && name(node) == name(&next)
                        && node.kind() == next.kind());
                }
            }
        }
    }

    /// What the conditions on a node say together.
    fn truth_of(&self, view: &View, node: &SyntaxNode) -> Result<Option<Truth>, SyntaxProblem> {
        let mut together = None;
        for attribute in node
            .descendants()
            .filter(|it| it.kind() == SyntaxKind::ATTR && host(it) == *node)
        {
            if let Some(Condition::On(predicate)) = condition(&attribute) {
                let position = view.range_of(&attribute).map_or(0, |it| it.start);
                let truth = self.truth(position, &predicate)?;
                together = Some(together.map_or(truth, |it: Truth| it.and(truth)));
            }
        }
        Ok(together)
    }

    fn calls(&mut self) -> Result<(), SyntaxProblem> {
        let source = self.source;
        for view in &source.views {
            for node in view
                .nodes()
                .filter(|it| it.kind() == SyntaxKind::MACRO_CALL)
            {
                let range = view
                    .range_of(&node)
                    .expect("a view gives nodes of the file");
                let Some(call) =
                    ast::MacroCall::cast(node.clone()).filter(|_| self.is_free(&range))
                else {
                    continue;
                };
                let name = call.path().map(|it| last_name(&it)).unwrap_or_default();
                if name == "cfg" {
                    let text = call
                        .token_tree()
                        .map(|it| it.syntax().text().to_string())
                        .unwrap_or_default();
                    let predicate = text
                        .get(1..text.len().saturating_sub(1))
                        .unwrap_or_default();
                    match self.truth(range.start, predicate)? {
                        Truth::True => self.fold(view, &node, true)?,
                        Truth::False => self.fold(view, &node, false)?,
                        Truth::Test | Truth::NotTest => {}
                    }
                } else if name.starts_with("debug_assert") && self.options.removes_debug_asserts {
                    let whole = node
                        .parent()
                        .filter(|it| it.kind() == SyntaxKind::MACRO_EXPR)
                        .unwrap_or(node);
                    if let Some(statement) = statement(&whole) {
                        self.delete(removal(source, view, &statement, false));
                    } else {
                        self.replace(range, vec![Part::Text("()".to_owned())]);
                    }
                }
            }
        }
        Ok(())
    }

    /// Puts the value in the place of the largest expression that it decides.
    fn fold(
        &mut self,
        view: &View,
        call: &SyntaxNode,
        mut value: bool,
    ) -> Result<(), SyntaxProblem> {
        let mut node = call
            .parent()
            .filter(|it| it.kind() == SyntaxKind::MACRO_EXPR)
            .unwrap_or(call.clone());
        while let Some(parent) = node.parent().filter(|it| view.range_of(it).is_some()) {
            let is_first = parent.children().next().as_ref() == Some(&node);
            if let Some(not) = ast::PrefixExpr::cast(parent.clone()) {
                if not.op_kind() != Some(UnaryOp::Not) {
                    break;
                }
                value = !value;
            } else if let Some(both) = ast::BinExpr::cast(parent.clone()) {
                let Some(BinaryOp::LogicOp(operator)) = both.op_kind() else {
                    break;
                };
                let other = if is_first { both.rhs() } else { both.lhs() };
                let Some(other) = other else { break };
                if value == (operator == LogicOp::And) {
                    return self.put(view, &parent, other.syntax());
                }
                if !is_first && !is_pure(&other) {
                    break;
                }
            } else if let Some(condition) = ast::IfExpr::cast(parent.clone()) {
                if !is_first {
                    break;
                }
                return self.branch(view, &condition, value);
            } else if parent.kind() == SyntaxKind::WHILE_EXPR && is_first && !value {
                let statement = statement(&parent).unwrap_or(parent);
                self.delete(removal(self.source, view, &statement, false));
                return Ok(());
            } else if parent.kind() == SyntaxKind::MATCH_GUARD {
                if value {
                    let mut range = view.range_of(&parent).expect("the parent is in the file");
                    range.start = self.source.text[..range.start].trim_end().len();
                    self.delete(vec![range]);
                } else if let Some(arm) = parent.parent() {
                    self.delete(removal(self.source, view, &arm, false));
                }
                return Ok(());
            } else if parent.kind() != SyntaxKind::PAREN_EXPR {
                break;
            }
            node = parent;
        }
        let range = view.range_of(&node).expect("the node is in the file");
        self.replace(range, vec![Part::Text(value.to_string())]);
        Ok(())
    }

    /// Puts a part of `node` in its place.
    fn put(
        &mut self,
        view: &View,
        node: &SyntaxNode,
        part: &SyntaxNode,
    ) -> Result<(), SyntaxProblem> {
        let range = |it| view.range_of(it).expect("the node is in the file");
        let (whole, part_range) = (range(node), range(part));
        let needs_parentheses = ast::Expr::cast(part.clone()).zip(node.parent());
        let mut parts = vec![Part::Copy(part_range.clone())];
        if needs_parentheses
            .is_some_and(|(part, parent)| part.needs_parens_in_place_of(&parent, node))
        {
            parts = vec![
                Part::Text("(".to_owned()),
                Part::Copy(part_range.clone()),
                Part::Text(")".to_owned()),
            ];
        }
        self.dedent(&whole, &part_range);
        self.replace(whole, parts);
        Ok(())
    }

    /// Takes the branch of an `if` whose condition is known.
    fn branch(
        &mut self,
        view: &View,
        condition: &ast::IfExpr,
        value: bool,
    ) -> Result<(), SyntaxProblem> {
        let node = condition.syntax();
        let chosen = match value {
            true => condition.then_branch().map(ElseBranch::Block),
            false => condition.else_branch(),
        };
        let range = view.range_of(node).expect("the node is in the file");
        let is_else = node
            .parent()
            .is_some_and(|it| it.kind() == SyntaxKind::IF_EXPR);
        match chosen {
            None if is_else => {
                let before = self.source.text[..range.start].trim_end();
                let start = before
                    .strip_suffix("else")
                    .map_or(range.start, |it| it.trim_end().len());
                self.replace(start..range.end, Vec::new());
            }
            None => match statement(node) {
                Some(statement) => self.delete(removal(self.source, view, &statement, false)),
                None => self.replace(range, vec![Part::Text("()".to_owned())]),
            },
            Some(ElseBranch::IfExpr(other)) => self.put(view, node, other.syntax())?,
            Some(ElseBranch::Block(block)) => {
                let only = only_value(&block);
                if let Some(statement) = statement(node)
                    && self.dissolve(view, &statement, &block)
                {
                } else if !is_else && let Some(only) = only {
                    self.put(view, node, only.syntax())?;
                } else {
                    let block = view
                        .range_of(block.syntax())
                        .expect("the block is in the file");
                    self.replace(range, vec![Part::Copy(block)]);
                }
            }
        }
        Ok(())
    }

    /// Puts what is in `block` in the place of `statement`, if nothing changes by that.
    fn dissolve(&mut self, view: &View, statement: &SyntaxNode, block: &ast::BlockExpr) -> bool {
        // A macro's text may be more than the statements of its rule.
        let Some(outer) = statement.parent().filter(|it| view.range_of(it).is_some()) else {
            return false;
        };
        let is_plain = block.modifier().is_none() && block.label().is_none();
        let Some(inner) = block
            .stmt_list()
            .filter(|_| is_plain && outer.kind() == SyntaxKind::STMT_LIST)
        else {
            return false;
        };

        let text = self.source.text;
        let place = view
            .range_of(inner.syntax())
            .expect("the block is in the file");
        let content = &text[place.start + 1..place.end - 1];
        let start = place.start + 1 + (content.len() - content.trim_start().len());
        let content = start..start + content.trim().len();
        let whole = view
            .range_of(statement)
            .expect("the statement is in the file");

        let ends =
            inner.statements().last().is_some_and(|it| is_end(&it)) && inner.tail_expr().is_none();
        let is_last =
            layout::next_code(statement).is_none_or(|it| it.kind() == SyntaxKind::R_CURLY);
        let is_only = outer.children().count() == 1;
        let names_nothing = inner.statements().all(|it| matches!(it, Stmt::ExprStmt(_)));
        let has_items = inner.statements().any(|it| matches!(it, Stmt::Item(_)));
        let is_same = is_only || (names_nothing || ((is_last || ends) && !has_items));
        if !is_same {
            return false;
        }
        if content.is_empty() {
            self.delete(removal(self.source, view, statement, false));
            return true;
        }

        let mut parts = vec![Part::Copy(content.clone())];
        let has_semicolon = statement
            .last_token()
            .is_some_and(|it| it.kind() == SyntaxKind::SEMICOLON);
        if inner
            .tail_expr()
            .is_some_and(|it| (!is_last || has_semicolon) && !it.is_block_like())
        {
            parts.push(Part::Text(";".to_owned()));
        }
        self.dedent(&whole, &content);
        self.replace(whole.clone(), parts);
        if ends && !is_last {
            // The rest can't be reached.
            let end = view.range_of(&outer).expect("the list is in the file").end - 1;
            let end = text[..end].trim_end_matches([' ', '\t']).len();
            let rest = whole.end..end.max(whole.end);
            self.delete(vec![rest]);
            self.edits.push(Edit::insert(whole.end, "\n"));
        }
        true
    }

    /// Moves the lines of `part` to the indent of `whole`.
    fn dedent(&mut self, whole: &Range<usize>, part: &Range<usize>) {
        let indent = layout::indent(self.source.text, whole.start).len();
        self.edits.extend(layout::moved(self.source, part, indent));
    }
}

/// What an item or a statement is called.
fn name(node: &SyntaxNode) -> Option<String> {
    node.children().find_map(|it| match it.kind() {
        SyntaxKind::NAME => Some(it.text().to_string()),
        SyntaxKind::IDENT_PAT => ast::IdentPat::cast(it)?.name().map(|it| it.to_string()),
        _ => None,
    })
}

/// The statement or the item that an expression is, if it is a whole one.
fn statement(node: &SyntaxNode) -> Option<SyntaxNode> {
    let parent = node.parent()?;
    match parent.kind() {
        SyntaxKind::EXPR_STMT => Some(parent),
        SyntaxKind::STMT_LIST
        | SyntaxKind::SOURCE_FILE
        | SyntaxKind::ITEM_LIST
        | SyntaxKind::ASSOC_ITEM_LIST => Some(node.clone()),
        _ => None,
    }
}

fn block_of(statement: &SyntaxNode) -> Option<ast::BlockExpr> {
    match ast::ExprStmt::cast(statement.clone())?.expr()? {
        ast::Expr::BlockExpr(block) => Some(block),
        _ => None,
    }
}

/// The value of a block that has nothing else, not even a comment.
fn only_value(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let list = block.stmt_list()?;
    let value = list
        .tail_expr()
        .filter(|_| block.modifier().is_none() && block.label().is_none())?;
    let is_other = |it: &Element| match it {
        NodeOrToken::Node(node) => node != value.syntax(),
        NodeOrToken::Token(token) => token.kind() == SyntaxKind::COMMENT,
    };
    (!list.syntax().children_with_tokens().any(|it| is_other(&it))).then_some(value)
}

/// Whether nothing after it runs.
fn is_end(statement: &Stmt) -> bool {
    let Stmt::ExprStmt(statement) = statement else {
        return false;
    };
    matches!(
        statement.expr(),
        Some(ast::Expr::ReturnExpr(_) | ast::Expr::BreakExpr(_) | ast::Expr::ContinueExpr(_))
    )
}

/// Whether it does nothing but give its value.
fn is_pure(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::PathExpr(_) | ast::Expr::Literal(_) => true,
        ast::Expr::FieldExpr(field) => field.expr().is_some_and(|it| is_pure(&it)),
        ast::Expr::ParenExpr(inner) => inner.expr().is_some_and(|it| is_pure(&it)),
        ast::Expr::PrefixExpr(prefix) => {
            prefix.op_kind() == Some(UnaryOp::Not) && prefix.expr().is_some_and(|it| is_pure(&it))
        }
        ast::Expr::BinExpr(both) => {
            let is_simple = matches!(
                both.op_kind(),
                Some(BinaryOp::LogicOp(_) | BinaryOp::CmpOp(_))
            );
            is_simple
                && [both.lhs(), both.rhs()]
                    .into_iter()
                    .flatten()
                    .all(|it| is_pure(&it))
        }
        _ => false,
    }
}

#[cfg(test)]
mod test;
