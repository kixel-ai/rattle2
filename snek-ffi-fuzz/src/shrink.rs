//! Makes a case as small as it goes, as long as it fails in the same way.

use crate::check::{Failure, Kind};
use crate::model::{Api, Arg, Callee, Case, Field, Op, Param, Shape, State, Ty, Value, Wrap};
use std::collections::BTreeSet;

/// How many smaller cases to try at most. Each takes some seconds.
const TRIES: usize = 400;
/// How many to try at the same time.
const THREADS: usize = 8;

/// Checks a case for only this kind of failure.
pub type Probe<'p> = &'p (dyn Fn(&Case, &Kind) -> Result<(), Failure> + Sync);

pub fn shrink(case: &Case, failure: Failure, probe: Probe) -> (Case, Failure) {
    let mut best = (case.clone(), failure);
    let mut tries = 0;
    'smaller: loop {
        let less = smaller(&best.0);
        for some in less.chunks(THREADS) {
            if tries >= TRIES {
                break 'smaller;
            }
            tries += some.len();
            let kind = &best.1.kind;
            let found = std::thread::scope(|scope| {
                let all: Vec<_> = some
                    .iter()
                    .map(|it| scope.spawn(move || probe(it, kind).err()))
                    .collect();
                // All of them end first. The first one wins, whichever was the fastest, so a seed always gives the same.
                let all: Vec<_> = all.into_iter().map(|it| it.join().ok().flatten()).collect();
                let mut all = some.iter().zip(all);
                all.find_map(|(case, it)| Some((case.clone(), it.filter(|it| it.kind == *kind)?)))
            });
            if let Some(it) = found {
                best = it;
                continue 'smaller;
            }
        }
        break;
    }
    best
}

/// Every case that has a part less, the greatest parts first.
pub fn smaller(case: &Case) -> Vec<Case> {
    let mut all = Vec::new();
    let mut add = |it: Case| {
        // Without a step, some later ones can't be.
        let mut state = State::default();
        let mut script = Vec::new();
        for op in it.script {
            let mut next = state.clone();
            if next.apply(&it.api, &op).is_some() {
                state = next;
                script.push(op);
            }
        }
        let it = Case { script, ..it };
        if !it.script.is_empty() && it != *case && !all.contains(&it) {
            all.push(it);
        }
    };
    let len = case.script.len();
    let mut size = len / 2;
    while size > 0 {
        for from in (0..len).step_by(size) {
            let mut it = case.clone();
            it.script.drain(from..(from + size).min(len));
            add(it);
        }
        size /= 2;
    }
    for (at, op) in case.script.iter().enumerate() {
        if let Op::Call { then, .. } | Op::Drop { then, .. } = op {
            for n in 0..then.len() {
                let mut it = case.clone();
                if let Op::Call { then, .. } | Op::Drop { then, .. } = &mut it.script[at] {
                    then.remove(n);
                }
                add(it);
            }
        }
    }
    let called = case.callees();
    for i in 0..case.api.functions.len() {
        if called.contains(&Callee::Free(i)) {
            functions(case, i).into_iter().for_each(&mut add);
        }
    }
    for i in used(case) {
        fields(case, i).into_iter().for_each(&mut add);
    }
    values(case).into_iter().for_each(&mut add);
    all
}

/// The types that a function that is called has.
fn used(case: &Case) -> BTreeSet<usize> {
    let mut all = BTreeSet::new();
    for it in case.callees() {
        let Callee::Free(i) = it else { continue };
        let it = &case.api.functions[i];
        for ty in it
            .params
            .iter()
            .filter_map(|it| it.1.item())
            .chain([&it.ok, &it.err])
        {
            case.api.visit(ty, &mut |ty| {
                if let Ty::Named(i) = ty {
                    all.insert(*i);
                }
            });
        }
    }
    all
}

fn each_call(script: &mut [Op], change: &mut dyn FnMut(Callee, &mut Vec<Arg>)) {
    for op in script {
        let then = match op {
            Op::Call { call, then, .. } => {
                change(call.callee, &mut call.args);
                then
            }
            Op::Drop { then, .. } => then,
            Op::Refused(it) => {
                change(it.call.callee, &mut it.call.args);
                continue;
            }
        };
        then.iter_mut()
            .for_each(|it| change(it.call.callee, &mut it.call.args));
    }
}

/// With one parameter less, or a simpler result.
fn functions(case: &Case, i: usize) -> Vec<Case> {
    let mut all = Vec::new();
    let own = &case.api.functions[i];
    for at in 0..own.params.len() {
        if own.echo == Some(at) {
            continue;
        }
        let mut it = case.clone();
        let function = &mut it.api.functions[i];
        function.params.remove(at);
        function.echo = function.echo.map(|echo| echo - usize::from(echo > at));
        // What is wrong with this parameter goes with it, and is about another place after it.
        for op in &mut it.script {
            if let Op::Call { then, .. } | Op::Drop { then, .. } = op {
                then.retain(|it| it.call.callee != Callee::Free(i) || it.at != at);
            }
        }
        it.script.retain(
            |it| !matches!(it, Op::Refused(it) if it.call.callee == Callee::Free(i) && it.at == at),
        );
        for op in &mut it.script {
            let then = match op {
                Op::Call { then, .. } | Op::Drop { then, .. } => then.as_mut_slice(),
                Op::Refused(it) => std::slice::from_mut(it),
            };
            for it in then
                .iter_mut()
                .filter(|it| it.call.callee == Callee::Free(i) && it.at > at)
            {
                it.at -= 1;
            }
        }
        each_call(&mut it.script, &mut |callee, args| {
            if callee == Callee::Free(i) {
                args.remove(at);
            }
        });
        all.push(it);
    }
    let mut with = |change: &dyn Fn(&mut crate::model::Function)| {
        let mut it = case.clone();
        change(&mut it.api.functions[i]);
        all.push(it);
    };
    if own.wrap != Wrap::Whole {
        with(&|it| (it.wrap, it.err) = (Wrap::Whole, Ty::Unit));
    }
    if own.err != Ty::Unit {
        with(&|it| it.err = Ty::Unit);
    }
    // The others have no form for a `()` in them in some language.
    if own.ok != Ty::Unit && matches!(own.wrap, Wrap::Whole | Wrap::Result) {
        with(&|it| (it.ok, it.echo) = (Ty::Unit, None));
    }
    all
}

/// With one field less in a type, wherever there is a value of it.
fn fields(case: &Case, i: usize) -> Vec<Case> {
    let mut all = Vec::new();
    let variants: Vec<&Vec<Field>> = match &case.api.types[i].shape {
        Shape::Struct(all) => vec![all],
        Shape::Enum(all) => all.iter().map(|it| &it.1).collect(),
    };
    for (n, own) in variants.iter().enumerate() {
        // A struct without fields is another kind of thing.
        let least = usize::from(matches!(case.api.types[i].shape, Shape::Struct(_)));
        if own.len() <= least {
            continue;
        }
        for at in 0..own.len() {
            let mut it = case.clone();
            match &mut it.api.types[i].shape {
                Shape::Struct(all) => all.remove(at),
                Shape::Enum(all) => all[n].1.remove(at),
            };
            let api = &case.api;
            each_call(&mut it.script, &mut |callee, args| {
                for ((_, param), arg) in api.signature(callee).params.iter().zip(args) {
                    let (Some(ty), Arg::Value(value)) = (param.item(), arg) else {
                        continue;
                    };
                    if let (Param::Slice(_) | Param::OptionSlice(_), Value::All(all)) =
                        (param, &mut *value)
                    {
                        all.iter_mut()
                            .for_each(|it| without(api, ty, it, (i, n, at)));
                    } else {
                        without(api, ty, value, (i, n, at));
                    }
                }
            });
            all.push(it);
        }
    }
    all
}

/// Takes a field out of each value of a type in this one. `gone` is the type, the variant and the field.
fn without(api: &Api, ty: &Ty, value: &mut Value, gone: (usize, usize, usize)) {
    let each = |types: Vec<&Ty>, values: &mut Vec<Value>| {
        types
            .into_iter()
            .zip(values)
            .for_each(|(ty, it)| without(api, ty, it, gone));
    };
    match (ty, value) {
        (Ty::Option(ty), Value::Some(it)) => without(api, ty, it, gone),
        (Ty::Vec(ty), Value::All(all)) => all.iter_mut().for_each(|it| without(api, ty, it, gone)),
        (Ty::Tuple(types), Value::All(all)) => each(types.iter().collect(), all),
        (Ty::Named(i), value) => {
            let (n, fields, values) = match (&api.types[*i].shape, value) {
                (Shape::Struct(fields), Value::All(all)) => (0, fields, all),
                (Shape::Enum(variants), Value::Variant(n, all)) => (*n, &variants[*n].1, all),
                _ => return,
            };
            each(fields.iter().map(|it| &it.ty).collect(), values);
            if (*i, n) == (gone.0, gone.1) {
                values.remove(gone.2);
            }
        }
        _ => {}
    }
}

/// With one argument as simple as it can be.
fn values(case: &Case) -> Vec<Case> {
    let mut all = Vec::new();
    let mut count = 0;
    each_call(&mut case.script.clone(), &mut |_, args| count += args.len());
    for chosen in 0..count {
        let (mut it, mut at) = (case.clone(), 0);
        each_call(&mut it.script, &mut |callee, args| {
            for ((_, param), arg) in case.api.signature(callee).params.iter().zip(args) {
                if at == chosen
                    && let Arg::Value(value) = arg
                {
                    match param {
                        Param::Slice(_) | Param::Bytes => *value = Value::All(Vec::new()),
                        Param::Str => *value = Value::Text(String::new()),
                        Param::OptionStr | Param::OptionSlice(_) => *value = Value::None,
                        it => simplify(it.ty(), value),
                    }
                }
                at += 1;
            }
        });
        all.push(it);
    }
    all
}

fn simplify(ty: Option<&Ty>, value: &mut Value) {
    match value {
        Value::Bool(it) => *it = false,
        Value::Number(it) => *it = "0".into(),
        Value::Text(it) => it.clear(),
        Value::Some(_) => *value = Value::None,
        Value::All(all) if matches!(ty, Some(Ty::Vec(_))) => all.clear(),
        Value::All(all) | Value::Variant(_, all) => {
            all.iter_mut().for_each(|it| simplify(None, it))
        }
        Value::Unit | Value::None => {}
    }
}
