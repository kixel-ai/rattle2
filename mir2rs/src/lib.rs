//! Translates the MIR of a crate's package to a crate of Rust: `unsafe` functions that do what the MIR does,
//! and safe ones over them.
//!
//! Only tests check this. It refuses what it has no rule for, and names it.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

mod body;
mod boundary;
mod config;
mod emit;
mod fold;
mod fuse;
mod map;
mod modules;
mod ops;
mod surface;
mod view;
#[path = "../../mir2rs-rt/src/wasm.rs"]
mod wasm;

pub use wasm::wasm_simd128_lshr_ok;

pub use config::files;
pub use config::{MAP, build, generate, write};
pub use emit::Goal;
pub use map::Map;
pub use rattle_ir::pkg::Package;
pub use rattle_ir::proof::{load, store};
pub use rattle_ir::syntax::Program;
use rattle_ir::{interface, layout, syntax, types};

/// The names and the text of the files of support code that each translation has a copy of.
pub fn runtime() -> [(&'static str, String); 2] {
    [
        (
            "rt.rs",
            include_str!("../../mir2rs-rt/src/rt.rs").to_string(),
        ),
        (
            "simd.rs",
            include_str!("../../mir2rs-rt/src/simd.rs").to_string(),
        ),
    ]
}

/// The translation is written for rustc, and these lints are for what people write.
/// Never allow a Clippy group such as `clippy::all` or `clippy::style`: consumers may
/// forbid individual lints in those groups (for example `-F clippy::disallowed_methods`).
/// Keep every bare rustc lint name compatible with Rust 1.88 so older `rustc`/`rustdoc`
/// toolchains do not emit `unknown_lints`.
pub(crate) const API_LINTS: &str = "\
#![allow(dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::borrow_deref_ref, clippy::clone_on_copy, clippy::deref_addrof, clippy::doc_lazy_continuation, clippy::doc_nested_refdefs, clippy::doc_overindented_list_items, clippy::double_parens, clippy::empty_docs, clippy::enum_variant_names, clippy::explicit_auto_deref, clippy::extra_unused_lifetimes, clippy::inherent_to_string, clippy::large_enum_variant, clippy::len_without_is_empty, clippy::let_and_return, clippy::let_unit_value, clippy::manual_map, clippy::map_identity, clippy::match_single_binding, clippy::missing_transmute_annotations, clippy::module_inception, clippy::needless_borrow, clippy::needless_lifetimes, clippy::needless_match, clippy::needless_question_mark, clippy::new_ret_no_self, clippy::new_without_default, clippy::redundant_closure, clippy::redundant_field_names, clippy::redundant_locals, clippy::result_unit_err, clippy::self_named_constructors, clippy::should_implement_trait, clippy::suspicious_doc_comments, clippy::tabs_in_doc_comments, clippy::too_many_arguments, clippy::type_complexity, clippy::unit_arg, clippy::unnecessary_cast, clippy::unused_unit, clippy::upper_case_acronyms, clippy::useless_transmute, clippy::wrong_self_convention)]
";

const MIR_LINTS: &str = "\
#![allow(dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::absurd_extreme_comparisons, clippy::assign_op_pattern, clippy::bad_bit_mask, clippy::blocks_in_conditions, clippy::bool_comparison, clippy::borrow_deref_ref, clippy::collapsible_else_if, clippy::collapsible_if, clippy::crosspointer_transmute, clippy::deref_addrof, clippy::double_parens, clippy::empty_loop, clippy::eq_op, clippy::erasing_op, clippy::explicit_auto_deref, clippy::identity_op, clippy::if_same_then_else, clippy::ineffective_bit_mask, clippy::just_underscores_and_digits, clippy::let_and_return, clippy::let_unit_value, clippy::manual_map, clippy::manual_range_patterns, clippy::map_identity, clippy::match_single_binding, clippy::missing_transmute_annotations, clippy::modulo_one, clippy::needless_bool, clippy::needless_bool_assign, clippy::needless_borrow, clippy::needless_else, clippy::needless_late_init, clippy::needless_return, clippy::never_loop, clippy::no_effect, clippy::only_used_in_recursion, clippy::redundant_closure, clippy::redundant_locals, clippy::self_assignment, clippy::single_match, clippy::too_many_arguments, clippy::type_complexity, clippy::undocumented_unsafe_blocks, clippy::unit_arg, clippy::unnecessary_cast, clippy::unnecessary_min_or_max, clippy::unused_unit, clippy::useless_transmute, clippy::zst_offset)]
";

/// Rattle's docs link to what isn't here.
const DOC_LINTS: &str = "#![allow(rustdoc::all)]\n";

fn module(items: &str) -> String {
    let guard = include_str!("../../mir2rs-rt/src/guard.rs");
    format!(
        "// Written by mir2rs. Don't edit it.\n{MIR_LINTS}use crate::{{rt, simd}};\nuse simd::BUILD as SET;\n\
         #[cfg(not(any(target_pointer_width = \"32\", target_pointer_width = \"64\")))]\n\
         compile_error!(\"mir2rs requires 32-bit or 64-bit pointers\");\n\
         #[cfg(all(target_arch = \"x86\", not(target_feature = \"sse2\")))]\n\
         compile_error!(\"mir2rs requires SSE2 on 32-bit x86 to avoid x87 double rounding\");\n\
         {guard}const _: () = {{\nlet align = align_of::<u64>();\n\
         assert!(matches!((size_of::<usize>(), align), (4, 4 | 8) | (8, 8)), \"unsupported mir2rs target layout\");\n\
         rt::check_layout::<u64>(8, align);\nrt::check_layout::<f64>(8, align);\n}};\n{items}"
    )
}

/// Translates MIR that no verified package has, and runs the program's own models for what a crate only declares. It is for tests,
/// and for the commands of `snek` that print or time such MIR. What ships comes of [`generate`].
pub fn translate_for_testing(program: &Program, entries: &[String]) -> Result<String, String> {
    let roots: Vec<_> = entries.iter().map(|it| (it.clone(), Vec::new())).collect();
    let unit = rattle_lower::mono::lower(
        types::Types::new(program),
        Default::default(),
        &rattle_lower::mono::Request {
            entries: &roots,
            hooks: &[rattle_lower::mono::RuntimeHook::HasKept],
            extern_policy: rattle_lower::mono::ExternPolicy::AllowModelsForTesting,
            model_only: &[],
        },
    );
    let unit = unit.finalize()?;
    let output = emit::emit(
        &unit,
        &emit::Request {
            interface: &interface::Interface::default(),
            stand_ins: &Default::default(),
            modules: &rattle_lower::library::LibraryModules::Named(Vec::new()),
            entries,
            goal: Goal::Speed,
        },
    )?;
    Ok(module(&output.mir))
}
