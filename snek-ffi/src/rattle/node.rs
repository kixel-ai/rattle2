//! The Rattle under a Node-API addon: a crate with each function that JavaScript calls, over the proven crates, `ffi_runtime` and
//! `napi_values`, and one below it with the type that says what an external has. Rattle proves both, and `mir2llvm` registers the
//! functions that `[c.node]` in the `snek.toml` lists.
//!
//! Each function first makes Rattle's values of JavaScript's, which may run code of JavaScript's. Then it takes the bytes that it reads
//! in place, begins a use of all that it borrows, and reserves all that it takes. If one of these is refused it gives back the ones
//! before it, throws, and does nothing else. No body has `unsafe`.
//!
//! What crosses how is in [`native`](crate::native).

use super::functions::{Around, ends};
use super::retained::Retained;
use super::*;
use crate::ir::AsyncFunction;
use crate::native::{
    CANCEL, Entry, FREE, Is, Native, ident as name_of, is_boxed, ours, parameters,
};
use mir2llvm::node::{Addon, Tasks};

/// The name of the crate with the functions of an addon.
pub fn crate_of(library: &str) -> String {
    format!("{library}_node")
}

/// The crate below that, whose type an external has: a program defines the models of what reaches one.
pub fn raw_of(library: &str) -> String {
    format!("{library}_node_raw")
}

const MODELS: &str = include_str!("node/models.rt");
const IMPORTS: &str = include_str!("node/imports.axioms");
/// What only an addon with async functions has besides.
const QUEUE: &str = include_str!("node/queue.axioms");
/// The crate with what an external has, in the axioms.
const RAW: &str = "ADDON_node_raw";

const USES: &str = "\
use crate::types::*;
use ffi_runtime::call;
use ffi_runtime::cross::Borrow;
use napi_values::number::*;
use napi_values::raw::{self, Env, Js, Raised};
";

/// What an API's functions are for.
struct Glue<'a> {
    writer: Writer<'a>,
    native: &'a Native<'a>,
    /// The names of all functions in `types`, each of one type.
    names: Vec<String>,
    values: String,
    drops: String,
    frees: String,
    types: String,
    direct_lists: BTreeMap<String, String>,
    staged: BTreeSet<String>,
    /// What an external has of each value that borrows, beside its items: the types, and their names.
    rests: String,
    rest_names: Vec<String>,
    /// The path of each function, by its name in JavaScript.
    functions: BTreeMap<String, String>,
    /// Of each async function: the variants of `Work` and `Answer`, and the arms that make the second of the first and give it.
    work: String,
    answers: String,
    runs: String,
    skips: String,
    delivers: String,
}

/// The uses of a call's arguments.
struct Begun {
    lines: String,
    passes: Vec<Pass>,
    /// What gives back those that something after them refuses.
    undo: Vec<String>,
}

/// What an argument is called, before and after its use begins, and in a message.
fn place(function: &Function, arg: Arg) -> (String, String, &str) {
    match arg {
        Arg::Param(n) => (format!("a{n}"), format!("o{n}"), &*function.params[n].name),
        _ => ("own".into(), "this".into(), "self"),
    }
}

/// The crates of Rattle with the functions of an addon, for the folder of all crates.
pub fn files(abi: &Abi, native: &Native, sources: &Sources, names: &Names) -> Result<Files> {
    let mut writer = Writer::new(abi, sources, names);
    writer.for_python = true;
    let mut glue = Glue {
        writer,
        native,
        names: Vec::new(),
        values: String::new(),
        drops: String::new(),
        frees: String::new(),
        types: String::new(),
        direct_lists: BTreeMap::new(),
        staged: BTreeSet::new(),
        rests: String::new(),
        rest_names: Vec::new(),
        functions: BTreeMap::new(),
        work: String::new(),
        answers: String::new(),
        runs: String::new(),
        skips: String::new(),
        delivers: String::new(),
    };
    let mut refused = Vec::new();
    for it in &native.types {
        let name = key(&it.name);
        if glue.names.contains(&name) {
            return Err(format!("two types are called {name} here"));
        }
        glue.names.push(name);
    }
    for it in &native.types {
        if let Err(error) = glue.ty(it) {
            refused.push(format!("no glue for {}: {error}", it.name));
        }
    }
    let calls = crate::native::functions(native.api).zip(&native.calls);
    for (n, ((owner, function), call)) in calls.enumerate() {
        if let Err(error) = glue.function(n, owner.as_ref(), function, &call.native) {
            refused.push(format!("no glue for {}: {error}", function.path.join("::")));
        }
    }
    let tasks = native.api.async_functions.iter();
    let calls = native.calls.iter().filter(|it| it.is_async);
    for (n, (adapter, call)) in tasks.zip(calls).enumerate() {
        if let Err(error) = glue.task(n, adapter, &call.native) {
            refused.push(format!("no glue for {}: {error}", call.native));
        }
    }
    match refused.is_empty() {
        true => glue.finish(),
        false => Err(refused.join("\n")),
    }
}

/// A name for the functions of a type, of its own.
fn key(name: &str) -> String {
    if name == "()" {
        return "unit".into();
    }
    let mut out = String::new();
    for it in name.chars() {
        match it {
            '(' => out.push_str("tuple_"),
            '[' => out.push_str("slice_"),
            it if it.is_ascii_alphanumeric() || it == '_' => out.push(it),
            _ if out.ends_with('_') => {}
            _ => out.push('_'),
        }
    }
    out.trim_end_matches('_').into()
}

/// The part of a value at each place of an array: the text that binds it in a pattern or a value, and its type.
struct Part {
    field: String,
    of: Type,
}

/// `path { a: f0, b: f1 }`, or only the path of what has no fields.
fn whole(path: &str, parts: &[Part]) -> String {
    let all: Vec<String> = (parts.iter().enumerate())
        .map(|(n, it)| format!("{}: f{n}", it.field))
        .collect();
    match all.is_empty() {
        true => path.into(),
        false => format!("{path} {{ {} }}", all.join(", ")),
    }
}

fn of_fields(all: &[Field]) -> Vec<Part> {
    let one = |it: &Field| Part {
        field: ident(&it.name),
        of: it.ty.clone(),
    };
    all.iter().map(one).collect()
}

fn tuple_parts(all: &[Type]) -> (String, Vec<Part>) {
    let parts = all
        .iter()
        .map(|it| Part {
            field: String::new(),
            of: it.clone(),
        })
        .collect();
    let names: String = (0..all.len()).map(|n| format!("f{n}, ")).collect();
    (format!("({})", names.trim_end()), parts)
}

impl Glue<'_> {
    /// The name of a type's functions.
    fn key(&self, ty: &Type) -> Result<&str> {
        // `napi_values` has one pair of functions for a float, whether or not JavaScript may pass a NaN for it.
        match ty {
            Type::MaybeNanF32 => return Ok("f32"),
            Type::MaybeNanF64 => return Ok("f64"),
            _ => {}
        }
        let n = self.native.of(ty).ok_or("no function has this type")?;
        Ok(&self.names[n])
    }

    /// Adds a function that JavaScript calls by this name.
    fn add(&mut self, module: &str, name: &str, own: &str, text: &str) -> Result<()> {
        self.writer.line(module, text);
        let path = format!("{}::{module}::{own}", crate_of(&self.writer.abi.prefix));
        match self.functions.insert(name.into(), path) {
            None => Ok(()),
            Some(it) => Err(format!("{it} is called {name} too")),
        }
    }

    /// Adds one of the addon's own, over a value.
    fn add_own(&mut self, own: &str, text: &str) -> Result<()> {
        self.add("values", &ours(own), own, text)
    }

    /// A tuple may own handles but is itself an array in JavaScript. A named struct
    /// or enum with owning fields is an object, opened by its own constructor.
    fn stages(&self, ty: &Type) -> bool {
        match self.native.plainly(ty) {
            Type::Option(it) => self.stages(&it),
            Type::Result(ok, err) => self.stages(&ok) || self.stages(&err),
            Type::Tuple(all) => all.iter().any(|it| self.stages(it)),
            Type::Record(i) => self.native.api.records[i]
                .fields
                .iter()
                .any(|it| self.stages(&it.ty)),
            Type::Enum(i) => self.native.api.enums[i]
                .variants
                .iter()
                .flat_map(|it| &it.fields)
                .any(|it| self.stages(&it.ty)),
            Type::Object(_) => true,
            _ => false,
        }
    }

    fn staged_type(&self, ty: &Type) -> Result<String> {
        match self.native.plainly(ty) {
            Type::Object(i) => Ok(format!("Taken<'s, {}>", self.writer.held(i)?)),
            ty if self.stages(&ty) => Ok(format!("Taken_{}<'s>", self.key(&ty)?)),
            ty => self.writer.own(&ty),
        }
    }

    fn finish_staged(&self, ty: &Type) -> &'static str {
        match self.native.plainly(ty) {
            Type::Object(i) if !self.native.api.objects[i].sync => ".into_value().into_inner()",
            _ => ".into_value()",
        }
    }

    /// Generate only the reservations used as inputs. Each case holds the
    /// checked plain fields and all the still-reversible reservations inside it.
    fn parser(&mut self, ty: &Type) -> Result<String> {
        let ty = self.native.plainly(ty);
        let key = self.key(&ty)?.to_string();
        if !self.stages(&ty) {
            return Ok(format!("take_{key}"));
        }
        if self.native.keeps(&ty) {
            return Err("a kept value cannot be nested in a destructively taken value".into());
        }
        let parser = format!("taken_{key}");
        if matches!(ty, Type::Object(_)) || !self.staged.insert(key.clone()) {
            return Ok(parser);
        }

        let own = self.writer.own(&ty)?;
        let one = |word: &str, it: &Type| {
            (
                format!("{word}(f0)"),
                vec![Part {
                    field: String::new(),
                    of: it.clone(),
                }],
            )
        };
        let cases = match &ty {
            Type::Option(it) => vec![("None".into(), vec![]), one("Some", it)],
            Type::Result(ok, err) => vec![one("Ok", ok), one("Err", err)],
            Type::Tuple(all) => vec![tuple_parts(all)],
            Type::Record(i) => {
                let parts = of_fields(&self.native.api.records[*i].fields);
                vec![(whole(&own, &parts), parts)]
            }
            Type::Enum(i) => self.variants(&own, &self.native.api.enums[*i].variants),
            _ => return Err(format!("cannot reserve a {key}")),
        };
        let tagged = matches!(ty, Type::Result(..) | Type::Enum(_));
        let mut variants = String::new();
        let mut undo = String::new();
        let mut finish = String::new();
        let mut parse = String::new();
        for (tag, (pattern, parts)) in cases.iter().enumerate() {
            let mut fields = Vec::new();
            let mut names = Vec::new();
            let mut moves = String::new();
            let mut rollback = Vec::new();
            for (n, part) in parts.iter().enumerate() {
                fields.push(self.staged_type(&part.of)?);
                names.push(format!("f{n}"));
                if self.stages(&part.of) {
                    rollback.push(format!("f{n}.undo(); "));
                    let _ = write!(moves, "let f{n} = f{n}{}; ", self.finish_staged(&part.of));
                }
            }
            let case = |args: Vec<String>| match args.is_empty() {
                true => format!("V{tag}"),
                false => format!("V{tag}({})", args.join(", ")),
            };
            let _ = writeln!(variants, "    {},", case(fields));
            let value = format!("Taken_{key}::{}", case(names));
            let rollback: String = rollback.into_iter().rev().collect();
            let _ = writeln!(undo, "            {value} => {{ {rollback}}}");
            let _ = writeln!(finish, "            {value} => {{ {moves}{pattern} }}");
            if let Type::Option(inner) = &ty {
                if tag == 0 {
                    let _ = writeln!(parse, "    if is_null(env, js) {{ return Ok({value}); }}");
                    continue;
                }
                if is_boxed(&self.native.plainly(inner)) {
                    parse += "    check(env, js, 1, at)?;\n    let js = raw::item(env, js, 0)?;\n";
                }
                let _ = writeln!(
                    parse,
                    "    let f0 = {}(env, js, at)?;\n    Ok({value})",
                    self.parser(inner)?
                );
            } else {
                let indent = if tagged { "            " } else { "    " };
                if tagged {
                    let _ = writeln!(parse, "        {tag} => {{");
                }
                if !tagged || !parts.is_empty() {
                    let first = usize::from(tagged);
                    let _ = writeln!(
                        parse,
                        "{indent}check(env, js, {}, at)?;",
                        parts.len() + first
                    );
                    parse += &self.takes(parts, first, indent, false)?;
                }
                let _ = writeln!(parse, "{indent}Ok({value})");
                if tagged {
                    parse += "        }\n";
                }
            }
        }
        if tagged {
            parse = format!(
                "    match tag(env, js, at)? {{\n{parse}        _ => Err(unfit(env, at, {key:?})),\n    }}\n"
            );
        }
        let _ = write!(
            self.types,
            "pub enum Taken_{key}<'s> {{\n{variants}}}\n\n\
             impl<'s> Taken_{key}<'s> {{\n    pub fn undo(self) {{\n        match self {{\n{undo}        }}\n    }}\n\n    pub fn into_value(self) -> {own} {{\n        match self {{\n{finish}        }}\n    }}\n}}\n\n\
             pub fn {parser}<'s>(env: &mut Env<'s>, js: &'s Js, at: &str) -> Result<Taken_{key}<'s>, Raised> {{\n{parse}}}\n\n"
        );
        Ok(parser)
    }

    /// A linear staging buffer for a list whose items may be composite values.
    fn direct_list(&mut self, ty: &Type) -> Result<String> {
        let key = self.key(ty)?;
        let name = format!("TakenList_{key}");
        if self.direct_lists.contains_key(&name) {
            return Ok(name);
        }
        let staged = self.staged_type(ty)?;
        let own = self.writer.own(ty)?;
        let finish = self.finish_staged(ty);
        let text = format!(
            "struct {name}<'s> {{\n    slots: std::slot::Slots<{staged}>,\n    len: usize,\n    capacity: usize,\n    ghost packed: {{ capacity ≡ length slots × len ≤ capacity × AreFull (take len slots) }},\n    ghost narrow: {{ capacity < 2 ^ 32 }},\n}}\n\n\
             impl<'s> {name}<'s> {{\n    fn new(capacity: usize) -> {name}<'s>\n        requires {{ capacity < 2 ^ 32 }}\n    {{\n        {name} {{ slots: std::slot::Slots::with_capacity(capacity), len: 0, capacity }}\n    }}\n\n    fn push(&mut self, value: {staged})\n        requires {{ self.old.len < self.old.capacity }}\n        ensures {{ self.new.len ≡ self.old.len + 1 }}\n    {{\n        self.slots.put(self.len, value);\n        self.len += 1;\n    }}\n\n    fn undo(self) {{\n        let {name} {{ slots, len, capacity: _ }} = self;\n        let mut items = slots.into_vec(len);\n        while let Some(item) = items.pop() {{\n            item.undo();\n        }}\n        items.destroy_empty();\n    }}\n\n    fn finish(self) -> Vec<{own}> {{\n        let {name} {{ slots, len, capacity: _ }} = self;\n        let mut all = Vec::new();\n        let mut items = slots.into_vec(len);\n        while let Some(item) = items.pop() {{\n            all.push(item{finish});\n        }}\n        all.reverse();\n        items.destroy_empty();\n        all\n    }}\n}}\n\n"
        );
        self.direct_lists.insert(name.clone(), text);
        Ok(name)
    }

    fn direct_proofs(&self, crate_name: &str) -> String {
        let goals: String = self
            .direct_lists
            .keys()
            .map(|key| {
                format!(
                    "from Rattle.{crate_name}.crate.needs use types-impl-{key}-s-push-invariant_of-self-goal\n"
                )
            })
            .collect();
        let mut out = format!(
            "from RattleGenerated.Prelude use ThisTarget\nmod proofs ⦃this_target : ThisTarget⦄ where\n\
             from Prim.Native.Nat use ℕ, ◌<◌, ◌+◌\n\
             from Rattle.core.specs.Lemmas.Unsafe.Elements use at_bound, at_set, at_take\n\
             from Rattle.core.specs.Unsafe.Slot use AreFull\n\
             from native.List use get_elem?, length, length-take_of_le, lengths, set, take\n\
             from std.List use List\n\
             from std.Option use Option, none, some\n\
             from std.Path use ◌∙◌, ◌≡◌, refl, subst, sym\n\
             from std.Logic use inl, inr\n{goals}\
             mod _ {{A : Type 0}} where\n  full_after_set : (slots : List (Option A)) (len : ℕ) (value : A)\n    → len < length slots\n    → AreFull (take len slots)\n    → AreFull (take (len + 1) (set slots len (some value)))\n  full_after_set slots len value below full i empty =\n    let size : length (take (len + 1) (set slots len (some value))) ≡ len + 1 =\n      length-take_of_le (len + 1) (set slots len (some value)) (grind lengths) in\n    let inside : i < len + 1 = omega (at_bound (take (len + 1) (set slots len (some value))) i empty, size) in\n    let at : get_elem? (take (len + 1) (set slots len (some value))) i ≡ get_elem? (set slots len (some value)) i =\n      at_take (set slots len (some value)) (len + 1) i inside in\n    elim (at_set slots len i (some value) (sym at ∙ empty)) [\n      | inl here ↦ absurd (grind only here)\n      | inr other ↦\n          let before : i < len = omega only (inside, other.0) in\n          let old : get_elem? (take len slots) i ≡ get_elem? slots i = at_take slots len i before in\n          full i (old ∙ other.1)\n    ]\n\n"
        );
        for key in self.direct_lists.keys() {
            let _ = writeln!(
                out,
                "pub types-impl-{key}-s-push-invariant_of-self {{𝓁}} : types-impl-{key}-s-push-invariant_of-self-goal {{𝓁}}\n\
types-impl-{key}-s-push-invariant_of-self known =\n  let old = known.args.self.old in\n  let packed = known.ranges.self-invariant.packed in\n  let narrow = known.ranges.self-invariant.narrow in\n  let below : old.len < length old.slots = omega (known.requires, packed.0) in\n  let full = full_after_set old.slots old.len _ below packed.2 in\n  let full = subst (λ slots. AreFull (take (old.len + 1) slots)) (sym known.put.ensures.value) full in\n  record {{ packed = (grind (packed.0, known.put.ensures.value, lengths), omega, full); narrow = narrow }}\n"
            );
        }
        out
    }

    /// Every fallible step after a reservation must first give back all earlier ones.
    fn checked(name: &str, call: &str, undo: &[String], indent: &str) -> String {
        if undo.is_empty() {
            return format!("{indent}let {name} = {call}?;\n");
        }
        let rollback: String = undo
            .iter()
            .rev()
            .map(|it| format!("{indent}        {it}\n"))
            .collect();
        format!(
            "{indent}let {name} = match {call} {{\n{indent}    Ok(it) => it,\n{indent}    Err(raised) => {{\n{rollback}{indent}        return Err(raised);\n{indent}    }}\n{indent}}};\n"
        )
    }

    /// A constructor commits its parts here. A nested parser hands them on to the caller.
    fn takes(
        &mut self,
        parts: &[Part],
        first: usize,
        indent: &str,
        commit: bool,
    ) -> Result<String> {
        let mut out = String::new();
        for (n, _) in parts.iter().enumerate() {
            let _ = writeln!(
                out,
                "{indent}let j{n} = raw::item(env, js, {})?;",
                n + first
            );
        }
        let mut undo = Vec::new();
        let mut moves = String::new();
        for (n, part) in parts.iter().enumerate() {
            let call = format!("{}(env, j{n}, at)", self.parser(&part.of)?);
            out += &Self::checked(&format!("f{n}"), &call, &undo, indent);
            if self.stages(&part.of) {
                undo.push(format!("f{n}.undo();"));
                if commit {
                    let _ = writeln!(
                        moves,
                        "{indent}let f{n} = f{n}{};",
                        self.finish_staged(&part.of)
                    );
                }
            }
        }
        Ok(out + &moves)
    }

    /// The lines that make an array of a number, if there is one, and of the parts.
    fn gives(&self, tag: Option<usize>, parts: &[Part], indent: &str) -> Result<String> {
        let first = usize::from(tag.is_some());
        let mut out = format!(
            "{indent}let array = raw::array(env, {})?;\n",
            parts.len() + first
        );
        if let Some(tag) = tag {
            let _ = writeln!(
                out,
                "{indent}let it = give_u32(env, {tag})?;\n{indent}put(env, array, 0, it)?;"
            );
        }
        for (n, it) in parts.iter().enumerate() {
            let _ = writeln!(
                out,
                "{indent}let it = give_{}(env, f{n})?;\n{indent}put(env, array, {}, it)?;",
                self.key(&it.of)?,
                n + first
            );
        }
        out += &format!("{indent}Ok(array)\n");
        Ok(out)
    }

    /// Both functions of a type whose raw value is made of its parts, with these at the start of their names.
    fn structural(&mut self, key: &str, own: &str, words: [&str; 2], bodies: [String; 2]) {
        let [take, give] = bodies;
        let _ = write!(
            self.types,
            "pub fn {}_{key}<'s>(env: &mut Env<'s>, js: &'s Js, at: &str) -> Result<{own}, Raised> {{\n{take}}}\n\n\
             pub fn {}_{key}<'s>(env: &mut Env<'s>, value: {own}) -> Result<&'s Js, Raised> {{\n{give}}}\n\n",
            words[0], words[1]
        );
    }

    fn product(&mut self, pattern: &str, parts: &[Part]) -> Result<[String; 2]> {
        Ok([
            format!(
                "    check(env, js, {}, at)?;\n{}    Ok({pattern})\n",
                parts.len(),
                self.takes(parts, 0, "    ", true)?
            ),
            format!(
                "    let {pattern} = value;\n{}",
                self.gives(None, parts, "    ")?
            ),
        ])
    }

    /// The same for variants, each with the text of its pattern.
    fn sum(&mut self, name: &str, variants: &[(String, Vec<Part>)]) -> Result<[String; 2]> {
        let (mut take, mut give) = (String::new(), String::new());
        for (tag, (pattern, parts)) in variants.iter().enumerate() {
            if parts.is_empty() {
                let _ = writeln!(take, "        {tag} => Ok({pattern}),");
                let _ = writeln!(give, "        {pattern} => give_u32(env, {tag}),");
                continue;
            }
            let indent = " ".repeat(12);
            let _ = writeln!(
                take,
                "        {tag} => {{\n{indent}check(env, js, {}, at)?;\n{}{indent}Ok({pattern})\n        }}",
                parts.len() + 1,
                self.takes(parts, 1, &indent, true)?
            );
            let _ = writeln!(
                give,
                "        {pattern} => {{\n{}        }}",
                self.gives(Some(tag), parts, &indent)?
            );
        }
        Ok([
            format!(
                "    match tag(env, js, at)? {{\n{take}        _ => Err(unfit(env, at, {name:?})),\n    }}\n"
            ),
            format!("    match value {{\n{give}    }}\n"),
        ])
    }

    fn variants(&self, path: &str, all: &[Variant]) -> Vec<(String, Vec<Part>)> {
        let one = |it: &Variant| {
            let parts = of_fields(&it.fields);
            (
                whole(&format!("{path}::{}", ident(&it.name)), &parts),
                parts,
            )
        };
        all.iter().map(one).collect()
    }

    /// All functions of one type. Numbers have theirs in `napi_values`.
    fn ty(&mut self, entry: &Entry) -> Result<()> {
        let api = self.native.api;
        let ty = &entry.ty;
        if matches!(
            entry.is,
            Is::Unit
                | Is::Boolean
                | Is::Single
                | Is::Double
                | Is::MaybeSingle
                | Is::MaybeDouble
                | Is::Integer(..)
        ) {
            return Ok(());
        }
        // Each function that lends has the borrow out of its `Option` by itself.
        if crate::native::has_borrow(ty) && !matches!(ty, Type::Ref(..)) {
            return Ok(());
        }
        let key = self.key(ty)?.to_string();
        if let Type::Ref(m, it) = ty {
            return self.lent(&key, &entry.name, *m, it);
        }
        if let Type::Object(i) = ty
            && api.objects[*i].lifetimes > 0
        {
            return self.kept(*i, &key, entry);
        }
        let own = self.writer.own(ty)?;
        let plain = ["take", "give"];
        match ty {
            Type::Option(it) => {
                let inner = self.key(it)?.to_string();
                let (take, give) = match is_boxed(&self.native.plainly(it)) {
                    false => (
                        format!("    Ok(Some(take_{inner}(env, js, at)?))\n"),
                        format!("give_{inner}(env, it)"),
                    ),
                    true => (
                        format!(
                            "    check(env, js, 1, at)?;\n    let it = raw::item(env, js, 0)?;\n    Ok(Some(take_{inner}(env, it, at)?))\n"
                        ),
                        format!(
                            "{{\n            let array = raw::array(env, 1)?;\n            let it = give_{inner}(env, it)?;\n            \
                             put(env, array, 0, it)?;\n            Ok(array)\n        }}"
                        ),
                    ),
                };
                let take =
                    format!("    if is_null(env, js) {{\n        return Ok(None);\n    }}\n{take}");
                let give = format!(
                    "    match value {{\n        None => raw::null(env),\n        Some(it) => {give},\n    }}\n"
                );
                self.structural(&key, &own, plain, [take, give]);
            }
            Type::Result(ok, err) => {
                let one = |word: &str, it: &Type| {
                    let field = "0".to_string();
                    let of = it.clone();
                    (format!("{word}(f0)"), vec![Part { field, of }])
                };
                let bodies = self.sum(&entry.name, &[one("Ok", ok), one("Err", err)])?;
                self.structural(&key, &own, plain, bodies);
            }
            Type::Tuple(all) => {
                let (pattern, parts) = tuple_parts(all);
                let bodies = self.product(&pattern, &parts)?;
                self.structural(&key, &own, plain, bodies);
            }
            Type::Record(i) => match &api.records[*i].opaque {
                Some(_) => self.opaque(&key, &entry.name, &own),
                None => {
                    let parts = of_fields(&api.records[*i].fields);
                    let bodies = self.product(&whole(&own, &parts), &parts)?;
                    self.structural(&key, &own, plain, bodies);
                }
            },
            Type::Enum(i) => {
                let all = self.variants(&own, &api.enums[*i].variants);
                let bodies = self.sum(&entry.name, &all)?;
                self.structural(&key, &own, plain, bodies);
            }
            Type::Object(i) => self.object(*i, &key, entry, &own)?,
            _ => return Err("it has no form here".into()),
        }
        Ok(())
    }

    /// A value that JavaScript copies and never looks into.
    fn opaque(&mut self, key: &str, name: &str, own: &str) {
        let _ = writeln!(self.values, "    {key}({own}),");
        let _ = writeln!(self.drops, "        Value::{key}(_) => {{}}");
        let _ = write!(
            self.types,
            "pub fn take_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<{own}, Raised> {{\n    \
             match value(env, js) {{\n        Some(Value::{key}(it)) => Ok(it.clone()),\n        \
             _ => Err(unexpected(env, at, \"a {name}\", js)),\n    }}\n}}\n\n\
             pub fn give_{key}<'s>(env: &Env<'s>, value: {own}) -> Result<&'s Js, Raised> {{\n    \
             made(env, Value::{key}(value))\n}}\n\n"
        );
    }

    /// What owns a value, by a handle.
    fn object(&mut self, i: usize, key: &str, entry: &Entry, own: &str) -> Result<()> {
        let object = &self.native.api.objects[i];
        let held = self.writer.held(i)?;
        let name = &entry.name;
        let (new, inner, free) = match object.sync {
            true => ("value", "", "free"),
            false => ("Exclusive::new(value)", ".into_inner()", "free_alone"),
        };
        let _ = writeln!(self.values, "    {key}(Handle<{held}>),");
        let _ = writeln!(
            self.drops,
            "        Value::{key}(it) => ffi_free::{free}(it),"
        );
        // An `Exclusive` has no drop, so its value has to come out first.
        let ended = match object.sync {
            true => "ended(it)",
            false => {
                "match call::take(it) {\n            Ok(it) => {\n                let _ = it.into_value().into_inner();\n                Ok(())\n            }\n            Err(why) => Err(why),\n        }"
            }
        };
        let _ = writeln!(self.frees, "        Some(Value::{key}(it)) => {ended},");
        if object.sync {
            self.writer.generics.extend(NEARBY);
            let _ = write!(
                self.types,
                "pub fn shared_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<Nearby<{held}>, Raised> {{\n    \
                 checked(env, at, call::share(own_{key}(env, js, at)?))\n}}\n\n"
            );
        }
        let _ = write!(
            self.types,
            "pub fn own_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<&'s Handle<{held}>, Raised> {{\n    \
             match value(env, js) {{\n        Some(Value::{key}(it)) => Ok(it),\n        \
             _ => Err(unexpected(env, at, \"a {name}\", js)),\n    }}\n}}\n\n\
             pub fn taken_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<Taken<'s, {held}>, Raised> {{\n    \
             checked(env, at, call::take(own_{key}(env, js, at)?))\n}}\n\n\
             pub fn take_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<{own}, Raised> {{\n    \
             Ok(taken_{key}(env, js, at)?.into_value(){inner})\n}}\n\n\
             pub fn give_{key}<'s>(env: &Env<'s>, value: {own}) -> Result<&'s Js, Raised> {{\n    \
             made(env, Value::{key}(call::handle({new})))\n}}\n\n"
        );
        let Some(handle) = entry.handle.clone() else {
            return Err("it has no handle".into());
        };
        let bodies = match &object.form {
            Form::Hidden => return Ok(()),
            Form::Struct(all) => {
                let parts = of_fields(all);
                self.product(&whole(own, &parts), &parts)?
            }
            Form::Enum(all) => self.sum(name, &self.variants(own, all))?,
            Form::String => [
                "    Ok(text(env, js, at)?.to_string())\n".into(),
                "    give_bytes(env, value.as_bytes())\n".into(),
            ],
            form @ Form::List(_) if form.is_bytes() => [
                "    Ok(bytes(env, js, at)?.to_vec())\n".into(),
                "    give_bytes(env, value.as_slice())\n".into(),
            ],
            Form::List(it) => {
                let item = self.key(it)?.to_string();
                let take = match self.stages(it) {
                    false => format!(
                        "    let count = count(env, js, at)?;\n    let mut all = Vec::new();\n    'items: for n in 0..count {{\n        let it = raw::item(env, js, n)?;\n        all.push(take_{item}(env, it, at)?);\n    }}\n    Ok(all)\n"
                    ),
                    true => {
                        let call = format!("{}(env, it, at)", self.parser(it)?);
                        let staging = self.direct_list(it)?;
                        format!(
                            "    let count = count(env, js, at)?;\n    let mut taken = {staging}::new(count as usize);\n    'items: while taken.len < taken.capacity {{\n        let n = taken.len;\n        let it = match raw::item(env, js, n as u32) {{\n            Ok(it) => it,\n            Err(error) => {{\n                taken.undo();\n                return Err(error);\n            }}\n        }};\n        let item = match {call} {{\n            Ok(it) => it,\n            Err(error) => {{\n                taken.undo();\n                return Err(error);\n            }}\n        }};\n        taken.push(item);\n    }}\n    Ok(taken.finish())\n"
                        )
                    }
                };
                [
                    take,
                    format!(
                        "    let count = room(env, value.len())?;\n    let array = raw::array(env, count)?;\n    let mut n = 0;\n    'items: for it in value {{\n        \
                         let it = give_{item}(env, it)?;\n        put(env, array, n, it)?;\n        n = n.saturating_add(1);\n    }}\n    Ok(array)\n"
                    ),
                ]
            }
            Form::Tuple(_) | Form::Array(..) => return Err("it has an array".into()),
        };
        self.structural(key, own, ["open", "close"], bodies);
        for (name, body) in [
            (
                handle.make,
                format!(
                    "    let it = open_{key}(env, js, \"the value\")?;\n    give_{key}(env, it)\n"
                ),
            ),
            (
                handle.split,
                format!(
                    "    let it = take_{key}(env, js, \"the handle\")?;\n    close_{key}(env, it)\n"
                ),
            ),
        ] {
            let name = name.ok_or("it has no such function")?;
            let text = format!(
                "pub fn {name}<'s>(env: &mut Env<'s>, js: &'s Js) -> Result<&'s Js, Raised> {{\n{body}}}\n"
            );
            self.add_own(&name, &text)?;
        }
        Ok(())
    }

    /// A value that keeps a borrow: its items, and a type for the rest of it. An external has it with no handle around it, as its own
    /// state says who uses it.
    fn kept(&mut self, i: usize, key: &str, entry: &Entry) -> Result<()> {
        let Retained { item, rest, parts } = self.writer.retained(i, key)?;
        let (held, name) = (format!("{item}, {key}_rest"), &entry.name);
        self.rests += &rest;
        self.rest_names.push(format!("{key}_rest"));
        let _ = writeln!(self.values, "    {key}(Kept<{held}>),");
        let _ = writeln!(self.drops, "        Value::{key}(it) => drop(it),");
        let _ = writeln!(
            self.frees,
            "        Some(Value::{key}(it)) => it.dispose(),"
        );
        let _ = write!(
            self.types,
            "{parts}\
             pub fn own_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<&'s Kept<{held}>, Raised> {{\n    \
             match value(env, js) {{\n        Some(Value::{key}(it)) => Ok(it),\n        \
             _ => Err(unexpected(env, at, \"a {name}\", js)),\n    }}\n}}\n\n\
             pub fn shared_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<Sharing<'s, {held}>, Raised> {{\n    \
             checked(env, at, own_{key}(env, js, at)?.share())\n}}\n\n\
             pub fn taken_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<Keeping<'s, {held}>, Raised> {{\n    \
             checked(env, at, own_{key}(env, js, at)?.take())\n}}\n\n\
             pub fn give_{key}<'s>(env: &Env<'s>, parts: Parts<{held}>) -> Result<&'s Js, Raised> {{\n    \
             made(env, Value::{key}(Kept::new(parts)))\n}}\n\n"
        );
        let object = &self.native.api.objects[i];
        let variants: Vec<(String, Option<usize>, &[Field])> = match &object.form {
            Form::Struct(all) => vec![(String::new(), None, all)],
            Form::Enum(all) => (all.iter().enumerate())
                .map(|(n, it)| (format!("::{}", ident(&it.name)), Some(n), &it.fields[..]))
                .collect(),
            // Its fields are its crate's.
            _ => return Ok(()),
        };
        // The borrow gets a handle of its own, which speaks of the lender and not of this value.
        let mut arms = String::new();
        for (variant, tag, fields) in variants {
            let parts = of_fields(fields);
            let pattern: Vec<String> = (parts.iter().enumerate())
                .filter(|(_, it)| it.of.is_plain())
                .map(|(n, it)| format!("{}: f{n}", it.field))
                .collect();
            let pattern = match (pattern.is_empty(), tag) {
                (true, Some(_)) => String::new(),
                _ => format!(" {{ {} }}", pattern.join(", ")),
            };
            if parts.is_empty()
                && let Some(tag) = tag
            {
                let _ = writeln!(arms, "        {key}_rest{variant} => give_u32(env, {tag}),");
                continue;
            }
            let lent = parts.iter().position(|it| !it.of.is_plain());
            let lent = lent.map_or(String::new(), |n| format!("            let f{n} = lent;\n"));
            let _ = writeln!(
                arms,
                "        {key}_rest{variant}{pattern} => {{\n{lent}{}        }}",
                self.gives(tag, &parts, &" ".repeat(12))?
            );
        }
        let _ = write!(
            self.types,
            "pub fn close_{key}<'s>(env: &mut Env<'s>, rest: {key}_rest, lent: Borrow<{item}>) -> Result<&'s Js, Raised> {{\n    \
             match rest {{\n{arms}    }}\n}}\n\n"
        );
        let split = entry.handle.as_ref().and_then(|it| it.split.clone());
        let split = split.ok_or("it has no such function")?;
        let text = format!(
            "pub fn {split}<'s>(env: &mut Env<'s>, js: &'s Js) -> Result<&'s Js, Raised> {{\n    \
             let own = shared_{key}(env, js, \"the handle\")?;\n    let rest = own.rest();\n    \
             let (own, lent) = own.lend(move |_rest, items| items);\n    own.end();\n    \
             checked(env, \"the handle\", own_{key}(env, js, \"the handle\")?.dispose())?;\n    \
             close_{key}(env, rest, lent)\n}}\n"
        );
        self.add_own(&split, &text)
    }

    /// A borrow that a function gives.
    fn lent(&mut self, key: &str, name: &str, m: Mutability, of: &Type) -> Result<()> {
        let Type::Slice(i) = of else {
            return Err("it lends one value".into());
        };
        let form = &self.native.api.objects[*i].form;
        let base = name_of(self.native.api, of);
        let (borrow, copy) = match (form, m) {
            (Form::String, _) => ("Text".to_string(), "give_bytes(env, own.get().as_bytes())"),
            (_, Mutability::Mut) => ("Loan".to_string(), "give_bytes(env, own.get_mut())"),
            (Form::List(it), _) => (
                format!("Borrow<{}>", self.writer.own(it)?),
                match form.is_bytes() {
                    true => "give_bytes(env, own.get())",
                    false => "items(env, own.get())",
                },
            ),
            _ => return Err("it lends no list".into()),
        };
        let word = if m == Mutability::Mut { "mut " } else { "" };
        let _ = writeln!(self.values, "    {key}(Lent<{borrow}>),");
        let _ = writeln!(self.drops, "        Value::{key}(it) => it.end(),");
        if borrow.starts_with("Borrow") {
            self.writer.generics.insert(PACKED);
        }
        let _ = write!(
            self.types,
            "pub fn give_{key}<'s>(env: &Env<'s>, lent: {borrow}) -> Result<&'s Js, Raised> {{\n    \
             made(env, Value::{key}(Lent::new(lent)))\n}}\n\n\
             pub fn own_{key}<'s>(env: &Env<'s>, js: &'s Js, at: &str) -> Result<&'s Lent<{borrow}>, Raised> {{\n    \
             match value(env, js) {{\n        Some(Value::{key}(it)) => Ok(it),\n        \
             _ => Err(unexpected(env, at, \"a {name}\", js)),\n    }}\n}}\n\n"
        );
        let begin = format!(
            "    let {word}own = checked(env, \"the borrow\", own_{key}(env, js, \"the borrow\")?.begin())?;\n"
        );
        let split = match copy.starts_with("items") {
            false => format!("{begin}    let made = {copy};\n    own.end();\n    made\n"),
            true => {
                let Form::List(it) = form else {
                    return Err("it lends no list".into());
                };
                let item = self.key(it)?;
                // Nothing of JavaScript's runs while the borrow is in use.
                format!(
                    "{begin}    let all = own.get().to_vec();\n    own.end();\n    let count = room(env, all.len())?;\n    \
                     let array = raw::array(env, count)?;\n    let mut n = 0;\n    'items: for it in all {{\n        \
                     let it = give_{item}(env, it)?;\n        put(env, array, n, it)?;\n        n = n.saturating_add(1);\n    }}\n    Ok(array)\n"
                )
            }
        };
        let name = format!("read_{base}");
        let name = if m == Mutability::Mut {
            format!("{name}_mut")
        } else {
            name
        };
        let text = format!(
            "pub fn {name}<'s>(env: &mut Env<'s>, js: &'s Js) -> Result<&'s Js, Raised> {{\n{split}}}\n"
        );
        self.add_own(&name, &text)?;
        if m == Mutability::Mut {
            let name = format!("write_{base}");
            let text = format!(
                "/// Copies the bytes to the start of the borrowed ones.\npub fn {name}<'s>(env: &mut Env<'s>, js: &'s Js, from: &'s Js) -> Result<&'s Js, Raised> {{\n    \
                 let from = bytes(env, from, \"the bytes\")?;\n{begin}    let to = own.get_mut();\n    let fits = from.len() <= to.len();\n    \
                 if fits {{\n        to[..from.len()].copy_from_slice(from);\n    }}\n    own.end();\n    \
                 if fits {{ give_unit(env, ()) }} else {{ Err(unfit(env, \"the bytes\", \"list that fits\")) }}\n}}\n"
            );
            self.add_own(&name, &text)?;
        }
        Ok(())
    }

    /// The use of an argument that isn't plain: what begins it, and how the call goes on with it.
    fn begin(
        &self,
        function: &Function,
        arg: Arg,
        name: &str,
        ty: &Type,
        [o, at]: [&str; 2],
    ) -> Result<(String, Pass)> {
        let is_kept = function.keeps() == Some(arg);
        let whole;
        let (of, access) = match ty {
            Type::Object(_) => (ty, None),
            Type::Ref(m, it) => match **it {
                // The handle that the slice is all of.
                Type::Slice(i) if is_kept => {
                    whole = Type::Object(i);
                    (&whole, Some(*m))
                }
                _ => (&**it, Some(*m)),
            },
            _ => return Err("it has an argument that JavaScript has no form for".into()),
        };
        let Type::Object(i) = of else {
            return Err("it takes a callback".into());
        };
        let object = &self.native.api.objects[*i];
        let key = self.key(of)?;
        let taken = format!("taken_{key}(env, {o}, {at})");
        let undo = Some(format!("{name}.undo();"));
        if object.lifetimes > 0 {
            let join = format!("let k{name} = join_{key}({name}.rest(), {name}.items());");
            let lends = function.slots().any(|it| it.1 == Some(arg));
            let shared = format!("shared_{key}(env, {o}, {at})");
            // One that only reads shares it, and any other has it alone. What lends or changes it makes the value itself.
            let (begin, word, undo, ready, end) = match access {
                Some(Mutability::Not) => (shared, "&", "end", (!lends).then_some(join), "end"),
                Some(Mutability::Mut) => (taken, "&mut ", "put_back", None, "put_back"),
                None => (taken, "", "put_back", Some(join), "finish"),
            };
            let pass = Pass {
                undo: Some(format!("{name}.{undo}();")),
                ready,
                end: Some(format!("{name}.{end}();")),
                lender: match access {
                    Some(Mutability::Not) => Lender::Kept {
                        value: format!("&join_{key}(rest, it)"),
                    },
                    _ => Lender::No,
                },
                ..Pass::plain(format!("{word}k{name}"))
            };
            return Ok((begin, pass));
        }
        Ok(match access {
            None => {
                let inner = if object.sync { "" } else { ".into_inner()" };
                let pass = Pass {
                    undo,
                    ready: Some(format!("let {name} = {name}.into_value(){inner};")),
                    ..Pass::plain(name)
                };
                (taken, pass)
            }
            Some(m) if m == Mutability::Mut || !object.sync => {
                let is_exclusive = !object.sync;
                let more = if is_exclusive { ".get_mut()" } else { "" };
                let pass = Pass {
                    undo,
                    ready: Some(format!("let mut {name} = {name}.own();")),
                    end: Some(format!("call::put_back({name});")),
                    lender: Lender::Owned { is_exclusive },
                    ..Pass::plain(format!("{name}.get_mut(){more}"))
                };
                (taken, pass)
            }
            Some(_) => {
                let end = Some(format!("{name}.end();"));
                let part = match (ty, &object.form) {
                    (Type::Ref(_, it), form) if matches!(**it, Type::Slice(_)) => match form {
                        Form::String => ".as_str()",
                        _ => ".as_slice()",
                    },
                    _ => "",
                };
                let pass = Pass {
                    undo: end.clone(),
                    end,
                    lender: match is_kept {
                        true => Lender::Whole { part },
                        false => Lender::Shared,
                    },
                    ..Pass::plain(format!("{name}.get(){part}"))
                };
                (format!("shared_{key}(env, {o}, {at})"), pass)
            }
        })
    }

    /// Begins every use of an argument, or gives back those before one that is refused.
    fn arguments(
        &mut self,
        function: &Function,
        called: &str,
        args: &[(Arg, Type)],
    ) -> Result<Begun> {
        let at = |arg: Arg| format!("\"{called}() argument '{}'\"", place(function, arg).2);
        let mut lines = String::new();
        let mut passes: Vec<Option<Pass>> = args.iter().map(|_| None).collect();
        let slices: Vec<(Arg, &str)> = (args.iter())
            // What the result keeps a borrow of is a handle.
            .filter(|(arg, _)| function.keeps() != Some(*arg))
            .filter_map(|(arg, ty)| match ty {
                Type::Ref(_, it) => match **it {
                    Type::Slice(i) if self.native.api.objects[i].form == Form::String => {
                        Some((*arg, "text"))
                    }
                    Type::Slice(_) => Some((*arg, "bytes")),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        // Read JavaScript arrays before borrowing bytes. Their getters may run
        // JavaScript, including detaching an argument's backing buffer.
        let mut begun = Vec::new();
        for (pass, (arg, ty)) in passes.iter_mut().zip(args) {
            let (it, word) = match ty {
                Type::Ref(_, it) if it.is_plain() => (&**it, "&"),
                Type::Object(_) if self.native.plainly(ty) != *ty => (ty, ""),
                Type::Ref(..) | Type::Object(_) => continue,
                it => (it, ""),
            };
            let (name, o, _) = place(function, *arg);
            let call = format!("{}(env, {o}, {})", self.parser(it)?, at(*arg));
            lines += &Self::checked(&name, &call, &begun, "    ");
            let mut own = Pass::plain(format!("{word}{name}"));
            if self.stages(it) {
                begun.push(format!("{name}.undo();"));
                own.ready = Some(format!("let {name} = {name}{};", self.finish_staged(it)));
            }
            *pass = Some(own);
        }
        for (pass, (arg, _)) in passes.iter_mut().zip(args) {
            if let Some((_, how)) = slices.iter().find(|it| it.0 == *arg) {
                let (name, o, _) = place(function, *arg);
                let call = format!("{how}(env, {o}, {})", at(*arg));
                lines += &Self::checked(&name, &call, &begun, "    ");
                *pass = Some(Pass::plain(name));
            }
        }
        for (pass, (arg, ty)) in passes.iter_mut().zip(args) {
            if pass.is_some() {
                continue;
            }
            let (name, o, _) = place(function, *arg);
            let (begin, own) = self.begin(function, *arg, &name, ty, [&o, &at(*arg)])?;
            lines += &Self::checked(&name, &begin, &begun, "    ");
            begun.extend(own.undo.clone());
            *pass = Some(own);
        }
        Ok(Begun {
            lines,
            passes: passes.into_iter().flatten().collect(),
            undo: begun,
        })
    }

    /// What all async functions share.
    fn tasks(&mut self, raw: &str) -> Result<()> {
        self.values += "    task(ffi_runtime::task::Task),\n";
        self.drops += "        Value::task(it) => drop(it),\n";
        self.add(
            "tasks",
            &ours(CANCEL),
            CANCEL,
            &format!(
                "/// Asks a task to give nothing. One that is done stays so.\npub fn {CANCEL}<'s>(env: &mut Env<'s>, js: &'s Js) -> Result<&'s Js, Raised> {{\n    \
                 match value(env, js) {{\n        Some(Value::task(it)) => it.cancel(),\n        \
                 _ => return Err(unexpected(env, \"the task\", \"a task\", js)),\n    }}\n    give_unit(env, ())\n}}\n"
            ),
        )?;
        let text = format!(
            r#"/// Has the work run on another thread, and `then` get its answer. If that fails, the work ends without its call.
fn queue<'s>(env: &Env<'s>, then: &'s Js, work: Box<Work>) -> Result<(), Raised> {{
    {raw}::queue(env, then, work).finish()
}}

/// Ends the work, on whichever thread this is.
pub fn run(work: Box<Work>) -> Box<Answer> {{
    let mut answer = Answer::Cancelled;
    let given = &mut answer;
    match *work {{
{}    }}
    Box::new(answer)
}}

/// Ends work that nobody has begun and nobody waits for. Its arguments are dropped.
pub fn skip(work: Box<Work>) {{
    match *work {{
{}    }}
}}

/// `null` of a cancelled call, and otherwise an array of what it gave.
pub fn deliver<'s>(env: &mut Env<'s>, answer: Box<Answer>) -> Result<&'s Js, Raised> {{
    let it = match *answer {{
        Answer::Cancelled => return raw::null(env),
{}    }};
    let array = raw::array(env, 1)?;
    put(env, array, 0, it)?;
    Ok(array)
}}

/// JavaScript is gone, and gets no answer any more.
pub fn lose(answer: Box<Answer>) {{
    drop(answer);
}}
"#,
            self.runs, self.skips, self.delivers
        );
        self.writer.line("tasks", text);
        Ok(())
    }

    /// The function that queues call `n` of the async ones, by the name that JavaScript has for it, and what its work does.
    fn task(&mut self, n: usize, adapter: &AsyncFunction, called: &str) -> Result<()> {
        let function = &adapter.function;
        let args = parameters(self.native.api, None, function);
        let Begun {
            mut lines,
            passes,
            undo,
        } = self.arguments(function, called, &args)?;
        let refused: String = (undo.iter().rev())
            .map(|it| format!("        {it}\n"))
            .collect();
        let _ = write!(
            lines,
            "    let Some((task, dispatch, completion)) = task::start() else {{\n{refused}        \
             return Err(raw::throw(env, raw::TYPE_ERROR, b\"{called}() needs a runtime that isn't shut down\"));\n    }};\n"
        );
        // The arguments are still reserved until the task has a JavaScript owner.
        let mut rollback = undo;
        rollback.push("dispatch.returned();".into());
        rollback.push("completion.finish(None::<bool>, move |_cancelled, _value| ());".into());
        lines += &Self::checked(
            "external",
            "made(env, Value::task(task))",
            &rollback,
            "    ",
        );
        for it in passes.iter().filter_map(|it| it.ready.as_ref()) {
            let _ = writeln!(lines, "    {it}");
        }
        let packed: String = passes.iter().map(|it| format!(", {}", it.value)).collect();
        let own = format!("t{n}_{}", snake(function.name()));
        let params: String = args
            .iter()
            .map(|it| format!(", {}: &'s Js", place(function, it.0).1))
            .collect();
        let text = format!(
            "/// `{called}`, whose answer `then` gets.\npub fn {own}<'s>(env: &mut Env<'s>{params}, then: &'s Js) -> Result<&'s Js, Raised> {{\n    \
             if raw::kind(env, then) != raw::FUNCTION {{\n        return Err(unexpected(env, \"{called}() argument 'then'\", \"a function\", then));\n    }}\n{lines}    \
             let queued = queue(env, then, Box::new(Work::Call{n}(completion{packed})));\n    dispatch.returned();\n    queued?;\n    \
             Ok(external)\n}}\n"
        );
        self.add("tasks", called, &own, &text)?;

        let result = crate::native::result(function);
        let answer = self.writer.own(&result)?;
        let mut fields = String::new();
        for param in &function.params {
            fields += &format!(", {}", self.writer.own(&param.ty)?);
        }
        let _ = writeln!(
            self.work,
            "    Call{n}(ffi_runtime::task::Completion{fields}),"
        );
        let _ = writeln!(self.answers, "    Call{n}({answer}),");
        let names: Vec<String> = (0..function.params.len())
            .map(|n| format!("a{n}"))
            .collect();
        let call = self.writer.value(function, None, &names)?;
        let names: String = names.iter().map(|it| format!(", {it}")).collect();
        let _ = writeln!(
            self.runs,
            "        Work::Call{n}(completion{names}) => {{\n            \
             let value = if completion.cancelled() {{ None }} else {{ Some({call}) }};\n            \
             completion.finish(value, move |_cancelled, value| {{\n                \
             if let Some(it) = value {{\n                    *given = Answer::Call{n}(it);\n                }}\n            }});\n        }}"
        );
        let unused = names.replace(", a", ", _a");
        let _ = writeln!(
            self.skips,
            "        Work::Call{n}(completion{unused}) => completion.finish(None::<bool>, move |_cancelled, _value| ()),"
        );
        let given = self.key(&result)?.to_string();
        let _ = writeln!(
            self.delivers,
            "        Answer::Call{n}(it) => give_{given}(env, it)?,"
        );
        Ok(())
    }

    /// The function of one of the crate's, by the place `n` that it has among all.
    fn function(
        &mut self,
        n: usize,
        owner: Option<&Type>,
        function: &Function,
        called: &str,
    ) -> Result<()> {
        let args = parameters(self.native.api, owner, function);
        let at = |arg: Arg| format!("\"{called}() argument '{}'\"", place(function, arg).2);
        let Begun {
            mut lines, passes, ..
        } = self.arguments(function, called, &args)?;
        for it in passes.iter().filter_map(|it| it.ready.as_ref()) {
            let _ = writeln!(lines, "    {it}");
        }
        let result = self.key(&crate::native::result(function))?.to_string();
        // What the borrow that a call keeps or changes is of.
        let lender = function.keeps().or_else(|| {
            let changes =
                |ty: &Type| matches!(ty, Type::Ref(Mutability::Mut, it) if self.native.keeps(it));
            args.iter().find(|it| changes(&it.1)).map(|it| it.0)
        });
        let around = Around {
            class: &|i| Ok(self.key(&Type::Object(i))?.to_string()),
            fail: &format!(
                "return Err(napi_values::error::refused(env, {}, why));",
                at(lender.unwrap_or(Arg::Static))
            ),
            give: &|class, parts| format!("    give_{class}(env, {parts})\n"),
            end: &|_| String::new(),
        };
        let keeping = (self.writer).keeping(&around, function, owner, &args, &passes)?;
        let changing = (self.writer).changing(&around, function, owner, &args, &passes)?;
        let is_kept = keeping.is_some() || changing.is_some();
        if let Some(body) = keeping {
            if function.keeps().is_some() {
                // What it keeps is a `Packed`, also where nothing lends JavaScript a list.
                self.writer.generics.insert(PACKED);
            }
            lines += &body;
        } else if let Some(body) = changing {
            let _ = writeln!(lines, "{body}    give_{result}(env, given)");
        }
        let lending = match is_kept {
            true => None,
            false => self.writer.lending(function, owner, &args, &passes)?,
        };
        match lending {
            _ if is_kept => {}
            Some(it) if it.is_one => return Err("it lends one value".into()),
            Some(it) => {
                lines += &it.lines;
                let of = function.ok.some();
                let give = format!("give_{}(env", self.key(of)?);
                let _ = match (it.is_option, it.is_static) {
                    (false, _) => writeln!(lines, "    {give}, {})", it.lent),
                    (true, true) => writeln!(
                        lines,
                        "    if given.is_none() {{\n        return raw::null(env);\n    }}\n    {give}, {})",
                        it.lent
                    ),
                    (true, false) => writeln!(
                        lines,
                        "    if is_some {{ {give}, {}) }} else {{ raw::null(env) }}",
                        it.lent
                    ),
                };
            }
            None => {
                let values: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
                let call = self.writer.value(function, owner, &values)?;
                let _ = writeln!(lines, "    let given = {call};");
                ends(&mut lines, &passes, None);
                let _ = writeln!(lines, "    give_{result}(env, given)");
            }
        }
        let own = format!("f{n}_{}", snake(function.name()));
        let params: String = args
            .iter()
            .map(|it| format!(", {}: &'s Js", place(function, it.0).1))
            .collect();
        let clause = super::panics(self.native.api.may_panic.contains(&function.path));
        let text = format!(
            "/// `{called}`.\npub fn {own}<'s>(env: &mut Env<'s>{params}) -> Result<&'s Js, Raised>{clause}{{\n{lines}}}\n"
        );
        let module = self.writer.module(owner);
        self.add(&module, called, &own, &text)
    }

    fn finish(mut self) -> Result<Files> {
        let library = self.writer.abi.prefix.clone();
        let (name, raw) = (crate_of(&library), raw_of(&library));
        let has_tasks = !self.work.is_empty();
        if has_tasks {
            self.tasks(&raw)?;
        }
        let contract = crate::header::native_contract_hash(self.writer.abi);
        self.add_own(
            "contract",
            &format!(
                "/// The semantic ABI contract of this addon.\npub fn contract<'s>(env: &mut Env<'s>) -> Result<&'s Js, Raised> {{\n    raw::bigint(env, false, {contract}, 0)\n}}\n"
            ),
        )?;
        let free = format!(
            "/// Drops what a handle has now. It does nothing for one without a value.\npub fn {FREE}<'s>(env: &mut Env<'s>, js: &'s Js) -> Result<&'s Js, Raised> {{\n    \
             let begun = match value(env, js) {{\n        None => return Err(unexpected(env, \"the handle\", \"a handle of {library}\", js)),\n{}        \
             Some(_) => Ok(()),\n    }};\n    match begun {{\n        Ok(()) | Err(Status::Moved) => give_unit(env, ()),\n        \
             Err(why) => Err(refused(env, \"the handle\", why)),\n    }}\n}}\n",
            self.frees
        );
        self.add_own(FREE, &free)?;
        let crates = self.native.api.crates.join(", ");
        // Only a library with a value that borrows names it.
        let (kept, uses, reach) = match self.rest_names.is_empty() {
            true => ("", "", "Value".to_string()),
            false => (
                "use ffi_runtime::retained::Kept;\n",
                "use ffi_runtime::retained::{Keeping, Kept, Parts, Sharing};\n",
                format!("{{Value, {}}}", self.rest_names.join(", ")),
            ),
        };
        let direct_lists: String = self.direct_lists.values().cloned().collect();
        let all_types = format!("{direct_lists}{}", self.types);
        let raw_text = format!(
            "{HEAD}
//! What an external of {library} has, and the two functions that reach it. `mir2llvm` writes them over Node-API.

#![targets(\"x86_64-linux\")]

use ffi_runtime::call::Text;
use ffi_runtime::cross::{{Borrow, Loan}};
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::handle::Handle;
{kept}use napi_raw::{{{}Env, Js, Raised}};
use napi_values::lent::Lent;

{}pub enum Value {{
{}}}

{}{DECLARED}{}}}
",
            if has_tasks { "Done, " } else { "" },
            self.rests,
            self.values,
            match has_tasks {
                true => format!(
                    "/// What another thread does for an async function.\npub enum Work {{\n{}}}\n\n\
                     /// What came of it.\n#[derive(Drop)]\npub enum Answer {{\n    Cancelled,\n{}}}\n\n",
                    self.work, self.answers
                ),
                false => String::new(),
            },
            if has_tasks { DECLARED_QUEUE } else { "" }
        );
        let types = format!(
            "{HEAD}
//! What makes a value of JavaScript's, and one of Rattle's of that.

use ffi_runtime::call::{{self, Taken, Text}};
use ffi_runtime::cross::{{Borrow, Loan, Nearby}};
use ffi_runtime::exclusive::Exclusive;
use ffi_runtime::gate::Status;
use ffi_runtime::handle::Handle;
{uses}use napi_values::error::{{checked, unexpected, unfit}};
use napi_values::lent::Lent;
use napi_values::number::*;
use napi_values::parts::{{check, count, put, room, tag}};
use napi_values::raw::{{self, Env, Js, Raised}};
use {raw}::{reach};
ghost {{ from Rattle.core.specs.Unsafe.Slot use AreFull }};
ghost {{ from native.List use take }};

{}
/// Node-API calls it once JavaScript has lost an external, or if there is none.
pub fn end(it: Box<Value>) {{
    match *it {{
{}    }}
}}

/// A new external.
pub fn made<'s>(env: &Env<'s>, it: Value) -> Result<&'s Js, Raised> {{
    store(env, Box::new(it))
}}

/// Drops the value of a handle, which stays without one.
pub fn ended<T: Drop>(handle: &Handle<T>) -> Result<(), Status> {{
    match call::take(handle) {{
        Ok(it) => {{
            let _ = it.into_value();
            Ok(())
        }}
        Err(why) => Err(why),
    }}
}}

{}",
            REACH.replace("RAW", &raw),
            self.drops,
            all_types
        );
        let addon_proofs = match self.direct_lists.is_empty() {
            true => TACTIC.into(),
            false => format!("{TACTIC}\n{}", self.direct_proofs(&name)),
        };
        let named = self.writer.crates.borrow().clone();
        let mut deps: BTreeSet<&str> = named.iter().map(String::as_str).collect();
        deps.extend(["ffi_runtime", "history", "napi_raw", "napi_values"]);
        let deps_of = |all: &BTreeSet<&str>| list("deps", all.iter().map(|it| it.to_string()));
        let below = deps_of(&deps);
        deps.extend(["ffi_free", &raw]);
        let addon = Addon {
            end: Some(format!("{name}::types::end")),
            functions: self.functions,
            tasks: has_tasks.then(|| Tasks {
                run: format!("{name}::tasks::run"),
                deliver: format!("{name}::tasks::deliver"),
                skip: format!("{name}::tasks::skip"),
                lose: format!("{name}::tasks::lose"),
            }),
        };
        let mut manifest = format!(
            "# Written by `snek ffi`. Do not edit.\n{}\n[c]\nno-interp-reason = \"These generated ABI entry points require a foreign caller.\"\n{}opaque = [\"napi_raw::Env\", \"napi_raw::Js\"]\n\n",
            deps_of(&deps),
            list(
                "handles",
                ["Value", "Work", "Answer"]
                    .iter()
                    .take(if has_tasks { 3 } else { 1 })
                    .map(|it| format!("{raw}::{it}"))
            )
        );
        manifest += "[c.node]\n";
        if let Some(it) = &addon.end {
            let _ = writeln!(manifest, "end = \"{it}\"");
        }
        if let Some(it) = &addon.tasks {
            let _ = writeln!(
                manifest,
                "\n[c.node.tasks]\nrun = \"{}\"\nskip = \"{}\"\ndeliver = \"{}\"\nlose = \"{}\"",
                it.run, it.skip, it.deliver, it.lose
            );
        }
        manifest += "\n[c.node.functions]\n";
        for (name, path) in &addon.functions {
            let _ = writeln!(manifest, "\"{name}\" = \"{path}\"");
        }
        manifest += "\n[c.exports]\n";
        let tasks = addon.tasks.iter();
        let tasks = tasks.flat_map(Tasks::paths);
        let paths: BTreeSet<&String> = (addon.functions.values().chain(&addon.end))
            .chain(tasks)
            .collect();
        for path in paths {
            let _ = writeln!(manifest, "\"{path}\" = \"{}\"", path.replace("::", "_"));
        }
        manifest += "\n[c.imports]\n";
        for (path, symbol) in imports(&raw, has_tasks) {
            let _ = writeln!(manifest, "\"{path}\" = \"{symbol}\"");
        }
        let mut main = format!(
            "{HEAD}\n//! The Node-API addon of {crates}, which Rattle proves with them. `snek c {name} --node` makes it.\n\n#![targets(\"x86_64-linux\")]\n#![never_panics]\n\n"
        );
        let modules = &mut self.writer.modules;
        for (it, text) in modules.iter_mut() {
            let retained = match text.contains("retained::") {
                true => "use ffi_runtime::retained;\n",
                false => "",
            };
            let more = match it.as_str() {
                "values" => format!(
                    "use ffi_runtime::gate::Status;\nuse napi_values::error::{{checked, refused, unexpected, unfit}};\n{}use {raw}::Value;\n",
                    match text.contains("room(") {
                        true => "use napi_values::parts::{put, room};\n",
                        false => "",
                    }
                ),
                "tasks" => format!(
                    "use ffi_runtime::task;\nuse napi_values::error::unexpected;\nuse napi_values::parts::put;\nuse std::boxed::Box;\nuse {raw}::{{Answer, Value, Work}};\n"
                ),
                _ => String::new(),
            };
            *text = format!("{HEAD}\n{USES}{retained}{more}\n{text}");
        }
        modules.insert("types".into(), types);
        modules.insert("models".into(), models(&raw, has_tasks));
        for it in modules.keys() {
            let public = if it == "models" { "" } else { "pub " };
            let _ = writeln!(main, "{public}mod {it};");
        }
        main += "\nfn main() {}\n";
        let mut files = vec![
            (
                format!("{raw}/snek.toml"),
                format!("# Written by `snek ffi`. Do not edit.\n{below}"),
            ),
            (format!("{raw}/src/lib.rt"), raw_text),
            (format!("{raw}/proofs/Lib.antt"), TACTIC.into()),
            (format!("{name}/snek.toml"), manifest),
            (format!("{name}/src/main.rt"), main),
            (format!("{name}/imports.axioms"), axioms(&raw, has_tasks)),
            (format!("{name}/proofs/Lib.antt"), addon_proofs),
        ];
        // Rattle has no such goal of a type that no function uses, and refuses a file that names one.
        // Nor has it one of `Kept` where that is in no handle, as here.
        if !self.writer.generics.is_empty() {
            let text = invariants(&name, &self.writer.generics, false);
            files.push((format!("{name}/proofs/Invariants.antt"), text));
        }
        let sources = std::mem::take(&mut self.writer.modules).into_iter();
        files.extend(sources.map(|(it, text)| (format!("{name}/src/{it}.rt"), text)));
        Ok(files)
    }
}

/// Both functions, as a program defines them. Only the wrappers of these, in the crate above, say how long what they give is there.
const DECLARED: &str = "\
unsafe extern \"Rattle\" {
    #[never_panics]
    pub unsafe fn value(env: &Env<'_>, js: &Js) -> Option<&'static Value>;

    #[never_panics]
    pub unsafe fn store(env: &Env<'_>, it: Box<Value>) -> Result<&'static Js, Raised>;
";

const DECLARED_QUEUE: &str = "
    #[never_panics]
    pub safe fn queue(env: &Env<'_>, then: &Js, work: Box<Work>) -> Done;
";

const REACH: &str = "\
/// What this library's external has, or none for any other value.
#[inline]
pub fn value<'s>(env: &Env<'s>, js: &'s Js) -> Option<&'s Value> {
    unsafe { RAW::value(env, js) }
}

/// A new external, which has the value. If there is no memory for one, `end` drops it.
#[inline]
fn store<'s>(env: &Env<'s>, it: Box<Value>) -> Result<&'s Js, Raised> {
    unsafe { RAW::store(env, it) }
}
";

/// The contracts of an addon, with those of its tasks if it has any.
fn contracts(raw: &str, has_tasks: bool) -> String {
    let more = if has_tasks { QUEUE } else { "" };
    format!("{IMPORTS}{more}").replace(RAW, raw)
}

/// The path of each function that Node-API or `mir2llvm` has, and its name there.
fn imports(raw: &str, has_tasks: bool) -> Vec<(String, String)> {
    let text = contracts(raw, has_tasks);
    let all = text.lines().filter_map(|it| {
        let (path, symbol) = it.strip_prefix("axiom ")?.split_once(", of the symbol `")?;
        Some((path.into(), symbol.trim_end_matches('`').into()))
    });
    all.collect()
}

fn axioms(raw: &str, has_tasks: bool) -> String {
    let text = contracts(raw, has_tasks);
    let mut all: Vec<&str> = text.split("\n\naxiom ").map(str::trim_end).collect();
    // Rattle sorts them by their names, which start with a crate's.
    all[1..].sort_by_key(|it| it.split(',').next());
    all.join("\n\naxiom ") + "\n"
}

fn models(raw: &str, has_tasks: bool) -> String {
    let queue = match has_tasks {
        true => format!(
            "
#[unsafe(defines({raw}::queue))]
fn queue(_env: &Env<'_>, _then: &Js, work: Box<{raw}::Work>) -> Done {{
    crate::tasks::lose(crate::tasks::run(work));
    unsafe {{ model::done() }}
}}
"
        ),
        false => String::new(),
    };
    format!(
        "{HEAD}{MODELS}
#[unsafe(defines({raw}::value))]
unsafe fn value(_env: &Env<'_>, _js: &Js) -> Option<&'static {raw}::Value> {{
    None
}}

#[unsafe(defines({raw}::store))]
unsafe fn store(_env: &Env<'_>, it: Box<{raw}::Value>) -> Result<&'static Js, Raised> {{
    crate::types::end(it);
    unsafe {{ Err(model::raise()) }}
}}
{queue}"
    )
}
