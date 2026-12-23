//! In native Rattle `as` has to be exact, and in Rust it truncates, saturates or rounds. For each cast that Rattle can't
//! prove exact, we write out what Rust's does. All `as` that is left or new still has to be exact, so one that we get
//! wrong or miss is an open goal.

use crate::edit::{Edit, Part};
use crate::log::{self, Problem};
use crate::view::{Source, View, line};
use crate::{Outcome, files};
use ra_ap_syntax::ast::{self, AstNode};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum From {
    Unsigned,
    Signed,
    /// It has the 64 bits of an `i64`.
    I64,
    Float,
}

/// Reads a goal, like `FitsUnsigned (int_sort u8) args.x`: what the number is, and the type that it has to fit.
fn read(goal: &str) -> Result<(From, String), String> {
    let sort = |text: &str| {
        let text = text.strip_prefix('(')?;
        let (inside, rest) = text.split_once(')')?;
        let name = inside
            .strip_prefix("int_sort ")
            .or_else(|| inside.strip_prefix("sort_of target ty_"))?;
        Some((name.to_owned(), rest.trim_start().to_owned()))
    };
    if goal.ends_with("< (address_space target)") {
        return Err(
            "it has to fit a `usize`, which may have 32 bits unless the crate has `#![targets(..)]`"
                .to_owned(),
        );
    }
    if let Some(bits) = goal
        .rsplit_once(" < (2 ^ ")
        .and_then(|it| it.1.strip_suffix(')'))
    {
        return Ok((From::Unsigned, format!("u{bits}")));
    }
    if let Some((to, _)) = goal.strip_prefix("FitsUnsigned ").and_then(sort) {
        return Ok((From::Signed, to));
    }
    if let Some((to, number)) = goal.strip_prefix("InRange ").and_then(sort) {
        return Ok((
            if number.starts_with("(pos ") {
                From::Unsigned
            } else {
                From::Signed
            },
            to,
        ));
    }
    if let Some(rest) = goal.strip_prefix("(converted exactly ") {
        let float = |text: &str| {
            let text = text.strip_prefix("(floats (plain_float binary")?;
            let (bits, rest) = text.split_once("))")?;
            Some((format!("f{bits}"), rest.trim_start().to_owned()))
        };
        if let Some((_, rest)) = float(rest)
            && let Some((to, _)) = sort(&rest).or_else(|| float(&rest))
        {
            return Ok((From::Float, to));
        }
        if let Some((from, rest)) = sort(rest)
            && let Some((to, _)) = float(&rest)
        {
            return match (from.as_str(), to.as_str()) {
                ("i64", "f64") => Ok((From::I64, to)),
                _ => Err(format!(
                    "Rattle has no function that rounds an {from} to an {to}"
                )),
            };
        }
    }
    Err(format!("we don't know the goal `{goal}`"))
}

/// What goes before and after the number.
fn form(from: From, to: &str) -> Option<(String, String)> {
    let mask = |bits: &str| match bits {
        "8" => Some("0xff"),
        "16" => Some("0xffff"),
        "32" => Some("0xffff_ffff"),
        "64" => Some("0xffff_ffff_ffff_ffff"),
        _ => None,
    };
    let both = |before: &str, after: String| Some((before.to_owned(), after));
    match (from, to.split_at_checked(1)?) {
        (From::Float, _) => both(
            &format!("std::num::casts::FloatCast::<{to}>::cast("),
            ")".into(),
        ),
        (From::I64, _) => both(&format!("{to}::rounded_from("), ")".into()),
        (From::Unsigned, ("i", "size")) => both("(", " as usize).cast_signed()".into()),
        (From::Unsigned, ("i", "128")) => both("(", " as u128).cast_signed()".into()),
        (From::Unsigned, ("u", bits)) => both("(", format!(" & {}) as {to}", mask(bits)?)),
        (From::Unsigned, ("i", bits)) => both(
            "((",
            format!(" & {}) as u{bits}).cast_signed()", mask(bits)?),
        ),
        (From::Signed, ("u", "size")) => both("(", " as isize).cast_unsigned()".into()),
        (From::Signed, ("u", "64")) => both("(", " as i64).cast_unsigned()".into()),
        (From::Signed, ("u", "128")) => both("(", " as i128).cast_unsigned()".into()),
        (From::Signed, ("u", bits)) => both(
            "((",
            format!(" as i64).cast_unsigned() & {}) as {to}", mask(bits)?),
        ),
        // One to `i64` is from an `i128`, which the form itself would have to cast to `i64`.
        (From::Signed, ("i", bits @ ("8" | "16" | "32"))) => both(
            "(((",
            format!(
                " as i64).cast_unsigned() & {}) as u{bits}).cast_signed()",
                mask(bits)?
            ),
        ),
        _ => None,
    }
}

/// The casts to this type that start on a line, or else those that go over it.
fn casts<'a>(source: &'a Source, number: usize, to: &str) -> Vec<(&'a View, ast::CastExpr)> {
    let mut found = Vec::new();
    for view in &source.views {
        for it in view.nodes().filter_map(ast::CastExpr::cast) {
            let range = view
                .range_of(it.syntax())
                .expect("a view gives nodes of the file");
            let lines = line(source.text, range.start)..=line(source.text, range.end);
            if it.ty().is_some_and(|it| it.syntax().text() == to) && lines.contains(&number) {
                found.push((*lines.start() == number, view, it));
            }
        }
    }
    let is_any_first = found.iter().any(|it| it.0);
    found
        .into_iter()
        .filter(|it| it.0 || !is_any_first)
        .map(|(_, view, it)| (view, it))
        .collect()
}

/// The edits for one file, and what is left.
fn fixes(source: &Source, problems: &[&Problem]) -> (Vec<Edit>, Vec<(usize, String)>) {
    let (mut wanted, mut left): (BTreeMap<(usize, String), Vec<From>>, _) =
        (BTreeMap::new(), Vec::new());
    // `cast-result`, `cast-result-2` and so on.
    let goals = problems
        .iter()
        .flat_map(|it| &it.goals)
        .filter(|it| it.0.starts_with("cast-result"));
    for (_, line, goal) in goals {
        match read(goal) {
            Ok((from, to)) => wanted.entry((*line, to)).or_default().push(from),
            Err(why) => left.push((*line, why)),
        }
    }

    let mut edits: Vec<Edit> = Vec::new();
    for ((number, to), from) in wanted {
        let casts = casts(source, number, &to);
        // A goal has its line, but not its column. So it is clear only if all casts to its type there have the same.
        let is_clear = casts.len() == from.len() && from.iter().all(|it| *it == from[0]);
        let Some((before, after)) = form(from[0], &to).filter(|_| is_clear) else {
            left.push((
                number,
                match casts.len() {
                    0 => format!(
                        "there is no `as {to}` here, so it may be in a macro or have an alias"
                    ),
                    _ if is_clear => {
                        format!("we have no form for a cast to {to} that loses something")
                    }
                    count => format!(
                        "{} of {count} casts to {to} lose something, so give each its own line",
                        from.len()
                    ),
                },
            ));
            continue;
        };
        for (view, cast) in casts {
            let range = view
                .range_of(cast.syntax())
                .expect("a view gives nodes of the file");
            let number = cast
                .expr()
                .and_then(|it| view.range_of(it.syntax()))
                .expect("a cast has a number");
            let parts = vec![
                Part::Text(before.clone()),
                Part::Copy(number),
                Part::Text(after.clone()),
            ];
            edits.push(Edit {
                range,
                parts,
                is_tidy: false,
            });
        }
    }
    (edits, left)
}

pub fn run(folder: &Path, log: &str) -> Result<Outcome, String> {
    let problems = log::problems(log, &log::crate_of(folder)?);
    files::change(folder, |path, source| {
        let here: Vec<_> = problems
            .iter()
            .filter(|it| log::is_file(&it.place, folder, path))
            .collect();
        let (edits, left) = fixes(source, &here);
        Ok((
            edits,
            left.into_iter()
                .map(|(line, it)| format!("{}:{line}: {it}", path.display()))
                .collect(),
        ))
    })
}

#[cfg(test)]
mod test;
