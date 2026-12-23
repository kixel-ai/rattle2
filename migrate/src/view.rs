//! The syntax trees of a file: its own, and one for each text in a macro that reads as Rust.
//!
//! A macro's call or rules are only tokens in the file's tree. So that each pass sees the code there too, that
//! text is parsed by itself, in a frame that makes a file of it (`fn f(){f(` .. `)}` for arguments). In a macro's
//! rules, `$name` stands for a name of the same length, and a repetition for one turn of it. So each node of any
//! tree has its place in the file.

use ra_ap_syntax::ast::{self, AstNode};
use ra_ap_syntax::{
    Edition, NodeOrToken, SourceFile, SyntaxKind, SyntaxNode, SyntaxToken, TextRange, TextSize,
};
use std::collections::HashMap;
use std::ops::Range;

pub const EDITION: Edition = Edition::Edition2024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    File,
    /// In a macro's call.
    Call,
    /// In a macro's rules.
    Rules,
}

pub struct View {
    pub root: SyntaxNode,
    pub place: Place,
    /// The part of the tree that is in the file.
    inner: Range<usize>,
    /// Where that part starts in the file.
    start: usize,
}

impl View {
    /// Where the node or token is in the file. It gives `None` for the frame.
    pub fn range(&self, range: TextRange) -> Option<Range<usize>> {
        let (start, end) = (usize::from(range.start()), usize::from(range.end()));
        let is_inside = self.inner.start <= start && end <= self.inner.end;
        is_inside
            .then(|| self.start + start - self.inner.start..self.start + end - self.inner.start)
    }

    pub fn range_of(&self, node: &SyntaxNode) -> Option<Range<usize>> {
        self.range(node.text_range())
    }

    /// The nodes that are in the file, each before those inside it.
    pub fn nodes(&self) -> impl Iterator<Item = SyntaxNode> + '_ {
        self.root
            .descendants()
            .filter(|it| self.range(it.text_range()).is_some())
    }
}

/// A place where the text isn't Rust.
#[derive(Debug, PartialEq, Eq)]
pub struct SyntaxProblem {
    pub position: usize,
    pub message: String,
}

pub struct Source<'a> {
    pub text: &'a str,
    /// The first is the file's own.
    pub views: Vec<View>,
}

impl<'a> Source<'a> {
    pub fn parse(text: &'a str) -> Result<Self, SyntaxProblem> {
        let root = parse_file(text)?;
        let mut source = Source {
            text,
            views: Vec::new(),
        };
        source.add(View {
            root,
            place: Place::File,
            inner: 0..text.len(),
            start: 0,
        });
        Ok(source)
    }

    pub fn file(&self) -> &View {
        &self.views[0]
    }

    fn add(&mut self, view: View) {
        let macros: Vec<SyntaxNode> = view.nodes().filter(|it| is_macro(it.kind())).collect();
        let (outer, place) = (self.views.len(), view.place);
        self.views.push(view);
        for node in macros {
            if let Some(call) = ast::MacroCall::cast(node.clone()) {
                let is_text = call
                    .path()
                    .is_some_and(|it| matches!(last_name(&it).as_str(), "stringify" | "cfg"));
                if !is_text && let Some(tree) = call.token_tree() {
                    self.add_text(
                        outer,
                        tree.syntax(),
                        &tree.syntax().text().to_string(),
                        place.max_call(),
                    );
                }
            } else {
                self.add_rules(outer, &node);
            }
        }
    }

    /// Adds a view of what is between a tree's brackets. `text` is that of the tree, or stands for it.
    fn add_text(&mut self, outer: usize, tree: &SyntaxNode, text: &str, place: Place) {
        let Some(range) = self.views[outer].range_of(tree) else {
            return;
        };
        if text.len() > 2 {
            self.add_piece(
                &text[1..text.len() - 1],
                range.start + 1,
                Shape::in_brackets(&text[..1]),
                place,
            );
        }
    }

    fn add_piece(&mut self, text: &str, start: usize, shapes: &[Shape], place: Place) {
        if text.trim().is_empty() {
            return;
        }
        match shapes.iter().find_map(|shape| shape.parse(text)) {
            Some((root, inner)) => self.add(View {
                root,
                place,
                inner,
                start,
            }),
            None => self.add_parts(text, start, place),
        }
    }

    /// For a text with a syntax of its own. What is between its commas and the like may still be Rust.
    fn add_parts(&mut self, text: &str, start: usize, place: Place) {
        let framed = format!("m!{{{text}\n}}");
        let Ok(file) = parse_file(&framed) else {
            return;
        };
        let Some(tree) = file.descendants().find_map(ast::TokenTree::cast) else {
            return;
        };

        let elements: Vec<_> = tree.syntax().children_with_tokens().collect();
        let elements = &elements[1..elements.len() - 1];
        for list in split(elements, &[SyntaxKind::COMMA, SyntaxKind::SEMICOLON]) {
            if self.add_part(text, start, list, place) {
                continue;
            }
            for part in split(list, &[SyntaxKind::COLON, SyntaxKind::EQ]) {
                if self.add_part(text, start, part, place) {
                    continue;
                }
                for element in part {
                    if let NodeOrToken::Node(group) = element {
                        let range = in_text(group.text_range());
                        let (open, inside) = (
                            &text[range.start..range.start + 1],
                            range.start + 1..range.end - 1,
                        );
                        let shapes = Shape::in_brackets(open);
                        self.add_piece(&text[inside.clone()], start + inside.start, shapes, place);
                    }
                }
            }
        }
    }

    /// Says whether it reads as Rust.
    fn add_part(&mut self, text: &str, start: usize, part: &[Element], place: Place) -> bool {
        let mut code = part.iter().filter(|it| !is_trivia(it.kind()));
        let Some(first) = code.next() else {
            return true;
        };
        let last = code.next_back().unwrap_or(first);
        let range = in_text(first.text_range().cover(last.text_range()));
        match Shape::PARTS
            .iter()
            .find_map(|shape| shape.parse(&text[range.clone()]))
        {
            Some((root, inner)) => {
                self.add(View {
                    root,
                    place,
                    inner,
                    start: start + range.start,
                });
                true
            }
            None => false,
        }
    }

    fn add_rules(&mut self, outer: usize, definition: &SyntaxNode) {
        let Some(rules) = definition
            .children()
            .find(|it| it.kind() == SyntaxKind::TOKEN_TREE)
        else {
            return;
        };
        // `macro_rules!` has pairs of a matcher and a text, with `=>` between them.
        let groups: Vec<SyntaxNode> = rules
            .children()
            .filter(|it| it.kind() == SyntaxKind::TOKEN_TREE)
            .collect();
        for [matcher, rule] in groups.as_chunks().0 {
            self.add_text(
                outer,
                rule,
                &without_dollars(rule, &fragments(matcher)),
                Place::Rules,
            );
        }
    }
}

pub fn line(text: &str, position: usize) -> usize {
    text[..position].matches('\n').count() + 1
}

impl Place {
    fn max_call(self) -> Self {
        if self == Place::Rules {
            Place::Rules
        } else {
            Place::Call
        }
    }
}

pub fn parse_file(text: &str) -> Result<SyntaxNode, SyntaxProblem> {
    let parse = SourceFile::parse(text, EDITION);
    match parse.errors().first() {
        None => Ok(parse.syntax_node()),
        Some(error) => {
            let position = usize::from(error.range().start()).min(text.len());
            Err(SyntaxProblem {
                position,
                message: error.to_string(),
            })
        }
    }
}

fn is_macro(kind: SyntaxKind) -> bool {
    matches!(kind, SyntaxKind::MACRO_CALL | SyntaxKind::MACRO_RULES)
}

pub fn last_name(path: &ast::Path) -> String {
    path.segment()
        .and_then(|it| it.name_ref())
        .map_or_else(String::new, |it| it.text().to_string())
}

/// Whether a token or a node of this kind is only space or a comment.
pub fn is_trivia(kind: SyntaxKind) -> bool {
    use SyntaxKind::{COMMENT, DOC_COMMENT, INNER_DOC_COMMENT, OUTER_DOC_COMMENT, WHITESPACE};
    matches!(
        kind,
        COMMENT | DOC_COMMENT | INNER_DOC_COMMENT | OUTER_DOC_COMMENT | WHITESPACE
    )
}

pub type Element = NodeOrToken<SyntaxNode, SyntaxToken>;

/// Splits at these tokens, but not at a `::`, a `==` or the like.
fn split<'a>(elements: &'a [Element], at: &[SyntaxKind]) -> Vec<&'a [Element]> {
    let is_joined = |index: usize| {
        let is_operator = |other: &Element| {
            use SyntaxKind::{
                AMP, BANG, CARET, COLON, EQ, L_ANGLE, MINUS, PERCENT, PIPE, PLUS, R_ANGLE, SLASH,
                STAR,
            };
            let kinds = [
                AMP, BANG, CARET, COLON, EQ, L_ANGLE, MINUS, PERCENT, PIPE, PLUS, R_ANGLE, SLASH,
                STAR,
            ];
            kinds.contains(&other.kind())
        };
        let before = index.checked_sub(1).and_then(|it| elements.get(it));
        matches!(elements[index].kind(), SyntaxKind::COLON | SyntaxKind::EQ)
            && (before.is_some_and(is_operator) || elements.get(index + 1).is_some_and(is_operator))
    };
    let (mut parts, mut start) = (Vec::new(), 0);
    for index in 0..elements.len() {
        if at.contains(&elements[index].kind()) && !is_joined(index) {
            parts.push(&elements[start..index]);
            start = index + 1;
        }
    }
    parts.push(&elements[start..]);
    parts
}

/// From a range in `m!{` .. `}` to one in the text.
fn in_text(range: TextRange) -> Range<usize> {
    let shifted = range - TextSize::from(3);
    usize::from(shifted.start())..usize::from(shifted.end())
}

/// What a text in a macro may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Items,
    Methods,
    Statements,
    Arguments,
    Elements,
    Fields,
    Values,
    Variants,
    Arms,
    /// A pattern, with or without its guard.
    Arm,
    Type,
}

impl Shape {
    const PARTS: &[Shape] = &[
        Shape::Arguments,
        Shape::Type,
        Shape::Arm,
        Shape::Statements,
        Shape::Items,
    ];

    fn in_brackets(open: &str) -> &'static [Shape] {
        use Shape::*;
        match open {
            "(" => &[Arguments, Elements, Statements, Items, Methods, Type, Arm],
            "[" => &[Elements, Arguments, Statements, Items, Methods, Type, Arm],
            _ => &[
                Items, Statements, Methods, Arguments, Elements, Arms, Fields, Values, Variants,
                Type, Arm,
            ],
        }
    }

    /// The tree, and where the text is in it.
    fn parse(self, text: &str) -> Option<(SyntaxNode, Range<usize>)> {
        let (before, after) = match self {
            Shape::Items => ("", ""),
            Shape::Methods => ("impl T{", "\n}"),
            Shape::Statements => ("fn f(){", "\n}"),
            Shape::Arguments => ("fn f(){f(", "\n)}"),
            Shape::Elements => ("fn f(){[", "\n]}"),
            Shape::Fields => ("struct S{", "\n}"),
            Shape::Values => ("fn f(){S{", "\n}}"),
            Shape::Variants => ("enum E{", "\n}"),
            Shape::Arms => ("fn f(){match f{", "\n}}"),
            Shape::Arm => ("fn f(){match f{", "\n=>f,}}"),
            Shape::Type => ("type T=", "\n;"),
        };
        let root = parse_file(&format!("{before}{text}{after}")).ok()?;
        Some((root, before.len()..before.len() + text.len()))
    }
}

/// The kind of each `$name:kind` in a matcher.
fn fragments(matcher: &SyntaxNode) -> HashMap<String, String> {
    let mut words = matcher
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token);
    let mut found = HashMap::new();
    while let Some(token) = words.next() {
        if token.kind() == SyntaxKind::DOLLAR
            && let Some(name) = words.next()
            && let Some(colon) = words.next()
            && colon.kind() == SyntaxKind::COLON
            && let Some(kind) = words.next()
        {
            found.insert(name.text().to_owned(), kind.text().to_owned());
        }
    }
    found
}

/// The text of a macro's rule, with names for its `$name`s and one turn of each repetition.
fn without_dollars(rule: &SyntaxNode, fragments: &HashMap<String, String>) -> String {
    let start = rule.text_range().start();
    let mut text = rule.text().to_string().into_bytes();
    let mut put = |range: TextRange, new: &str| {
        let place = Range::<usize>::from(range - start);
        let new = new.bytes().chain(std::iter::repeat(b' '));
        text[place]
            .iter_mut()
            .zip(new)
            .for_each(|(old, new)| *old = new);
    };

    for tree in rule
        .descendants()
        .filter(|it| it.kind() == SyntaxKind::TOKEN_TREE)
    {
        let elements: Vec<Element> = tree.children_with_tokens().collect();
        for (index, element) in elements.iter().enumerate() {
            if element.kind() != SyntaxKind::DOLLAR {
                continue;
            }
            match elements.get(index + 1) {
                Some(NodeOrToken::Node(group)) => {
                    put(element.text_range(), "");
                    for bracket in [group.first_token(), group.last_token()]
                        .into_iter()
                        .flatten()
                    {
                        put(bracket.text_range(), "");
                    }
                    let is_turn = |it: &Element| {
                        matches!(
                            it.kind(),
                            SyntaxKind::STAR | SyntaxKind::PLUS | SyntaxKind::QUESTION
                        )
                    };
                    let rest = &elements[(index + 2).min(elements.len())..];
                    let count = rest.iter().take(3).position(is_turn).map_or(0, |it| it + 1);
                    for sign in &rest[..count] {
                        put(sign.text_range(), "");
                    }
                }
                Some(NodeOrToken::Token(name)) => {
                    let whole = element.text_range().cover(name.text_range());
                    match fragments.get(name.text()).map(String::as_str) {
                        Some("vis") => put(whole, ""),
                        Some("lifetime") => put(element.text_range(), "'"),
                        Some("block") if name.text().len() > 1 => put(whole, "{ }"),
                        Some("block") => put(whole, "{}"),
                        Some("item") if name.text().len() > 2 => put(whole, "m!{}"),
                        Some("item") => put(whole, ""),
                        _ => put(element.text_range(), "_"),
                    }
                }
                None => {}
            }
        }
    }
    String::from_utf8(text).expect("only whole tokens are replaced")
}

#[cfg(test)]
mod test;
