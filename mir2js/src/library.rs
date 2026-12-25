//! The package that all others import: Rattle's `Vec` and `String`, the runtime, and what turns a value into JavaScript's own.
//!
//! It is translated from its MIR as any crate is. Other packages import the functions in its `link.ts` where they would have the
//! same ones, so a page has one of each. Their names have a hash of all that the package does, so that a package written with
//! another one doesn't load.

use crate::config::{HEAD, manifest};
use crate::element::Element;
use crate::emit::{Emitter, Shared};
use crate::runtime;
use rattle_ir::plant;
use rattle_ir::proof::hash_of;
use rattle_ir::types::Result;
use std::collections::BTreeSet;
use std::fmt::Write;

/// What every other package takes from the library, by a name that only this version has.
const VERSION: &str = "VERSION";

/// Those that aren't of a `Vec`.
const CONVERSIONS: &str = "\
/** A `String` of the same text. It throws for half of a surrogate pair, which no UTF-8 has. */
export const RattleString_from_js: (text: string) => rs.RattleString = rs.fromString;

/** The text as a string of JavaScript's. */
export const RattleString_to_js: (text: rs.RattleStringRef) => string = rs.toString;

";

/// The functions between a wide integer and a `bigint`.
fn integers() -> String {
    let mut text = String::new();
    for (name, bits, is_signed) in [
        ("u64", 64, false),
        ("usize", 64, false),
        ("i64", 64, true),
        ("isize", 64, true),
        ("u128", 128, false),
        ("i128", 128, true),
    ] {
        let _ = write!(
            text,
            "\n/** A `{name}` of this value. It throws if there is none. A number up to 2^53 - 1 in magnitude is one already. */\n\
             export const {name}_from_js = (value: bigint): rs.Wide => rs.fromBigInt(value, {bits}, {is_signed});\n\n\
             /** The value as a `bigint`. */\n\
             export const {name}_to_js: (value: rs.Wide) => bigint = rs.toBigInt;\n"
        );
    }
    text
}

/// What the package has for others.
pub struct Text {
    runtime: Vec<(String, String)>,
    link: String,
    hash: String,
    /// All that others can import, and what the package's own exports do.
    names: BTreeSet<String>,
}

impl Text {
    pub fn new(emitter: &Emitter, is_debug: bool) -> Result<Text> {
        let shared: &Shared = emitter.shared.as_ref().ok_or("the library isn't written")?;
        let runtime = runtime::files(is_debug);
        let link = format!(
            "// Written by mir2js. Don't edit it.\n\n\
             // The functions behind the exports, for the other packages that mir2js wrote with this one. The end of each name is a hash\n\
             // of this package, so one that was written with another doesn't load.\n\nimport * as rs from \"./rs.ts\";\n\n{}\n{}\n",
            shared.constants,
            shared.text.trim_end()
        );
        let mut all = link.clone();
        for (name, text) in &runtime {
            let _ = write!(all, "{name}\n{text}");
        }
        let names = shared.names().into_iter().map(str::to_string);
        Ok(Text {
            runtime,
            hash: plant!(hash_of(all.as_bytes()), "js-same-hash" => "0".repeat(64))[..8].into(),
            link,
            names: names.collect(),
        })
    }

    /// The lines that import the runtime and these functions, from a package beside this one. One that takes no function still
    /// asks for this version, whose runtime it has.
    pub fn imports(&self, library: &str, taken: &BTreeSet<String>) -> String {
        let mut names = taken.clone();
        names.insert(VERSION.into());
        // Bun leaves out an import that TypeScript doesn't use.
        self.import(&format!("../{library}"), &names) + &format!("\n{VERSION};\n")
    }

    fn import(&self, folder: &str, taken: &BTreeSet<String>) -> String {
        let hash = &self.hash;
        let names: Vec<String> = taken
            .iter()
            .map(|it| format!("{it}_{hash} as {it}"))
            .collect();
        let mut text = format!("import * as rs from \"{folder}/rs.ts\";\n");
        if !names.is_empty() {
            let names = names.join(", ");
            let _ = writeln!(text, "import {{ {names} }} from \"{folder}/link.ts\";");
        }
        text
    }

    /// What a program that uses the package sees.
    pub fn index(&self, shells: &str, elements: &[Element]) -> String {
        let mut text = format!(
            "{HEAD}{}\nexport type {{ RattleString, RattleStringRef, RattleStringRefMut, Vec, VecRef, VecRefMut, Wide }} from \"./rs.ts\";\n\n{shells}",
            self.import(".", &self.names)
        );
        for element in elements {
            text += &element.conversions();
        }
        text + CONVERSIONS + &integers()
    }

    pub fn files(&self, name: &str, index: String) -> Vec<(String, String)> {
        let hash = &self.hash;
        let names: Vec<String> = [VERSION]
            .into_iter()
            .chain(self.names.iter().map(|it| &**it))
            .map(|it| format!("{it} as {it}_{hash}"))
            .collect();
        let link = format!(
            "{}\nconst {VERSION} = true;\n\nexport {{ {} }};\n",
            self.link,
            names.join(", ")
        );
        let mut files = self.runtime.clone();
        files.push(("link.ts".into(), link));
        files.push(("index.ts".into(), index));
        files.push(("package.json".into(), manifest(name)));
        files
    }
}
