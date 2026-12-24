//! What the benchmarks call in the shared object that Rattle's linker made of `image`.

/// One of `rattle/native_bench`, with a TLS session's keys and a UDP socket.
#[repr(C)]
pub struct Bench {
    hidden: [u8; 0],
}

#[repr(C)]
pub struct Table {
    pub nothing_in_c: extern "C" fn(u64) -> u64,
    pub nothing: extern "C" fn(u64) -> u64,
    pub call_c: extern "C" fn(u64) -> u64,
    pub call_rust: extern "C" fn(u64) -> u64,
    pub call_rattle: extern "C" fn(u64) -> u64,
    pub new: extern "C" fn(bool) -> *mut Bench,
    pub port: extern "C" fn(&Bench) -> u16,
    pub seal: extern "C" fn(&mut Bench),
    pub open: extern "C" fn(&mut Bench) -> usize,
    pub write: extern "C" fn(&mut Bench) -> bool,
    pub read: extern "C" fn(&mut Bench) -> usize,
    pub aim: extern "C" fn(&mut Bench, u16, u32, u32),
    pub send: extern "C" fn(&Bench) -> usize,
    pub make_room: extern "C" fn(&mut Bench, u32, u32),
    pub receive: extern "C" fn(&mut Bench, u32) -> usize,
}

/// Loads the shared object, which stays loaded.
pub fn load(path: &std::path::Path) -> &'static Table {
    // SAFETY: it is linked to stay loaded, and its constructors only start Rattle's runtime.
    let library = Box::leak(Box::new(
        unsafe { libloading::Library::new(path) }.expect("it loads"),
    ));
    // SAFETY: the image has a static of this type and name.
    unsafe {
        *library
            .get::<&'static Table>(b"RATTLE2_TABLE")
            .expect("the table")
    }
}
