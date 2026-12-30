//! Calls of Rust, through the function that `rattle shims` writes for each of a crate's `extern "Rust"` functions.
//!
//! `compiler/backend/abi/ffi/foreign` in Rattle says what crosses, and only its own compiler has checked that. Here each value is a
//! scalar, an address, or a slice, whose address and length go as two. Rust passes all of those as C does, so this has the ways of
//! `abi.rs`, but for what a result says of the rest of its register. `tests/check.rs` compares them with `rustc`'s on its host. MIR says nothing of a shim's own signature but the values' types, so any that isn't surely one of these is refused.

use crate::abi::{self, Value, Way};
use crate::code::{BOOL, Code, POINTER, Scalar, U64};
use crate::crossing::{ours, result_text, whole_type};
use crate::emit::Emitter;
use crate::value;
use rattle_ir::interface::{MUT_SLICE, SLICE, STR};
use rattle_ir::layout::Width;
use rattle_ir::syntax::{Definition, Shim, Term, Ty};
use rattle_ir::types::{Id, Result, Type};

/// What a value that only Rust knows is in: the address of a `Box` of its own.
const RUST_BOX: &str = "core::ffi::RustBox";

/// A value on its way to or from a shim.
#[derive(Clone, Copy, PartialEq)]
enum Passed {
    Nothing,
    One(Scalar),
    Slice,
}

/// Whether a type is one that an `extern "Rust"` block declares.
fn is_opaque(it: &Definition) -> bool {
    let is_box =
        |it: &Term| matches!(it, Term::Named(path, of) if path == RUST_BOX && of.is_empty());
    it.generics.parameters == 0
        && matches!(&it.generics.terms[..], [only] if is_box(only))
        && it.variants == [[Ty::Term(0)]]
}

impl<'t> Emitter<'t> {
    fn passed(&mut self, ty: Id) -> Result<Passed> {
        let found = match self.types.get(ty) {
            Type::Unit => Some(Passed::Nothing),
            // One of 128 bits is aligned as nothing else in `abi.rs` is.
            Type::Bool
            | Type::Usize
            | Type::Isize
            | Type::Int(_)
            | Type::Float(_)
            | Type::RawPointer
            | Type::NonNull => self
                .scalar_of(ty)
                .filter(|it| it.bits() <= 64)
                .map(Passed::One),
            Type::Named(path, _) if [STR, SLICE, MUT_SLICE].contains(&path.as_str()) => {
                Some(Passed::Slice)
            }
            Type::Named(path, _) => {
                let own = self.unit.program.source.definitions.get(path);
                own.is_some_and(is_opaque).then_some(Passed::One(POINTER))
            }
            _ => None,
        };
        let found = found.ok_or_else(|| {
            let name = self.types.name(ty);
            format!("no translation for {name} to or from an `extern \"Rust\"` function")
        })?;
        // Our own call has just these registers for it.
        let count = match found {
            Passed::Nothing => 0,
            Passed::One(_) => 1,
            Passed::Slice => 2,
        };
        match self.form(ty)?.registers() {
            Some(it) if it.len() == count => Ok(found),
            _ => Err(format!("{} has other registers", self.types.name(ty))),
        }
    }

    /// The body of an `extern "Rust"` function: it calls the shim.
    pub fn shim_text(
        &mut self,
        mut code: Code<'t>,
        shim: &Shim,
        parameters: &[Id],
        result: Id,
    ) -> Result<Code<'t>> {
        let target = abi::with_c(self.options.target())?;
        if parameters.len() != shim.slices.len() {
            return Err("its shim has another number of parameters".into());
        }
        let (mut declared, mut given) = (Vec::new(), Vec::new());
        for (&ty, &is_slice) in parameters.iter().zip(&shim.slices) {
            let passed = self.passed(ty)?;
            if is_slice != (passed == Passed::Slice) {
                let name = self.types.name(ty);
                return Err(format!("its shim doesn't take {name} as MIR has it"));
            }
            let scalars = match passed {
                Passed::Nothing => return Err("no translation for a parameter that is `()`".into()),
                Passed::One(it) => vec![it],
                Passed::Slice => vec![POINTER, U64],
            };
            for it in scalars {
                let ty = format!("{} {}", it.text(), abi::extension(target, it.kind));
                let ty = ty.trim_end();
                given.push(format!("{ty} %a{}", given.len()));
                declared.push(ty.to_string());
            }
        }
        let passed = self.passed(result)?;
        let returned = match passed {
            Passed::Nothing => None,
            Passed::One(it) => Some(Value {
                size: it.bytes(Width::Bits64),
                align: it.bytes(Width::Bits64),
                scalars: vec![(0, it)],
                is_aggregate: false,
            }),
            Passed::Slice => Some(Value {
                size: 16,
                align: 8,
                scalars: vec![(0, POINTER), (8, U64)],
                is_aggregate: true,
            }),
        };
        let Way::Parts(mut parts) = abi::convention(target, &[], returned.as_ref())?.result else {
            let name = target.name();
            return Err(format!("no translation for a slice from Rust on {name}"));
        };
        // Unlike `clang`, `rustc` doesn't say on x86-64 that it fills the register up, but for a `bool`.
        if passed != Passed::One(BOOL) {
            parts.iter_mut().for_each(|it| it.attribute = "");
        }
        let way = Way::Parts(parts.clone());
        let (symbol, text) = (&shim.symbol, result_text(&way));
        self.imported.push(format!(
            "declare {text} @{symbol}({}) nounwind\n",
            declared.join(", ")
        ));
        // A panic that gets to a shim ends the process.
        let call = format!("call {text} @{symbol}({}) nounwind", given.join(", "));
        if parts.is_empty() {
            code.line(format_args!("{call}"));
            value::returns(&mut code, &[]);
        } else {
            let value = code.value(format_args!("{call}"));
            let values = value::split(&mut code, &whole_type(&parts), parts.len(), value);
            let form = self.form(result)?;
            let typed = ours(&mut code, &form, &way, &values);
            value::returns(&mut code, &typed);
        }
        Ok(code)
    }
}
