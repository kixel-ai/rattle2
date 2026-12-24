//! The package that all others import: Rattle's `Vec` and `String`, the runtime, and what turns a value into JavaScript's own.
//!
//! It is translated from its MIR as any crate is. Other packages import the functions in its `link.ts` where they would have the
//! same ones, so a page has one of each. Their names have a hash of all that the package does, so that a package written with
//! another one doesn't load.

use crate::config::{HEAD, manifest};
use crate::describe::id_of;
use crate::emit::{Emitter, Shared, array_type};
use crate::form::{Leaf, OBJECT};
use crate::runtime;
use crate::shell::{Elements, element_name};
use rattle_ir::interface::Interface;
use rattle_ir::plant;
use rattle_ir::proof::hash_of;
use rattle_ir::surface::{STRING, Surface};
use rattle_ir::syntax::{Definition, Generics, Int, Program, Repr, Ty};
use rattle_ir::types::{Id, Result, Type};
use std::collections::BTreeSet;
use std::fmt::Write;

/// The witnesses that a generic function gets for its `T: Copy`, after `T`.
const COPY: [&str; 2] = [
    "core::ops::impl-Drop-for-T",
    "core::clone::impl-Clone-for-T",
];

/// Adds the type for a value of JavaScript's own to a program. The library's functions have it only for some `T`, which the MIR of
/// a generic function doesn't name, so its definition is in no more than the crate's interface.
pub fn define(program: &mut Program, interface: &Interface) -> Result<()> {
    let shape = interface.types.get(OBJECT);
    let shape = shape.ok_or_else(|| format!("{OBJECT} isn't in the interface"))?;
    let is_number = shape.variants.is_none()
        && shape.generics.is_empty()
        && matches!(&shape.fields[..], [it] if it.ty == "u32");
    if !is_number {
        return Err(format!("{OBJECT} isn't a struct of one `u32`"));
    }
    let own = Definition {
        generics: Generics::default(),
        variants: vec![vec![Ty::Int(Int::U32)]],
        repr: Repr {
            align: 1,
            ..Repr::default()
        },
    };
    match program.definitions.get(OBJECT) {
        Some(it) if *it != own => Err(format!("{OBJECT} is another type in the MIR")),
        _ => {
            program.definitions.insert(OBJECT.into(), own);
            Ok(())
        }
    }
}

/// What every other package takes from the library, by a name that only this version has.
const VERSION: &str = "VERSION";

/// What a `Vec` can be of.
pub struct Element {
    pub id: Id,
    pub surface: Surface,
    /// Its name in `mir/calls.txt`, and in the names of the functions for it.
    pub name: String,
    pub js_name: String,
    pub is_copy: bool,
    /// What a slot has of it, if it takes one.
    leaf: Option<Leaf>,
}

impl Element {
    /// The element that `snek.toml` names.
    pub fn read(emitter: &mut Emitter, text: &str, is_copy: bool) -> Result<Element> {
        let surface = match text.rsplit_once("::") {
            _ if text == STRING => Surface::String,
            Some((_, name)) => Surface::Named {
                name: name.into(),
                lifetimes: Vec::new(),
                is_self: false,
                path: Some(text.into()),
            },
            None => Surface::parse(text)?,
        };
        let id = id_of(emitter, &surface)?;
        Ok(Element::new(emitter, id, surface, is_copy))
    }

    fn new(emitter: &Emitter, id: Id, surface: Surface, is_copy: bool) -> Element {
        let (name, js_name) = element_name(&surface);
        Element {
            id,
            surface,
            name,
            js_name,
            is_copy,
            leaf: Leaf::of(emitter.types.get(id)),
        }
    }

    /// The types that the library has no functions for, and that a crate's exports have a `Vec` of.
    pub fn own(
        emitter: &Emitter,
        elements: &Elements,
        interface: &Interface,
    ) -> Result<Vec<Element>> {
        let all = elements.own.iter();
        all.map(|(path, (id, surface))| {
            let shape = interface.types.get(path);
            let shape = shape.ok_or_else(|| format!("{path} isn't in the interface"))?;
            let is_copy = shape.derives.iter().any(|it| it == "Copy");
            Ok(Element::new(emitter, *id, surface.clone(), is_copy))
        })
        .collect()
    }

    /// The generic arguments of a function for it.
    pub fn arguments(&self, emitter: &mut Emitter, path: &str) -> Result<Vec<Id>> {
        let count = emitter.function_of(path)?.generics.parameters;
        let mut arguments = vec![self.id];
        if count == 1 {
            return Ok(arguments);
        }
        // `Copy` has no functions of its own, but what drops and clones a value that has it.
        if count != 1 + COPY.len() || !self.is_copy {
            return Err(format!("{path} asks more of an element than `Copy`"));
        }
        for it in COPY {
            let witness = Type::Witness(it.into(), vec![self.id]);
            arguments.push(emitter.types.intern(witness));
        }
        Ok(arguments)
    }

    /// The functions between a `Vec` of these and JavaScript's own arrays.
    fn conversions(&self) -> String {
        let (own, name) = (&self.name, &self.js_name);
        if self.leaf == Some(Leaf::Object) {
            return format!(
                "/** A `Vec` of the same objects as the array. */\n\
                 export const Vec_{name}_from_js: (array: readonly unknown[]) => rs.Vec<{OBJECT:?}> = rs.fromObjects;\n\n\
                 /** An array of the same objects as the `Vec`. */\n\
                 export const Vec_{name}_to_js: (items: rs.VecRef<{OBJECT:?}>) => unknown[] = rs.toObjects;\n\n"
            );
        }
        let Some(array) = self.leaf.and_then(array_type) else {
            return String::new();
        };
        let (ty, borrowed) = (format!("rs.Vec<{own:?}>"), format!("rs.VecRef<{own:?}>"));
        let (given, nan, own_nan) = match self.leaf {
            Some(Leaf::Float(_)) => (
                "rs.withoutNan(array)",
                " It throws for a NaN, which no float of Rattle's is.",
                ", and nothing there looks for a NaN",
            ),
            _ => ("array", "", ""),
        };
        format!(
            "/** A `Vec` with a copy of the array.{nan} */\n\
             export const Vec_{name}_from_js = (array: {array}): {ty} => rs.fromTyped({array}, {given});\n\n\
             /** The array itself as a `Vec`, without a copy. Nothing else may use the array from then on.{nan} */\n\
             export const Vec_{name}_from_js_owned = (array: {array}): {ty} => rs.fromTypedOwned({array}, {given});\n\n\
             /** A copy of the `Vec`. */\n\
             export const Vec_{name}_to_js = (items: {borrowed}): {array} => rs.toTyped({array}, items);\n\n\
             /** What the `Vec` has now, without a copy. It is valid until the `Vec` changes. Writing there changes the `Vec`{own_nan}. */\n\
             export const Vec_{name}_view_js = (items: {borrowed}): {array} => rs.viewTyped({array}, items);\n\n"
        )
    }
}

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
