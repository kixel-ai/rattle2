//! `snek inspect wide`: which functions Rattle has proved only for pointers of 64 bits.

use anyhow::{Context, Result, ensure};
use rattle_ir::syntax::Program;
use rattle_lower::mono::effects::Wide;
use std::collections::BTreeSet;

/// What the pinned standard library has for 64 bits only. `docs/proving.md` says how it was found.
pub const CATALOG: &str = include_str!("wide_catalog.txt");

const CRATES: &str = "# Functions by crate, and whether";
const WIDE: &str = "# Those that hold only at 64 bits";

/// What the standard library's own proofs say of its functions.
pub struct Catalog {
    crates: BTreeSet<String>,
    /// The functions that need 64 bits, each with dashes in its path but for that after its crate.
    wide: BTreeSet<String>,
}

/// The functions of a program that need 64 bits.
pub struct Found {
    /// How many functions there are, and how many of them are the library's.
    all: usize,
    library: usize,
    wide: BTreeSet<String>,
}

/// The second word of each line between a title and the next one.
fn section(text: &str, title: &str) -> Result<BTreeSet<String>> {
    let mut lines = text.lines().skip_while(|it| !it.starts_with(title));
    lines
        .next()
        .with_context(|| format!("the catalog has no `{title}`"))?;
    let own = lines.take_while(|it| !it.starts_with("# "));
    let own = own.filter(|it| !it.is_empty()).map(|it| {
        let word = it.split_whitespace().nth(1);
        Ok(word
            .with_context(|| format!("no rule for `{it}` in the catalog"))?
            .to_owned())
    });
    own.collect()
}

impl Catalog {
    pub fn read(text: &str) -> Result<Catalog> {
        let mut crates = section(text, CRATES)?;
        // It is the library's too, and has nothing to list.
        crates.insert("global".into());
        crates.insert("arena".into());
        Ok(Catalog {
            crates,
            wide: section(text, WIDE)?,
        })
    }

    /// Fails if the program's own MIR says something else of the library.
    pub fn check(&self, program: &Program) -> Result<Found> {
        let functions = program.functions.iter();
        let own = Wide::new(program);
        let wide = functions.filter(|it| own.needs_64_bits(it.1));
        let wide: BTreeSet<String> = wide.map(|it| it.0.clone()).collect();
        let is_library = |path: &&String| {
            let own = path.split("::").next();
            own.is_some_and(|it| self.crates.contains(it))
        };
        let library: Vec<&String> = program.functions.keys().filter(is_library).collect();
        for path in &library {
            let written = path.replace("::", "-").replacen('-', "::", 1);
            let is_listed = self.wide.contains(&written);
            ensure!(
                is_listed == wide.contains(*path),
                "the catalog says that {path} {}, and its MIR says that it {}",
                needs(is_listed),
                needs(!is_listed),
            );
        }
        Ok(Found {
            all: program.functions.len(),
            library: library.len(),
            wide,
        })
    }
}

fn needs(is_wide: bool) -> &'static str {
    match is_wide {
        true => "needs 64 bits",
        false => "doesn't need 64 bits",
    }
}

impl Found {
    pub fn text(&self, name: &str) -> String {
        let Found { all, library, wide } = self;
        let mut text = format!(
            "{name}: {all} functions, {library} of the library, {} only for 64 bits\n",
            wide.len()
        );
        for it in wide {
            text += &format!("  {it}\n");
        }
        text
    }
}

#[cfg(test)]
mod test;
