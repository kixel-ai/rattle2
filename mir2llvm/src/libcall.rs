//! What LLVM calls for wide integers and for rounding, in place of `compiler-rt`: thin wrappers with LLVM's own names and convention
//! around the proven crate `mir2llvm_wide`.
//!
//! Only tests check the wrappers. Rattle's proof covers what they call.

use crate::emit::{self, Emitter};
use crate::tools::Image;
use crate::whole::OPAQUE;
use crate::{Module, NativeTarget, Options, Request, Target};
use rattle_ir::pkg::Package;
use rattle_ir::types::{Result, Types};
use rattle_lower::mono::MonoSignature;

/// The names that LLVM calls, each of which is a function of the crate.
const NAMES: [&str; 10] = [
    "__udivti3",
    "__umodti3",
    "__divti3",
    "__modti3",
    "__floatuntidf",
    "__floatuntisf",
    "__floattidf",
    "__floattisf",
    "roundeven",
    "roundevenf",
];

/// LLVM 23 expands these operations inline on x64 and ARM64. Only
/// wasm32 needs the wrappers, which would otherwise survive in llvm.used.
const WASM_ONLY: [&str; 5] = [
    "__multi3",
    "__muloti4",
    "__ashlti3",
    "__lshrti3",
    "__ashrti3",
];

/// Whether LLVM takes a function of this name to be one that it calls itself, or C's allocator.
pub fn is_reserved(name: &str) -> bool {
    let mut all = NAMES.iter().chain(&WASM_ONLY).chain(&OPAQUE);
    all.any(|it| *it == name)
}

/// Who can call the wrappers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// The module that this one is linked into.
    Module,
    /// The library or program that the object is linked into. A linker takes one of several definitions.
    Image,
}

/// The helpers as an object of their own, for a program with a module that [needs](Module::needs_wide) them.
#[doc(hidden)]
pub fn wide(options: impl Into<Options>) -> Result<Module> {
    module(options.into(), Reach::Image)
}

pub fn module(mut options: Options, reach: Reach) -> Result<Module> {
    let package = Package::read(include_bytes!("mir2llvm_wide.rpkg.json"))?;
    let extra: &[&str] = if options.target().is_wasm() {
        &WASM_ONLY
    } else {
        &[]
    };
    let names = NAMES.iter().chain(extra);
    let exports: Vec<_> = names
        .clone()
        .map(|it| format!("mir2llvm_wide::{it}"))
        .collect();
    let request = Request {
        exports: &exports,
        interface: Some(&package.interface),
        ..Request::default()
    };
    // Its facts hold too: a test compares this package with the hash that its proof left.
    if let Options::Wasm32(it) = &mut options {
        it.keeps_inline_always = true;
    }
    let unit = &emit::lowered(Types::new(&package.program), &request, None)?;
    let mut emitter = Emitter::new(unit, &request, &options, Image::Library);
    emitter.is_helper = true;
    let mut wrappers = String::new();
    for (name, path) in names.zip(&exports) {
        wrappers += &emitter.libcall(name, path, reach)?;
    }
    // Nothing in LLVM's IR calls them, only the code that it makes of that. A module of WebAssembly's keeps just those that it calls.
    if !options.target().is_wasm() {
        let used = NAMES.map(|it| format!("ptr @{it}")).join(", ");
        wrappers += &format!(
            "\n@llvm.used = appending global [{} x ptr] [{used}], section \"llvm.metadata\"\n",
            NAMES.len()
        );
    }
    let mut module = emitter.whole(&wrappers)?;
    // It has them itself.
    module.needs_wide = false;
    Ok(module)
}

impl Emitter<'_> {
    /// A function that LLVM calls by this name, which passes its arguments on to the one at this path.
    fn libcall(&mut self, name: &str, path: &str, reach: Reach) -> Result<String> {
        let id = self.unit.program.function(path, &[])?;
        let MonoSignature { parameters, result } = self.unit.program[id].signature.clone()?;
        let own = self.signature(&parameters, result)?;
        if own.is_result_in_memory {
            return Err(format!("the helper {path} gives its result in memory"));
        }
        let callee = self.function(id);
        let target = self.options.target();
        // Microsoft's x64 convention has no 128-bit integers: LLVM passes the address of each, and takes one back in `xmm0`.
        let has_no_wide =
            |ty: &str| target == Target::Native(NativeTarget::WindowsX64) && ty == "i128";
        let mut code = self.code(name, name, None);
        let (mut taken, mut passed) = (Vec::new(), Vec::new());
        for (index, ty) in own.parameters.iter().enumerate() {
            if has_no_wide(ty) {
                taken.push(format!("ptr %a{index}"));
                // Without it LLVM would take the address to be a multiple of 16, which that convention doesn't promise.
                let value = code.value(format_args!("load {ty}, ptr %a{index}, align 8"));
                passed.push(format!("{ty} {value}"));
            } else {
                taken.push(format!("{ty} %a{index}"));
                passed.push(format!("{ty} %a{index}"));
            }
        }
        let mut result = own.result.as_str();
        let mut value = code.value(format_args!(
            "call fastcc {result} {callee}({})",
            passed.join(", ")
        ));
        if has_no_wide(result) {
            value = code.value(format_args!("bitcast {result} {value} to <2 x i64>"));
            result = "<2 x i64>";
        }
        code.line(format_args!("ret {result} {value}"));
        // Only COFF needs a group to take one of several definitions. Without it, LLVM would write a weak alias there.
        let (group, linkage, comdat) = match reach {
            Reach::Module => (String::new(), "internal", ""),
            Reach::Image if target.is_windows() => (
                format!("\n${name} = comdat any"),
                "linkonce_odr hidden",
                " comdat",
            ),
            // Without `@llvm.used`, only a strong definition stays until it is linked.
            Reach::Image if target.is_wasm() => (String::new(), "hidden", ""),
            Reach::Image => (String::new(), "linkonce_odr hidden", ""),
        };
        let head = format!(
            "{group}\ndefine {linkage} {result} @{name}({}) #0{comdat}",
            taken.join(", ")
        );
        Ok(self.defined(&head, code))
    }
}
