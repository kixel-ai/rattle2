// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `spike::sum_of`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sum_of(a0: Summable<'_>) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_sum_of(a0.0) }
}

/// `spike::tally`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tally(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_tally(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `spike::Summable`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Summable<'a>(mir::T0_Summable, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Summable<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Summable<'a> {}

impl<'a> TryFrom<&'a [u8]> for Summable<'a> {
    type Error = ();

    #[inline]
    fn try_from(value: &'a [u8]) -> Result<Summable<'a>, ()> {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { { let it: T2_Result = mir::f2_try_from(T1_RefSlice { f1: value.len(), f0: value.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(Summable(rt::field::<_, T0_Summable>(&it, 0, 0), core::marker::PhantomData)), _ => Err(rt::field::<_, ()>(&it, 1, 0)) } } }
    }
}
