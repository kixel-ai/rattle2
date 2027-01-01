//! Line maps and the second set of functions compiled for AVX2. Sharing is decided on the lowered program.

use crate::map::Map;
use crate::types::Result;
use rattle_lower::mono::Item;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Before what only targets of one pointer size have.
const NARROW: &str = "#[cfg(target_pointer_width = \"32\")]\n";
const WIDE: &str = "#[cfg(target_pointer_width = \"64\")]\n";

/// What every function of the second copy has, or a caller into which it is inlined.
const AVX2: &str = "#[target_feature(enable = \"avx2,fma\")]\n";
pub const INLINE_ALWAYS: &str = "#[inline(always)]\n";

/// The build for which there are two sets, as in `simd.rs`.
macro_rules! two_sets {
    () => {
        r#"all(target_arch = "x86_64", target_feature = "sse2", not(all(target_feature = "avx2", target_feature = "fma")), not(mir2rs_scalar))"#
    };
}

/// By which the library calls a function that has a copy, and the start of the module with the copies.
const PICK: &str = concat!(
    "\
/// Calls a function, or its copy for AVX2 and FMA if there is one and the CPU has both. It asks the same of its caller as the
/// function does.
#[cfg(",
    two_sets!(),
    ")]
macro_rules! pick {
    ($function:ident($($argument:expr),*)) => {
        // The copy also asks that the CPU has both.
        if $crate::simd::choice::has_avx2() { $crate::mir::avx2::$function($($argument),*) } else { $crate::mir::$function($($argument),*) }
    };
}
#[cfg(not(",
    two_sets!(),
    "))]
macro_rules! pick {
    ($function:ident($($argument:expr),*)) => { $crate::mir::$function($($argument),*) };
}
pub(crate) use pick;

/// What reaches a vector, once more, with all that it calls. Only a CPU with AVX2 and FMA can run it.
#[cfg(",
    two_sets!(),
    ")]
pub mod avx2 {
use super::*;

// SAFETY: only the functions here use it, which nobody may call where the CPU lacks AVX2.
const SET: simd::Avx2 = unsafe { simd::Avx2::new() };

"
);

#[derive(Default)]
pub struct Written {
    pub doc: String,
    pub text: String,
    /// Where the ordinary body calls through `pick!` but a copy calls directly.
    pub picked: Option<(String, Vec<Option<usize>>)>,
    pub attributes: String,
    pub alias: Option<(Item, String, String)>,
    pub paths: Vec<String>,
    pub lines: Vec<Option<usize>>,
    pub calls: Vec<Item>,
}

/// Calls are edges between the emitted items. Taking an address never adds an edge.
pub fn write(
    check: String,
    definitions: Vec<Written>,
    items: Vec<(Item, Written)>,
    roots: BTreeSet<Item>,
    entries: BTreeSet<Item>,
    addressed: BTreeSet<Item>,
) -> Result<(String, Map)> {
    let mut output = Output {
        line: check.lines().count() + 1,
        text: check,
        map: Map::default(),
    };
    for it in &definitions {
        output.add(it, &it.attributes, &it.text, &it.lines);
    }
    // Fusion can replace a call with a vector operation. Only keep bodies that the Rust code still uses.
    let found: HashMap<_, _> = items.iter().map(|(id, it)| (*id, it)).collect();
    let live = reachable(&found, &roots, true)?;
    for (id, it) in &items {
        if !live.contains(id) {
            continue;
        }
        if let Some((_, first, own)) = &it.alias {
            output.push(&format!("{NARROW}pub use self::{first} as {own};\n{WIDE}"));
        }
        match &it.picked {
            Some((text, lines)) => output.add(it, &it.attributes, text, lines),
            None => output.add(it, &it.attributes, &it.text, &it.lines),
        }
    }
    if !entries.is_empty() {
        let chosen = reachable(&found, &entries, false)?;
        let recursive = recursive(&found, &chosen);
        output.push(PICK);
        for (id, it) in &items {
            if !chosen.contains(id) {
                continue;
            }
            // rustc refuses inline(always) beside target_feature. Only helpers guaranteed
            // to inline can inherit the features of every caller.
            let attr = match it.attributes.strip_prefix(INLINE_ALWAYS) {
                Some(rest) if recursive.contains(id) || addressed.contains(id) => {
                    format!("{AVX2}#[inline]\n{rest}")
                }
                Some(_) if !entries.contains(id) => it.attributes.clone(),
                Some(rest) => format!("{AVX2}{rest}"),
                None => format!("{AVX2}{}", it.attributes),
            };
            output.add(it, &attr, &it.text, &it.lines);
        }
        output.push("}\n");
    }
    Ok((output.text, output.map))
}

/// Kosaraju's two passes over the post-fusion calls. A component is recursive iff it
/// has more than one member or its only member calls itself.
fn recursive(items: &HashMap<Item, &Written>, chosen: &BTreeSet<Item>) -> HashSet<Item> {
    let mut callers = HashMap::<Item, Vec<Item>>::new();
    let mut order = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = Vec::new();
    for &root in chosen {
        stack.push((root, false));
        while let Some((id, done)) = stack.pop() {
            if done {
                order.push(id);
            } else if seen.insert(id) {
                stack.push((id, true));
                for &callee in &items[&id].calls {
                    callers.entry(callee).or_default().push(id);
                    stack.push((callee, false));
                }
            }
        }
    }
    let mut recursive = HashSet::new();
    for root in order.into_iter().rev() {
        if !seen.remove(&root) {
            continue;
        }
        let mut component = vec![root];
        let mut at = 0;
        while let Some(id) = component.get(at) {
            for &caller in callers.get(id).into_iter().flatten() {
                if seen.remove(&caller) {
                    component.push(caller);
                }
            }
            at += 1;
        }
        if component.len() > 1 || items[&root].calls.contains(&root) {
            recursive.extend(component);
        }
    }
    recursive
}

/// The ordinary set must include both pointer widths. AVX2 copies are only for x86-64.
pub(crate) fn reachable(
    items: &HashMap<Item, &Written>,
    roots: &BTreeSet<Item>,
    include_narrow: bool,
) -> Result<BTreeSet<Item>> {
    let mut seen = BTreeSet::new();
    let mut left: Vec<_> = roots.iter().copied().collect();
    while let Some(id) = left.pop() {
        if !seen.insert(id) {
            continue;
        }
        let it = items
            .get(&id)
            .ok_or_else(|| format!("no Rust body for {id:?}"))?;
        left.extend(&it.calls);
        if include_narrow && let Some((target, ..)) = &it.alias {
            left.push(*target);
        }
    }
    Ok(seen)
}

struct Output {
    line: usize,
    text: String,
    map: Map,
}

impl Output {
    fn push(&mut self, text: &str) {
        self.line += text.matches('\n').count();
        self.text.push_str(text);
    }

    fn add(&mut self, it: &Written, attributes: &str, text: &str, statements: &[Option<usize>]) {
        self.push(&it.doc);
        let first = self.line;
        self.push(attributes);
        if !it.paths.is_empty() {
            let mut lines = vec![None; self.line - first];
            lines.extend(statements);
            lines.resize(self.line - first + text.lines().count(), None);
            for path in &it.paths {
                self.map.add(path, first, &lines);
            }
        }
        self.push(text);
        self.push("\n");
    }
}
