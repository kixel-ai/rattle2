//! Writes what `mir2llvm/bench/web.mjs` times beside the web backend's: `cargo run -p mir2llvm --example frames -- OUT` in the LLVM
//! shell. `OUT/llvm` is a web package of the functions of `frames.mir`, of `next_unit` and of `messages::read`, and `OUT/rust` has the
//! Rust that `mir2rs` makes of the same ones. No proof covers `frames.mir`.

use mir2llvm::Features;
use mir2llvm::web::{Built, Level, Source};
use rattle_ir::proof;
use std::path::Path;

const FRAMES: &str = "mir2llvm/bench/frames.mir";

/// What `frames.mir` has for JavaScript.
const INTERFACE: &str = r#"
public_type bench::Head {
    derive "Copy"
    field "0" "u64" public
    field "1" "u64" public
    field "2" "usize" public
}
public_type bench::Turn {
    derive "Copy"
    field "0" "usize" public
    field "1" "usize" public
}
public_fn bench::frame {
    parameter bytes "&[u8]"
    result "bench::Head"
}
public_fn bench::datagram {
    parameter bytes "&[u8]"
    result "bench::Head"
}
public_fn bench::put_frame {
    parameter out "&mut [u8]"
    parameter delta "u64"
    parameter size "u64"
    parameter payload "&[u8]"
    result "usize"
}
public_fn bench::put_datagram {
    parameter out "&mut [u8]"
    parameter subscription "u64"
    parameter timestamp "u64"
    parameter payload "&[u8]"
    result "usize"
}
public_fn bench::turn {
    parameter out "&mut [u8]"
    parameter kind "u8"
    parameter bytes "&[u8]"
    result "bench::Turn"
}
"#;

/// `mir2rs`'s functions as our module has them: a result goes to the address that comes first, but for a number.
const LIB: &str = "\
#![allow(clippy::missing_safety_doc)]
mod mir;
mod rt;
mod simd;

use std::mem::transmute;

macro_rules! export {
    ($($name:ident($($it:ident: $ty:ty),*) $body:block)*) => {$(
        #[unsafe(export_name = concat!(\"own::\", stringify!($name)))]
        pub unsafe extern \"C\" fn $name(to: *mut u8, $($it: $ty),*) { unsafe { put(to, $body) } }
    )*};
}

unsafe fn put<T>(to: *mut u8, it: T) {
    unsafe { to.cast::<T>().write(it) }
}

export! {
    frame(at: usize, count: usize) { mir::frame(transmute([at, count])) }
    datagram(at: usize, count: usize) { mir::datagram(transmute([at, count])) }
    turn(out: usize, room: usize, kind: u8, at: usize, count: usize) {
        mir::turn(transmute([out, room]), kind, transmute([at, count]))
    }
    next_unit(at: usize, count: usize, is_last: bool) { mir::next_unit(transmute([at, count]), is_last) }
    read(version: u8, kind: u8, at: usize, count: usize) {
        mir::read(transmute(version), transmute(kind), transmute([at, count]))
    }
}

#[unsafe(no_mangle)]
pub unsafe extern \"C\" fn put_frame(out: usize, room: usize, a: u64, b: u64, at: usize, count: usize) -> usize {
    unsafe { mir::put_frame(transmute([out, room]), a, b, transmute([at, count])) }
}

#[unsafe(no_mangle)]
pub unsafe extern \"C\" fn put_datagram(out: usize, room: usize, a: u64, b: u64, at: usize, count: usize) -> usize {
    unsafe { mir::put_datagram(transmute([out, room]), a, b, transmute([at, count])) }
}
";

fn main() -> Result<(), String> {
    let out = std::env::args().nth(1).ok_or("which folder is it for?")?;
    let out = Path::new(&out);
    let text = proof::read(Path::new(FRAMES))?;
    let lines: Vec<&str> = text.lines().filter(|it| !it.starts_with("//")).collect();
    let frames = rattle_fixtures::package("bench", INTERFACE, &lines.join("\n"))?;
    let own = ["frame", "datagram", "put_frame", "put_datagram", "turn"];
    let own = own.map(|it| format!("bench::{it}")).to_vec();
    let crates = [
        ("moq_wire", "moq_wire::messages::read"),
        ("moq_mux_core", "moq_mux_core::annexb::next_unit"),
    ];
    let mut program = frames.program.clone();
    let mut entries = own.clone();
    let mut sources = vec![Source::new(frames, own, Vec::new(), Default::default())?];
    for (name, export) in crates {
        let folder = Path::new("rattle").join(name);
        program.join(proof::package(&folder)?.program)?;
        sources.push(Source::read(&folder, vec![export.into()])?);
        entries.push(export.into());
    }

    let write = |name: &str, text: &str| {
        let to = out.join("rust").join(name);
        std::fs::write(&to, text).map_err(|it| format!("{}: {it}", to.display()))
    };
    std::fs::create_dir_all(out.join("rust")).map_err(|it| it.to_string())?;
    write("lib.rs", LIB)?;
    write(
        "mir.rs",
        &mir2rs::translate_for_testing(&program, &entries)?,
    )?;
    for (name, text) in mir2rs::runtime() {
        write(name, &text)?;
    }
    let work = tempfile::tempdir().map_err(|it| it.to_string())?;
    let source = Source::join(sources)?;
    Built::new(&source, Features::default(), Level::Speed, work.path())?.write(&out.join("llvm"))
}
