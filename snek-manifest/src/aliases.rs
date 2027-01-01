use super::{BTreeMap, Deserialize};

/// The public path of each module whose items a crate exports for another, by its path in MIR. Generated bindings name the items by
/// it. Any that exist are paths, none is below another, and no two have the same public path, so that applying them has one result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(try_from = "BTreeMap<String, String>")]
pub struct Aliases(BTreeMap<String, String>);

impl TryFrom<BTreeMap<String, String>> for Aliases {
    type Error = String;

    fn try_from(all: BTreeMap<String, String>) -> Result<Self, String> {
        for (from, to) in &all {
            if !is_path(from) || !is_path(to) || from == to {
                return Err(format!("invalid alias `{from}` = `{to}`"));
            }
        }
        for (at, (one, to)) in all.iter().enumerate() {
            for (two, other) in all.iter().skip(at + 1) {
                // The shorter comes first in the map.
                if two
                    .strip_prefix(one.as_str())
                    .is_some_and(|it| it.starts_with("::"))
                {
                    return Err(format!("overlapping aliases for `{one}` and `{two}`"));
                }
                if to == other {
                    return Err(format!("`{one}` and `{two}` both have the alias `{to}`"));
                }
            }
        }
        Ok(Aliases(all))
    }
}

impl Aliases {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The paths that have one.
    pub fn sources(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// Those of both, unless they contradict each other.
    pub fn join(self, more: Self) -> Result<Self, String> {
        let mut all = self.0;
        for (from, to) in more.0 {
            if let Some(before) = all.get(&from)
                && *before != to
            {
                return Err(format!(
                    "conflicting aliases for `{from}`: `{before}` and `{to}`"
                ));
            }
            all.insert(from, to);
        }
        all.try_into()
    }

    /// Rewrites each whole path in a name, such as `Option<a::b::T>`, once.
    pub fn apply(&self, name: &str) -> String {
        let is_part = |it: char| it.is_ascii_alphanumeric() || matches!(it, '_' | '-');
        let mut found = String::with_capacity(name.len());
        let mut rest = name;
        while let Some(next) = rest.chars().next() {
            let is_start = is_part(next) && !found.ends_with(|it| is_part(it) || it == ':');
            let alias = self.0.iter().find_map(|(from, to)| {
                let after = rest.strip_prefix(from.as_str())?;
                (is_start && !after.starts_with(is_part)).then_some((after, to))
            });
            if let Some((after, to)) = alias {
                found += to;
                rest = after;
            } else {
                found.push(next);
                rest = &rest[next.len_utf8()..];
            }
        }
        found
    }
}

fn is_path(path: &str) -> bool {
    path.split("::").all(|part| {
        part.starts_with(|it: char| it.is_ascii_alphabetic() || it == '_')
            && part
                .chars()
                .all(|it| it.is_ascii_alphanumeric() || it == '_')
    })
}
