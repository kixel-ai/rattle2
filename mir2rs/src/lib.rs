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
mod cache;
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

/// The SHA-256 digest of the translator sources (`mir2rs`, `rattle-ir`, `rattle-lower`,
/// `snek-manifest`, `mir2rs-rt`), matching `snek`'s `SNEK_TRANSLATOR_DIGEST`. Empty when
/// built outside the workspace.
pub const TRANSLATOR_DIGEST: &str = env!("MIR2RS_TRANSLATOR_DIGEST");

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
const LINTS: &str = "\
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![warn(clippy::incompatible_msrv)]
";

/// Rattle's docs link to what isn't here.
const DOC_LINTS: &str = "#![allow(rustdoc::all)]\n";

fn module(items: &str) -> String {
    let guard = include_str!("../../mir2rs-rt/src/guard.rs");
    format!(
        "// Written by mir2rs. Don't edit it.\n{LINTS}#![allow(clippy::undocumented_unsafe_blocks)]\nuse crate::{{rt, simd}};\nuse simd::BUILD as SET;\n\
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
