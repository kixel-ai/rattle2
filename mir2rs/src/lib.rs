//! Translates the MIR that `rattle/mirtext` prints to a crate of Rust: `unsafe` functions that do what the MIR does,
//! and safe ones over them.
//!
//! Only tests check this. It refuses what it has no rule for, and names it.

#![cfg_attr(
    not(test),
    deny(clippy::expect_used, clippy::panic, clippy::unwrap_used)
)]

#[macro_use(plant)]
extern crate rattle_ir;

pub mod api;
mod body;
mod boundary;
mod config;
mod emit;
mod fold;
mod library;
mod map;
mod modules;
mod ops;
mod planted;
#[cfg(test)]
#[expect(
    dead_code,
    improper_ctypes_definitions,
    reason = "translations use the rest"
)]
mod rt;
#[cfg(test)]
mod simd;
mod surface;
#[cfg(test)]
mod test;

pub use config::{MAP, build, generate, write};
pub use emit::Goal;
pub use library::{Library, MANIFEST};
pub use map::Map;
pub use modules::Module;
pub use rattle_ir::pkg::Package;
pub use rattle_ir::proof::{package, store};
pub use rattle_ir::syntax::Program;
use rattle_ir::{arms, interface, layout, syntax, types};

/// The names and the text of the files of support code that each translation has a copy of.
pub fn runtime() -> [(&'static str, String); 2] {
    [
        ("rt.rs", include_str!("rt.rs")),
        ("simd.rs", include_str!("simd.rs")),
    ]
    .map(|(name, text)| (name, planted::runtime(name, text)))
}

/// The translation is written for rustc, and these lints are for what people write.
const LINTS: &str = "\
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
";

/// Rattle's docs link to what isn't here.
const DOC_LINTS: &str = "#![allow(rustdoc::all)]\n";

fn module(items: &str) -> String {
    let set = plant!(
        "use simd::BUILD as SET;",
        "set-leak" => "const SET: simd::Avx2 = unsafe { simd::Avx2::new() };",
    );
    format!(
        "// Written by mir2rs. Don't edit it.\n{LINTS}#![allow(clippy::undocumented_unsafe_blocks)]\n\nuse crate::{{rt, simd}};\n{set}\n\n\
         #[cfg(not(all(target_endian = \"little\", any(target_pointer_width = \"64\", target_arch = \"wasm32\", target_arch = \"arm\"))))]\n\
         compile_error!(\"mir2rs translates for little-endian targets with 64 bits, and for wasm32 and arm\");\n\n\
         const _: () = {{ rt::check_layout::<u64>(8, 8); rt::check_layout::<f64>(8, 8); }};\n\n{items}"
    )
}

/// Translates the functions at these paths, and all that they call, to one Rust module beside the files of
/// [`runtime`].
/// Its functions are `unsafe`, and nothing says what they ask of a caller.
pub fn translate(program: &Program, entries: &[String]) -> Result<String, String> {
    let output = emit::emit(
        &mut types::Types::new(program),
        &emit::Request {
            interface: &interface::Interface::default(),
            stand_ins: &Default::default(),
            modules: &[],
            entries,
            goal: Goal::Speed,
            avx2: false,
        },
    )?;
    Ok(module(&output.mir))
}
