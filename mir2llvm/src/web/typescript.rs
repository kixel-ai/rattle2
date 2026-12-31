//! The declarations of a package, by the generator that every binding of JavaScript's has. Where a value lies stays in
//! [`Description`].

use super::{Description, Is, Variant};
use rattle_ir::types::Result;
use snek_ts::{self as ts, Bindings, Type, TypedArray};

const OWN: &str = "export interface Api {
  /**
   * Runs this at once with the memory of a `Vec<T>` or `&mut [T]`, which it can read and write. An element is an integer of a fixed
   * width or a `MaybeNan`. It refuses what a write could break, for which there is `copyOut`: a `&[T]`, a list of `f32` or `f64`, and
   * a list that something still borrows. The view must not escape the callback.
   */
  withView<T>(value: Owned, run: (view: NumericArray) => T): T;
  copyText(value: Owned): string;
  /** Frees a region of `reserve`. */
  release(region: Region): void;
  /**
   * Runs this, and then frees all that was made in it at once. Whatever it gives has to be JavaScript's own: each handle and region
   * from in there has expired. It takes regions from before, and no handles.
   */
  arena<T>(run: () => T): T;
}
export declare function instantiate(wasm: BufferSource, index: string): Promise<Api>;
/** Fixed-size reservations with revocable leases. */
export declare class RegionPool {
  constructor(api: Api, length: number, count?: number);
  acquire(): Region;
  release(slot: Region): void;
  [Symbol.dispose](): void;
}
";

fn variant(it: &Variant) -> ts::Variant<'_> {
    let fields = it.members.iter().map(|it| (it.name.as_deref(), it.of));
    ts::Variant {
        tag: &it.name,
        fields: fields.collect(),
    }
}

/// An integer's kind, as its layout says whether it is a word.
fn integer(description: &Description, at: usize, bits: u32, is_signed: bool) -> Result<Type<'_>> {
    Type::integer(bits, is_signed, description.layouts[at].word)
}

/// The array that has numbers of this type.
fn typed(description: &Description, at: usize) -> Result<TypedArray> {
    let number = match description.types[at] {
        Is::Integer(bits, is_signed) => integer(description, at, bits, is_signed)?,
        Is::Single | Is::MaybeSingle => Type::Number(TypedArray::Float32),
        Is::Double | Is::MaybeDouble => Type::Number(TypedArray::Float64),
        _ => Type::Undeclared,
    };
    match number {
        Type::Number(it) => Ok(it),
        _ => Err(format!(
            "no typed array has elements like {:?}",
            description.types[at]
        )),
    }
}

/// The types that a caller finds in values of these.
fn within(description: &Description, mut next: Vec<usize>) -> Vec<bool> {
    let mut found = vec![false; description.types.len()];
    while let Some(it) = next.pop() {
        if std::mem::replace(&mut found[it], true) || description.private.contains(&it) {
            continue;
        }
        match &description.types[it] {
            Is::Reference(memory) => next.push(description.memories[*memory].of),
            Is::String(list) | Is::Text(list) | Is::Vec(list) | Is::Slice(list) => {
                next.push(description.memories[list.memory].of);
            }
            Is::Struct(it) => next.extend(it.members.iter().map(|it| it.of)),
            Is::Enum(all) => next.extend(all.iter().flat_map(|it| &it.members).map(|it| it.of)),
            _ => {}
        }
    }
    found
}

/// The declarations, and the table by which `shared.mjs` finds each operation.
pub fn generate(description: &Description) -> Result<(String, Bindings)> {
    let all = description.functions.iter().flat_map(|it| &it.parameters);
    // The rest are of private fields, or of bytes that a caller lends as a region.
    let mut own: Vec<usize> = all.filter(|it| it.lent.is_none()).map(|it| it.of).collect();
    let taken = within(description, own.clone());
    own.extend(description.functions.iter().map(|it| it.result));
    let declared = within(description, own);
    let mut types = Vec::new();
    for (at, is) in description.types.iter().enumerate() {
        // A caller makes a borrow only to pass it on.
        let can_make =
            !description.opaque.contains(&at) && (taken[at] || !description.borrowed.contains(&at));
        types.push(match is {
            _ if !declared[at] => Type::Undeclared,
            Is::Unit => Type::Unit,
            Is::Boolean => Type::Bool,
            Is::Single | Is::Double | Is::MaybeSingle | Is::MaybeDouble => {
                Type::Number(typed(description, at)?)
            }
            Is::Integer(bits, is_signed) => integer(description, at, *bits, *is_signed)?,
            Is::Reference(memory) => Type::Reference(description.memories[*memory].of),
            Is::Array(it) => Type::Array(typed(description, it.of)?),
            Is::Hidden => Type::Hidden,
            _ if description.private.contains(&at) => Type::Hidden,
            Is::Struct(it) => Type::Struct(variant(it), can_make),
            Is::Enum(all) => Type::Enum(all.iter().map(variant).collect(), can_make),
            Is::String(list) | Is::Text(list) | Is::Vec(list) | Is::Slice(list) => Type::List {
                element: description.memories[list.memory].of,
                text: matches!(is, Is::String(_) | Is::Text(_)),
                can_make,
                can_split: true,
            },
        });
    }
    let functions = description.functions.iter().map(|it| ts::Function {
        export: &it.export,
        call: &it.call,
        parameters: it
            .parameters
            .iter()
            .map(|it| {
                let is = &description.types[it.of];
                let access = match is {
                    _ if it.is_changed => ts::Access::Change,
                    // The caller keeps what these lead to.
                    Is::Reference(_) | Is::Slice(_) | Is::Text(_) => ts::Access::Read,
                    _ => ts::Access::Take,
                };
                match (it.lent, is) {
                    (Some(_), _) => ts::Parameter::Region(it.of, access),
                    (None, Is::Reference(memory)) if it.optional => {
                        ts::Parameter::Nullable(description.memories[*memory].of, access)
                    }
                    (None, Is::Reference(memory)) => {
                        ts::Parameter::Value(description.memories[*memory].of, access)
                    }
                    (None, _) => ts::Parameter::Value(it.of, access),
                }
            })
            .collect(),
        result: it.result,
        is_async: false,
    });
    let (text, bindings) = ts::generate(&description.names, &types, functions)?;
    Ok((format!("{text}{}{OWN}", ts::LOAD), bindings))
}
