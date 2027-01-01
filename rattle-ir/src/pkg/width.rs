//! A direct call still has the resolved type, even for an alias or an inferred
//! `size_of_val`. Only the source can tell us about expressions folded before MIR.

use crate::layout::Abi;
use crate::syntax::{Callee, Generic, Program, Statement};
use crate::types::{Types, lookup};

pub(super) fn record(program: &Program, flags: &mut Vec<String>) {
    let mut types = Types::new(program);
    for (path, function) in &program.functions {
        let Some((krate, _)) = path.split_once("::") else {
            continue;
        };
        // The standard library implements memory primitives in terms of other
        // memory primitives. Its internal queries follow the target layout.
        if crate::stdlib::names().contains(&krate) {
            continue;
        }
        let Ok(body) = &function.body else { continue };
        let mut environment = None;
        crate::marks::walk(body, &mut |statement| {
            let Statement::Call(_, Callee::Function(name, args, _), _) = statement else {
                return;
            };
            let align = match name.as_str() {
                "core::mem::size_of" | "core::mem::size_of_val" => false,
                "core::mem::align_of" | "core::mem::align_of_val" => true,
                _ => return,
            };
            let env = environment.get_or_insert_with(|| types.own_terms(&function.generics));
            let id = match args.as_slice() {
                [Generic::Known(index)] => index
                    .checked_sub(function.generics.parameters)
                    .and_then(|at| lookup(env, at).ok()),
                _ => None,
            };
            let [four, eight, wide] = Abi::ALL.map(|abi| {
                let layout = types.layout(id?, abi).ok()?;
                Some(if align { layout.align } else { layout.size })
            });
            let prefix = if wide.is_none() || wide != eight {
                ""
            } else if wide != four {
                crate::interface::NARROW4
            } else {
                return;
            };
            let ty = id.map_or_else(|| "_".to_owned(), |id| types.name(id));
            let flag = format!("{prefix}{path}: {name}::<{ty}>");
            if !flags.contains(&flag) {
                flags.push(flag);
            }
        });
    }
}

#[cfg(test)]
mod test;
