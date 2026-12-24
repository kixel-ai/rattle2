//! Calls, as JSON that every language can repeat. A call has its arguments by the names of the Rattle source.
//!
//! A number is `{"int": "5"}`, as JavaScript's own JSON can't read 64 bits. Bytes are `{"hex": "00ff"}`, a variant
//! `{"enum": ["auth.Link", "Peer"]}`, a record `{"record": ["auth.Claims", {..}]}`, a pair `{"pair": [..]}`, and what an
//! earlier call gave `{"on": 7}`. An answer leaves out the names of enums and records, and an error is `{"error": ..}`.

use std::cell::RefCell;

use serde_json::{Map, Value, json};

thread_local! {
    static CALLS: RefCell<(usize, Vec<Value>)> = const { RefCell::new((0, Vec::new())) };
}

/// The calls since the last `take`.
pub fn take() -> Vec<Value> {
    CALLS.with_borrow_mut(|it| std::mem::take(&mut it.1))
}

pub fn call<const N: usize>(name: &str, args: [(&str, Value); N], answer: Value) {
    let args: Map<_, _> = args
        .map(|(name, it)| (name.to_string(), it))
        .into_iter()
        .collect();
    CALLS.with_borrow_mut(|it| {
        it.1.push(json!({ "call": name, "args": args, "answer": answer }));
    });
}

/// A value that only Rust makes, and the number that later calls have for it.
#[derive(Clone, Copy)]
pub struct Given<T> {
    pub it: T,
    number: usize,
}

impl<T> Given<T> {
    pub fn on(&self) -> Value {
        json!({ "on": self.number })
    }
}

/// A call that gives such a value, or nothing.
pub fn give<T, const N: usize>(
    name: &str,
    args: [(&str, Value); N],
    it: Option<T>,
) -> Option<Given<T>> {
    call(
        name,
        args,
        if it.is_some() {
            json!("given")
        } else {
            Value::Null
        },
    );
    CALLS.with_borrow_mut(|(number, calls)| {
        let it = it?;
        *number += 1;
        calls.last_mut().expect("the call")["gives"] = json!(*number);
        Some(Given {
            it,
            number: *number,
        })
    })
}

pub fn int(it: impl ToString) -> Value {
    json!({ "int": it.to_string() })
}

pub fn maybe(it: Option<u64>) -> Value {
    it.map_or(Value::Null, int)
}

pub fn hex(bytes: &[u8]) -> Value {
    let text: String = bytes.iter().map(|it| format!("{it:02x}")).collect();
    json!({ "hex": text })
}

pub fn variant(name: &str, it: impl std::fmt::Debug) -> Value {
    json!({ "enum": [name, format!("{it:?}")] })
}

pub fn result<T, E>(it: &Result<T, E>, ok: fn(&T) -> Value, error: fn(&E) -> Value) -> Value {
    match it {
        Ok(it) => ok(it),
        Err(it) => json!({ "error": error(it) }),
    }
}
