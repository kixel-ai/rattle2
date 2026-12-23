//! What goes with a node when it goes: its comments, its comma, its lines.

use crate::edit::Edit;
use crate::view::{Element, Source, View};
use ra_ap_syntax::{NodeOrToken, SyntaxKind, SyntaxNode};
use std::ops::Range;

/// The node that an attribute is on.
pub fn host(attribute: &SyntaxNode) -> SyntaxNode {
    let mut host = attribute.parent().expect("an attribute is on something");
    // An expression has its attributes in its first part.
    while let Some(parent) = host.parent()
        && parent.text_range().start() == host.text_range().start()
        && parent.kind() != SyntaxKind::SOURCE_FILE
    {
        host = parent;
    }
    host
}

pub fn is_comment(element: &Element) -> bool {
    matches!(
        element.kind(),
        SyntaxKind::COMMENT | SyntaxKind::DOC_COMMENT
    )
}

pub fn is_space(element: &Element) -> bool {
    element.kind() == SyntaxKind::WHITESPACE
}

/// A comment that is for the item after it, on whichever line that is.
fn is_doc(comment: &str) -> bool {
    comment.starts_with("///") && !comment.starts_with("////")
}

/// A comment that must stay in any file.
pub fn is_notice(comment: &str) -> bool {
    ["Copyright", "copyright", "SPDX", "Licensed under", "(c)"]
        .iter()
        .any(|it| comment.contains(it))
}

/// The next element that is code.
pub fn next_code(node: &SyntaxNode) -> Option<Element> {
    let mut next = node.next_sibling_or_token();
    while let Some(element) = &next
        && (is_space(element) || is_comment(element))
    {
        next = element.next_sibling_or_token();
    }
    next
}

pub fn line_start(text: &str, position: usize) -> usize {
    text[..position].rfind('\n').map_or(0, |it| it + 1)
}

fn line_end(text: &str, position: usize) -> usize {
    text[position..]
        .find('\n')
        .map_or(text.len(), |it| position + it)
}

/// Whether only space is before it on its line.
pub fn starts_line(text: &str, position: usize) -> bool {
    text[line_start(text, position)..position].trim().is_empty()
}

pub fn indent(text: &str, position: usize) -> &str {
    let line = &text[line_start(text, position)..];
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// The lines of `range` if nothing else is on them, with a comment after it. Else `range` and the space at its side.
pub fn lines(text: &str, range: Range<usize>) -> Range<usize> {
    let (start, end) = (line_start(text, range.start), line_end(text, range.end));
    let rest = text[range.end..end].trim();
    let ends_line = rest.is_empty() || rest.starts_with("//") && !is_doc(rest);
    match (starts_line(text, range.start), ends_line) {
        (true, true) => start..(end + 1).min(text.len()),
        (false, true) => {
            let before = text[..range.start].trim_end_matches([' ', '\t']).len();
            before..range.end + text[range.end..end].trim_end().len()
        }
        (_, false) => {
            let space = text[range.end..end].len() - text[range.end..end].trim_start().len();
            range.start..range.end + space
        }
    }
}

/// The comments right above a node, where they aren't in it: `range` starts at the first.
fn with_comments_above(
    source: &Source,
    view: &View,
    node: &SyntaxNode,
    mut range: Range<usize>,
) -> Range<usize> {
    let mut before = node.prev_sibling_or_token();
    while let Some(element) = before {
        let Some(place) = view.range(element.text_range()) else {
            break;
        };
        let text = &source.text[place.clone()];
        if is_comment(&element) && starts_line(source.text, place.start) && !is_notice(text) {
            range.start = place.start;
        } else if !is_space(&element) || text.matches('\n').count() > 1 {
            break;
        }
        before = element.prev_sibling_or_token();
    }
    range
}

/// The elements of a node, but for a comment that is after the one before it on its line.
fn own_children(source: &Source, view: &View, node: &SyntaxNode) -> Vec<Element> {
    let is_other = |it: &Element| {
        let is_after =
            |it: Range<usize>| !starts_line(source.text, it.start) && !is_doc(&source.text[it]);
        is_space(it) || is_comment(it) && view.range(it.text_range()).is_some_and(is_after)
    };
    node.children_with_tokens().skip_while(is_other).collect()
}

/// Whether there are comments above the code of a node.
pub fn has_comments(source: &Source, view: &View, node: &SyntaxNode) -> bool {
    let is_before_code =
        |it: &&Element| is_space(it) || is_comment(it) || it.kind() == SyntaxKind::ATTR;
    if own_children(source, view, node)
        .iter()
        .take_while(is_before_code)
        .any(is_comment)
    {
        return true;
    }
    let above = node
        .prev_sibling_or_token()
        .filter(is_space)
        .and_then(|it| it.prev_sibling_or_token());
    let place = above
        .filter(is_comment)
        .and_then(|it| view.range(it.text_range()));
    place.is_some_and(|it| starts_line(source.text, it.start))
}

/// The parts to delete so that a node goes, with its attributes, its comments, its comma and its lines.
pub fn removal(
    source: &Source,
    view: &View,
    node: &SyntaxNode,
    keeps_comments: bool,
) -> Vec<Range<usize>> {
    let Some(mut range) = view.range_of(node) else {
        return Vec::new();
    };
    let children = own_children(source, view, node);
    let place = |it: &Element| {
        view.range(it.text_range())
            .expect("it is in a node of the file")
    };
    range.start = children.first().map_or(range.start, |it| place(it).start);
    let is_in_list = node.parent().is_some_and(|it| has_commas(it.kind()));
    if is_in_list
        && let Some(NodeOrToken::Token(comma)) = next_code(node)
        && comma.kind() == SyntaxKind::COMMA
        && let Some(comma) = view.range(comma.text_range())
    {
        range.end = comma.end;
    } else if is_in_list && !starts_line(source.text, range.start) {
        // The last one of a list on one line.
        let before = source.text[..range.start].trim_end();
        range.start = before.strip_suffix(',').map_or(range.start, str::len);
    }

    let holds_notice = children
        .iter()
        .any(|it| is_comment(it) && is_notice(&source.text[place(it)]));
    if !keeps_comments && !holds_notice {
        let range = with_comments_above(source, view, node, range);
        return vec![lines(source.text, range)];
    }

    let mut parts = Vec::new();
    for child in &children {
        if is_comment(child) && (keeps_comments || is_notice(&source.text[place(child)])) {
            continue;
        }
        if child.kind() == SyntaxKind::ATTR || is_comment(child) {
            parts.push(lines(source.text, place(child)));
        } else if !is_space(child) {
            parts.push(lines(source.text, place(child).start..range.end));
            break;
        }
    }
    parts
}

fn has_commas(kind: SyntaxKind) -> bool {
    use SyntaxKind::*;
    matches!(
        kind,
        ARG_LIST
            | ARRAY_EXPR
            | GENERIC_ARG_LIST
            | GENERIC_PARAM_LIST
            | MATCH_ARM_LIST
            | PARAM_LIST
            | RECORD_EXPR_FIELD_LIST
            | RECORD_FIELD_LIST
            | RECORD_PAT_FIELD_LIST
            | SLICE_PAT
            | TUPLE_EXPR
            | TUPLE_FIELD_LIST
            | TUPLE_PAT
            | TUPLE_STRUCT_PAT
            | TUPLE_TYPE
            | USE_TREE_LIST
            | VARIANT_LIST
    )
}

/// Moves the lines of a part so that they fit a line with this indent. Lines in a string or a comment stay.
pub fn moved(source: &Source, part: &Range<usize>, indent: usize) -> Vec<Edit> {
    let old = self::indent(source.text, part.start).len();
    let tokens = source
        .file()
        .root
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token);
    let spaces = tokens
        .filter(|it| it.kind() == SyntaxKind::WHITESPACE)
        .map(|it| Range::<usize>::from(it.text_range()));
    let spaces = spaces.filter(|it| part.start <= it.start && it.end <= part.end);
    let edit = |space: Range<usize>| {
        let line = space.start + source.text[space.clone()].rfind('\n')? + 1;
        if indent > old {
            Some(Edit::insert(space.end, " ".repeat(indent - old)))
        } else {
            Some(Edit::delete(line..(line + old - indent).min(space.end)))
        }
    };
    if indent == old {
        Vec::new()
    } else {
        spaces.filter_map(edit).collect()
    }
}

#[cfg(test)]
mod test;
