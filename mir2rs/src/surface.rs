//! How a value of each type in a signature crosses between safe Rust and MIR.

use crate::boundary::Direction;
use crate::emit::{Emitter, number};
use crate::types::{Id, Type};
use rattle_ir::interface::NON_ZERO;
pub use rattle_ir::surface::{Callback, Surface};
use rattle_lower::safe::{Inspect, Kind};

type Result<T> = std::result::Result<T, String>;

// ---- Values

/// Rust lays out what this leads to in its own way, so MIR can't have its address.
fn only_a_parameter(surface: &Surface) -> String {
    format!(
        "no translation here for `{}`, which has to be a function's own parameter",
        surface.rust()
    )
}

impl Emitter<'_, '_> {
    fn is_value(&self, id: Id) -> bool {
        self.unit
            .exports
            .named_type(id)
            .is_ok_and(|it| matches!(&*it.kind, Kind::Value(_)))
    }

    /// What a type of the library's holds by value, with MIR's type for each.
    pub fn parts(&mut self, surface: &Surface, id: Id) -> Result<Vec<(Surface, Id)>> {
        let own = match (surface, self.types.get(id).clone()) {
            (Surface::Tuple(_), _) => self.unit.tuple(id)?.unwrap_or_default(),
            (Surface::Array { .. }, Type::Array(own, _)) => vec![own],
            (
                Surface::Option(_) | Surface::Result(..) | Surface::Vec(_),
                Type::Named(_, arguments),
            ) => arguments,
            _ => return Ok(Vec::new()),
        };
        Ok(surface.parts().into_iter().cloned().zip(own).collect())
    }

    /// Whether a value of its own for MIR takes no more than moving this one. If it is also `shared`, two may be there
    /// at once: none of its types can change through a `&`, as an opaque one might.
    pub fn is_shallow(&mut self, surface: &Surface, id: Id, is_shared: bool) -> Result<bool> {
        match (surface, self.types.get(id)) {
            (Surface::Vec(element), Type::Named(_, arguments)) => {
                return self.unit.is_exact(element, arguments[0]);
            }
            (Surface::Slice { is_mut, .. }, _) => return Ok(!(*is_mut && is_shared)),
            (Surface::Named { .. }, _) => {
                let kind = self.unit.exports.named_type(id)?.kind.clone();
                let Kind::Value(it) = &*kind else {
                    return Ok(!is_shared || self.unit.is_copy(id)?);
                };
                for part in it.variants.iter().flat_map(|(.., parts)| parts) {
                    if !self.is_shallow(&part.surface, part.id, is_shared)? {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            _ => {}
        }
        for (surface, own) in self.parts(surface, id)? {
            if !self.is_shallow(&surface, own, is_shared)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// MIR's types for this `Vec`, its header and its allocator. The pin fixes what the header's numbers are: the
    /// capacity, and then the length.
    pub fn vec_types(&mut self, id: Id) -> Result<[String; 3]> {
        if !self.unit.exports.has_own_heap() {
            return Err("no translation for its `Vec`, as the crate has a `#[global_allocator]`, and Rust another".into());
        }
        let changed = || "its `Vec` isn't the one that mir2rs knows".to_string();
        let Type::Named(..) = self.types.get(id) else {
            return Err(changed());
        };
        let [header, global] = match self.types.variants(id)? {
            [fields] => <[Id; 2]>::try_from(fields.as_slice()).map_err(|_| changed())?,
            _ => return Err(changed()),
        };
        let Type::Named(_, arguments) = self.types.get(header) else {
            return Err(changed());
        };
        let fields = match self.types.variants(header)? {
            [fields] => fields.clone(),
            _ => return Err(changed()),
        };
        let fields: Vec<&Type> = fields.iter().map(|&it| self.types.get(it)).collect();
        if fields != [&Type::NonNull, &Type::Usize, &Type::Usize] || arguments.len() != 1 {
            return Err(changed());
        }
        Ok([self.ty(id)?, self.ty(header)?, self.ty(global)?])
    }

    fn check_vec_copy(&self, element: &Surface, own: Id, converter: &str) -> Result<()> {
        if self.no_boundary_alloc {
            return Err(format!(
                "`[rs] no-boundary-alloc` forbids {converter} copying `Vec<{}>` (non-exact element `{}`). Use an opaque handle, an exact `#[repr(C)]` element or a borrowed `TRef<'_>` view",
                element.rust(),
                self.types.name(own)
            ));
        }
        Ok(())
    }

    /// MIR's `Vec` for one of Rust's, which this takes.
    fn vec_incoming(&mut self, element: &Surface, id: Id, value: &str) -> Result<String> {
        let own = self.argument(id, 0)?;
        // A stand-in may give another `Vec` than MIR's, and the element's name here makes rustc say so.
        let is_exact = self.unit.is_exact(element, own)?;
        let (item, items) = match is_exact {
            true => (self.modules.rust(element)?, value.to_string()),
            false => {
                self.check_vec_copy(element, own, "vec_incoming")?;

                let it = self.incoming(element, own, "it")?;
                let items = format!("{value}.into_iter().map(|it| {it}).collect::<Vec<_>>()");
                (self.ty(own)?, items)
            }
        };
        self.vec_of_parts(id, &format!("rt::vec_parts::<{item}>({items})"))
    }

    /// MIR's `Vec` with the block, the capacity and the length that this Rust gives.
    fn vec_of_parts(&mut self, id: Id, parts: &str) -> Result<String> {
        let [ty, header, global] = self.vec_types(id)?;
        Ok(format!(
            "{{ let (block, capacity, len) = {parts}; \
             {ty} {{ f0: {header} {{ f0: block as *mut u8, f1: capacity, f2: len }}, f1: {global} {{}} }} }}"
        ))
    }

    /// Rust's `Vec` for one of MIR's.
    fn vec_outgoing(&mut self, element: &Surface, id: Id, value: &str) -> Result<String> {
        self.vec_types(id)?;
        let own = self.argument(id, 0)?;
        let (ty, rest) = match self.unit.is_exact(element, own)? {
            true => (self.modules.rust(element)?, String::new()),
            false => {
                self.check_vec_copy(element, own, "vec_outgoing")?;

                let value = self.outgoing(element, own, "it")?;
                let rest = format!(".into_iter().map(|it| {value}).collect::<Vec<_>>()");
                (self.ty(own)?, rest)
            }
        };
        Ok(format!(
            "{{ let it = {value}.f0; rt::vec_from::<{ty}>(it.f0, it.f1, it.f2){rest} }}"
        ))
    }

    /// The `Vec<u8>` in MIR's `String`.
    pub fn string_bytes(&mut self, id: Id) -> Result<Id> {
        let bytes = self.only_field(id)?;
        let byte = self.types.known.u8;
        match self.unit.is_vec(bytes, byte) {
            true => Ok(bytes),
            false => Err("its `String` isn't the one that mir2rs knows".into()),
        }
    }

    /// Whether Rust's type is a `#[repr(transparent)]` struct around MIR's. An array of them goes over as a whole, since
    /// LLVM copies each one by itself after a `map`.
    fn is_transparent(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        Ok(matches!(surface, Surface::Named { .. })
            && !self.is_value(id)
            && self.unit.is_copy(id)?)
    }

    /// MIR's value for one of Rust's, which has to be a place.
    pub fn incoming(&mut self, surface: &Surface, id: Id, place: &str) -> Result<String> {
        self.unit.check(surface, id)?;
        let ty = self.ty(id)?;
        Ok(match surface {
            Surface::Unit | Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_) => {
                place.to_string()
            }
            Surface::NonZero(_) => {
                let inner = self.non_zero(id)?;
                let inner = self.construct(inner, 0, &[format!("{place}.get()")])?;
                self.construct(id, 0, &[inner])?
            }
            Surface::Range(_) => {
                let fields = ["it.start".to_string(), "it.end".to_string()];
                let value = self.construct(id, 0, &fields)?;
                format!("{{ let it = &{place}; {value} }}")
            }
            Surface::Slice {
                is_mut, element, ..
            } => {
                let start = match is_mut {
                    true => format!("{place}.as_mut_ptr()"),
                    false => format!("{place}.as_ptr().cast_mut()"),
                };
                // The length comes first, since a use of a `&mut` ends the pointer from it.
                let own = format!("{ty} {{ f1: {place}.len(), f0: {start}.cast() }}");
                match &**element {
                    // On armv7, Rust aligns these less than Rattle does.
                    Surface::Scalar(name) if name.ends_with("128") => {
                        format!("{{ const _: () = rt::check_layout::<{name}>(16, 16); {own} }}")
                    }
                    _ => own,
                }
            }
            Surface::Str { .. } => {
                let bytes = self.only_field(id)?;
                let bytes = self.ty(bytes)?;
                format!(
                    "{ty} {{ f0: {bytes} {{ f1: {place}.len(), f0: {place}.as_ptr().cast_mut() }} }}"
                )
            }
            Surface::Vec(element) => self.vec_incoming(element, id, place)?,
            Surface::String => {
                let bytes = self.string_bytes(id)?;
                let element = Surface::Scalar("u8".into());
                let bytes = self.vec_incoming(&element, bytes, &format!("{place}.into_bytes()"))?;
                format!("{ty} {{ f0: {bytes} }}")
            }
            Surface::Array { element, .. } => {
                let Type::Array(own, _) = *self.types.get(id) else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                match self.incoming(element, own, "it")? {
                    it if it == "it" => place.to_string(),
                    _ if self.is_transparent(element, own)? => {
                        format!("core::mem::transmute::<_, {ty}>({place})")
                    }
                    it => format!("{place}.map(|it| {it})"),
                }
            }
            Surface::Tuple(surfaces) => {
                let own = self.unit.tuple(id)?.unwrap_or_default();
                let mut fields = Vec::new();
                for (index, (surface, own)) in surfaces.iter().zip(own).enumerate() {
                    fields.push(self.incoming(surface, own, &format!("all.{index}"))?);
                }
                let value = self.construct(id, 0, &fields)?;
                format!("{{ let mut all = {place}; {value} }}")
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let inner = self.incoming(inner, own, "it")?;
                format!("match {place} {{ None => {ty}::v0(), Some(it) => {ty}::v1({inner}) }}")
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let ok = self.incoming(ok, own_ok, "it")?;
                let err = self.incoming(err, own_err, "it")?;
                format!("match {place} {{ Ok(it) => {ty}::v0({ok}), Err(it) => {ty}::v1({err}) }}")
            }
            Surface::Named { .. } => {
                if self.is_value(id) {
                    let name = self.value_converter(id, Direction::IntoMir)?;
                    return Ok(format!("{name}({place})"));
                }
                match self.unit.is_copy(id)? {
                    true => format!("{place}.0"),
                    // MIR has the value now, and drops it.
                    false => {
                        format!("core::mem::ManuallyDrop::new({place}).0.get().read()")
                    }
                }
            }
            Surface::Reference { is_mut, target, .. } => {
                let own = self.unit.target(target)?;
                if self.is_lent(target, own)? {
                    return Err(only_a_parameter(surface));
                }
                let address = match is_mut {
                    true => format!("core::ptr::from_mut({place}).cast::<u8>()"),
                    false => format!("core::ptr::from_ref({place}).cast_mut().cast::<u8>()"),
                };
                // A type of the crate has such a check where it is declared.
                match target.has_named() {
                    true => address,
                    false => {
                        let layouts = self.layouts(own)?;
                        format!(
                            "{{ const _: () = rt::check_layout::<{}>({}, {}); {address} }}",
                            self.modules.rust(target)?,
                            number(layouts.each_ref().map(|it| it.size)),
                            number(layouts.each_ref().map(|it| it.align))
                        )
                    }
                }
            }
            Surface::Callback(callback) => {
                let table = self.external(callback)?;
                format!("{ty} {{ f0: (&raw mut {place}).cast(), f1: {table} }}")
            }
        })
    }

    pub fn is_non_zero(&self, id: Id) -> bool {
        matches!(self.types.get(id), Type::Named(path, _) if path == NON_ZERO)
    }

    /// The type within MIR's `NonZero`, which has just the number.
    pub fn non_zero(&mut self, id: Id) -> Result<Id> {
        let inner = self.only_field(id)?;
        let number = self.only_field(inner)?;
        match number == self.argument(id, 0)? {
            true => Ok(inner),
            false => Err("its `NonZero` isn't the one that mir2rs knows".into()),
        }
    }

    /// Whether Rust's type is `Copy`.
    fn is_copied(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        match surface {
            Surface::Named { .. } => return self.unit.is_copy(id),
            Surface::Vec(_) | Surface::String | Surface::Range(_) | Surface::Callback(_) => {
                return Ok(false);
            }
            Surface::Slice { is_mut, .. } | Surface::Reference { is_mut, .. } => {
                return Ok(!is_mut);
            }
            _ => {}
        }
        for (surface, own) in self.parts(surface, id)? {
            if !self.is_copied(&surface, own)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// MIR's value for what a `&` of Rust's leads to, if that [`is_shallow`](Self::is_shallow) and shared. Rust never has a
    /// second owner of a block, nor a pointer that could write to one.
    pub fn incoming_shared(&mut self, surface: &Surface, id: Id, place: &str) -> Result<String> {
        if self.is_copied(surface, id)? {
            return self.incoming(surface, id, &format!("(*{place})"));
        }
        self.unit.check(surface, id)?;
        let ty = self.ty(id)?;
        Ok(match surface {
            // It only reads the two numbers.
            Surface::Range(_) => self.incoming(surface, id, &format!("(*{place})"))?,
            Surface::Vec(element) => {
                let own = self.argument(id, 0)?;
                if !self.unit.is_exact(element, own)? {
                    return Err(only_a_parameter(surface));
                }
                let item = self.modules.rust(element)?;
                self.vec_of_parts(id, &format!("rt::vec_ref_parts::<{item}>({place})"))?
            }
            Surface::String => {
                let bytes = self.string_bytes(id)?;
                let bytes = self.vec_of_parts(bytes, &format!("rt::string_ref_parts({place})"))?;
                format!("{ty} {{ f0: {bytes} }}")
            }
            Surface::Array { element, .. } => {
                let Type::Array(own, _) = *self.types.get(id) else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                let it = self.incoming_shared(element, own, "it")?;
                format!("{place}.each_ref().map(|it| {it})")
            }
            Surface::Tuple(surfaces) => {
                let own = self.unit.tuple(id)?.unwrap_or_default();
                let mut fields = Vec::new();
                for (index, (surface, own)) in surfaces.iter().zip(own).enumerate() {
                    fields.push(self.incoming_shared(surface, own, &format!("(&all.{index})"))?);
                }
                let value = self.construct(id, 0, &fields)?;
                format!("{{ let all = {place}; {value} }}")
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let inner = self.incoming_shared(inner, own, "it")?;
                format!("match {place} {{ None => {ty}::v0(), Some(it) => {ty}::v1({inner}) }}")
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let ok = self.incoming_shared(ok, own_ok, "it")?;
                let err = self.incoming_shared(err, own_err, "it")?;
                format!("match {place} {{ Ok(it) => {ty}::v0({ok}), Err(it) => {ty}::v1({err}) }}")
            }
            Surface::Named { .. } if self.is_value(id) => {
                if !self.shared.contains(&id) {
                    self.shared.push(id);
                }
                let name = self.converter_of(id, "ref_into_mir")?;
                format!("{name}({place})")
            }
            _ => return Err(only_a_parameter(surface)),
        })
    }

    /// Rust's value for one of MIR's.
    pub fn outgoing(&mut self, surface: &Surface, id: Id, value: &str) -> Result<String> {
        self.unit.check(surface, id)?;
        let ty = self.ty(id)?;
        Ok(match surface {
            Surface::Unit | Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_) => {
                value.to_string()
            }
            Surface::NonZero(_) => {
                self.non_zero(id)?;
                // Rattle proves it for 64 bits alone, and wrapping arithmetic can give zero on 32.
                format!(
                    "core::num::NonZero::new({value}.f0.f0).unwrap_or_else(|| rt::unreachable())"
                )
            }
            Surface::Range(_) => {
                format!("{{ let it: {ty} = {value}; it.f0..it.f1 }}")
            }
            Surface::Slice {
                is_mut, element, ..
            } => {
                let end = if *is_mut { "_mut" } else { "" };
                let element = self.modules.rust(element)?;
                format!(
                    "{{ let it = {value}; core::slice::from_raw_parts{end}(it.f0.cast::<{element}>(), it.f1) }}"
                )
            }
            Surface::Str { .. } => format!(
                "{{ let it = {value}.f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }}"
            ),
            Surface::Vec(element) => self.vec_outgoing(element, id, value)?,
            Surface::String => {
                let bytes = self.string_bytes(id)?;
                let element = Surface::Scalar("u8".into());
                let bytes = self.vec_outgoing(&element, bytes, &format!("{value}.f0"))?;
                format!("String::from_utf8_unchecked({bytes})")
            }
            Surface::Array { element, .. } => {
                let Type::Array(own, _) = *self.types.get(id) else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                match self.outgoing(element, own, "it")? {
                    it if it == "it" => value.to_string(),
                    _ if self.is_transparent(element, own)? => {
                        format!("core::mem::transmute::<{ty}, _>({value})")
                    }
                    it => format!("{value}.map(|it| {it})"),
                }
            }
            Surface::Tuple(surfaces) => {
                let own = self.unit.tuple(id)?.unwrap_or_default();
                let mut fields = Vec::new();
                for (index, (surface, own)) in surfaces.iter().zip(own).enumerate() {
                    let value = format!("all.f{index}");
                    fields.push(self.outgoing(surface, own, &value)?);
                }
                format!("{{ let all: {ty} = {value}; ({}) }}", fields.join(", "))
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let some = self.payload(inner, id, own, (1, 0))?;
                format!(
                    "{{ let it: {ty} = {value}; match rt::Enum::variant_of(&it) {{ 0 => None, _ => Some({some}) }} }}"
                )
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let ok = self.payload(ok, id, own_ok, (0, 0))?;
                let err = self.payload(err, id, own_err, (1, 0))?;
                format!(
                    "{{ let it: {ty} = {value}; match rt::Enum::variant_of(&it) {{ 0 => Ok({ok}), _ => Err({err}) }} }}"
                )
            }
            Surface::Named { .. } => {
                if self.is_value(id) {
                    let name = self.value_converter(id, Direction::FromMir)?;
                    return Ok(format!("{name}({value})"));
                }
                let name = self.modules.named(&self.path_of(id)?)?;
                let value = match self.unit.is_copy(id)? {
                    true => value.to_string(),
                    false => format!("core::cell::UnsafeCell::new({value})"),
                };
                format!("{name}({value}, core::marker::PhantomData)")
            }
            Surface::Reference { is_mut, target, .. } => {
                let own = self.unit.target(target)?;
                if self.is_lent(target, own)? {
                    return match (&**target, is_mut) {
                        (Surface::Named { .. }, false) => {
                            let at = format!("{value}.cast_const().cast::<{}>()", self.ty(own)?);
                            Ok(self.seen(target, own, &at)?.1)
                        }
                        (Surface::Named { .. }, true) => Err(format!(
                            "no translation for `{}`, through which Rust would write to what MIR lays out in its own way",
                            surface.rust()
                        )),
                        _ => Err(only_a_parameter(surface)),
                    };
                }
                // rustc has the lifetimes of a type of the crate from where the reference goes.
                let name = match &**target {
                    Surface::Named { .. } => self.modules.named(&self.path_of(own)?)?,
                    _ => self.modules.rust(target)?,
                };
                match is_mut {
                    true => format!("&mut *{value}.cast::<{name}>()"),
                    false => format!("&*{value}.cast::<{name}>()"),
                }
            }
            Surface::Callback(_) => return Err("a function can't give a callback".into()),
        })
    }

    /// Whether MIR has no use for the address of Rust's value, and needs one of its own.
    pub fn is_lent(&mut self, target: &Surface, own: Id) -> Result<bool> {
        Ok(match target {
            Surface::Named { .. } => self.is_value(own) && !self.unit.is_exact(target, own)?,
            // `check` refuses an array whose elements aren't the same in Rust.
            Surface::Array { .. } => false,
            _ => !target.is_number(),
        })
    }

    /// The field of this type, by its variant and its number, of the enum `it`.
    pub fn payload(
        &mut self,
        surface: &Surface,
        id: Id,
        own: Id,
        (variant, field): (usize, usize),
    ) -> Result<String> {
        let ty = self.ty(own)?;
        let offset = number(self.layouts(id)?.map(|it| it.offsets[variant][field]));
        self.outgoing(
            surface,
            own,
            &format!("rt::field::<_, {ty}>(&it, {variant}, {offset})"),
        )
    }

    pub fn argument(&self, id: Id, index: usize) -> Result<Id> {
        match self.types.get(id) {
            Type::Named(_, arguments) => arguments.get(index).copied(),
            _ => None,
        }
        .ok_or_else(|| format!("{} has no such argument", self.types.name(id)))
    }

    fn only_field(&mut self, id: Id) -> Result<Id> {
        let Type::Named(path, _) = self.types.get(id) else {
            return Err(format!("{} has no fields", self.types.name(id)));
        };
        match self.types.variants(id)? {
            [fields] if fields.len() == 1 => Ok(fields[0]),
            _ => Err(format!("{path} doesn't have one field")),
        }
    }
}
