//! Changes to a text. All that they don't name stays byte for byte.

use std::cmp::Reverse;
use std::fmt;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Text(String),
    /// A part of the old text, with the edits that are in it.
    Copy(Range<usize>),
}

/// Puts `parts` in place of `range`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub range: Range<usize>,
    pub parts: Vec<Part>,
    /// Whether to close the gap of blank lines that it leaves.
    pub is_tidy: bool,
}

impl Edit {
    pub fn delete(range: Range<usize>) -> Self {
        Edit {
            range,
            parts: Vec::new(),
            is_tidy: false,
        }
    }

    pub fn replace(range: Range<usize>, text: impl Into<String>) -> Self {
        Edit {
            range,
            parts: vec![Part::Text(text.into())],
            is_tidy: false,
        }
    }

    pub fn insert(position: usize, text: impl Into<String>) -> Self {
        Edit::replace(position..position, text)
    }

    pub fn tidy(mut self) -> Self {
        self.is_tidy = true;
        self
    }

    fn is_deletion(&self) -> bool {
        self.parts.is_empty()
    }
}

/// Two edits that overlap, and neither is inside the other.
#[derive(Debug, PartialEq, Eq)]
pub struct Clash {
    pub first: Range<usize>,
    pub second: Range<usize>,
}

impl fmt::Display for Clash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "two edits overlap: {:?} and {:?}",
            self.first, self.second
        )
    }
}

/// An edit inside another one counts only if that one copies it.
pub fn apply(text: &str, edits: Vec<Edit>) -> Result<String, Clash> {
    if edits.is_empty() {
        return Ok(text.to_owned());
    }
    let edits = in_order(edits);
    let all: Vec<&Edit> = edits.iter().collect();
    let mut out = Output {
        text: String::with_capacity(text.len()),
        gaps: Vec::new(),
    };
    render(text, 0..text.len(), &all, &mut out)?;
    Ok(out.tidied())
}

/// Sorts them, each before those inside it. Deletions that overlap become one.
fn in_order(mut edits: Vec<Edit>) -> Vec<Edit> {
    edits.sort_by_key(|it| (it.range.start, !it.range.is_empty(), Reverse(it.range.end)));
    let mut kept: Vec<Edit> = Vec::with_capacity(edits.len());
    let mut last_deletion: Option<usize> = None;
    for edit in edits {
        if edit.is_deletion() {
            if let Some(index) = last_deletion
                && edit.range.start < kept[index].range.end
            {
                let last = &mut kept[index];
                last.range.end = last.range.end.max(edit.range.end);
                last.is_tidy |= edit.is_tidy;
                continue;
            }
            last_deletion = Some(kept.len());
        }
        if kept.last() != Some(&edit) {
            kept.push(edit);
        }
    }
    kept
}

struct Output {
    text: String,
    /// Where a tidy edit was.
    gaps: Vec<usize>,
}

fn render(text: &str, range: Range<usize>, edits: &[&Edit], out: &mut Output) -> Result<(), Clash> {
    let (mut position, mut index) = (range.start, 0);
    while let Some(&edit) = edits.get(index) {
        let mut after = index + 1;
        while let Some(inner) = edits.get(after)
            && inner.range.start < edit.range.end
        {
            if inner.range.end > edit.range.end {
                return Err(Clash {
                    first: edit.range.clone(),
                    second: inner.range.clone(),
                });
            }
            after += 1;
        }

        out.text.push_str(&text[position..edit.range.start]);
        for part in &edit.parts {
            match part {
                Part::Text(new) => out.text.push_str(new),
                Part::Copy(copied) => {
                    let inside = edits_in(copied, &edits[index + 1..after])?;
                    render(text, copied.clone(), &inside, out)?;
                }
            }
        }
        if edit.is_tidy {
            out.gaps.push(out.text.len());
        }
        (position, index) = (edit.range.end, after);
    }
    out.text.push_str(&text[position..range.end]);
    Ok(())
}

fn edits_in<'a>(range: &Range<usize>, edits: &[&'a Edit]) -> Result<Vec<&'a Edit>, Clash> {
    let mut inside = Vec::new();
    for &edit in edits {
        let Range { start, end } = edit.range;
        if range.start <= start && end <= range.end {
            inside.push(edit);
        } else if start < range.end
            && range.start < end
            && !(start <= range.start && range.end <= end)
        {
            return Err(Clash {
                first: range.clone(),
                second: edit.range.clone(),
            });
        }
    }
    Ok(inside)
}

impl Output {
    /// At each gap, leaves at most one blank line, and none at the start or the end of a block.
    fn tidied(self) -> String {
        let bytes = self.text.as_bytes();
        let (mut out, mut position) = (String::with_capacity(bytes.len()), 0);
        for &gap in &self.gaps {
            let is_blank = |byte: &u8| matches!(byte, b' ' | b'\t' | b'\n' | b'\r');
            let start = bytes[..gap]
                .iter()
                .rposition(|it| !is_blank(it))
                .map_or(0, |it| it + 1);
            let end = bytes[gap..]
                .iter()
                .position(|it| !is_blank(it))
                .map_or(bytes.len(), |it| gap + it);
            if start < position {
                continue;
            }
            let space = &self.text[start..end];
            let lines = space.matches('\n').count();
            let most = match (bytes[..start].last(), bytes.get(end)) {
                (None, _) => 0,
                (Some(b'{' | b'(' | b'['), _) | (_, None | Some(b'}' | b')' | b']')) => 1,
                _ => 2,
            };
            if lines > most {
                out.push_str(&self.text[position..start]);
                out.push_str(&"\n".repeat(most));
                out.push_str(&space[space.rfind('\n').map_or(0, |it| it + 1)..]);
                position = end;
            }
        }
        out.push_str(&self.text[position..]);
        out
    }
}

#[cfg(test)]
mod test;
