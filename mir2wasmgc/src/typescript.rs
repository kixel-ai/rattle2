//! Adapt the WasmGC description to the caller's types. Memory layout stays here.

use crate::describe::{Description, Is, Variant};
use snek_ffi::typescript::{self as ts, Bindings, Type};

fn variant(v: &Variant) -> ts::Variant<'_> {
    ts::Variant {
        tag: &v.name,
        fields: v
            .members
            .iter()
            .map(|m| (m.name.as_deref(), m.of))
            .collect(),
    }
}

pub fn generate(description: &Description) -> Result<(String, Bindings), String> {
    let mut types = Vec::new();
    for (i, ty) in description.types.iter().enumerate() {
        let can_make = !description.opaque.contains(&i);
        types.push(match ty {
            Is::Unit => Type::Unit,
            Is::Boolean => Type::Bool,
            Is::Single | Is::Double => Type::Number,
            Is::Integer(bits, signed) => Type::Integer(*bits, *signed),
            Is::Character => return Err("no web binding for char".into()),
            Is::Reference(memory) => Type::Reference(description.memories[*memory].of),
            Is::Hidden => Type::Hidden,
            Is::Struct(v) => Type::Struct(variant(v), can_make),
            Is::Enum(v) => Type::Enum(v.iter().map(variant).collect(), can_make),
            Is::String(list) | Is::Text(list) | Is::Vec(list) | Is::Slice(list) => {
                let memory = &description.memories[list.memory];
                Type::List {
                    element: memory.of,
                    text: matches!(ty, Is::String(_) | Is::Text(_)),
                    can_make: memory.new.is_some() && memory.store.is_some(),
                    can_split: memory.load.is_some(),
                }
            }
        });
    }
    let functions = description.functions.iter().map(|f| ts::Function {
        export: &f.export,
        call: &f.call,
        parameters: f
            .parameters
            .iter()
            .map(|p| {
                if p.lent.is_some() {
                    ts::Parameter::Region
                } else if let Is::Reference(memory) = description.types[p.of] {
                    ts::Parameter::Value(description.memories[memory].of)
                } else {
                    ts::Parameter::Value(p.of)
                }
            })
            .collect(),
        result: f.result,
    });
    ts::generate(&description.names, &types, functions)
}
