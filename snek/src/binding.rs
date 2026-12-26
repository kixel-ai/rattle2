//! The shared conversion from a manifest's C binding to the lowerer's representation.

use rattle_lower::binding::Binding;
use snek::manifest::C;

pub fn of(c: &C) -> Binding {
    Binding {
        exports: c.exports.clone(),
        imports: c.imports.clone(),
        opaque: c.opaque.clone(),
        handles: c.handles.clone(),
        pointers: c.pointers.clone(),
        borrows: c.borrows.clone(),
        values: c.values.clone(),
    }
}
