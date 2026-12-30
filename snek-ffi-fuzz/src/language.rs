//! What each language can take of a case. A function that isn't here on purpose is one that `snek ffi` refuses by name, so a refusal of
//! any other is a failure.

use crate::Error;
use crate::model::{
    Api, Arg, Callee, Case, Class, Gives, Items, Misuse, Op, Param, Refused, State, Ty, Wrap,
};
use serde_json::{Value as Json, json};
use snek_ffi::Caller;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Language {
    C,
    Cpp,
    Go,
    Swift,
    Python,
    Kotlin,
    Node,
    Web,
}

impl Language {
    pub const ALL: [Language; 8] = [
        Language::C,
        Language::Cpp,
        Language::Go,
        Language::Swift,
        Language::Python,
        Language::Kotlin,
        Language::Node,
        Language::Web,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Language::C => "c",
            Language::Cpp => "cpp",
            Language::Go => "go",
            Language::Swift => "swift",
            Language::Python => "python",
            Language::Kotlin => "kotlin",
            Language::Node => "node",
            Language::Web => "web",
        }
    }

    pub fn named(name: &str) -> Result<Language, Error> {
        let found = Self::ALL.into_iter().find(|it| it.name() == name);
        Ok(found.ok_or_else(|| {
            let all = Self::ALL.map(Self::name).join(", ");
            format!("no language is called {name}. There are {all}")
        })?)
    }

    /// Whose crate of glue it calls, or none for the web.
    pub fn caller(self) -> Option<Caller> {
        Some(match self {
            Language::C | Language::Cpp | Language::Go | Language::Swift => Caller::C,
            Language::Python => Caller::Python,
            Language::Kotlin => Caller::Kotlin,
            Language::Node => Caller::JavaScript,
            Language::Web => return None,
        })
    }

    /// The languages of one name share a library. Swift's has fewer functions, as one that it can't have refuses the whole file.
    pub fn group(self) -> &'static str {
        match self {
            Language::Swift | Language::Web => self.name(),
            it => it.caller().map_or("", Caller::word),
        }
    }

    /// Whether its bindings have this function.
    fn takes(self, api: &Api, callee: Callee) -> bool {
        let signature = api.signature(callee);
        let params = || signature.params.iter().map(|it| &it.1);
        // Whether some type in the signature is so, also inside of others.
        let has = |is: &dyn Fn(&Ty) -> bool| {
            let ok = match &signature.ok {
                Gives::Value(it) => Some(it),
                Gives::Lent(_) => None,
            };
            let err = (signature.wrap == Wrap::Result).then_some(&signature.err);
            let mut found = false;
            for it in params().filter_map(Param::item).chain(ok).chain(err) {
                api.visit(it, &mut |ty| found |= is(ty));
            }
            found
        };
        let borrows = |it: &Ty| matches!(it, Ty::Object(Class::Reader(_)));
        let changes_plain = |it: &Param| matches!(it, Param::Mut(ty) if api.is_plain(ty));
        match self {
            Language::C | Language::Cpp | Language::Go => true,
            Language::Swift => {
                let is_strange = |it: &Ty| match it {
                    Ty::Float(_) | Ty::Number("u128" | "i128") => true,
                    // Swift would have the numbers of such a list as signed.
                    Ty::Vec(it) => **it == Ty::Number("usize"),
                    Ty::Option(it) => **it == Ty::Unit,
                    _ => false,
                };
                let crosses = |it: &Param| match it {
                    Param::Slice(ty) => *ty != Ty::Number("usize"),
                    Param::OptionStr | Param::OptionSlice(_) => false,
                    it => !changes_plain(it),
                };
                let lends = signature.ok != Gives::Lent(Items::Number("usize"));
                // An error of Swift's is copied.
                let has_plain_error =
                    signature.wrap != Wrap::Result || api.is_plain(&signature.err);
                !has(&is_strange) && params().all(crosses) && lends && has_plain_error
            }
            // No value of Python's changes in place.
            Language::Python => !params().any(changes_plain),
            Language::Kotlin => {
                let is_listed = |it: &Ty| {
                    !matches!(it, Ty::Bool | Ty::Number(_))
                        || matches!(it, Ty::Number("u8" | "u64"))
                };
                let is_strange = |it: &Ty| match it {
                    Ty::Float(_) | Ty::Number("u128" | "i128") => true,
                    // A `Long` for a size has no number that a list can't have.
                    Ty::Number("usize") => api.has_wide_sizes,
                    Ty::Vec(it) => !is_listed(it),
                    _ => false,
                };
                let lists = |it: &Param| match it {
                    Param::Slice(ty) | Param::OptionSlice(ty) => is_listed(ty),
                    _ => true,
                };
                let lends = match &signature.ok {
                    Gives::Lent(Items::Number(of)) => is_listed(&Ty::Number(of)),
                    _ => true,
                };
                !has(&borrows)
                    && !has(&is_strange)
                    && !params().any(changes_plain)
                    && params().all(lists)
                    && lends
            }
            // JavaScript has no list of numbers but one of bytes, which nobody changes in place.
            Language::Node => {
                let crosses = |it: &Param| match it {
                    Param::Slice(ty) => *ty == Ty::Number("u8"),
                    Param::OptionStr | Param::OptionSlice(_) | Param::Bytes => false,
                    it => !changes_plain(it),
                };
                params().all(crosses)
            }
            // The web has no value that borrows, and numbers of 32 bits for sizes.
            Language::Web => {
                let is_wide =
                    |it: &Ty| api.has_wide_sizes && matches!(it, Ty::Number("usize" | "isize"));
                let lends = matches!(&signature.ok, Gives::Lent(Items::Number(it)) if is_wide(&Ty::Number(it)));
                !has(&borrows) && !has(&is_wide) && !lends
            }
        }
    }

    /// Whether a program in it can even make this mistake.
    fn errs(self, api: &Api, it: &Refused) -> bool {
        let signature = api.signature(it.call.callee);
        let Some((_, param)) = signature.params.get(it.at) else {
            return false;
        };
        match (self, it.misuse) {
            // Its compiler refuses the others, or its types have no way to write them.
            (Language::Swift, it) => matches!(it, Misuse::Borrowed | Misuse::Outlived),
            (Language::C, Misuse::Freed) => false,
            (Language::C, Misuse::Out) => {
                signature.wrap != Wrap::Whole || !matches!(signature.ok, Gives::Value(Ty::Unit))
            }
            (_, Misuse::Out) => false,
            (Language::Cpp, Misuse::Null | Misuse::Freed) => false,
            (Language::Go, Misuse::Null | Misuse::Tag) => false,
            (Language::Kotlin, Misuse::Null | Misuse::Tag) => false,
            // What borrows a list there is the caller's own memory, and never a list that another call lent.
            (Language::Node | Language::Web, Misuse::Outlived) => !matches!(param, Param::Str),
            _ => true,
        }
    }

    /// The lines that it replays, and the functions that they call. Without a function that it can't have, what that would have made or
    /// changed isn't there either.
    pub fn picks(self, case: &Case, lines: &[Json]) -> (Vec<Json>, BTreeSet<Callee>) {
        let api = &case.api;
        let (mut state, mut stale) = (State::default(), BTreeSet::new());
        let (mut picked, mut called) = (Vec::new(), BTreeSet::new());
        let whole = case.whole();
        for (op, line) in whole.iter().zip(lines) {
            let can = |it: &Refused| self.takes(api, it.call.callee) && self.errs(api, it);
            let mut line = line.clone();
            let mut op = op.clone();
            if let Op::Call { then, .. } | Op::Drop { then, .. } = &mut op {
                let (all, texts) = (std::mem::take(then), line["then"].take());
                let texts = texts.as_array().cloned().unwrap_or_default();
                let (kept, texts): (Vec<_>, Vec<_>) =
                    all.into_iter().zip(texts).filter(|it| can(&it.0)).unzip();
                *then = kept;
                if let Some(it) = line.as_object_mut() {
                    it.remove("then");
                }
                if !texts.is_empty() {
                    line["then"] = Json::Array(texts);
                }
            }
            let is_in = match &op {
                Op::Call { call, .. } => {
                    let knows = |it: &Arg| !matches!(it, Arg::Object(id) if stale.contains(id));
                    self.takes(api, call.callee) && call.args.iter().all(knows)
                }
                Op::Drop { .. } => true,
                Op::Refused(it) => can(it),
            };
            let mut next = state.clone();
            if is_in && next.apply(api, &op).is_some() {
                state = next;
                called.extend(op.calls().map(|it| it.callee));
                picked.push(line);
            } else if let Op::Call { call, .. } = &op {
                // What it would have changed is something else from here on.
                let params = api.signature(call.callee).params;
                for ((_, param), arg) in params.iter().zip(&call.args) {
                    let is_changed =
                        matches!(param, Param::Mut(_)) || call.callee == Callee::CellAdd;
                    if let (Arg::Object(id), true) = (arg, is_changed) {
                        stale.insert(*id);
                    }
                }
            }
        }
        picked.extend(
            state
                .left()
                .into_iter()
                .map(|id| json!({ "drop": format!("o{id}") })),
        );
        (picked, called)
    }
}
