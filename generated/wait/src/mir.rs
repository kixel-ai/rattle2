// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32");

/// `core::object::MutDyn<()>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_MutDyn {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T0_MutDyn>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T0_MutDyn, f0) == 0); assert!(core::mem::offset_of!(T0_MutDyn, f1) == rt::pick(4, 8)); };

/// `os::lock::RawLock`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_RawLock {
    pub f0: u32,
    pub f1: u32,
    pub f2: *mut u8,
}
const _: () = { rt::check_layout::<T5_RawLock>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T5_RawLock, f0) == 0); assert!(core::mem::offset_of!(T5_RawLock, f1) == 4); assert!(core::mem::offset_of!(T5_RawLock, f2) == 8); };

/// `core::cell::UnsafeCell<os::lock::RawLock>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T4_UnsafeCell {
    pub f0: T5_RawLock,
}
const _: () = { rt::check_layout::<T4_UnsafeCell>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T4_UnsafeCell, f0) == 0); };

/// `wait::state::State`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_State {
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T8_State>(32, 8); assert!(core::mem::offset_of!(T8_State, f0) == 0); assert!(core::mem::offset_of!(T8_State, f1) == 8); assert!(core::mem::offset_of!(T8_State, f2) == 16); assert!(core::mem::offset_of!(T8_State, f3) == 24); };

/// `alloc::vec::Header<wait::table::Waiter>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T10_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T10_Header, f0) == 0); assert!(core::mem::offset_of!(T10_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T10_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_Global {
}
const _: () = { rt::check_layout::<T11_Global>(0, 1); };

/// `alloc::vec::Vec<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_Vec {
    pub f0: T10_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T9_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T9_Vec, f0) == 0); assert!(core::mem::offset_of!(T9_Vec, f1) == rt::pick(12, 24)); };

/// `core::marker::PhantomData<raw_pointer>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_PhantomData {
}
const _: () = { rt::check_layout::<T14_PhantomData>(0, 1); };

/// `core::algebra::Element<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_Element {
    pub f0: T14_PhantomData,
}
const _: () = { rt::check_layout::<T13_Element>(0, 1); assert!(core::mem::offset_of!(T13_Element, f0) == 0); };

/// `wait::history::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Ledger {
    pub f0: T13_Element,
}
const _: () = { rt::check_layout::<T12_Ledger>(0, 1); assert!(core::mem::offset_of!(T12_Ledger, f0) == 0); };

/// `wait::table::WaitTable`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_WaitTable {
    pub f0: u64,
    pub f1: T8_State,
    pub f2: T9_Vec,
    pub f3: T12_Ledger,
}
const _: () = { rt::check_layout::<T7_WaitTable>(rt::pick(56, 64), 8); assert!(core::mem::offset_of!(T7_WaitTable, f0) == 0); assert!(core::mem::offset_of!(T7_WaitTable, f1) == 8); assert!(core::mem::offset_of!(T7_WaitTable, f2) == 40); assert!(core::mem::offset_of!(T7_WaitTable, f3) == rt::pick(52, 64)); };

/// `core::cell::UnsafeCell<wait::table::WaitTable>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_UnsafeCell {
    pub f0: T7_WaitTable,
}
const _: () = { rt::check_layout::<T6_UnsafeCell>(rt::pick(56, 64), 8); assert!(core::mem::offset_of!(T6_UnsafeCell, f0) == 0); };

/// `core::marker::PhantomData<core::cell::UnsafeCell<std::sync::mutex::Leveled>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_PhantomData {
}
const _: () = { rt::check_layout::<T15_PhantomData>(0, 1); };

/// `std::sync::mutex::Mutex<wait::table::WaitTable, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Mutex {
    pub f0: T4_UnsafeCell,
    pub f1: T6_UnsafeCell,
    pub f2: T15_PhantomData,
}
const _: () = { rt::check_layout::<T3_Mutex>(rt::pick(72, 80), 8); assert!(core::mem::offset_of!(T3_Mutex, f0) == 0); assert!(core::mem::offset_of!(T3_Mutex, f1) == 16); assert!(core::mem::offset_of!(T3_Mutex, f2) == rt::pick(72, 80)); };

/// `wait::signal::Signal`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_Signal {
    pub f0: T3_Mutex,
}
const _: () = { rt::check_layout::<T2_Signal>(rt::pick(72, 80), 8); assert!(core::mem::offset_of!(T2_Signal, f0) == 0); };

/// `wait::export::Notifier`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_Notifier {
    pub f0: T2_Signal,
}
const _: () = { rt::check_layout::<T1_Notifier>(rt::pick(72, 80), 8); assert!(core::mem::offset_of!(T1_Notifier, f0) == 0); };

/// `wait::state::WaitKey`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T16_WaitKey(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T16_WaitKey>(16, 8); };

impl T16_WaitKey {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 3);
        it
    }

}

impl rt::Enum for T16_WaitKey {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `core::option::Option<wait::state::State>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T17_Option(rt::Blob<{ 8 }, { 4 }>);
const _: () = { rt::check_layout::<T17_Option>(32, 8); };

impl T17_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 24, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T8_State) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T17_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 24, 1) { 2 => 0, _ => 1 }
    }
}

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T18_Option(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T18_Option>(16, 8); };

impl T18_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T18_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `alloc::vec::Header<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T21_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T21_Header, f0) == 0); assert!(core::mem::offset_of!(T21_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T21_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T20_Vec {
    pub f0: T21_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T20_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T20_Vec, f0) == 0); assert!(core::mem::offset_of!(T20_Vec, f1) == rt::pick(12, 24)); };

/// `wait::export::Snapshot`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Snapshot {
    pub f0: T20_Vec,
}
const _: () = { rt::check_layout::<T19_Snapshot>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Snapshot, f0) == 0); };

/// `alloc::vec::block::Slots<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_Slots {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T28_Slots>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T28_Slots, f0) == 0); assert!(core::mem::offset_of!(T28_Slots, f1) == rt::pick(4, 8)); };

/// `std::collections::vec_deque::VecDeque<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_VecDeque {
    pub f0: T28_Slots,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T27_VecDeque>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T27_VecDeque, f0) == 0); assert!(core::mem::offset_of!(T27_VecDeque, f1) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T27_VecDeque, f2) == rt::pick(12, 24)); };

/// `wait::queue::Queued<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_Queued {
    pub f0: T7_WaitTable,
    pub f1: T27_VecDeque,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T26_Queued>(rt::pick(80, 104), 8); assert!(core::mem::offset_of!(T26_Queued, f0) == 0); assert!(core::mem::offset_of!(T26_Queued, f1) == rt::pick(56, 64)); assert!(core::mem::offset_of!(T26_Queued, f2) == rt::pick(72, 96)); };

/// `core::cell::UnsafeCell<wait::queue::Queued<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_UnsafeCell {
    pub f0: T26_Queued,
}
const _: () = { rt::check_layout::<T25_UnsafeCell>(rt::pick(80, 104), 8); assert!(core::mem::offset_of!(T25_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<wait::queue::Queued<u64>, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T24_Mutex {
    pub f0: T4_UnsafeCell,
    pub f1: T25_UnsafeCell,
    pub f2: T15_PhantomData,
}
const _: () = { rt::check_layout::<T24_Mutex>(rt::pick(96, 120), 8); assert!(core::mem::offset_of!(T24_Mutex, f0) == 0); assert!(core::mem::offset_of!(T24_Mutex, f1) == 16); assert!(core::mem::offset_of!(T24_Mutex, f2) == rt::pick(96, 120)); };

/// `wait::queue::Queue<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_Queue {
    pub f0: T24_Mutex,
}
const _: () = { rt::check_layout::<T23_Queue>(rt::pick(96, 120), 8); assert!(core::mem::offset_of!(T23_Queue, f0) == 0); };

/// `wait::export::Numbers`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T22_Numbers {
    pub f0: T23_Queue,
}
const _: () = { rt::check_layout::<T22_Numbers>(rt::pick(96, 120), 8); assert!(core::mem::offset_of!(T22_Numbers, f0) == 0); };

/// `core::option::Option<wait::export::Numbers>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T29_Option(rt::Blob<{ 8 }, { rt::pick(13, 16) }>);
const _: () = { rt::check_layout::<T29_Option>(rt::pick(104, 128), 8); };

impl T29_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T22_Numbers) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T29_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<core::option::Option<u64>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T30_Option(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T30_Option>(16, 8); };

impl T30_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T18_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T30_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 2 => 0, _ => 1 }
    }
}

/// `core::result::Result<(), ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T32_Result(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T32_Result>(1, 1); };

impl T32_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T32_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<core::result::Result<(), ()>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T31_Option(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T31_Option>(1, 1); };

impl T31_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T32_Result) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T31_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 2 => 0, _ => 1 }
    }
}

/// `alloc::vec::Header<wait::tasks::Slot>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T39_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T39_Header, f0) == 0); assert!(core::mem::offset_of!(T39_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T39_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T38_Vec {
    pub f0: T39_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T38_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T38_Vec, f0) == 0); assert!(core::mem::offset_of!(T38_Vec, f1) == rt::pick(12, 24)); };

/// `wait::tasks::Board`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_Board {
    pub f0: T38_Vec,
    pub f1: T27_VecDeque,
    pub f2: T20_Vec,
}
const _: () = { rt::check_layout::<T37_Board>(rt::pick(40, 80), rt::pick(4, 8)); assert!(core::mem::offset_of!(T37_Board, f0) == 0); assert!(core::mem::offset_of!(T37_Board, f1) == rt::pick(12, 24)); assert!(core::mem::offset_of!(T37_Board, f2) == rt::pick(28, 56)); };

/// `core::cell::UnsafeCell<wait::tasks::Board>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T36_UnsafeCell {
    pub f0: T37_Board,
}
const _: () = { rt::check_layout::<T36_UnsafeCell>(rt::pick(40, 80), rt::pick(4, 8)); assert!(core::mem::offset_of!(T36_UnsafeCell, f0) == 0); };

/// `std::sync::mutex::Mutex<wait::tasks::Board, std::sync::mutex::Leveled>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_Mutex {
    pub f0: T4_UnsafeCell,
    pub f1: T36_UnsafeCell,
    pub f2: T15_PhantomData,
}
const _: () = { rt::check_layout::<T35_Mutex>(rt::pick(52, 96), rt::pick(4, 8)); assert!(core::mem::offset_of!(T35_Mutex, f0) == 0); assert!(core::mem::offset_of!(T35_Mutex, f1) == rt::pick(12, 16)); assert!(core::mem::offset_of!(T35_Mutex, f2) == rt::pick(52, 96)); };

/// `wait::tasks::Tasks`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_Tasks {
    pub f0: T35_Mutex,
}
const _: () = { rt::check_layout::<T34_Tasks>(rt::pick(52, 96), rt::pick(4, 8)); assert!(core::mem::offset_of!(T34_Tasks, f0) == 0); };

/// `wait::export::Scheduler`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_Scheduler {
    pub f0: T34_Tasks,
}
const _: () = { rt::check_layout::<T33_Scheduler>(rt::pick(52, 96), rt::pick(4, 8)); assert!(core::mem::offset_of!(T33_Scheduler, f0) == 0); };

/// `core::slice::RefSlice<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T40_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T40_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T40_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T41_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T41_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T41_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T41_RefSlice, f1) == rt::pick(4, 8)); };

/// `wait::export::Waking`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_Waking {
    pub f0: T0_MutDyn,
}
const _: () = { rt::check_layout::<T42_Waking>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T42_Waking, f0) == 0); };

/// `wait::history::Seen`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T45_Seen {
    pub f0: T13_Element,
}
const _: () = { rt::check_layout::<T45_Seen>(0, 1); assert!(core::mem::offset_of!(T45_Seen, f0) == 0); };

/// `wait::table::Wait`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_Wait {
    pub f0: u64,
    pub f1: T16_WaitKey,
    pub f2: T45_Seen,
}
const _: () = { rt::check_layout::<T44_Wait>(24, 8); assert!(core::mem::offset_of!(T44_Wait, f0) == 0); assert!(core::mem::offset_of!(T44_Wait, f1) == 8); assert!(core::mem::offset_of!(T44_Wait, f2) == 24); };

/// `wait::table::Poll<wait::state::State, wait::table::Wait>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T43_Poll(rt::Blob<{ 8 }, { 4 }>);
const _: () = { rt::check_layout::<T43_Poll>(32, 8); };

impl T43_Poll {
    #[inline(always)]
    pub const unsafe fn v0(f0: T8_State) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T44_Wait) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0); rt::put_tag(start, 24, 1, 2);
        it
    }

}

impl rt::Enum for T43_Poll {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 24, 1) { 2 => 1, _ => 0 }
    }
}

/// `wait::signal::Refused`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T47_Refused(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T47_Refused>(1, 1); };

impl T47_Refused {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T47_Refused {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<u64, wait::signal::Refused>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T46_Result(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T46_Result>(16, 8); };

impl T46_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T47_Refused) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T46_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `wait::table::Registered`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T48_Registered(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T48_Registered>(1, 1); };

impl T48_Registered {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T48_Registered {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::num::nonzero::InnerUsize`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_InnerUsize {
    pub f0: usize,
}
const _: () = { rt::check_layout::<T50_InnerUsize>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T50_InnerUsize, f0) == 0); };

/// `core::num::nonzero::NonZero<usize, impl core::num::nonzero::impl-Integer-for-usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_NonZero {
    pub f0: T50_InnerUsize,
}
const _: () = { rt::check_layout::<T49_NonZero>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_NonZero, f0) == 0); };

/// `core::option::Option<core::num::nonzero::NonZero<usize, impl core::num::nonzero::impl-Integer-for-usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T51_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T51_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T51_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T49_NonZero) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T51_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `wait::table::Poll<core::option::Option<u64>, wait::table::Wait>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T52_Poll(rt::Blob<{ 8 }, { 4 }>);
const _: () = { rt::check_layout::<T52_Poll>(32, 8); };

impl T52_Poll {
    #[inline(always)]
    pub const unsafe fn v0(f0: T18_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T44_Wait) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T52_Poll {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `wait::queue::Closed`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_Closed {
}
const _: () = { rt::check_layout::<T55_Closed>(0, 1); };

/// `core::result::Result<(), wait::queue::Closed>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T54_Result(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T54_Result>(1, 1); };

impl T54_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T55_Closed) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T54_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `wait::table::Poll<core::result::Result<(), wait::queue::Closed>, wait::table::Wait>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T53_Poll(rt::Blob<{ 8 }, { 3 }>);
const _: () = { rt::check_layout::<T53_Poll>(24, 8); };

impl T53_Poll {
    #[inline(always)]
    pub const unsafe fn v0(f0: T54_Result) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0); rt::put_tag(start, 8, 8, 18446744073709551615);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T44_Wait) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T53_Poll {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 8, 8) { 18446744073709551615 => 0, _ => 1 }
    }
}

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T56_Iter {
    pub f0: T41_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T56_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T56_Iter, f0) == 0); assert!(core::mem::offset_of!(T56_Iter, f1) == rt::pick(8, 16)); };

/// `wait::cases::wait_cases::closure-1<non_null, non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T57_closure_1 {
    pub f0: *mut u8,
    pub f1: *mut u8,
    pub f2: *mut u8,
}
const _: () = { rt::check_layout::<T57_closure_1>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T57_closure_1, f0) == 0); assert!(core::mem::offset_of!(T57_closure_1, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T57_closure_1, f2) == rt::pick(8, 16)); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T58_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T58_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T58_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T58_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `std::sync::mutex::MutexGuard<wait::table::WaitTable>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T59_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T59_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T59_MutexGuard, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<wait::ticket::WokenTicket>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T61_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T61_Header, f0) == 0); assert!(core::mem::offset_of!(T61_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T61_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_Vec {
    pub f0: T61_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T60_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T60_Vec, f0) == 0); assert!(core::mem::offset_of!(T60_Vec, f1) == rt::pick(12, 24)); };

/// `wait::table::Poll<(), wait::table::Wait>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T62_Poll(rt::Blob<{ 8 }, { 3 }>);
const _: () = { rt::check_layout::<T62_Poll>(24, 8); };

impl T62_Poll {
    #[inline(always)]
    pub const unsafe fn v0(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0); rt::put_tag(start, 8, 8, 18446744073709551615);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T44_Wait) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T62_Poll {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 8, 8) { 18446744073709551615 => 0, _ => 1 }
    }
}

/// `std::sync::mutex::MutexGuard<wait::queue::Queued<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T63_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T63_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T63_MutexGuard, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::option::Option<u64>, alloc::vec::Vec<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_generated_5515cc7a453fbe40 {
    pub f0: T18_Option,
    pub f1: T60_Vec,
}
const _: () = { rt::check_layout::<T64_generated_5515cc7a453fbe40>(rt::pick(32, 40), 8); assert!(core::mem::offset_of!(T64_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T64_generated_5515cc7a453fbe40, f1) == 16); };

/// `core::slice::iter::Iter<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Iter {
    pub f0: T40_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T66_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T66_Iter, f0) == 0); assert!(core::mem::offset_of!(T66_Iter, f1) == rt::pick(8, 16)); };

/// `std::collections::vec_deque::iter::Iter<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_Iter {
    pub f0: T66_Iter,
    pub f1: T66_Iter,
}
const _: () = { rt::check_layout::<T65_Iter>(rt::pick(24, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_Iter, f0) == 0); assert!(core::mem::offset_of!(T65_Iter, f1) == rt::pick(12, 24)); };

/// `std::sync::mutex::MutexGuard<wait::tasks::Board>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_MutexGuard {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T67_MutexGuard>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T67_MutexGuard, f0) == 0); assert!(core::mem::offset_of!(T67_MutexGuard, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<wait::tasks::Slot>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T69_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T69_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T69_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<wait::tasks::Slot>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T68_Iter {
    pub f0: T69_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T68_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T68_Iter, f0) == 0); assert!(core::mem::offset_of!(T68_Iter, f1) == rt::pick(8, 16)); };

/// `wait::tasks::Stage`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T70_Stage(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T70_Stage>(1, 1); };

impl T70_Stage {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3);
        it
    }

    #[inline(always)]
    pub const unsafe fn v4() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4);
        it
    }

    #[inline(always)]
    pub const unsafe fn v5() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 5);
        it
    }

}

impl rt::Enum for T70_Stage {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, _ => rt::unreachable() }
    }
}

/// `wait::cases::fold_all::closure-1`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_closure_1 {
}
const _: () = { rt::check_layout::<T71_closure_1>(0, 1); };

/// `wait::ticket::WokenTicket`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_WokenTicket {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T72_WokenTicket>(8, 8); assert!(core::mem::offset_of!(T72_WokenTicket, f0) == 0); };

/// `core::slice::MutSlice<wait::ticket::WokenTicket>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T73_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T73_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T73_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::option::Option<wait::ticket::WokenTicket>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T74_Option(rt::Blob<{ 8 }, { 2 }>);
const _: () = { rt::check_layout::<T74_Option>(16, 8); };

impl T74_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T72_WokenTicket) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1);
        it
    }

}

impl rt::Enum for T74_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::RefSlice<wait::table::Waiter>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T76_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T76_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T76_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T76_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<wait::table::Waiter>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_Iter {
    pub f0: T76_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T75_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T75_Iter, f0) == 0); assert!(core::mem::offset_of!(T75_Iter, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<u64, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T77_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T77_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T77_generated_5515cc7a453fbe40, f1) == 8); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u64>, core::slice::RefSlice<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_generated_5515cc7a453fbe40 {
    pub f0: T40_RefSlice,
    pub f1: T40_RefSlice,
}
const _: () = { rt::check_layout::<T78_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T78_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T78_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<core::slice::RefSlice<u64>, core::slice::RefSlice<u64>>, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_generated_5515cc7a453fbe40 {
    pub f0: T78_generated_5515cc7a453fbe40,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T79_generated_5515cc7a453fbe40>(rt::pick(20, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T79_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T79_generated_5515cc7a453fbe40, f1) == rt::pick(16, 32)); };

/// `core::option::Option<wait::tasks::Stage>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T80_Option(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T80_Option>(1, 1); };

impl T80_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T70_Stage) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T80_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 255 => 0, _ => 1 }
    }
}

/// `wait::tasks::Slot`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_Slot {
    pub f0: u64,
    pub f1: T70_Stage,
}
const _: () = { rt::check_layout::<T81_Slot>(16, 8); assert!(core::mem::offset_of!(T81_Slot, f0) == 0); assert!(core::mem::offset_of!(T81_Slot, f1) == 8); };

/// `generated_5515cc7a453fbe40<u64, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T82_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T82_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T82_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T82_generated_5515cc7a453fbe40, f1) == 8); };

/// `wait::table::Waiter`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_Waiter {
    pub f1: T16_WaitKey,
    pub f0: u64,
}
const _: () = { rt::check_layout::<T83_Waiter>(24, 8); assert!(core::mem::offset_of!(T83_Waiter, f1) == 0); assert!(core::mem::offset_of!(T83_Waiter, f0) == 16); };

/// `core::slice::MutSlice<wait::table::Waiter>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T84_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T84_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T84_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::algebra::Element<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>, core::algebra::Element<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_generated_5515cc7a453fbe40 {
    pub f0: T13_Element,
    pub f1: T13_Element,
}
const _: () = { rt::check_layout::<T85_generated_5515cc7a453fbe40>(0, 1); assert!(core::mem::offset_of!(T85_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T85_generated_5515cc7a453fbe40, f1) == 0); };

/// `core::slice::RefSlice<wait::ticket::WokenTicket>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T86_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T86_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T86_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<core::slot::Slot<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T87_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T87_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T87_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>, core::slice::RefSlice<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_closure_1 {
    pub f0: T40_RefSlice,
}
const _: () = { rt::check_layout::<T88_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T88_closure_1, f0) == 0); };

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_AllocError {
}
const _: () = { rt::check_layout::<T90_AllocError>(0, 1); };

/// `core::result::Result<non_null, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T89_Result(rt::Blob<{ rt::pick(4, 8) }, { 1 }>);
const _: () = { rt::check_layout::<T89_Result>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T89_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T90_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 0, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 0, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

}

impl rt::Enum for T89_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8) { 0 => 1, _ => 0 } }
    }
}

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T91_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }>);
const _: () = { rt::check_layout::<T91_generated_7f443bcd057b90f4>(0, 1); };

impl T91_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T91_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        rt::unreachable()
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone, core::slice::RefSlice<wait::tasks::Slot>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T92_closure_1 {
    pub f0: T69_RefSlice,
}
const _: () = { rt::check_layout::<T92_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T92_closure_1, f0) == 0); };

/// `core::slice::MutSlice<wait::tasks::Slot>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T93_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T93_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T93_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<wait::ticket::WokenTicket>, core::slice::MutSlice<wait::ticket::WokenTicket>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T94_generated_5515cc7a453fbe40 {
    pub f0: T73_MutSlice,
    pub f1: T73_MutSlice,
}
const _: () = { rt::check_layout::<T94_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T94_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T94_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_f8fa5e1c5000811a<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_generated_f8fa5e1c5000811a {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T95_generated_f8fa5e1c5000811a>(8, 8); assert!(core::mem::offset_of!(T95_generated_f8fa5e1c5000811a, f0) == 0); };

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone, core::slice::RefSlice<wait::table::Waiter>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T96_closure_1 {
    pub f0: T76_RefSlice,
}
const _: () = { rt::check_layout::<T96_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T96_closure_1, f0) == 0); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<core::slot::Slot<u64>>, core::slice::RefSlice<core::slot::Slot<u64>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_generated_5515cc7a453fbe40 {
    pub f0: T87_RefSlice,
    pub f1: T87_RefSlice,
}
const _: () = { rt::check_layout::<T97_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::slice::MutSlice<core::slot::Slot<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T98_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T98_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T98_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::slot::Slot<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_Slot {
    pub f0: rt::Blob<{ 8 }, { 1 }>,
}
const _: () = { rt::check_layout::<T99_Slot>(8, 8); assert!(core::mem::offset_of!(T99_Slot, f0) == 0); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T100_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T100_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T100_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T90_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T100_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::MutSlice<core::slot::Slot<wait::tasks::Slot>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T101_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T101_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T101_MutSlice, f1) == rt::pick(4, 8)); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T102_Ledger>(1, 1); assert!(core::mem::offset_of!(T102_Ledger, f0) == 0); };

/// `core::slice::MutSlice<core::slot::Slot<wait::table::Waiter>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T103_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T103_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T103_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T103_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::MutSlice<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T104_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T104_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T104_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T105_generated_f8fa5e1c5000811a {
    pub f0: T20_Vec,
}
const _: () = { rt::check_layout::<T105_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T105_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T106_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T106_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T106_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1); }
        it
    }

}

impl rt::Enum for T106_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slot::Slot<wait::tasks::Slot>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T107_Slot {
    pub f0: rt::Blob<{ 8 }, { 2 }>,
}
const _: () = { rt::check_layout::<T107_Slot>(16, 8); assert!(core::mem::offset_of!(T107_Slot, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T108_generated_f8fa5e1c5000811a {
    pub f0: T38_Vec,
}
const _: () = { rt::check_layout::<T108_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T108_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::slot::Slot<wait::table::Waiter>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T109_Slot {
    pub f0: rt::Blob<{ 8 }, { 3 }>,
}
const _: () = { rt::check_layout::<T109_Slot>(24, 8); assert!(core::mem::offset_of!(T109_Slot, f0) == 0); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T110_generated_f8fa5e1c5000811a {
    pub f0: T9_Vec,
}
const _: () = { rt::check_layout::<T110_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T110_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::slice::RefSlice<core::slot::Slot<wait::tasks::Slot>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T111_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T111_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T111_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T111_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::RefSlice<core::slot::Slot<wait::table::Waiter>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T112_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T112_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T112_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T112_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<core::slot::Slot<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T114_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T114_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T114_Header, f0) == 0); assert!(core::mem::offset_of!(T114_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T114_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T113_Vec {
    pub f0: T114_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T113_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T113_Vec, f0) == 0); assert!(core::mem::offset_of!(T113_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<u64>>, core::slice::MutSlice<core::slot::Slot<u64>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T115_generated_5515cc7a453fbe40 {
    pub f0: T98_MutSlice,
    pub f1: T98_MutSlice,
}
const _: () = { rt::check_layout::<T115_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T115_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T115_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T116_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T116_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T116_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T116_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `alloc::vec::Header<core::slot::Slot<wait::tasks::Slot>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T118_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T118_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T118_Header, f0) == 0); assert!(core::mem::offset_of!(T118_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T118_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<wait::tasks::Slot>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T117_Vec {
    pub f0: T118_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T117_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T117_Vec, f0) == 0); assert!(core::mem::offset_of!(T117_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<wait::tasks::Slot>>, core::slice::MutSlice<core::slot::Slot<wait::tasks::Slot>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T119_generated_5515cc7a453fbe40 {
    pub f0: T101_MutSlice,
    pub f1: T101_MutSlice,
}
const _: () = { rt::check_layout::<T119_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T119_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T119_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `alloc::vec::Header<core::slot::Slot<wait::table::Waiter>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T121_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T121_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T121_Header, f0) == 0); assert!(core::mem::offset_of!(T121_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T121_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<wait::table::Waiter>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T120_Vec {
    pub f0: T121_Header,
    pub f1: T11_Global,
}
const _: () = { rt::check_layout::<T120_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T120_Vec, f0) == 0); assert!(core::mem::offset_of!(T120_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<wait::table::Waiter>>, core::slice::MutSlice<core::slot::Slot<wait::table::Waiter>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T122_generated_5515cc7a453fbe40 {
    pub f0: T103_MutSlice,
    pub f1: T103_MutSlice,
}
const _: () = { rt::check_layout::<T122_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T122_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T122_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `wait::export::impl-Notifier::cancel`
pub unsafe fn f0_cancel(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0;
    _3 = f36_cancel(_2, _1);
    return ();
}

/// `wait::export::impl-Notifier::close`
pub unsafe fn f1_close(mut _0: *mut u8, mut _1: T0_MutDyn) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T0_MutDyn = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T42_Waking = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T42_Waking>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _2 = _0;
        _9 = _1.f1;
        _8 = _1.f0;
        _5 = T0_MutDyn { f0: _8, f1: _9 };
        _7 = T42_Waking { f0: _5 };
        _4.cast::<T42_Waking>().write(_7);
        _3 = _4;
        _6 = f37_close(_2, _3);
    }
    return ();
}

/// `wait::export::impl-Notifier::copy`
pub unsafe fn f2_copy(mut _0: *mut u8) -> T1_Notifier {
    let mut _1: T1_Notifier = rt::zeroed();
    let mut _2: T2_Signal = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = f38_copy(_3);
    _1 = T1_Notifier { f0: _2 };
    return _1;
}

/// `wait::export::impl-Notifier::new`
pub unsafe fn f3_new() -> T1_Notifier {
    let mut _0: T1_Notifier = rt::zeroed();
    let mut _1: T2_Signal = rt::zeroed();
    _1 = f39_new();
    _0 = T1_Notifier { f0: _1 };
    return _0;
}

/// `wait::export::impl-Notifier::poll`
pub unsafe fn f4_poll(mut _0: *mut u8, mut _1: T16_WaitKey) -> T17_Option {
    let mut _2: T17_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T43_Poll = rt::zeroed();
    let mut _6: T8_State = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T43_Poll>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f40_poll(_4, _1);
        _3.cast::<T43_Poll>().write(_5);
        _10 = <T43_Poll as rt::Enum>::variant(_3);
        match _10 as u32 {
            0 => {
                _6 = _3.cast::<T8_State>().read();
                _2 = T17_Option::v1(_6);
            }
            1 => {
                _2 = T17_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        _7 = _3;
        _11 = f41_drop(_7);
    }
    return _2;
}

/// `wait::export::impl-Notifier::publish`
pub unsafe fn f5_publish(mut _0: *mut u8, mut _1: T0_MutDyn) -> T18_Option {
    let mut _2: T18_Option = rt::zeroed();
    let mut _3: T46_Result = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T0_MutDyn = rt::zeroed();
    let mut _8: T42_Waking = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T42_Waking>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _10 = _1.f1;
        _9 = _1.f0;
        _7 = T0_MutDyn { f0: _9, f1: _10 };
        _8 = T42_Waking { f0: _7 };
        _6.cast::<T42_Waking>().write(_8);
        _5 = _6;
        _3 = f42_publish(_4, _5);
        _2 = f43_ok(_3);
    }
    return _2;
}

/// `wait::export::impl-Notifier::register`
pub unsafe fn f6_register(mut _0: *mut u8, mut _1: u64, mut _2: T16_WaitKey) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: T48_Registered = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _5 = _0;
    _4 = f44_wait_for(_5, _1, _2);
    _3 = f45_is_waiting(_4);
    return _3;
}

/// `wait::export::impl-Notifier::snapshot`
pub unsafe fn f7_snapshot(mut _0: *mut u8) -> T19_Snapshot {
    let mut _1: T19_Snapshot = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T20_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f46_new();
        _2.cast::<T20_Vec>().write(_3);
        _4 = _0;
        _5 = _2;
        _6 = f47_write(_4, _5);
        _7 = _2.cast::<T20_Vec>().read();
        _1 = T19_Snapshot { f0: _7 };
    }
    return _1;
}

/// `wait::export::impl-Numbers::cancel`
pub unsafe fn f8_cancel(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0;
    _3 = f48_cancel(_2, _1);
    return ();
}

/// `wait::export::impl-Numbers::close`
pub unsafe fn f9_close(mut _0: *mut u8, mut _1: T0_MutDyn) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T0_MutDyn = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T42_Waking = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T42_Waking>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _2 = _0;
        _9 = _1.f1;
        _8 = _1.f0;
        _5 = T0_MutDyn { f0: _8, f1: _9 };
        _7 = T42_Waking { f0: _5 };
        _4.cast::<T42_Waking>().write(_7);
        _3 = _4;
        _6 = f49_close(_2, _3);
    }
    return ();
}

/// `wait::export::impl-Numbers::copy`
pub unsafe fn f10_copy(mut _0: *mut u8) -> T22_Numbers {
    let mut _1: T22_Numbers = rt::zeroed();
    let mut _2: T23_Queue = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = f50_copy(_3);
    _1 = T22_Numbers { f0: _2 };
    return _1;
}

/// `wait::export::impl-Numbers::new`
pub unsafe fn f11_new(mut _0: usize) -> T29_Option {
    let mut _1: T29_Option = rt::zeroed();
    let mut _2: T51_Option = rt::zeroed();
    let mut _3: T49_NonZero = rt::zeroed();
    let mut _4: T22_Numbers = rt::zeroed();
    let mut _5: T23_Queue = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    _2 = f51_new(_0);
    _9 = rt::Enum::variant_of(&_2);
    match _9 as u32 {
        1 => {
            _3 = rt::field::<_, T49_NonZero>(&_2, 1, 0);
            _5 = f52_new(_3);
            _4 = T22_Numbers { f0: _5 };
            _1 = T29_Option::v1(_4);
        }
        0 => {
            _1 = T29_Option::v0();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `wait::export::impl-Numbers::poll_pop`
pub unsafe fn f12_poll_pop(mut _0: *mut u8, mut _1: T0_MutDyn) -> T30_Option {
    let mut _2: T30_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T0_MutDyn = rt::zeroed();
    let mut _8: T42_Waking = rt::zeroed();
    let mut _9: T52_Poll = rt::zeroed();
    let mut _10: T18_Option = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    let mut _15: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T52_Poll>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T42_Waking>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _4 = _0;
            _12 = _1.f1;
            _11 = _1.f0;
            _7 = T0_MutDyn { f0: _11, f1: _12 };
            _8 = T42_Waking { f0: _7 };
            _6.cast::<T42_Waking>().write(_8);
            _5 = _6;
            _9 = f53_poll_pop(_4, _5);
            _3.cast::<T52_Poll>().write(_9);
            _14 = <T52_Poll as rt::Enum>::variant(_3);
            match _14 as u32 {
                0 => {
                    _10 = _3.wrapping_add(8).cast::<T18_Option>().read();
                    _2 = T30_Option::v1(_10);
                }
                1 => {
                    _2 = T30_Option::v0();
                }
                _ => {
                    rt::unreachable();
                }
            }
            _11 = _3;
            _15 = f54_drop(_11);
        }
    }
    return _2;
}

/// `wait::export::impl-Numbers::poll_push`
pub unsafe fn f13_poll_push(mut _0: *mut u8, mut _1: u64, mut _2: T0_MutDyn) -> T31_Option {
    let mut _3: T31_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T18_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T0_MutDyn = rt::zeroed();
    let mut _12: T42_Waking = rt::zeroed();
    let mut _13: T53_Poll = rt::zeroed();
    let mut _14: T32_Result = rt::zeroed();
    let mut _15: T32_Result = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    let mut _20: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T18_Option>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = T18_Option::v1(_1);
        _4.cast::<T18_Option>().write(_5);
        {
            let mut storage = core::mem::MaybeUninit::<T53_Poll>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T42_Waking>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                _7 = _0;
                _8 = _4;
                _17 = _2.f1;
                _16 = _2.f0;
                _11 = T0_MutDyn { f0: _16, f1: _17 };
                _12 = T42_Waking { f0: _11 };
                _10.cast::<T42_Waking>().write(_12);
                _9 = _10;
                _13 = f55_poll_push(_7, _8, _9);
                _6.cast::<T53_Poll>().write(_13);
                _19 = <T53_Poll as rt::Enum>::variant(_6);
                match _19 as u32 {
                    0 => {
                        _19 = <T54_Result as rt::Enum>::variant(_6);
                        match _19 as u32 {
                            0 => {
                                _14 = T32_Result::v0(());
                                _3 = T31_Option::v1(_14);
                            }
                            1 => {
                                _15 = T32_Result::v1(());
                                _3 = T31_Option::v1(_15);
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    1 => {
                        _3 = T31_Option::v0();
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _16 = _6;
                _20 = f56_drop(_16);
            }
        }
    }
    return _3;
}

/// `wait::export::impl-Numbers::register`
pub unsafe fn f14_register(mut _0: *mut u8, mut _1: u64, mut _2: T16_WaitKey) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: T48_Registered = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _5 = _0;
    _4 = f57_wait_for(_5, _1, _2);
    _3 = f45_is_waiting(_4);
    return _3;
}

/// `wait::export::impl-Numbers::snapshot`
pub unsafe fn f15_snapshot(mut _0: *mut u8) -> T19_Snapshot {
    let mut _1: T19_Snapshot = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T20_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f46_new();
        _2.cast::<T20_Vec>().write(_3);
        _4 = _0;
        _5 = _2;
        _6 = f58_write(_4, _5);
        _7 = _2.cast::<T20_Vec>().read();
        _1 = T19_Snapshot { f0: _7 };
    }
    return _1;
}

/// `wait::export::impl-Scheduler::copy`
pub unsafe fn f16_copy(mut _0: *mut u8) -> T33_Scheduler {
    let mut _1: T33_Scheduler = rt::zeroed();
    let mut _2: T34_Tasks = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = f59_copy(_3);
    _1 = T33_Scheduler { f0: _2 };
    return _1;
}

/// `wait::export::impl-Scheduler::finish`
pub unsafe fn f17_finish(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0;
    _3 = f60_finish(_2, _1);
    return ();
}

/// `wait::export::impl-Scheduler::new`
pub unsafe fn f18_new() -> T33_Scheduler {
    let mut _0: T33_Scheduler = rt::zeroed();
    let mut _1: T34_Tasks = rt::zeroed();
    _1 = f61_new();
    _0 = T33_Scheduler { f0: _1 };
    return _0;
}

/// `wait::export::impl-Scheduler::next`
pub unsafe fn f19_next(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = f62_next(_2);
    return _1;
}

/// `wait::export::impl-Scheduler::park`
pub unsafe fn f20_park(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = f63_park(_3, _1);
    return _2;
}

/// `wait::export::impl-Scheduler::snapshot`
pub unsafe fn f21_snapshot(mut _0: *mut u8) -> T19_Snapshot {
    let mut _1: T19_Snapshot = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T20_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f46_new();
        _2.cast::<T20_Vec>().write(_3);
        _4 = _0;
        _5 = _2;
        _6 = f64_write(_4, _5);
        _7 = _2.cast::<T20_Vec>().read();
        _1 = T19_Snapshot { f0: _7 };
    }
    return _1;
}

/// `wait::export::impl-Scheduler::spawn`
pub unsafe fn f22_spawn(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = f65_spawn(_2);
    return _1;
}

/// `wait::export::impl-Scheduler::wake`
pub unsafe fn f23_wake(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = f66_wake(_3, _1);
    return _2;
}

/// `wait::export::impl-Snapshot::words`
pub unsafe fn f24_words(mut _0: *mut u8) -> T40_RefSlice {
    let mut _1: T40_RefSlice = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: T40_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _4 = _0;
    _3 = f67_as_slice(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T40_RefSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T40_RefSlice { f0: _5, f1: _7 };
    return _1;
}

/// `wait::state::impl-State::is_closed`
pub unsafe fn f25_is_closed(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    _1 = _0.wrapping_add(24).cast::<bool>().read();
    return _1;
}

/// `wait::state::impl-State::version`
pub unsafe fn f26_version(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    _1 = _0.cast::<u64>().read();
    return _1;
}

/// `wait::state::impl-WaitKey::at_least`
pub unsafe fn f27_at_least(mut _0: u64) -> T16_WaitKey {
    let mut _1: T16_WaitKey = rt::zeroed();
    _1 = T16_WaitKey::v2(_0);
    return _1;
}

/// `wait::state::impl-WaitKey::closed`
pub unsafe fn f28_closed() -> T16_WaitKey {
    let mut _0: T16_WaitKey = rt::zeroed();
    _0 = T16_WaitKey::v0();
    return _0;
}

/// `wait::state::impl-WaitKey::room_for`
pub unsafe fn f29_room_for(mut _0: u64) -> T16_WaitKey {
    let mut _1: T16_WaitKey = rt::zeroed();
    _1 = T16_WaitKey::v3(_0);
    return _1;
}

/// `wait::state::impl-WaitKey::version_gt`
pub unsafe fn f30_version_gt(mut _0: u64) -> T16_WaitKey {
    let mut _1: T16_WaitKey = rt::zeroed();
    _1 = T16_WaitKey::v1(_0);
    return _1;
}

/// `wait::cases::wait_cases`
pub unsafe fn f31_wait_cases(mut _0: T41_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T1_Notifier = rt::zeroed();
    let mut _7: T29_Option = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T22_Numbers = rt::zeroed();
    let mut _12: T33_Scheduler = rt::zeroed();
    let mut _13: T56_Iter = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T58_Option = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: u64 = rt::zeroed();
    let mut _22: u8 = rt::zeroed();
    let mut _23: u8 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: T57_closure_1 = rt::zeroed();
    let mut _28: u8 = rt::zeroed();
    let mut _29: u8 = rt::zeroed();
    let mut _30: u8 = rt::zeroed();
    let mut _31: u8 = rt::zeroed();
    let mut _32: T17_Option = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _34: T16_WaitKey = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T8_State = rt::zeroed();
    let mut _37: u64 = rt::zeroed();
    let mut _38: u64 = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: u64 = rt::zeroed();
    let mut _41: bool = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: bool = rt::zeroed();
    let mut _44: *mut u8 = rt::zeroed();
    let mut _45: T16_WaitKey = rt::zeroed();
    let mut _46: T18_Option = rt::zeroed();
    let mut _47: *mut u8 = rt::zeroed();
    let mut _48: T0_MutDyn = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: *mut u8 = rt::zeroed();
    let mut _51: *mut u8 = rt::zeroed();
    let mut _52: *mut u8 = rt::zeroed();
    let mut _53: () = rt::zeroed();
    let mut _55: bool = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: T0_MutDyn = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: *mut u8 = rt::zeroed();
    let mut _60: *mut u8 = rt::zeroed();
    let mut _61: () = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: *mut u8 = rt::zeroed();
    let mut _64: T0_MutDyn = rt::zeroed();
    let mut _65: *mut u8 = rt::zeroed();
    let mut _66: *mut u8 = rt::zeroed();
    let mut _67: *mut u8 = rt::zeroed();
    let mut _68: T30_Option = rt::zeroed();
    let mut _69: u64 = rt::zeroed();
    let mut _70: bool = rt::zeroed();
    let mut _71: *mut u8 = rt::zeroed();
    let mut _72: T16_WaitKey = rt::zeroed();
    let mut _73: T18_Option = rt::zeroed();
    let mut _74: *mut u8 = rt::zeroed();
    let mut _75: bool = rt::zeroed();
    let mut _76: *mut u8 = rt::zeroed();
    let mut _77: u64 = rt::zeroed();
    let mut _78: *mut u8 = rt::zeroed();
    let mut _79: u64 = rt::zeroed();
    let mut _80: u64 = rt::zeroed();
    let mut _81: u64 = rt::zeroed();
    let mut _82: u64 = rt::zeroed();
    let mut _83: () = rt::zeroed();
    let mut _84: *mut u8 = rt::zeroed();
    let mut _85: *mut u8 = rt::zeroed();
    let mut _86: T0_MutDyn = rt::zeroed();
    let mut _87: *mut u8 = rt::zeroed();
    let mut _88: *mut u8 = rt::zeroed();
    let mut _89: *mut u8 = rt::zeroed();
    let mut _90: T31_Option = rt::zeroed();
    let mut _92: bool = rt::zeroed();
    let mut _93: *mut u8 = rt::zeroed();
    let mut _94: T0_MutDyn = rt::zeroed();
    let mut _95: *mut u8 = rt::zeroed();
    let mut _96: *mut u8 = rt::zeroed();
    let mut _97: *mut u8 = rt::zeroed();
    let mut _98: () = rt::zeroed();
    let mut _99: T18_Option = rt::zeroed();
    let mut _100: *mut u8 = rt::zeroed();
    let mut _101: T1_Notifier = rt::zeroed();
    let mut _102: *mut u8 = rt::zeroed();
    let mut _103: T22_Numbers = rt::zeroed();
    let mut _104: *mut u8 = rt::zeroed();
    let mut _105: T33_Scheduler = rt::zeroed();
    let mut _106: *mut u8 = rt::zeroed();
    let mut _107: u64 = rt::zeroed();
    let mut _108: u64 = rt::zeroed();
    let mut _109: u64 = rt::zeroed();
    let mut _110: u64 = rt::zeroed();
    let mut _111: u64 = rt::zeroed();
    let mut _112: *mut u8 = rt::zeroed();
    let mut _113: *mut u8 = rt::zeroed();
    let mut _114: *mut u8 = rt::zeroed();
    let mut _115: T19_Snapshot = rt::zeroed();
    let mut _116: u64 = rt::zeroed();
    let mut _117: u64 = rt::zeroed();
    let mut _118: *mut u8 = rt::zeroed();
    let mut _119: *mut u8 = rt::zeroed();
    let mut _120: *mut u8 = rt::zeroed();
    let mut _121: T19_Snapshot = rt::zeroed();
    let mut _122: u64 = rt::zeroed();
    let mut _123: u64 = rt::zeroed();
    let mut _124: *mut u8 = rt::zeroed();
    let mut _125: *mut u8 = rt::zeroed();
    let mut _126: *mut u8 = rt::zeroed();
    let mut _127: T19_Snapshot = rt::zeroed();
    let mut _128: *mut u8 = rt::zeroed();
    let mut _131: u32 = rt::zeroed();
    let mut _132: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Notifier>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T22_Numbers>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T33_Scheduler>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _6 = f3_new();
                _2.cast::<T1_Notifier>().write(_6);
                'b0: {
                    'b1: {
                        _10 = f68_len(_0);
                        _9 = rt::Int::rem(_10, 3usize);
                        _8 = rt::Int::add(_9, 1usize);
                        _7 = f11_new(_8);
                        _131 = rt::Enum::variant_of(&_7);
                        match _131 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _11 = rt::field::<_, T22_Numbers>(&_7, 1, 8);
                        _3.cast::<T22_Numbers>().write(_11);
                        break 'b0;
                    }
                    _128 = _2;
                    _132 = f32_drop(_128);
                    return 0u64;
                }
                _12 = f18_new();
                _4.cast::<T33_Scheduler>().write(_12);
                _5 = 14695981039346656037u64;
                _13 = f69_iter(_0);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T56_Iter>::uninit();
                            _14 = (&raw mut storage).cast::<u8>();
                            _14.cast::<T56_Iter>().write(_13);
                            'b4: {
                                'l5: loop {
                                    _16 = _14;
                                    _15 = f70_next(_16);
                                    _131 = rt::Enum::variant_of(&_15);
                                    match _131 as u32 {
                                        1 => {
                                            _17 = rt::field::<_, *mut u8>(&_15, 1, 0);
                                            {
                                                let mut storage = core::mem::MaybeUninit::<u64>::uninit();
                                                _19 = (&raw mut storage).cast::<u8>();
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T57_closure_1>::uninit();
                                                    _20 = (&raw mut storage).cast::<u8>();
                                                    _23 = _17.read();
                                                    _22 = rt::Int::div(_23, 15u8);
                                                    _18 = _22 as u64;
                                                    _19.cast::<u64>().write(0u64);
                                                    _24 = _19;
                                                    _25 = _3;
                                                    _26 = _4;
                                                    _27 = T57_closure_1 { f0: _24, f1: _25, f2: _26 };
                                                    _20.cast::<T57_closure_1>().write(_27);
                                                    _31 = _17.read();
                                                    _28 = rt::Int::rem(_31, 15u8);
                                                    'b6: {
                                                        _29 = _28;
                                                        match _29 as u8 {
                                                            0 => {
                                                                'b7: {
                                                                    _33 = _2;
                                                                    _34 = f71_key(_18);
                                                                    _32 = f4_poll(_33, _34);
                                                                    _131 = rt::Enum::variant_of(&_32);
                                                                    match _131 as u32 {
                                                                        1 => {
                                                                            {
                                                                                let mut storage = core::mem::MaybeUninit::<T8_State>::uninit();
                                                                                _35 = (&raw mut storage).cast::<u8>();
                                                                                _36 = rt::field::<_, T8_State>(&_32, 1, 0);
                                                                                _35.cast::<T8_State>().write(_36);
                                                                                _39 = _35;
                                                                                _38 = f26_version(_39);
                                                                                _37 = f72_wrapping_mul(_38, 2u64);
                                                                                _42 = _35;
                                                                                _41 = f25_is_closed(_42);
                                                                                _40 = _41 as u64;
                                                                                _21 = rt::Int::add(_37, _40);
                                                                            }
                                                                        }
                                                                        0 => {
                                                                            _21 = 1000u64;
                                                                        }
                                                                        _ => {
                                                                            rt::unreachable();
                                                                        }
                                                                    }
                                                                    break 'b6;
                                                                }
                                                            }
                                                            1 | 2 => {
                                                                'b8: {
                                                                    _44 = _2;
                                                                    _45 = f71_key(_18);
                                                                    _43 = f6_register(_44, _18, _45);
                                                                    _21 = _43 as u64;
                                                                    break 'b6;
                                                                }
                                                            }
                                                            3 => {
                                                                'b9: {
                                                                    _47 = _2;
                                                                    _50 = _20;
                                                                    _49 = _50;
                                                                    _51 = rt::table_for::<T57_closure_1, 0>();
                                                                    _48 = f73_from_sized(_49, _51);
                                                                    _46 = f5_publish(_47, _48);
                                                                    _21 = f74_unwrap_or(_46, 1000u64);
                                                                    break 'b6;
                                                                }
                                                            }
                                                            4 => {
                                                                'b10: {
                                                                    _52 = _2;
                                                                    _53 = f0_cancel(_52, _18);
                                                                    _21 = 0u64;
                                                                    break 'b6;
                                                                }
                                                            }
                                                            5 => {
                                                                'b11: {
                                                                    _55 = _18 > 15u64;
                                                                    if _55 {
                                                                    } else {
                                                                        break 'b11;
                                                                    }
                                                                    _56 = _2;
                                                                    _59 = _20;
                                                                    _58 = _59;
                                                                    _60 = rt::table_for::<T57_closure_1, 0>();
                                                                    _57 = f73_from_sized(_58, _60);
                                                                    _61 = f1_close(_56, _57);
                                                                    _21 = 0u64;
                                                                    break 'b6;
                                                                }
                                                            }
                                                            7 | 8 => {
                                                                'b12: {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T30_Option>::uninit();
                                                                        _62 = (&raw mut storage).cast::<u8>();
                                                                        _63 = _3;
                                                                        _66 = _20;
                                                                        _65 = _66;
                                                                        _67 = rt::table_for::<T57_closure_1, 0>();
                                                                        _64 = f73_from_sized(_65, _67);
                                                                        _68 = f12_poll_pop(_63, _64);
                                                                        _62.cast::<T30_Option>().write(_68);
                                                                        _131 = <T30_Option as rt::Enum>::variant(_62);
                                                                        match _131 as u32 {
                                                                            1 => {
                                                                                _131 = <T18_Option as rt::Enum>::variant(_62);
                                                                                match _131 as u32 {
                                                                                    1 => {
                                                                                        _69 = _62.wrapping_add(8).cast::<u64>().read();
                                                                                        _21 = _69;
                                                                                    }
                                                                                    0 => {
                                                                                        _21 = 1000u64;
                                                                                    }
                                                                                    _ => {
                                                                                        rt::unreachable();
                                                                                    }
                                                                                }
                                                                            }
                                                                            0 => {
                                                                                _21 = 1001u64;
                                                                            }
                                                                            _ => {
                                                                                rt::unreachable();
                                                                            }
                                                                        }
                                                                    }
                                                                    break 'b6;
                                                                }
                                                            }
                                                            9 => {
                                                                'b13: {
                                                                    _71 = _3;
                                                                    _72 = f71_key(_18);
                                                                    _70 = f14_register(_71, _18, _72);
                                                                    _21 = _70 as u64;
                                                                    break 'b6;
                                                                }
                                                            }
                                                            11 => {
                                                                'b14: {
                                                                    _74 = _4;
                                                                    _73 = f19_next(_74);
                                                                    _21 = f74_unwrap_or(_73, 1000u64);
                                                                    break 'b6;
                                                                }
                                                            }
                                                            12 => {
                                                                'b15: {
                                                                    _76 = _4;
                                                                    _77 = rt::Int::rem(_18, 4u64);
                                                                    _75 = f20_park(_76, _77);
                                                                    _21 = _75 as u64;
                                                                    break 'b6;
                                                                }
                                                            }
                                                            13 => {
                                                                'b16: {
                                                                    _78 = _4;
                                                                    _80 = rt::Int::rem(_18, 4u64);
                                                                    _82 = rt::Int::div(_18, 8u64);
                                                                    _81 = rt::Int::shl(_82, 32i32 as u64);
                                                                    _79 = rt::Int::add(_80, _81);
                                                                    _83 = f17_finish(_78, _79);
                                                                    _21 = 0u64;
                                                                    break 'b6;
                                                                }
                                                            }
                                                            _ => {
                                                            }
                                                        }
                                                        _30 = _28;
                                                        match _30 as u8 {
                                                            5 | 6 => {
                                                                'b17: {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T31_Option>::uninit();
                                                                        _84 = (&raw mut storage).cast::<u8>();
                                                                        _85 = _3;
                                                                        _88 = _20;
                                                                        _87 = _88;
                                                                        _89 = rt::table_for::<T57_closure_1, 0>();
                                                                        _86 = f73_from_sized(_87, _89);
                                                                        _90 = f13_poll_push(_85, _18, _86);
                                                                        _84.cast::<T31_Option>().write(_90);
                                                                        _131 = <T31_Option as rt::Enum>::variant(_84);
                                                                        match _131 as u32 {
                                                                            1 => {
                                                                                _131 = <T32_Result as rt::Enum>::variant(_84);
                                                                                match _131 as u32 {
                                                                                    0 => {
                                                                                        _21 = 0u64;
                                                                                    }
                                                                                    1 => {
                                                                                        _21 = 1u64;
                                                                                    }
                                                                                    _ => {
                                                                                        rt::unreachable();
                                                                                    }
                                                                                }
                                                                            }
                                                                            0 => {
                                                                                _21 = 2u64;
                                                                            }
                                                                            _ => {
                                                                                rt::unreachable();
                                                                            }
                                                                        }
                                                                    }
                                                                    break 'b6;
                                                                }
                                                            }
                                                            10 => {
                                                                'b18: {
                                                                    _92 = _18 > 15u64;
                                                                    if _92 {
                                                                    } else {
                                                                        break 'b18;
                                                                    }
                                                                    _93 = _3;
                                                                    _96 = _20;
                                                                    _95 = _96;
                                                                    _97 = rt::table_for::<T57_closure_1, 0>();
                                                                    _94 = f73_from_sized(_95, _97);
                                                                    _98 = f9_close(_93, _94);
                                                                    _21 = 0u64;
                                                                    break 'b6;
                                                                }
                                                                'b19: {
                                                                    _100 = _4;
                                                                    _99 = f22_spawn(_100);
                                                                    _21 = f74_unwrap_or(_99, 1000u64);
                                                                    break 'b6;
                                                                }
                                                            }
                                                            _ => {
                                                            }
                                                        }
                                                        'b20: {
                                                            _102 = _2;
                                                            _101 = f2_copy(_102);
                                                            _128 = _2;
                                                            _132 = f32_drop(_128);
                                                            _2.cast::<T1_Notifier>().write(_101);
                                                            _104 = _3;
                                                            _103 = f10_copy(_104);
                                                            _128 = _3;
                                                            _132 = f34_drop(_128);
                                                            _3.cast::<T22_Numbers>().write(_103);
                                                            _106 = _4;
                                                            _105 = f16_copy(_106);
                                                            _128 = _4;
                                                            _132 = f35_drop(_128);
                                                            _4.cast::<T33_Scheduler>().write(_105);
                                                            _21 = 0u64;
                                                            break 'b6;
                                                        }
                                                    }
                                                    _109 = _19.cast::<u64>().read();
                                                    _108 = f75_fold(_5, _109);
                                                    _107 = f75_fold(_108, _21);
                                                    _5 = _107;
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T19_Snapshot>::uninit();
                                                        _113 = (&raw mut storage).cast::<u8>();
                                                        _111 = _5;
                                                        _114 = _2;
                                                        _115 = f7_snapshot(_114);
                                                        _113.cast::<T19_Snapshot>().write(_115);
                                                        _112 = _113;
                                                        _110 = f76_fold_all(_111, _112);
                                                        _5 = _110;
                                                        _128 = _113;
                                                        _132 = f33_drop(_128);
                                                    }
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T19_Snapshot>::uninit();
                                                        _119 = (&raw mut storage).cast::<u8>();
                                                        _117 = _5;
                                                        _120 = _3;
                                                        _121 = f15_snapshot(_120);
                                                        _119.cast::<T19_Snapshot>().write(_121);
                                                        _118 = _119;
                                                        _116 = f76_fold_all(_117, _118);
                                                        _5 = _116;
                                                        _128 = _119;
                                                        _132 = f33_drop(_128);
                                                    }
                                                    {
                                                        let mut storage = core::mem::MaybeUninit::<T19_Snapshot>::uninit();
                                                        _125 = (&raw mut storage).cast::<u8>();
                                                        _123 = _5;
                                                        _126 = _4;
                                                        _127 = f21_snapshot(_126);
                                                        _125.cast::<T19_Snapshot>().write(_127);
                                                        _124 = _125;
                                                        _122 = f76_fold_all(_123, _124);
                                                        _5 = _122;
                                                        _128 = _125;
                                                        _132 = f33_drop(_128);
                                                    }
                                                }
                                            }
                                        }
                                        0 => {
                                            break 'b4;
                                        }
                                        _ => {
                                            rt::unreachable();
                                        }
                                    }
                                }
                            }
                            _128 = _14;
                            _132 = f77_drop(_128);
                        }
                        break 'b2;
                    }
                }
                _1 = _5;
                _128 = _4;
                _132 = f35_drop(_128);
                _128 = _3;
                _132 = f34_drop(_128);
                _128 = _2;
                _132 = f32_drop(_128);
            }
        }
    }
    return _1;
}

/// `wait::export::Notifier::impl-Drop::drop`
pub unsafe fn f32_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f78_drop(_1);
    return ();
}

/// `wait::export::Snapshot::impl-Drop::drop`
pub unsafe fn f33_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f79_drop(_1);
    return ();
}

/// `wait::export::Numbers::impl-Drop::drop`
pub unsafe fn f34_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f80_drop(_1);
    return ();
}

/// `wait::export::Scheduler::impl-Drop::drop`
pub unsafe fn f35_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f81_drop(_1);
    return ();
}

/// `wait::signal::impl-Source-for-Signal::cancel`
pub unsafe fn f36_cancel(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T59_MutexGuard = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T59_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f82_lock(_3);
        _2.cast::<T59_MutexGuard>().write(_4);
        _6 = _2;
        _5 = f83_deref_mut(_6);
        _7 = _5;
        _8 = f84_cancel(_7, _1);
        _10 = _2.cast::<T59_MutexGuard>().read();
        _9 = f85_unlock(_10);
    }
    return ();
}

/// `wait::signal::impl-Signal::close<wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f37_close(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T8_State = rt::zeroed();
    let mut _4: T60_Vec = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T59_MutexGuard = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T8_State = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
    let mut _17: u64 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    let mut _19: T59_MutexGuard = rt::zeroed();
    let mut _20: T60_Vec = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _6 = f82_lock(_5);
        _2.cast::<T59_MutexGuard>().write(_6);
        _9 = _2;
        _8 = f86_deref(_9);
        _7 = _8;
        _3 = f87_state(_7);
        _11 = _2;
        _10 = f83_deref_mut(_11);
        _15 = _3.f0;
        _16 = _3.f1;
        _17 = _3.f2;
        _14 = T8_State { f0: _15, f1: _16, f2: _17, f3: true };
        _13 = _10;
        _4 = f88_change(_13, _14);
        _19 = _2.cast::<T59_MutexGuard>().read();
        _18 = f85_unlock(_19);
        _20 = _4;
        _21 = _1;
        _22 = f89_deliver_all(_20, _21);
    }
    return ();
}

/// `wait::signal::impl-Signal::copy`
pub unsafe fn f38_copy(mut _0: *mut u8) -> T2_Signal {
    let mut _1: T2_Signal = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T7_WaitTable = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T59_MutexGuard = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T59_MutexGuard = rt::zeroed();
    let mut _11: T3_Mutex = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f82_lock(_4);
        _2.cast::<T59_MutexGuard>().write(_5);
        _8 = _2;
        _7 = f86_deref(_8);
        _6 = _7;
        _3 = f90_copy(_6);
        _10 = _2.cast::<T59_MutexGuard>().read();
        _9 = f85_unlock(_10);
        _11 = f91_with_level(_3);
        _1 = T2_Signal { f0: _11 };
    }
    return _1;
}

/// `wait::signal::impl-Signal::new`
pub unsafe fn f39_new() -> T2_Signal {
    let mut _0: T2_Signal = rt::zeroed();
    let mut _1: T3_Mutex = rt::zeroed();
    let mut _2: T7_WaitTable = rt::zeroed();
    let mut _3: T8_State = rt::zeroed();
    _3 = T8_State { f0: 0u64, f1: 0u64, f2: 0u64, f3: false };
    _2 = f92_new(_3);
    _1 = f91_with_level(_2);
    _0 = T2_Signal { f0: _1 };
    return _0;
}

/// `wait::signal::impl-Signal::poll`
pub unsafe fn f40_poll(mut _0: *mut u8, mut _1: T16_WaitKey) -> T43_Poll {
    let mut _2: T43_Poll = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T8_State = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T59_MutexGuard = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T62_Poll = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: T59_MutexGuard = rt::zeroed();
    let mut _17: T44_Wait = rt::zeroed();
    let mut _18: bool = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _22: u32 = rt::zeroed();
    let mut _23: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T62_Poll>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _18 = false;
            _6 = _0;
            _7 = f82_lock(_6);
            _3.cast::<T59_MutexGuard>().write(_7);
            _10 = _3;
            _9 = f86_deref(_10);
            _8 = _9;
            _4 = f87_state(_8);
            _12 = _3;
            _11 = f83_deref_mut(_12);
            _13 = _11;
            _14 = f93_poll(_13, _1);
            _5.cast::<T62_Poll>().write(_14);
            _18 = true;
            _16 = _3.cast::<T59_MutexGuard>().read();
            _15 = f85_unlock(_16);
            _22 = <T62_Poll as rt::Enum>::variant(_5);
            match _22 as u32 {
                0 => {
                    _2 = T43_Poll::v0(_4);
                }
                1 => {
                    _18 = false;
                    _17 = _5.cast::<T44_Wait>().read();
                    _2 = T43_Poll::v1(_17);
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _18 {
                _19 = _5;
                _23 = f94_drop(_19);
            }
            _18 = false;
        }
    }
    return _2;
}

/// `wait::table::Poll::impl-Drop::drop<wait::state::State, wait::table::Wait, impl core::ops::impl-Drop-for-T<wait::state::State>, impl wait::table::Wait::impl-Drop>`
pub unsafe fn f41_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T43_Poll as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0;
            _5 = f95_drop(_1);
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f96_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `wait::signal::impl-Signal::publish<wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f42_publish(mut _0: *mut u8, mut _1: *mut u8) -> T46_Result {
    let mut _2: T46_Result = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T8_State = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T60_Vec = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T59_MutexGuard = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T59_MutexGuard = rt::zeroed();
    let mut _15: T46_Result = rt::zeroed();
    let mut _16: T47_Refused = rt::zeroed();
    let mut _17: bool = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    let mut _20: T59_MutexGuard = rt::zeroed();
    let mut _21: T46_Result = rt::zeroed();
    let mut _22: T47_Refused = rt::zeroed();
    let mut _23: u64 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: T8_State = rt::zeroed();
    let mut _29: u64 = rt::zeroed();
    let mut _30: u64 = rt::zeroed();
    let mut _31: bool = rt::zeroed();
    let mut _32: () = rt::zeroed();
    let mut _33: T59_MutexGuard = rt::zeroed();
    let mut _34: T60_Vec = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _7 = _0;
        _8 = f82_lock(_7);
        _3.cast::<T59_MutexGuard>().write(_8);
        _11 = _3;
        _10 = f86_deref(_11);
        _9 = _10;
        _4 = f87_state(_9);
        _12 = _4.f3;
        if _12 {
            _14 = _3.cast::<T59_MutexGuard>().read();
            _13 = f85_unlock(_14);
            _16 = T47_Refused::v0();
            _15 = T46_Result::v1(_16);
            return _15;
        }
        _18 = _4.f0;
        _17 = _18 == 18446744073709551615u64;
        if _17 {
            _20 = _3.cast::<T59_MutexGuard>().read();
            _19 = f85_unlock(_20);
            _22 = T47_Refused::v1();
            _21 = T46_Result::v1(_22);
            return _21;
        }
        _23 = _4.f0;
        _5 = rt::Int::add(_23, 1u64);
        _25 = _3;
        _24 = f83_deref_mut(_25);
        _29 = _4.f1;
        _30 = _4.f2;
        _31 = _4.f3;
        _28 = T8_State { f0: _5, f1: _29, f2: _30, f3: _31 };
        _27 = _24;
        _6 = f88_change(_27, _28);
        _33 = _3.cast::<T59_MutexGuard>().read();
        _32 = f85_unlock(_33);
        _34 = _6;
        _35 = _1;
        _36 = f89_deliver_all(_34, _35);
        _2 = T46_Result::v0(_5);
    }
    return _2;
}

/// `core::result::impl-Result-T-E::ok<u64, wait::signal::Refused, impl core::ops::impl-Drop-for-T<wait::signal::Refused>>`
pub unsafe fn f43_ok(mut _0: T46_Result) -> T18_Option {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T18_Option = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T46_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T46_Result>().write(_0);
        _8 = <T46_Result as rt::Enum>::variant(_1);
        match _8 as u32 {
            0 => {
                _3 = _1.wrapping_add(8).cast::<u64>().read();
                _2 = T18_Option::v1(_3);
            }
            1 => {
                _4 = true;
                _2 = T18_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _4 {
            _5 = _1.wrapping_add(1);
            _9 = f97_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `wait::signal::impl-Signal::wait_for`
pub unsafe fn f44_wait_for(mut _0: *mut u8, mut _1: u64, mut _2: T16_WaitKey) -> T48_Registered {
    let mut _3: T48_Registered = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T48_Registered = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T59_MutexGuard = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: T59_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _7 = f82_lock(_6);
        _4.cast::<T59_MutexGuard>().write(_7);
        _9 = _4;
        _8 = f83_deref_mut(_9);
        _10 = _8;
        _5 = f98_wait_for(_10, _1, _2);
        _12 = _4.cast::<T59_MutexGuard>().read();
        _11 = f85_unlock(_12);
        _3 = _5;
    }
    return _3;
}

/// `wait::export::is_waiting`
pub unsafe fn f45_is_waiting(mut _0: T48_Registered) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        0 => {
            _1 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<u64>`
pub unsafe fn f46_new() -> T20_Vec {
    let mut _0: T20_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T21_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f99_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T21_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T20_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `wait::signal::impl-Signal::write`
pub unsafe fn f47_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T59_MutexGuard = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T59_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T59_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f82_lock(_3);
        _2.cast::<T59_MutexGuard>().write(_4);
        _7 = _2;
        _6 = f86_deref(_7);
        _5 = _6;
        _8 = _1;
        _9 = f100_write(_5, _8);
        _11 = _2.cast::<T59_MutexGuard>().read();
        _10 = f85_unlock(_11);
    }
    return ();
}

/// `wait::queue::impl-Source-for-Queue-T::cancel<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f48_cancel(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T63_MutexGuard = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T63_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f101_lock(_3);
        _2.cast::<T63_MutexGuard>().write(_4);
        _6 = _2;
        _5 = f102_deref_mut(_6);
        _7 = _5;
        _8 = f84_cancel(_7, _1);
        _10 = _2.cast::<T63_MutexGuard>().read();
        _9 = f103_unlock(_10);
    }
    return ();
}

/// `wait::queue::impl-Queue-T::close<u64, impl core::ops::impl-Drop-for-T<u64>, wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f49_close(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T8_State = rt::zeroed();
    let mut _5: T60_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T63_MutexGuard = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T8_State = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: u64 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    let mut _18: T63_MutexGuard = rt::zeroed();
    let mut _19: T60_Vec = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _7 = f101_lock(_6);
        _2.cast::<T63_MutexGuard>().write(_7);
        _9 = _2;
        _8 = f102_deref_mut(_9);
        _3 = _8;
        _10 = _3;
        _4 = f87_state(_10);
        _14 = _4.f0;
        _15 = _4.f1;
        _16 = _4.f2;
        _13 = T8_State { f0: _14, f1: _15, f2: _16, f3: true };
        _12 = _3;
        _5 = f88_change(_12, _13);
        _18 = _2.cast::<T63_MutexGuard>().read();
        _17 = f103_unlock(_18);
        _19 = _5;
        _20 = _1;
        _21 = f89_deliver_all(_19, _20);
    }
    return ();
}

/// `wait::queue::impl-Queue-u64::copy`
pub unsafe fn f50_copy(mut _0: *mut u8) -> T23_Queue {
    let mut _1: T23_Queue = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T26_Queued = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T63_MutexGuard = rt::zeroed();
    let mut _6: T7_WaitTable = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T27_VecDeque = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: () = rt::zeroed();
    let mut _18: T63_MutexGuard = rt::zeroed();
    let mut _19: T24_Mutex = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f101_lock(_4);
        _2.cast::<T63_MutexGuard>().write(_5);
        _9 = _2;
        _8 = f104_deref(_9);
        _7 = _8;
        _6 = f90_copy(_7);
        _13 = _2;
        _12 = f104_deref(_13);
        _11 = _12.wrapping_add(rt::pick(56, 64));
        _10 = f105_clone(_11);
        _15 = _2;
        _14 = f104_deref(_15);
        _16 = _14.wrapping_add(rt::pick(72, 96)).cast::<usize>().read();
        _3 = T26_Queued { f0: _6, f1: _10, f2: _16 };
        _18 = _2.cast::<T63_MutexGuard>().read();
        _17 = f103_unlock(_18);
        _19 = f106_with_level(_3);
        _1 = T23_Queue { f0: _19 };
    }
    return _1;
}

/// `core::num::nonzero::impl-NonZero-T::new<usize, impl core::num::nonzero::impl-Integer-for-usize>`
pub unsafe fn f51_new(mut _0: usize) -> T51_Option {
    let mut _1: T51_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T49_NonZero = rt::zeroed();
    let mut _5: T50_InnerUsize = rt::zeroed();
    _3 = f107_is_zero(_0);
    if _3 {
        _1 = T51_Option::v0();
    } else {
        _5 = f108_wrap(_0);
        _4 = T49_NonZero { f0: _5 };
        _1 = T51_Option::v1(_4);
    }
    return _1;
}

/// `wait::queue::impl-Queue-T::new<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f52_new(mut _0: T49_NonZero) -> T23_Queue {
    let mut _1: T23_Queue = rt::zeroed();
    let mut _2: T24_Mutex = rt::zeroed();
    let mut _3: T26_Queued = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _4 = f109_get(_0);
    _3 = f110_new(_4);
    _2 = f106_with_level(_3);
    _1 = T23_Queue { f0: _2 };
    return _1;
}

/// `wait::queue::impl-Queue-T::poll_pop<u64, impl core::ops::impl-Drop-for-T<u64>, wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f53_poll_pop(mut _0: *mut u8, mut _1: *mut u8) -> T52_Poll {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T63_MutexGuard = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T62_Poll = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T16_WaitKey = rt::zeroed();
    let mut _13: T44_Wait = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: T63_MutexGuard = rt::zeroed();
    let mut _16: T52_Poll = rt::zeroed();
    let mut _17: T18_Option = rt::zeroed();
    let mut _18: T60_Vec = rt::zeroed();
    let mut _19: bool = rt::zeroed();
    let mut _20: T8_State = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: u64 = rt::zeroed();
    let mut _23: () = rt::zeroed();
    let mut _24: T63_MutexGuard = rt::zeroed();
    let mut _25: T52_Poll = rt::zeroed();
    let mut _26: T18_Option = rt::zeroed();
    let mut _27: T64_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: () = rt::zeroed();
    let mut _30: T63_MutexGuard = rt::zeroed();
    let mut _31: T60_Vec = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: () = rt::zeroed();
    let mut _34: T52_Poll = rt::zeroed();
    let mut _38: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _6 = f101_lock(_5);
        _3.cast::<T63_MutexGuard>().write(_6);
        _8 = _3;
        _7 = f102_deref_mut(_8);
        _4 = _7;
        _12 = T16_WaitKey::v2(1u64);
        _11 = _4;
        _9 = f93_poll(_11, _12);
        _38 = rt::Enum::variant_of(&_9);
        match _38 as u32 {
            1 => {
                _13 = rt::field::<_, T44_Wait>(&_9, 1, 0);
                _15 = _3.cast::<T63_MutexGuard>().read();
                _14 = f103_unlock(_15);
                _16 = T52_Poll::v1(_13);
                return _16;
            }
            0 => {
                _21 = _4;
                _20 = f87_state(_21);
                _22 = _20.f1;
                _19 = _22 == 0u64;
                if _19 {
                    _24 = _3.cast::<T63_MutexGuard>().read();
                    _23 = f103_unlock(_24);
                    _26 = T18_Option::v0();
                    _25 = T52_Poll::v0(_26);
                    return _25;
                }
                _28 = _4;
                _27 = f111_pop(_28);
                _17 = _27.f0;
                _18 = _27.f1;
                _30 = _3.cast::<T63_MutexGuard>().read();
                _29 = f103_unlock(_30);
                _31 = _18;
                _32 = _1;
                _33 = f89_deliver_all(_31, _32);
                _34 = T52_Poll::v0(_17);
                return _34;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `wait::table::Poll::impl-Drop::drop<core::option::Option<u64>, wait::table::Wait, impl core::option::Option::impl-Drop<u64, impl core::ops::impl-Drop-for-T<u64>>, impl wait::table::Wait::impl-Drop>`
pub unsafe fn f54_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T52_Poll as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(8);
            _5 = f112_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f96_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `wait::queue::impl-Queue-T::poll_push<u64, impl core::ops::impl-Drop-for-T<u64>, wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f55_poll_push(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8) -> T53_Poll {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T63_MutexGuard = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T62_Poll = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T16_WaitKey = rt::zeroed();
    let mut _14: T44_Wait = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: T63_MutexGuard = rt::zeroed();
    let mut _17: T53_Poll = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: T60_Vec = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: T8_State = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: () = rt::zeroed();
    let mut _24: T63_MutexGuard = rt::zeroed();
    let mut _25: T53_Poll = rt::zeroed();
    let mut _26: T54_Result = rt::zeroed();
    let mut _27: T55_Closed = rt::zeroed();
    let mut _28: T18_Option = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: T63_MutexGuard = rt::zeroed();
    let mut _32: T53_Poll = rt::zeroed();
    let mut _33: T54_Result = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: () = rt::zeroed();
    let mut _36: T63_MutexGuard = rt::zeroed();
    let mut _37: T60_Vec = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: () = rt::zeroed();
    let mut _40: T53_Poll = rt::zeroed();
    let mut _41: T54_Result = rt::zeroed();
    let mut _45: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _7 = f101_lock(_6);
        _4.cast::<T63_MutexGuard>().write(_7);
        _9 = _4;
        _8 = f102_deref_mut(_9);
        _5 = _8;
        _13 = T16_WaitKey::v3(1u64);
        _12 = _5;
        _10 = f93_poll(_12, _13);
        _45 = rt::Enum::variant_of(&_10);
        match _45 as u32 {
            1 => {
                _14 = rt::field::<_, T44_Wait>(&_10, 1, 0);
                _16 = _4.cast::<T63_MutexGuard>().read();
                _15 = f103_unlock(_16);
                _17 = T53_Poll::v1(_14);
                return _17;
            }
            0 => {
                _22 = _5;
                _21 = f87_state(_22);
                _20 = _21.f3;
                if _20 {
                    _24 = _4.cast::<T63_MutexGuard>().read();
                    _23 = f103_unlock(_24);
                    _27 = T55_Closed {  };
                    _26 = T54_Result::v1(_27);
                    _25 = T53_Poll::v0(_26);
                    return _25;
                }
                'b0: {
                    'b1: {
                        _29 = _1;
                        _28 = f113_take(_29);
                        _45 = rt::Enum::variant_of(&_28);
                        match _45 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _18 = rt::field::<_, u64>(&_28, 1, 8);
                        break 'b0;
                    }
                    _31 = _4.cast::<T63_MutexGuard>().read();
                    _30 = f103_unlock(_31);
                    _33 = T54_Result::v0(());
                    _32 = T53_Poll::v0(_33);
                    return _32;
                }
                _34 = _5;
                _19 = f114_push(_34, _18);
                _36 = _4.cast::<T63_MutexGuard>().read();
                _35 = f103_unlock(_36);
                _37 = _19;
                _38 = _2;
                _39 = f89_deliver_all(_37, _38);
                _41 = T54_Result::v0(());
                _40 = T53_Poll::v0(_41);
                return _40;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `wait::table::Poll::impl-Drop::drop<core::result::Result<(), wait::queue::Closed>, wait::table::Wait, impl core::result::Result::impl-Drop<(), wait::queue::Closed, impl core::ops::impl-Drop-for-T<()>, impl core::ops::impl-Drop-for-T<wait::queue::Closed>>, impl wait::table::Wait::impl-Drop>`
pub unsafe fn f56_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T53_Poll as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0;
            _5 = f115_drop(_1);
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f96_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `wait::queue::impl-Queue-T-2::wait_for<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f57_wait_for(mut _0: *mut u8, mut _1: u64, mut _2: T16_WaitKey) -> T48_Registered {
    let mut _3: T48_Registered = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T48_Registered = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T63_MutexGuard = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: T63_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _7 = f101_lock(_6);
        _4.cast::<T63_MutexGuard>().write(_7);
        _9 = _4;
        _8 = f102_deref_mut(_9);
        _10 = _8;
        _5 = f98_wait_for(_10, _1, _2);
        _12 = _4.cast::<T63_MutexGuard>().read();
        _11 = f103_unlock(_12);
        _3 = _5;
    }
    return _3;
}

/// `wait::queue::impl-Queue-u64::write`
pub unsafe fn f58_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T63_MutexGuard = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T65_Iter = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: T58_Option = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: u64 = rt::zeroed();
    let mut _21: () = rt::zeroed();
    let mut _22: () = rt::zeroed();
    let mut _23: T63_MutexGuard = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _27: u32 = rt::zeroed();
    let mut _28: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T63_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f101_lock(_3);
        _2.cast::<T63_MutexGuard>().write(_4);
        _7 = _2;
        _6 = f104_deref(_7);
        _5 = _6;
        _8 = _1;
        _9 = f100_write(_5, _8);
        _13 = _2;
        _12 = f104_deref(_13);
        _11 = _12.wrapping_add(rt::pick(56, 64));
        _10 = f116_iter(_11);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T65_Iter>::uninit();
                    _14 = (&raw mut storage).cast::<u8>();
                    _14.cast::<T65_Iter>().write(_10);
                    'b2: {
                        'l3: loop {
                            _16 = _14;
                            _15 = f117_next(_16);
                            _27 = rt::Enum::variant_of(&_15);
                            match _27 as u32 {
                                1 => {
                                    _17 = rt::field::<_, *mut u8>(&_15, 1, 0);
                                    _20 = _17.cast::<u64>().read();
                                    _19 = _1;
                                    _21 = f118_push(_19, _20);
                                }
                                0 => {
                                    break 'b2;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _24 = _14;
                    _28 = f119_drop(_24);
                }
                break 'b0;
            }
        }
        _23 = _2.cast::<T63_MutexGuard>().read();
        _22 = f103_unlock(_23);
    }
    return ();
}

/// `wait::tasks::impl-Tasks::copy`
pub unsafe fn f59_copy(mut _0: *mut u8) -> T34_Tasks {
    let mut _1: T34_Tasks = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T37_Board = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T67_MutexGuard = rt::zeroed();
    let mut _6: T38_Vec = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T27_VecDeque = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T20_Vec = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    let mut _19: T67_MutexGuard = rt::zeroed();
    let mut _20: T35_Mutex = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f120_lock(_4);
        _2.cast::<T67_MutexGuard>().write(_5);
        _9 = _2;
        _8 = f121_deref(_9);
        _7 = _8;
        _6 = f122_clone(_7);
        _13 = _2;
        _12 = f121_deref(_13);
        _11 = _12.wrapping_add(rt::pick(12, 24));
        _10 = f105_clone(_11);
        _17 = _2;
        _16 = f121_deref(_17);
        _15 = _16.wrapping_add(rt::pick(28, 56));
        _14 = f123_clone(_15);
        _3 = T37_Board { f0: _6, f1: _10, f2: _14 };
        _19 = _2.cast::<T67_MutexGuard>().read();
        _18 = f124_unlock(_19);
        _20 = f125_with_level(_3);
        _1 = T34_Tasks { f0: _20 };
    }
    return _1;
}

/// `wait::tasks::impl-Tasks::finish`
pub unsafe fn f60_finish(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T67_MutexGuard = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T67_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f120_lock(_3);
        _2.cast::<T67_MutexGuard>().write(_4);
        _6 = _2;
        _5 = f126_deref_mut(_6);
        _7 = _5;
        _8 = f127_finish(_7, _1);
        _10 = _2.cast::<T67_MutexGuard>().read();
        _9 = f124_unlock(_10);
    }
    return ();
}

/// `wait::tasks::impl-Tasks::new`
pub unsafe fn f61_new() -> T34_Tasks {
    let mut _0: T34_Tasks = rt::zeroed();
    let mut _1: T35_Mutex = rt::zeroed();
    let mut _2: T37_Board = rt::zeroed();
    _2 = f128_new();
    _1 = f125_with_level(_2);
    _0 = T34_Tasks { f0: _1 };
    return _0;
}

/// `wait::tasks::impl-Tasks::next`
pub unsafe fn f62_next(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T18_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T67_MutexGuard = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T67_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f120_lock(_4);
        _2.cast::<T67_MutexGuard>().write(_5);
        _7 = _2;
        _6 = f126_deref_mut(_7);
        _8 = _6;
        _3 = f129_next(_8);
        _10 = _2.cast::<T67_MutexGuard>().read();
        _9 = f124_unlock(_10);
        _1 = _3;
    }
    return _1;
}

/// `wait::tasks::impl-Tasks::park`
pub unsafe fn f63_park(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T67_MutexGuard = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T67_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _6 = f120_lock(_5);
        _3.cast::<T67_MutexGuard>().write(_6);
        _8 = _3;
        _7 = f126_deref_mut(_8);
        _9 = _7;
        _4 = f130_park(_9, _1);
        _11 = _3.cast::<T67_MutexGuard>().read();
        _10 = f124_unlock(_11);
        _2 = _4;
    }
    return _2;
}

/// `wait::tasks::impl-Tasks::write`
pub unsafe fn f64_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T67_MutexGuard = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: T68_Iter = rt::zeroed();
    let mut _14: T69_RefSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T58_Option = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: u64 = rt::zeroed();
    let mut _25: () = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: u64 = rt::zeroed();
    let mut _29: () = rt::zeroed();
    let mut _30: T70_Stage = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: u64 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: () = rt::zeroed();
    let mut _39: T65_Iter = rt::zeroed();
    let mut _40: *mut u8 = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: *mut u8 = rt::zeroed();
    let mut _44: T58_Option = rt::zeroed();
    let mut _45: *mut u8 = rt::zeroed();
    let mut _46: *mut u8 = rt::zeroed();
    let mut _48: *mut u8 = rt::zeroed();
    let mut _49: u64 = rt::zeroed();
    let mut _50: () = rt::zeroed();
    let mut _51: T66_Iter = rt::zeroed();
    let mut _52: T40_RefSlice = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: *mut u8 = rt::zeroed();
    let mut _55: *mut u8 = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: T58_Option = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: *mut u8 = rt::zeroed();
    let mut _61: *mut u8 = rt::zeroed();
    let mut _62: u64 = rt::zeroed();
    let mut _63: () = rt::zeroed();
    let mut _64: () = rt::zeroed();
    let mut _65: T67_MutexGuard = rt::zeroed();
    let mut _66: *mut u8 = rt::zeroed();
    let mut _69: u32 = rt::zeroed();
    let mut _70: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f120_lock(_3);
        _2.cast::<T67_MutexGuard>().write(_4);
        _11 = _2;
        _10 = f121_deref(_11);
        _9 = _10;
        _8 = f131_len(_9);
        _7 = _8 as u64;
        _6 = _1;
        _12 = f118_push(_6, _7);
        _16 = _2;
        _15 = f121_deref(_16);
        _17 = _15;
        _14 = f132_deref(_17);
        _13 = f133_iter(_14);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T68_Iter>::uninit();
                    _18 = (&raw mut storage).cast::<u8>();
                    _18.cast::<T68_Iter>().write(_13);
                    'b2: {
                        'l3: loop {
                            _20 = _18;
                            _19 = f134_next(_20);
                            _69 = rt::Enum::variant_of(&_19);
                            match _69 as u32 {
                                1 => {
                                    _21 = rt::field::<_, *mut u8>(&_19, 1, 0);
                                    _24 = _21.cast::<u64>().read();
                                    _23 = _1;
                                    _25 = f118_push(_23, _24);
                                    _30 = _21.wrapping_add(8).cast::<T70_Stage>().read();
                                    _28 = f135_word(_30);
                                    _27 = _1;
                                    _29 = f118_push(_27, _28);
                                }
                                0 => {
                                    break 'b2;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _66 = _18;
                    _70 = f136_drop(_66);
                }
                break 'b0;
            }
        }
        _37 = _2;
        _36 = f121_deref(_37);
        _35 = _36.wrapping_add(rt::pick(12, 24));
        _34 = f137_len(_35);
        _33 = _34 as u64;
        _32 = _1;
        _38 = f118_push(_32, _33);
        _42 = _2;
        _41 = f121_deref(_42);
        _40 = _41.wrapping_add(rt::pick(12, 24));
        _39 = f116_iter(_40);
        'b4: {
            'b5: {
                {
                    let mut storage = core::mem::MaybeUninit::<T65_Iter>::uninit();
                    _43 = (&raw mut storage).cast::<u8>();
                    _43.cast::<T65_Iter>().write(_39);
                    'b6: {
                        'l7: loop {
                            _45 = _43;
                            _44 = f117_next(_45);
                            _69 = rt::Enum::variant_of(&_44);
                            match _69 as u32 {
                                1 => {
                                    _46 = rt::field::<_, *mut u8>(&_44, 1, 0);
                                    _49 = _46.cast::<u64>().read();
                                    _48 = _1;
                                    _50 = f118_push(_48, _49);
                                }
                                0 => {
                                    break 'b6;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _66 = _43;
                    _70 = f119_drop(_66);
                }
                break 'b4;
            }
        }
        _54 = _2;
        _53 = f121_deref(_54);
        _55 = _53.wrapping_add(rt::pick(28, 56));
        _52 = f138_deref(_55);
        _51 = f139_iter(_52);
        'b8: {
            'b9: {
                {
                    let mut storage = core::mem::MaybeUninit::<T66_Iter>::uninit();
                    _56 = (&raw mut storage).cast::<u8>();
                    _56.cast::<T66_Iter>().write(_51);
                    'b10: {
                        'l11: loop {
                            _58 = _56;
                            _57 = f140_next(_58);
                            _69 = rt::Enum::variant_of(&_57);
                            match _69 as u32 {
                                1 => {
                                    _59 = rt::field::<_, *mut u8>(&_57, 1, 0);
                                    _62 = _59.cast::<u64>().read();
                                    _61 = _1;
                                    _63 = f118_push(_61, _62);
                                }
                                0 => {
                                    break 'b10;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _66 = _56;
                    _70 = f141_drop(_66);
                }
                break 'b8;
            }
        }
        _65 = _2.cast::<T67_MutexGuard>().read();
        _64 = f124_unlock(_65);
    }
    return ();
}

/// `wait::tasks::impl-Tasks::spawn`
pub unsafe fn f65_spawn(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T18_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T67_MutexGuard = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: T67_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f120_lock(_4);
        _2.cast::<T67_MutexGuard>().write(_5);
        _7 = _2;
        _6 = f126_deref_mut(_7);
        _8 = _6;
        _3 = f142_spawn(_8);
        _10 = _2.cast::<T67_MutexGuard>().read();
        _9 = f124_unlock(_10);
        _1 = _3;
    }
    return _1;
}

/// `wait::tasks::impl-Tasks::wake`
pub unsafe fn f66_wake(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T67_MutexGuard = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T67_MutexGuard = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T67_MutexGuard>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _5 = _0;
        _6 = f120_lock(_5);
        _3.cast::<T67_MutexGuard>().write(_6);
        _8 = _3;
        _7 = f126_deref_mut(_8);
        _9 = _7;
        _4 = f143_wake(_9, _1);
        _11 = _3.cast::<T67_MutexGuard>().read();
        _10 = f124_unlock(_11);
        _2 = _4;
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f67_as_slice(mut _0: *mut u8) -> T40_RefSlice {
    let mut _1: T40_RefSlice = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: T40_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    _3 = f138_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T40_RefSlice { f0: _4, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T40_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
pub unsafe fn f68_len(mut _0: T41_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f69_iter(mut _0: T41_RefSlice) -> T56_Iter {
    let mut _1: T56_Iter = rt::zeroed();
    let mut _2: T41_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T41_RefSlice { f0: _3, f1: _5 };
    _1 = T56_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f70_next(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option = rt::zeroed();
    let mut _2: T41_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T58_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T41_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T58_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.wrapping_add(_9);
    _8 = _16;
    _1 = T58_Option::v1(_8);
    return _1;
}

/// `wait::cases::key`
pub unsafe fn f71_key(mut _0: u64) -> T16_WaitKey {
    let mut _1: T16_WaitKey = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    _2 = rt::Int::rem(_0, 4u64);
    _3 = _2;
    match _3 as u64 {
        0 => {
            _1 = f28_closed();
        }
        1 => {
            _4 = rt::Int::div(_0, 4u64);
            _1 = f30_version_gt(_4);
        }
        2 => {
            _5 = rt::Int::div(_0, 4u64);
            _1 = f27_at_least(_5);
        }
        _ => {
            _6 = rt::Int::div(_0, 4u64);
            _1 = f29_room_for(_6);
        }
    }
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
pub unsafe fn f72_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::object::impl-FromSized-a-mut-T-for-MutDyn-a-D::from_sized<wait::cases::wait_cases::closure-1<non_null, non_null, non_null>, ()>`
pub unsafe fn f73_from_sized(mut _0: *mut u8, mut _1: *mut u8) -> T0_MutDyn {
    let mut _2: T0_MutDyn = rt::zeroed();
    let mut _3: T0_MutDyn = rt::zeroed();
    let mut _4: T0_MutDyn = rt::zeroed();
    let mut _5: T0_MutDyn = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    _6 = _0;
    _7 = _1;
    _5 = T0_MutDyn { f0: _6, f1: _7 };
    _9 = _5.f1;
    _8 = _5.f0;
    _4 = T0_MutDyn { f0: _8, f1: _9 };
    _9 = _4.f1;
    _8 = _4.f0;
    _3 = T0_MutDyn { f0: _8, f1: _9 };
    _9 = _3.f1;
    _8 = _3.f0;
    _2 = T0_MutDyn { f0: _8, f1: _9 };
    return _2;
}

/// `core::option::impl-Option-T-2::unwrap_or<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f74_unwrap_or(mut _0: T18_Option, mut _1: u64) -> u64 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T18_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T18_Option>().write(_0);
        _6 = true;
        _10 = <T18_Option as rt::Enum>::variant(_2);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(8).cast::<u64>().read();
                _5 = f144_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f112_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `wait::cases::fold`
pub unsafe fn f75_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    _3 = _0 ^ _1;
    _2 = f72_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `wait::cases::fold_all`
pub unsafe fn f76_fold_all(mut _0: u64, mut _1: *mut u8) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: T66_Iter = rt::zeroed();
    let mut _4: T40_RefSlice = rt::zeroed();
    let mut _5: T71_closure_1 = rt::zeroed();
    _4 = f24_words(_1);
    _3 = f139_iter(_4);
    _5 = T71_closure_1 {  };
    _2 = f145_fold(_3, _0, _5);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
pub unsafe fn f77_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `wait::signal::Signal::impl-Drop::drop`
pub unsafe fn f78_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f146_drop(_1);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u64, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u64>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f79_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T21_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f147_truncate(_3, 0usize);
    _2 = _1.cast::<T21_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f148_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f149_drop(_15);
    return ();
}

/// `wait::queue::Queue::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f80_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f150_drop(_1);
    return ();
}

/// `wait::tasks::Tasks::impl-Drop::drop`
pub unsafe fn f81_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f151_drop(_1);
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<wait::table::WaitTable>`
pub unsafe fn f82_lock(mut _0: *mut u8) -> T59_MutexGuard {
    let mut _1: T59_MutexGuard = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = f152_acquire(_2);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T59_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<wait::table::WaitTable>`
pub unsafe fn f83_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `wait::table::impl-WaitTable::cancel`
pub unsafe fn f84_cancel(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0.wrapping_add(40);
    _3 = f153_remove(_2, _1);
    return ();
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<wait::table::WaitTable>`
pub unsafe fn f85_unlock(mut _0: T59_MutexGuard) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _1 = _0.f0;
    _2 = ();
    _3 = f154_release(_1);
    return ();
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<wait::table::WaitTable>`
pub unsafe fn f86_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `wait::table::impl-WaitTable::state`
pub unsafe fn f87_state(mut _0: *mut u8) -> T8_State {
    let mut _1: T8_State = rt::zeroed();
    _1 = _0.wrapping_add(8).cast::<T8_State>().read();
    return _1;
}

/// `wait::table::impl-WaitTable::change`
pub unsafe fn f88_change(mut _0: *mut u8, mut _1: T8_State) -> T60_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T60_Vec = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T8_State = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T8_State>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T8_State>().write(_1);
        _5 = _0.cast::<u64>().read();
        _4 = f155_saturating_add(_5, 1u64);
        _0.cast::<u64>().write(_4);
        _6 = _2.cast::<T8_State>().read();
        _0.wrapping_add(8).cast::<T8_State>().write(_6);
        _7 = _0.wrapping_add(rt::pick(52, 64));
        _8 = f156_append(_7);
        _9 = _0.wrapping_add(40);
        _10 = _2;
        _3 = f157_take_woken(_9, _10);
        return _3;
    }
    rt::unreachable()
}

/// `wait::ticket::deliver_all<wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f89_deliver_all(mut _0: T60_Vec, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T73_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T74_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T72_WokenTicket = rt::zeroed();
    let mut _9: T72_WokenTicket = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: T60_Vec = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T60_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T60_Vec>().write(_0);
        _4 = _2;
        _3 = f158_deref_mut(_4);
        _5 = f159_reverse(_3);
        'b0: {
            'l1: loop {
                'b2: {
                    'b3: {
                        _7 = _2;
                        _6 = f160_pop(_7);
                        _17 = rt::Enum::variant_of(&_6);
                        match _17 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _8 = rt::field::<_, T72_WokenTicket>(&_6, 1, 8);
                        _9 = _8;
                        _10 = _1;
                        _11 = f161_deliver(_9, _10);
                        break 'b2;
                    }
                    break 'b0;
                }
            }
        }
        _13 = _2.cast::<T60_Vec>().read();
        _12 = f162_destroy_empty(_13);
    }
    return ();
}

/// `wait::table::impl-WaitTable::copy`
pub unsafe fn f90_copy(mut _0: *mut u8) -> T7_WaitTable {
    let mut _1: T7_WaitTable = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T8_State = rt::zeroed();
    let mut _4: T7_WaitTable = rt::zeroed();
    let mut _5: T9_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T7_WaitTable>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0.wrapping_add(8).cast::<T8_State>().read();
        _4 = f92_new(_3);
        _2.cast::<T7_WaitTable>().write(_4);
        _6 = _0.wrapping_add(40);
        _5 = f163_clone(_6);
        _7 = _2.wrapping_add(40);
        _11 = f164_drop(_7);
        _2.wrapping_add(40).cast::<T9_Vec>().write(_5);
        _1 = _2.cast::<T7_WaitTable>().read();
    }
    return _1;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<wait::table::WaitTable>`
pub unsafe fn f91_with_level(mut _0: T7_WaitTable) -> T3_Mutex {
    let mut _1: T3_Mutex = rt::zeroed();
    let mut _2: T4_UnsafeCell = rt::zeroed();
    let mut _3: T5_RawLock = rt::zeroed();
    let mut _4: T6_UnsafeCell = rt::zeroed();
    let mut _5: T15_PhantomData = rt::zeroed();
    _3 = f165_unlocked();
    _2 = f166_new(_3);
    _4 = f167_new(_0);
    _5 = T15_PhantomData {  };
    _1 = T3_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `wait::table::impl-WaitTable::new`
pub unsafe fn f92_new(mut _0: T8_State) -> T7_WaitTable {
    let mut _1: T7_WaitTable = rt::zeroed();
    let mut _2: T8_State = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: T12_Ledger = rt::zeroed();
    _2 = _0;
    _3 = f168_new();
    _4 = f169_new();
    _1 = T7_WaitTable { f0: 0u64, f1: _2, f2: _3, f3: _4 };
    return _1;
}

/// `wait::table::impl-WaitTable::poll`
pub unsafe fn f93_poll(mut _0: *mut u8, mut _1: T16_WaitKey) -> T62_Poll {
    let mut _2: T62_Poll = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T16_WaitKey = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T62_Poll = rt::zeroed();
    let mut _7: T44_Wait = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: T16_WaitKey = rt::zeroed();
    let mut _10: T45_Seen = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _4 = _1;
    _5 = _0.wrapping_add(8);
    _3 = f170_eval(_4, _5);
    if _3 {
        _6 = T62_Poll::v0(());
        return _6;
    }
    _8 = _0.cast::<u64>().read();
    _9 = _1;
    _11 = _0.wrapping_add(rt::pick(52, 64));
    _10 = f171_witness(_11);
    _7 = T44_Wait { f0: _8, f1: _9, f2: _10 };
    _2 = T62_Poll::v1(_7);
    return _2;
}

/// `wait::table::Poll::impl-Drop::drop<(), wait::table::Wait, impl core::ops::impl-Drop-for-T<()>, impl wait::table::Wait::impl-Drop>`
pub unsafe fn f94_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T62_Poll as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0;
            _5 = f172_drop(_1);
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f96_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-T::drop<wait::state::State>`
pub unsafe fn f95_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `wait::table::Wait::impl-Drop::drop`
pub unsafe fn f96_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(24);
    _5 = f173_drop(_1);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<wait::signal::Refused>`
pub unsafe fn f97_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `wait::table::impl-WaitTable::wait_for`
pub unsafe fn f98_wait_for(mut _0: *mut u8, mut _1: u64, mut _2: T16_WaitKey) -> T48_Registered {
    let mut _3: T48_Registered = rt::zeroed();
    let mut _4: T62_Poll = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T44_Wait = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _5 = _0;
    _4 = f93_poll(_5, _2);
    _11 = rt::Enum::variant_of(&_4);
    match _11 as u32 {
        0 => {
            _3 = T48_Registered::v0();
        }
        1 => {
            _6 = rt::field::<_, T44_Wait>(&_4, 1, 0);
            _7 = _0;
            _3 = f174_register(_7, _1, _6);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _3;
}

/// `alloc::vec::buffer::dangling_address<u64>`
pub unsafe fn f99_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<u64>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `wait::table::impl-WaitTable::write`
pub unsafe fn f100_write(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: u64 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _21: () = rt::zeroed();
    let mut _22: T75_Iter = rt::zeroed();
    let mut _23: T76_RefSlice = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: *mut u8 = rt::zeroed();
    let mut _26: T58_Option = rt::zeroed();
    let mut _27: *mut u8 = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: u64 = rt::zeroed();
    let mut _30: u64 = rt::zeroed();
    let mut _31: T77_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _32: T16_WaitKey = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    let mut _35: u64 = rt::zeroed();
    let mut _36: () = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: () = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _40: () = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _44: u32 = rt::zeroed();
    let mut _45: () = rt::zeroed();
    _2 = _0.wrapping_add(8).cast::<u64>().read();
    _3 = _0.wrapping_add(16).cast::<u64>().read();
    _4 = _0.wrapping_add(24).cast::<u64>().read();
    _5 = _0.wrapping_add(32).cast::<bool>().read();
    _6 = _1;
    _7 = f118_push(_6, _2);
    _8 = _1;
    _9 = f118_push(_8, _3);
    _10 = _1;
    _11 = f118_push(_10, _4);
    _14 = _5 as u64;
    _13 = _1;
    _15 = f118_push(_13, _14);
    _20 = _0.wrapping_add(40);
    _19 = f175_len(_20);
    _18 = _19 as u64;
    _17 = _1;
    _21 = f118_push(_17, _18);
    _24 = _0.wrapping_add(40);
    _23 = f176_deref(_24);
    _22 = f177_iter(_23);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T75_Iter>::uninit();
                _25 = (&raw mut storage).cast::<u8>();
                _25.cast::<T75_Iter>().write(_22);
                'b2: {
                    'l3: loop {
                        _27 = _25;
                        _26 = f178_next(_27);
                        _44 = rt::Enum::variant_of(&_26);
                        match _44 as u32 {
                            1 => {
                                _28 = rt::field::<_, *mut u8>(&_26, 1, 0);
                                _32 = _28.cast::<T16_WaitKey>().read();
                                _31 = f179_words(_32);
                                _29 = _31.f0;
                                _30 = _31.f1;
                                _35 = _28.wrapping_add(16).cast::<u64>().read();
                                _34 = _1;
                                _36 = f118_push(_34, _35);
                                _37 = _1;
                                _38 = f118_push(_37, _29);
                                _39 = _1;
                                _40 = f118_push(_39, _30);
                            }
                            0 => {
                                break 'b2;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
                _41 = _25;
                _45 = f180_drop(_41);
            }
            break 'b0;
        }
    }
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<wait::queue::Queued<u64>>`
pub unsafe fn f101_lock(mut _0: *mut u8) -> T63_MutexGuard {
    let mut _1: T63_MutexGuard = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = f152_acquire(_2);
    _7 = _0.wrapping_add(16);
    _6 = _7;
    _5 = _6;
    _1 = T63_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<wait::queue::Queued<u64>>`
pub unsafe fn f102_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<wait::queue::Queued<u64>>`
pub unsafe fn f103_unlock(mut _0: T63_MutexGuard) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _1 = _0.f0;
    _2 = ();
    _3 = f154_release(_1);
    return ();
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<wait::queue::Queued<u64>>`
pub unsafe fn f104_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `std::collections::vec_deque::impl-Clone-for-VecDeque-T::clone<u64, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f105_clone(mut _0: *mut u8) -> T27_VecDeque {
    let mut _1: T27_VecDeque = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: T40_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T78_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T20_Vec = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T40_RefSlice = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T40_RefSlice = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: T20_Vec = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f181_as_slices(_0);
        _2 = _5.f0;
        _3 = _5.f1;
        _6 = f137_len(_0);
        _7 = f182_with_capacity(_6);
        _4.cast::<T20_Vec>().write(_7);
        _19 = _2.f1;
        _17 = _2.f0;
        _10 = T40_RefSlice { f0: _17, f1: _19 };
        _9 = _4;
        _11 = f183_extend_from_slice(_9, _10);
        _19 = _3.f1;
        _17 = _3.f0;
        _14 = T40_RefSlice { f0: _17, f1: _19 };
        _13 = _4;
        _15 = f183_extend_from_slice(_13, _14);
        _16 = _4.cast::<T20_Vec>().read();
        _1 = f184_from_vec(_16);
    }
    return _1;
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<wait::queue::Queued<u64>>`
pub unsafe fn f106_with_level(mut _0: T26_Queued) -> T24_Mutex {
    let mut _1: T24_Mutex = rt::zeroed();
    let mut _2: T4_UnsafeCell = rt::zeroed();
    let mut _3: T5_RawLock = rt::zeroed();
    let mut _4: T25_UnsafeCell = rt::zeroed();
    let mut _5: T15_PhantomData = rt::zeroed();
    _3 = f165_unlocked();
    _2 = f166_new(_3);
    _4 = f185_new(_0);
    _5 = T15_PhantomData {  };
    _1 = T24_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `core::num::nonzero::impl-Integer-for-usize::is_zero`
pub unsafe fn f107_is_zero(mut _0: usize) -> bool {
    let mut _1: bool = rt::zeroed();
    _1 = _0 == 0usize;
    return _1;
}

/// `core::num::nonzero::impl-Integer-for-usize::wrap`
pub unsafe fn f108_wrap(mut _0: usize) -> T50_InnerUsize {
    let mut _1: T50_InnerUsize = rt::zeroed();
    _1 = f186_of(_0);
    return _1;
}

/// `core::num::nonzero::impl-NonZero-T::get<usize, impl core::num::nonzero::impl-Integer-for-usize>`
pub unsafe fn f109_get(mut _0: T49_NonZero) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: T50_InnerUsize = rt::zeroed();
    _2 = _0.f0;
    _1 = f187_unwrap(_2);
    return _1;
}

/// `wait::queue::impl-Queued-T::new<u64>`
pub unsafe fn f110_new(mut _0: usize) -> T26_Queued {
    let mut _1: T26_Queued = rt::zeroed();
    let mut _2: T8_State = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: T7_WaitTable = rt::zeroed();
    let mut _5: T27_VecDeque = rt::zeroed();
    _3 = _0 as u64;
    _2 = T8_State { f0: 0u64, f1: 0u64, f2: _3, f3: false };
    _4 = f92_new(_2);
    _5 = f188_new();
    _1 = T26_Queued { f0: _4, f1: _5, f2: _0 };
    return _1;
}

/// `wait::queue::impl-Queued-T::pop<u64>`
pub unsafe fn f111_pop(mut _0: *mut u8) -> T64_generated_5515cc7a453fbe40 {
    let mut _1: T64_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: T8_State = rt::zeroed();
    let mut _3: T18_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T18_Option = rt::zeroed();
    let mut _7: T60_Vec = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T8_State = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: u64 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    _4 = _0;
    _2 = f87_state(_4);
    _5 = _0.wrapping_add(rt::pick(56, 64));
    _3 = f189_pop_front(_5);
    _6 = _3;
    _13 = _2.f1;
    _11 = rt::Int::sub(_13, 1u64);
    _14 = _2.f2;
    _12 = rt::Int::add(_14, 1u64);
    _15 = _2.f0;
    _16 = _2.f3;
    _10 = T8_State { f0: _15, f1: _11, f2: _12, f3: _16 };
    _9 = _0;
    _7 = f88_change(_9, _10);
    _1 = T64_generated_5515cc7a453fbe40 { f0: _6, f1: _7 };
    return _1;
}

/// `core::option::Option::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f112_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T18_Option as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(8);
            _5 = f190_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::option::impl-Option-T::take<u64>`
pub unsafe fn f113_take(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T18_Option = rt::zeroed();
    _4 = T18_Option::v0();
    _3 = _0;
    _1 = f191_replace(_3, _4);
    return _1;
}

/// `wait::queue::impl-Queued-T::push<u64>`
pub unsafe fn f114_push(mut _0: *mut u8, mut _1: u64) -> T60_Vec {
    let mut _2: T60_Vec = rt::zeroed();
    let mut _3: T8_State = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T8_State = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: u64 = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    _4 = _0;
    _3 = f87_state(_4);
    _5 = _0.wrapping_add(rt::pick(56, 64));
    _6 = f192_push_back(_5, _1);
    _12 = _3.f1;
    _10 = rt::Int::add(_12, 1u64);
    _13 = _3.f2;
    _11 = rt::Int::sub(_13, 1u64);
    _14 = _3.f0;
    _15 = _3.f3;
    _9 = T8_State { f0: _14, f1: _10, f2: _11, f3: _15 };
    _8 = _0;
    _2 = f88_change(_8, _9);
    return _2;
}

/// `core::result::Result::impl-Drop::drop<(), wait::queue::Closed, impl core::ops::impl-Drop-for-T<()>, impl core::ops::impl-Drop-for-T<wait::queue::Closed>>`
pub unsafe fn f115_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = <T54_Result as rt::Enum>::variant(_0);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(1);
            _5 = f172_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f193_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::vec_deque::iter::impl-VecDeque-T::iter<u64>`
pub unsafe fn f116_iter(mut _0: *mut u8) -> T65_Iter {
    let mut _1: T65_Iter = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: T40_RefSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T78_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: T79_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _9: T66_Iter = rt::zeroed();
    let mut _10: T66_Iter = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T79_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f181_as_slices(_0);
        _7 = f137_len(_0);
        _8 = T79_generated_5515cc7a453fbe40 { f0: _6, f1: _7 };
        _5.cast::<T79_generated_5515cc7a453fbe40>().write(_8);
        _2 = _5.cast::<T40_RefSlice>().read();
        _3 = _5.wrapping_add(rt::pick(8, 16)).cast::<T40_RefSlice>().read();
        _4 = _5.wrapping_add(rt::pick(16, 32)).cast::<usize>().read();
    }
    _9 = f139_iter(_2);
    _10 = f139_iter(_3);
    _1 = T65_Iter { f0: _9, f1: _10 };
    return _1;
}

/// `std::collections::vec_deque::iter::impl-Iterator-for-Iter-a-T::next<u64>`
pub unsafe fn f117_next(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option = rt::zeroed();
    let mut _2: T58_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _9: u32 = rt::zeroed();
    _3 = _0;
    _2 = f140_next(_3);
    _9 = rt::Enum::variant_of(&_2);
    match _9 as u32 {
        1 => {
            _4 = rt::field::<_, *mut u8>(&_2, 1, 0);
            _1 = T58_Option::v1(_4);
        }
        0 => {
            _5 = _0.wrapping_add(rt::pick(12, 24));
            _1 = f140_next(_5);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f118_push(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<u64>();
        _7 = f194_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f195_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f196_slot(_13, _4);
    _12.cast::<u64>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `std::collections::vec_deque::iter::Iter::impl-Drop::drop<u64>`
pub unsafe fn f119_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f141_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f141_drop(_1);
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::lock<wait::tasks::Board>`
pub unsafe fn f120_lock(mut _0: *mut u8) -> T67_MutexGuard {
    let mut _1: T67_MutexGuard = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = f152_acquire(_2);
    _7 = _0.wrapping_add(rt::pick(12, 16));
    _6 = _7;
    _5 = _6;
    _1 = T67_MutexGuard { f0: _2, f1: _5 };
    return _1;
}

/// `std::sync::mutex::impl-Deref-for-MutexGuard-T::deref<wait::tasks::Board>`
pub unsafe fn f121_deref(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `alloc::vec::impl-Clone-for-Vec-T-A::clone<wait::tasks::Slot, alloc::alloc::Global, impl wait::tasks::Slot::impl-Clone, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f122_clone(mut _0: *mut u8) -> T38_Vec {
    let mut _1: T38_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T11_Global = rt::zeroed();
    let mut _6: T38_Vec = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T69_RefSlice = rt::zeroed();
    let mut _10: T69_RefSlice = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T38_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f131_len(_0);
        _4 = f197_allocator(_0);
        _5 = _4.cast::<T11_Global>().read();
        _6 = f198_with_capacity_in(_3, _5);
        _2.cast::<T38_Vec>().write(_6);
        _10 = f132_deref(_0);
        _14 = _10.f1;
        _12 = _10.f0;
        _9 = T69_RefSlice { f0: _12, f1: _14 };
        _8 = _2;
        _11 = f199_extend_from_slice(_8, _9);
        _1 = _2.cast::<T38_Vec>().read();
    }
    return _1;
}

/// `alloc::vec::impl-Clone-for-Vec-T-A::clone<u64, alloc::alloc::Global, impl core::clone::impl-Clone-for-T<u64>, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f123_clone(mut _0: *mut u8) -> T20_Vec {
    let mut _1: T20_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T11_Global = rt::zeroed();
    let mut _6: T20_Vec = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T40_RefSlice = rt::zeroed();
    let mut _10: T40_RefSlice = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f200_len(_0);
        _4 = f201_allocator(_0);
        _5 = _4.cast::<T11_Global>().read();
        _6 = f202_with_capacity_in(_3, _5);
        _2.cast::<T20_Vec>().write(_6);
        _10 = f138_deref(_0);
        _14 = _10.f1;
        _12 = _10.f0;
        _9 = T40_RefSlice { f0: _12, f1: _14 };
        _8 = _2;
        _11 = f183_extend_from_slice(_8, _9);
        _1 = _2.cast::<T20_Vec>().read();
    }
    return _1;
}

/// `std::sync::mutex::impl-MutexGuard-T::unlock<wait::tasks::Board>`
pub unsafe fn f124_unlock(mut _0: T67_MutexGuard) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _1 = _0.f0;
    _2 = ();
    _3 = f154_release(_1);
    return ();
}

/// `std::sync::mutex::impl-Mutex-T-Leveled::with_level<wait::tasks::Board>`
pub unsafe fn f125_with_level(mut _0: T37_Board) -> T35_Mutex {
    let mut _1: T35_Mutex = rt::zeroed();
    let mut _2: T4_UnsafeCell = rt::zeroed();
    let mut _3: T5_RawLock = rt::zeroed();
    let mut _4: T36_UnsafeCell = rt::zeroed();
    let mut _5: T15_PhantomData = rt::zeroed();
    _3 = f165_unlocked();
    _2 = f166_new(_3);
    _4 = f203_new(_0);
    _5 = T15_PhantomData {  };
    _1 = T35_Mutex { f0: _2, f1: _4, f2: _5 };
    return _1;
}

/// `std::sync::mutex::impl-DerefMut-for-MutexGuard-T::deref_mut<wait::tasks::Board>`
pub unsafe fn f126_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _1 = _2;
    return _1;
}

/// `wait::tasks::impl-Board::finish`
pub unsafe fn f127_finish(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T80_Option = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T81_Slot = rt::zeroed();
    let mut _8: T70_Stage = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T81_Slot = rt::zeroed();
    let mut _12: T70_Stage = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T80_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _0;
        _4 = f204_stage_of(_3, _1);
        _2.cast::<T80_Option>().write(_4);
        'b0: {
            'b1: {
                _19 = <T80_Option as rt::Enum>::variant(_2);
                match _19 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                'b2: {
                    'b3: {
                        _19 = <T70_Stage as rt::Enum>::variant(_2);
                        match _19 as u32 {
                            2 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        break 'b2;
                    }
                    'b4: {
                        _19 = <T70_Stage as rt::Enum>::variant(_2);
                        match _19 as u32 {
                            3 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        break 'b2;
                    }
                }
                _5 = _1 >= 18446744069414584320u64;
                if _5 {
                    _6 = _0;
                    _8 = T70_Stage::v5();
                    _7 = T81_Slot { f0: _1, f1: _8 };
                    _9 = f205_replace(_6, _1, _7);
                    return ();
                }
                _10 = _0;
                _12 = T70_Stage::v4();
                _11 = T81_Slot { f0: _1, f1: _12 };
                _13 = f205_replace(_10, _1, _11);
                _14 = _0.wrapping_add(rt::pick(28, 56));
                _15 = f118_push(_14, _1);
                return ();
            }
            'b5: {
                return ();
            }
        }
    }
    rt::unreachable()
}

/// `wait::tasks::impl-Board::new`
pub unsafe fn f128_new() -> T37_Board {
    let mut _0: T37_Board = rt::zeroed();
    let mut _1: T38_Vec = rt::zeroed();
    let mut _2: T27_VecDeque = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    _1 = f206_new();
    _2 = f188_new();
    _3 = f46_new();
    _0 = T37_Board { f0: _1, f1: _2, f2: _3 };
    return _0;
}

/// `wait::tasks::impl-Board::next`
pub unsafe fn f129_next(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T18_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: T18_Option = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T81_Slot = rt::zeroed();
    let mut _9: T70_Stage = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _3 = f189_pop_front(_4);
    _14 = rt::Enum::variant_of(&_3);
    match _14 as u32 {
        1 => {
            _5 = rt::field::<_, u64>(&_3, 1, 8);
            _2 = _5;
        }
        0 => {
            _6 = T18_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _0;
    _9 = T70_Stage::v2();
    _8 = T81_Slot { f0: _2, f1: _9 };
    _10 = f205_replace(_7, _2, _8);
    _1 = T18_Option::v1(_2);
    return _1;
}

/// `wait::tasks::impl-Board::park`
pub unsafe fn f130_park(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T80_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T81_Slot = rt::zeroed();
    let mut _8: T70_Stage = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T81_Slot = rt::zeroed();
    let mut _12: T70_Stage = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T80_Option>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f204_stage_of(_4, _1);
        _3.cast::<T80_Option>().write(_5);
        'b0: {
            _19 = <T80_Option as rt::Enum>::variant(_3);
            match _19 as u32 {
                1 => {
                    _19 = <T70_Stage as rt::Enum>::variant(_3);
                    match _19 as u32 {
                        2 => {
                            'b1: {
                                _6 = _0;
                                _8 = T70_Stage::v0();
                                _7 = T81_Slot { f0: _1, f1: _8 };
                                _9 = f205_replace(_6, _1, _7);
                                return false;
                            }
                        }
                        3 => {
                            'b2: {
                                _10 = _0;
                                _12 = T70_Stage::v1();
                                _11 = T81_Slot { f0: _1, f1: _12 };
                                _13 = f205_replace(_10, _1, _11);
                                _14 = _0.wrapping_add(rt::pick(12, 24));
                                _15 = f192_push_back(_14, _1);
                                return true;
                            }
                        }
                        _ => {
                        }
                    }
                }
                _ => {
                }
            }
            'b3: {
                return false;
            }
        }
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Vec-T-A-2::len<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f131_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f132_deref(mut _0: *mut u8) -> T69_RefSlice {
    let mut _1: T69_RefSlice = rt::zeroed();
    let mut _2: T69_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T69_RefSlice = rt::zeroed();
    let mut _6: T69_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f207_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T69_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T69_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T69_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<wait::tasks::Slot>`
pub unsafe fn f133_iter(mut _0: T69_RefSlice) -> T68_Iter {
    let mut _1: T68_Iter = rt::zeroed();
    let mut _2: T69_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T69_RefSlice { f0: _3, f1: _5 };
    _1 = T68_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<wait::tasks::Slot>`
pub unsafe fn f134_next(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option = rt::zeroed();
    let mut _2: T69_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T58_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T69_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T58_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T81_Slot>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T58_Option::v1(_8);
    return _1;
}

/// `wait::tasks::impl-Stage::word`
pub unsafe fn f135_word(mut _0: T70_Stage) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        0 => {
            _1 = 0u64;
        }
        1 => {
            _1 = 1u64;
        }
        2 => {
            _1 = 2u64;
        }
        3 => {
            _1 = 3u64;
        }
        4 => {
            _1 = 4u64;
        }
        5 => {
            _1 = 5u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<wait::tasks::Slot>`
pub unsafe fn f136_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::collections::vec_deque::impl-VecDeque-T::len<u64>`
pub unsafe fn f137_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f138_deref(mut _0: *mut u8) -> T40_RefSlice {
    let mut _1: T40_RefSlice = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T40_RefSlice = rt::zeroed();
    let mut _6: T40_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f208_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T40_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T40_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T40_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u64>`
pub unsafe fn f139_iter(mut _0: T40_RefSlice) -> T66_Iter {
    let mut _1: T66_Iter = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T40_RefSlice { f0: _3, f1: _5 };
    _1 = T66_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u64>`
pub unsafe fn f140_next(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T58_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T40_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T58_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<u64>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T58_Option::v1(_8);
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u64>`
pub unsafe fn f141_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `wait::tasks::impl-Board::spawn`
pub unsafe fn f142_spawn(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T18_Option = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T81_Slot = rt::zeroed();
    let mut _9: T70_Stage = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: T18_Option = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: T18_Option = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _20: T81_Slot = rt::zeroed();
    let mut _21: T70_Stage = rt::zeroed();
    let mut _22: () = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    let mut _24: () = rt::zeroed();
    let mut _28: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _4 = _0.wrapping_add(rt::pick(28, 56));
            _3 = f209_pop(_4);
            _28 = rt::Enum::variant_of(&_3);
            match _28 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = rt::field::<_, u64>(&_3, 1, 8);
            _6 = rt::Int::add(_5, 4294967296u64);
            _7 = _0;
            _9 = T70_Stage::v1();
            _8 = T81_Slot { f0: _6, f1: _9 };
            _10 = f205_replace(_7, _5, _8);
            _11 = _0.wrapping_add(rt::pick(12, 24));
            _12 = f192_push_back(_11, _6);
            _13 = T18_Option::v1(_6);
            return _13;
        }
    }
    _15 = _0;
    _14 = f131_len(_15);
    _2 = _14 as u64;
    _16 = _2 >= 4294967296u64;
    if _16 {
        _17 = T18_Option::v0();
        return _17;
    }
    _21 = T70_Stage::v1();
    _20 = T81_Slot { f0: _2, f1: _21 };
    _19 = _0;
    _22 = f210_push(_19, _20);
    _23 = _0.wrapping_add(rt::pick(12, 24));
    _24 = f192_push_back(_23, _2);
    _1 = T18_Option::v1(_2);
    return _1;
}

/// `wait::tasks::impl-Board::wake`
pub unsafe fn f143_wake(mut _0: *mut u8, mut _1: u64) -> bool {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T80_Option = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T81_Slot = rt::zeroed();
    let mut _8: T70_Stage = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T81_Slot = rt::zeroed();
    let mut _14: T70_Stage = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T80_Option>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0;
        _5 = f204_stage_of(_4, _1);
        _3.cast::<T80_Option>().write(_5);
        'b0: {
            _19 = <T80_Option as rt::Enum>::variant(_3);
            match _19 as u32 {
                1 => {
                    _19 = <T70_Stage as rt::Enum>::variant(_3);
                    match _19 as u32 {
                        0 => {
                            'b1: {
                                _6 = _0;
                                _8 = T70_Stage::v1();
                                _7 = T81_Slot { f0: _1, f1: _8 };
                                _9 = f205_replace(_6, _1, _7);
                                _10 = _0.wrapping_add(rt::pick(12, 24));
                                _11 = f192_push_back(_10, _1);
                                return true;
                            }
                        }
                        2 => {
                            'b2: {
                                _12 = _0;
                                _14 = T70_Stage::v3();
                                _13 = T81_Slot { f0: _1, f1: _14 };
                                _15 = f205_replace(_12, _1, _13);
                                return false;
                            }
                        }
                        _ => {
                        }
                    }
                }
                _ => {
                }
            }
            'b3: {
                return false;
            }
        }
    }
    rt::unreachable()
}

/// `core::mem::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f144_drop(mut _0: u64) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<u64>().write(_0);
        _2 = _1;
        _6 = f190_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::iter::iterator::Iterator::fold<core::slice::iter::Iter<u64>, impl core::slice::iter::impl-Iterator-for-Iter-a-T<u64>, u64, wait::cases::fold_all::closure-1, impl core::slice::iter::Iter::impl-Drop<u64>, impl wait::cases::fold_all::closure-1::FnMut, impl core::ops::impl-Drop-for-T<wait::cases::fold_all::closure-1>>`
pub unsafe fn f145_fold(mut _0: T66_Iter, mut _1: u64, mut _2: T71_closure_1) -> u64 {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: T58_Option = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T82_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _16: u32 = rt::zeroed();
    let mut _17: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T66_Iter>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T71_closure_1>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _3.cast::<T66_Iter>().write(_0);
            _4.cast::<T71_closure_1>().write(_2);
            _6 = _1;
            'b0: {
                'l1: loop {
                    'b2: {
                        'b3: {
                            _8 = _3;
                            _7 = f140_next(_8);
                            _16 = rt::Enum::variant_of(&_7);
                            match _16 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _9 = rt::field::<_, *mut u8>(&_7, 1, 0);
                            _11 = _4;
                            _12 = T82_generated_5515cc7a453fbe40 { f0: _6, f1: _9 };
                            _10 = f211_call_mut(_11, _12);
                            _6 = _10;
                            break 'b2;
                        }
                        break 'b0;
                    }
                }
            }
            _5 = _6;
            _13 = _4;
            _17 = f212_drop(_13);
            _13 = _3;
            _17 = f141_drop(_13);
            return _5;
        }
    }
    rt::unreachable()
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<wait::table::WaitTable, std::sync::mutex::Leveled, impl wait::table::WaitTable::impl-Drop>`
pub unsafe fn f146_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f213_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f214_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f147_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f215_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f196_slot(_5, _6);
                _14 = _12;
                _13 = f190_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f148_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<u64>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u64>();
    _8 = f216_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
pub unsafe fn f149_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<wait::queue::Queued<u64>, std::sync::mutex::Leveled, impl wait::queue::Queued::impl-Drop<u64, impl core::ops::impl-Drop-for-T<u64>>>`
pub unsafe fn f150_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f213_drop(_1);
    _1 = _0.wrapping_add(16);
    _5 = f217_drop(_1);
    return ();
}

/// `std::sync::mutex::impl-Drop-for-Mutex-T-L::drop<wait::tasks::Board, std::sync::mutex::Leveled, impl wait::tasks::Board::impl-Drop>`
pub unsafe fn f151_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f213_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f218_drop(_1);
    return ();
}

/// `os::lock::acquire`
pub unsafe fn f152_acquire(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    _3 = _0;
    _2 = f219_try_lock(_3);
    _1 = !_2;
    if _1 {
        _4 = f220_contend(_0, 16usize);
    }
    return ();
}

/// `wait::table::remove`
pub unsafe fn f153_remove(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T83_Waiter = rt::zeroed();
    let mut _9: T76_RefSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: u64 = rt::zeroed();
    let mut _14: T83_Waiter = rt::zeroed();
    let mut _15: T84_MutSlice = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    let mut _20: *mut u8 = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    _2 = 0usize;
    _3 = 0usize;
    'b0: {
        'l1: loop {
            _5 = _3;
            _7 = _0;
            _6 = f175_len(_7);
            _4 = _5 < _6;
            if _4 {
                _10 = _0;
                _9 = f176_deref(_10);
                _11 = _3;
                _22 = _9.f1;
                _20 = _9.f0;
                _22 = rt::Int::sub(_22, _11);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T83_Waiter>().wrapping_add(_11).cast::<u8>();
                _8 = _26.cast::<T83_Waiter>().read();
                _13 = _8.f0;
                _12 = _13 != _1;
                if _12 {
                    _14 = _8;
                    _16 = _0;
                    _15 = f221_deref_mut(_16);
                    _17 = _2;
                    _22 = _15.f1;
                    _20 = _15.f0;
                    _22 = rt::Int::sub(_22, _17);
                    _22 = rt::Int::sub(_22, 1usize);
                    _26 = _20.cast::<T83_Waiter>().wrapping_add(_17).cast::<u8>();
                    _26.cast::<T83_Waiter>().write(_14);
                    _2 = rt::Int::add(_2, 1usize);
                }
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _18 = _0;
    _19 = f222_truncate(_18, _2);
    return ();
}

/// `os::lock::release`
pub unsafe fn f154_release(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    _1 = _0;
    _2 = f223_give(_1);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
pub unsafe fn f155_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `wait::history::impl-Ledger::append`
pub unsafe fn f156_append(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T13_Element = rt::zeroed();
    let mut _3: T13_Element = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T13_Element = rt::zeroed();
    let mut _9: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: T13_Element = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _15: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T13_Element>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _3 = f224_new();
        _1.cast::<T13_Element>().write(_3);
        _4 = _0;
        _5 = _1;
        _6 = f225_swap(_4, _5);
        {
            let mut storage = core::mem::MaybeUninit::<T85_generated_5515cc7a453fbe40>::uninit();
            _7 = (&raw mut storage).cast::<u8>();
            _8 = _1.cast::<T13_Element>().read();
            _9 = f226_split(_8);
            _7.cast::<T85_generated_5515cc7a453fbe40>().write(_9);
            _2 = _7.cast::<T13_Element>().read();
            _11 = _7;
            _15 = f227_drop(_11);
        }
        _10 = _2;
        _11 = _0;
        _15 = f227_drop(_11);
        _11.cast::<T13_Element>().write(_10);
    }
    return ();
}

/// `wait::table::take_woken`
pub unsafe fn f157_take_woken(mut _0: *mut u8, mut _1: *mut u8) -> T60_Vec {
    let mut _2: T60_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T60_Vec = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: T83_Waiter = rt::zeroed();
    let mut _12: T76_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: T16_WaitKey = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T72_WokenTicket = rt::zeroed();
    let mut _20: () = rt::zeroed();
    let mut _21: u64 = rt::zeroed();
    let mut _22: T83_Waiter = rt::zeroed();
    let mut _23: T84_MutSlice = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: *mut u8 = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _34: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T60_Vec>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _6 = f228_new();
        _3.cast::<T60_Vec>().write(_6);
        _4 = 0usize;
        _5 = 0usize;
        'b0: {
            'l1: loop {
                _8 = _5;
                _10 = _0;
                _9 = f175_len(_10);
                _7 = _8 < _9;
                if _7 {
                    _13 = _0;
                    _12 = f176_deref(_13);
                    _14 = _5;
                    _30 = _12.f1;
                    _28 = _12.f0;
                    _30 = rt::Int::sub(_30, _14);
                    _30 = rt::Int::sub(_30, 1usize);
                    _34 = _28.cast::<T83_Waiter>().wrapping_add(_14).cast::<u8>();
                    _11 = _34.cast::<T83_Waiter>().read();
                    _16 = _11.f1;
                    _15 = f170_eval(_16, _1);
                    if _15 {
                        _21 = _11.f0;
                        _19 = f229_new(_21);
                        _18 = _3;
                        _20 = f230_push(_18, _19);
                    } else {
                        _22 = _11;
                        _24 = _0;
                        _23 = f221_deref_mut(_24);
                        _25 = _4;
                        _30 = _23.f1;
                        _28 = _23.f0;
                        _30 = rt::Int::sub(_30, _25);
                        _30 = rt::Int::sub(_30, 1usize);
                        _34 = _28.cast::<T83_Waiter>().wrapping_add(_25).cast::<u8>();
                        _34.cast::<T83_Waiter>().write(_22);
                        _4 = rt::Int::add(_4, 1usize);
                    }
                    _5 = rt::Int::add(_5, 1usize);
                } else {
                    break 'b0;
                }
            }
        }
        _26 = _0;
        _27 = f222_truncate(_26, _4);
        _2 = _3.cast::<T60_Vec>().read();
    }
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f158_deref_mut(mut _0: *mut u8) -> T73_MutSlice {
    let mut _1: T73_MutSlice = rt::zeroed();
    let mut _2: T73_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T73_MutSlice = rt::zeroed();
    let mut _6: T73_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f231_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T73_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T73_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T73_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::edit::impl-MutSlice-a-T::reverse<wait::ticket::WokenTicket>`
pub unsafe fn f159_reverse(mut _0: T73_MutSlice) -> () {
    let mut _1: usize = rt::zeroed();
    let mut _2: T86_RefSlice = rt::zeroed();
    let mut _3: T73_MutSlice = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _7 = _0.f1;
    _5 = _0.f0;
    _2 = T86_RefSlice { f0: _5, f1: _7 };
    _1 = f232_len(_2);
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T73_MutSlice { f0: _5, f1: _7 };
    _4 = f233_swap_ends(_3, _1);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f160_pop(mut _0: *mut u8) -> T74_Option {
    let mut _1: T74_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T74_Option = rt::zeroed();
    let mut _6: T72_WokenTicket = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f234_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T74_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f235_remove_last(_7);
    _1 = T74_Option::v1(_6);
    return _1;
}

/// `wait::ticket::impl-WokenTicket::deliver<wait::export::Waking, impl wait::export::impl-Dispatch-for-Waking>`
pub unsafe fn f161_deliver(mut _0: T72_WokenTicket, mut _1: *mut u8) -> () {
    let mut _2: u64 = rt::zeroed();
    let mut _3: T72_WokenTicket = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _3 = _0;
    _2 = _3.f0;
    _4 = _1;
    _5 = f236_wake(_4, _2);
    return ();
}

/// `alloc::vec::impl-Vec-T-A::destroy_empty<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f162_destroy_empty(mut _0: T60_Vec) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T61_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T11_Global = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: T60_Vec = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T60_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T60_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _2 = _1.cast::<T61_Header>().read();
            _4 = _1.wrapping_add(rt::pick(12, 24));
            _5 = _4.cast::<T11_Global>().read();
            _3.cast::<T11_Global>().write(_5);
            _7 = _1.cast::<T60_Vec>().read();
            _6 = ();
            _8 = _3;
            _9 = _2.f0;
            _11 = _2.f1;
            _10 = f237_deallocate_in(_8, _9, _11);
            _12 = _3;
            _16 = f149_drop(_12);
        }
        return ();
    }
    rt::unreachable()
}

/// `alloc::vec::impl-Clone-for-Vec-T-A::clone<wait::table::Waiter, alloc::alloc::Global, impl wait::table::Waiter::impl-Clone, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f163_clone(mut _0: *mut u8) -> T9_Vec {
    let mut _1: T9_Vec = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T11_Global = rt::zeroed();
    let mut _6: T9_Vec = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T76_RefSlice = rt::zeroed();
    let mut _10: T76_RefSlice = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T9_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f175_len(_0);
        _4 = f238_allocator(_0);
        _5 = _4.cast::<T11_Global>().read();
        _6 = f239_with_capacity_in(_3, _5);
        _2.cast::<T9_Vec>().write(_6);
        _10 = f176_deref(_0);
        _14 = _10.f1;
        _12 = _10.f0;
        _9 = T76_RefSlice { f0: _12, f1: _14 };
        _8 = _2;
        _11 = f240_extend_from_slice(_8, _9);
        _1 = _2.cast::<T9_Vec>().read();
    }
    return _1;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<wait::table::Waiter, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<wait::table::Waiter>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f164_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T10_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f222_truncate(_3, 0usize);
    _2 = _1.cast::<T10_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f241_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f149_drop(_15);
    return ();
}

/// `os::lock::unlocked`
pub unsafe fn f165_unlocked() -> T5_RawLock {
    let mut _0: T5_RawLock = rt::zeroed();
    let mut _1: *mut u8 = rt::zeroed();
    _1 = core::ptr::without_provenance_mut::<u8>(0usize);
    _0 = T5_RawLock { f0: 0u32, f1: 0u32, f2: _1 };
    return _0;
}

/// `core::cell::impl-UnsafeCell-T::new<os::lock::RawLock>`
pub unsafe fn f166_new(mut _0: T5_RawLock) -> T4_UnsafeCell {
    let mut _1: T4_UnsafeCell = rt::zeroed();
    _1 = T4_UnsafeCell { f0: _0 };
    return _1;
}

/// `core::cell::impl-UnsafeCell-T::new<wait::table::WaitTable>`
pub unsafe fn f167_new(mut _0: T7_WaitTable) -> T6_UnsafeCell {
    let mut _1: T6_UnsafeCell = rt::zeroed();
    _1 = T6_UnsafeCell { f0: _0 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<wait::table::Waiter>`
pub unsafe fn f168_new() -> T9_Vec {
    let mut _0: T9_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T10_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f242_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T10_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T9_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `wait::history::impl-Ledger::new`
pub unsafe fn f169_new() -> T12_Ledger {
    let mut _0: T12_Ledger = rt::zeroed();
    let mut _1: T13_Element = rt::zeroed();
    _1 = f224_new();
    _0 = T12_Ledger { f0: _1 };
    return _0;
}

/// `wait::state::impl-WaitKey::eval`
pub unsafe fn f170_eval(mut _0: T16_WaitKey, mut _1: *mut u8) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: u64 = rt::zeroed();
    let mut _9: u64 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _3 = _1.wrapping_add(24).cast::<bool>().read();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _14 = rt::Enum::variant_of(&_0);
                match _14 as u32 {
                    0 => {
                        _4 = false;
                    }
                    1 => {
                        _5 = rt::field::<_, u64>(&_0, 1, 8);
                        _6 = _1.cast::<u64>().read();
                        _4 = _5 < _6;
                    }
                    2 => {
                        _7 = rt::field::<_, u64>(&_0, 2, 8);
                        _8 = _1.wrapping_add(8).cast::<u64>().read();
                        _4 = _7 <= _8;
                    }
                    3 => {
                        _9 = rt::field::<_, u64>(&_0, 3, 8);
                        _10 = _1.wrapping_add(16).cast::<u64>().read();
                        _4 = _9 <= _10;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `wait::history::impl-Ledger::witness`
pub unsafe fn f171_witness(mut _0: *mut u8) -> T45_Seen {
    let mut _1: T45_Seen = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T13_Element = rt::zeroed();
    let mut _4: T13_Element = rt::zeroed();
    let mut _5: T13_Element = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    let mut _9: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: T13_Element = rt::zeroed();
    let mut _11: T13_Element = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T13_Element>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = f224_new();
        _2.cast::<T13_Element>().write(_5);
        _6 = _0;
        _7 = _2;
        _8 = f225_swap(_6, _7);
        _10 = _2.cast::<T13_Element>().read();
        _9 = f226_split(_10);
        _3 = _9.f0;
        _4 = _9.f1;
        _11 = _3;
        _12 = _0;
        _16 = f227_drop(_12);
        _12.cast::<T13_Element>().write(_11);
        _1 = T45_Seen { f0: _4 };
    }
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<()>`
pub unsafe fn f172_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `wait::history::Seen::impl-Drop::drop`
pub unsafe fn f173_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f227_drop(_1);
    return ();
}

/// `wait::table::impl-WaitTable::register`
pub unsafe fn f174_register(mut _0: *mut u8, mut _1: u64, mut _2: T44_Wait) -> T48_Registered {
    let mut _3: T48_Registered = rt::zeroed();
    let mut _4: T16_WaitKey = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T45_Seen = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: T16_WaitKey = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: T48_Registered = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: T83_Waiter = rt::zeroed();
    let mut _18: () = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _23: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T45_Seen>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _4 = _2.f1;
        _6 = _2.f2;
        _5.cast::<T45_Seen>().write(_6);
        _9 = _5;
        _8 = _0.wrapping_add(rt::pick(52, 64));
        _10 = f243_compare(_8, _9);
        _12 = _4;
        _13 = _0.wrapping_add(8);
        _11 = f170_eval(_12, _13);
        if _11 {
            _14 = T48_Registered::v0();
            _19 = _5;
            _23 = f173_drop(_19);
            return _14;
        }
        _17 = T83_Waiter { f0: _1, f1: _4 };
        _16 = _0.wrapping_add(40);
        _18 = f244_push(_16, _17);
        _3 = T48_Registered::v1();
        _19 = _5;
        _23 = f173_drop(_19);
    }
    return _3;
}

/// `alloc::vec::impl-Vec-T-A-2::len<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f175_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f176_deref(mut _0: *mut u8) -> T76_RefSlice {
    let mut _1: T76_RefSlice = rt::zeroed();
    let mut _2: T76_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: T76_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f245_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T76_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T76_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T76_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<wait::table::Waiter>`
pub unsafe fn f177_iter(mut _0: T76_RefSlice) -> T75_Iter {
    let mut _1: T75_Iter = rt::zeroed();
    let mut _2: T76_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T76_RefSlice { f0: _3, f1: _5 };
    _1 = T75_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<wait::table::Waiter>`
pub unsafe fn f178_next(mut _0: *mut u8) -> T58_Option {
    let mut _1: T58_Option = rt::zeroed();
    let mut _2: T76_RefSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T58_Option = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = _0.cast::<T76_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T58_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.cast::<T83_Waiter>().wrapping_add(_9).cast::<u8>();
    _8 = _16;
    _1 = T58_Option::v1(_8);
    return _1;
}

/// `wait::state::impl-WaitKey::words`
pub unsafe fn f179_words(mut _0: T16_WaitKey) -> T77_generated_5515cc7a453fbe40 {
    let mut _1: T77_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _8: u32 = rt::zeroed();
    _8 = rt::Enum::variant_of(&_0);
    match _8 as u32 {
        0 => {
            _1 = T77_generated_5515cc7a453fbe40 { f0: 0u64, f1: 0u64 };
        }
        1 => {
            _2 = rt::field::<_, u64>(&_0, 1, 8);
            _1 = T77_generated_5515cc7a453fbe40 { f0: 1u64, f1: _2 };
        }
        2 => {
            _3 = rt::field::<_, u64>(&_0, 2, 8);
            _1 = T77_generated_5515cc7a453fbe40 { f0: 2u64, f1: _3 };
        }
        3 => {
            _4 = rt::field::<_, u64>(&_0, 3, 8);
            _1 = T77_generated_5515cc7a453fbe40 { f0: 3u64, f1: _4 };
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::slice::iter::Iter::impl-Drop::drop<wait::table::Waiter>`
pub unsafe fn f180_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::collections::vec_deque::impl-VecDeque-T::as_slices<u64>`
pub unsafe fn f181_as_slices(mut _0: *mut u8) -> T78_generated_5515cc7a453fbe40 {
    let mut _1: T78_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: T87_RefSlice = rt::zeroed();
    let mut _3: T87_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = _0;
    _3 = f246_as_slice(_4);
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T87_RefSlice { f0: _7, f1: _9 };
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _1 = f247_halves(_2, _5, _6);
    return _1;
}

/// `alloc::vec::impl-Vec-T::with_capacity<u64>`
pub unsafe fn f182_with_capacity(mut _0: usize) -> T20_Vec {
    let mut _1: T20_Vec = rt::zeroed();
    let mut _2: T21_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T11_Global = rt::zeroed();
    _3 = f248_allocate(_0);
    _2 = T21_Header { f0: _3, f1: _0, f2: 0usize };
    _4 = T11_Global {  };
    _1 = T20_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f183_extend_from_slice(mut _0: *mut u8, mut _1: T40_RefSlice) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T88_closure_1 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T40_RefSlice = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = f249_clones_in_bulk();
    if _2 {
        _5 = T88_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f250_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T40_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f251_append_clones(_8, _9);
    }
    return ();
}

/// `std::collections::vec_deque::from_vec<u64>`
pub unsafe fn f184_from_vec(mut _0: T20_Vec) -> T27_VecDeque {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T27_VecDeque = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T28_Slots = rt::zeroed();
    let mut _6: T20_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T20_Vec>().write(_0);
        _4 = _1;
        _3 = f200_len(_4);
        _6 = _1.cast::<T20_Vec>().read();
        _5 = f252_from_vec(_6);
        _2 = T27_VecDeque { f0: _5, f1: 0usize, f2: _3 };
        return _2;
    }
    rt::unreachable()
}

/// `core::cell::impl-UnsafeCell-T::new<wait::queue::Queued<u64>>`
pub unsafe fn f185_new(mut _0: T26_Queued) -> T25_UnsafeCell {
    let mut _1: T25_UnsafeCell = rt::zeroed();
    _1 = T25_UnsafeCell { f0: _0 };
    return _1;
}

/// `core::num::nonzero::impl-InnerUsize::of`
pub unsafe fn f186_of(mut _0: usize) -> T50_InnerUsize {
    let mut _1: T50_InnerUsize = rt::zeroed();
    _1 = T50_InnerUsize { f0: _0 };
    return _1;
}

/// `core::num::nonzero::impl-Integer-for-usize::unwrap`
pub unsafe fn f187_unwrap(mut _0: T50_InnerUsize) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = f253_number(_0);
    return _1;
}

/// `std::collections::vec_deque::impl-VecDeque-T::new<u64>`
pub unsafe fn f188_new() -> T27_VecDeque {
    let mut _0: T27_VecDeque = rt::zeroed();
    let mut _1: T28_Slots = rt::zeroed();
    _1 = f254_new();
    _0 = T27_VecDeque { f0: _1, f1: 0usize, f2: 0usize };
    return _0;
}

/// `std::collections::vec_deque::impl-VecDeque-T::pop_front<u64>`
pub unsafe fn f189_pop_front(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T18_Option = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    _4 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _3 = _4 == 0usize;
    if _3 {
        _5 = T18_Option::v0();
        return _5;
    }
    _2 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _8 = _0;
    _7 = f255_capacity(_8);
    _6 = f256_next(_7, _2);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_6);
    _9 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = rt::Int::sub(_9, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_10);
    _12 = _0;
    _11 = f257_take(_12, _2);
    _1 = T18_Option::v1(_11);
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<u64>`
pub unsafe fn f190_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::mem::replace<core::option::Option<u64>>`
pub unsafe fn f191_replace(mut _0: *mut u8, mut _1: T18_Option) -> T18_Option {
    let mut _2: T18_Option = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T18_Option = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T18_Option>().read();
    _3.cast::<T18_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T::push_back<u64>`
pub unsafe fn f192_push_back(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    _3 = _0;
    _4 = _0.wrapping_add(rt::pick(8, 16));
    _5 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _6 = f258_make_room(_3, _4, _5, 1usize);
    _8 = _0;
    _7 = f255_capacity(_8);
    _9 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _2 = f259_position(_7, _9, _10);
    _11 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _12 = rt::Int::add(_11, 1usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(_12);
    _13 = _0;
    _14 = f260_put(_13, _2, _1);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<wait::queue::Closed>`
pub unsafe fn f193_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::buffer::doubled`
pub unsafe fn f194_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = rt::Int::mul(2usize, _0);
    _4 = f261_least_capacity(_1);
    _2 = f262_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f195_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<u64>();
    _6 = align_of::<u64>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u64>`
pub unsafe fn f196_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u64>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::allocator<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f197_allocator(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 24));
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::with_capacity_in<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f198_with_capacity_in(mut _0: usize, mut _1: T11_Global) -> T38_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T38_Vec = rt::zeroed();
    let mut _4: T89_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T39_Header = rt::zeroed();
    let mut _8: T11_Global = rt::zeroed();
    let mut _9: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T11_Global>().write(_1);
        _5 = _2;
        _4 = f264_allocate_in(_5, _0);
        _13 = rt::Enum::variant_of(&_4);
        match _13 as u32 {
            0 => {
                _6 = rt::field::<_, *mut u8>(&_4, 0, 0);
                _7 = T39_Header { f0: _6, f1: _0, f2: 0usize };
                _8 = _2.cast::<T11_Global>().read();
                _3 = T38_Vec { f0: _7, f1: _8 };
            }
            1 => {
                _9 = f265_out_of_memory();
                rt::unreachable();
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f199_extend_from_slice(mut _0: *mut u8, mut _1: T69_RefSlice) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T92_closure_1 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T69_RefSlice = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = f266_clones_in_bulk();
    if _2 {
        _5 = T92_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f267_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T69_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f268_append_clones(_8, _9);
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f200_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::allocator<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f201_allocator(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 24));
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::with_capacity_in<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f202_with_capacity_in(mut _0: usize, mut _1: T11_Global) -> T20_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: T89_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T21_Header = rt::zeroed();
    let mut _8: T11_Global = rt::zeroed();
    let mut _9: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T11_Global>().write(_1);
        _5 = _2;
        _4 = f269_allocate_in(_5, _0);
        _13 = rt::Enum::variant_of(&_4);
        match _13 as u32 {
            0 => {
                _6 = rt::field::<_, *mut u8>(&_4, 0, 0);
                _7 = T21_Header { f0: _6, f1: _0, f2: 0usize };
                _8 = _2.cast::<T11_Global>().read();
                _3 = T20_Vec { f0: _7, f1: _8 };
            }
            1 => {
                _9 = f265_out_of_memory();
                rt::unreachable();
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `core::cell::impl-UnsafeCell-T::new<wait::tasks::Board>`
pub unsafe fn f203_new(mut _0: T37_Board) -> T36_UnsafeCell {
    let mut _1: T36_UnsafeCell = rt::zeroed();
    _1 = T36_UnsafeCell { f0: _0 };
    return _1;
}

/// `wait::tasks::stage_of`
pub unsafe fn f204_stage_of(mut _0: *mut u8, mut _1: u64) -> T80_Option {
    let mut _2: T80_Option = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T81_Slot = rt::zeroed();
    let mut _8: T69_RefSlice = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: u64 = rt::zeroed();
    let mut _13: T80_Option = rt::zeroed();
    let mut _14: T70_Stage = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    _4 = rt::Int::rem(_1, 4294967296u64);
    _3 = rt::exact!(_4, u64, usize);
    _6 = f131_len(_0);
    _5 = _3 < _6;
    if _5 {
        _9 = _0;
        _8 = f132_deref(_9);
        _10 = _3;
        _17 = _8.f1;
        _15 = _8.f0;
        _17 = rt::Int::sub(_17, _10);
        _17 = rt::Int::sub(_17, 1usize);
        _21 = _15.cast::<T81_Slot>().wrapping_add(_10).cast::<u8>();
        _7 = _21.cast::<T81_Slot>().read();
        _12 = _7.f0;
        _11 = _12 == _1;
        if _11 {
            _14 = _7.f1;
            _13 = T80_Option::v1(_14);
            return _13;
        }
    }
    _2 = T80_Option::v0();
    return _2;
}

/// `wait::tasks::replace`
pub unsafe fn f205_replace(mut _0: *mut u8, mut _1: u64, mut _2: T81_Slot) -> () {
    let mut _3: T81_Slot = rt::zeroed();
    let mut _4: T93_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _3 = _2;
    _5 = _0;
    _4 = f270_deref_mut(_5);
    _7 = rt::Int::rem(_1, 4294967296u64);
    _6 = rt::exact!(_7, u64, usize);
    _10 = _4.f1;
    _8 = _4.f0;
    _10 = rt::Int::sub(_10, _6);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T81_Slot>().wrapping_add(_6).cast::<u8>();
    _14.cast::<T81_Slot>().write(_3);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<wait::tasks::Slot>`
pub unsafe fn f206_new() -> T38_Vec {
    let mut _0: T38_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T39_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f271_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T39_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T38_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `core::slice::from_raw_parts<wait::tasks::Slot>`
pub unsafe fn f207_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T69_RefSlice {
    let mut _2: T69_RefSlice = rt::zeroed();
    let mut _3: T69_RefSlice = rt::zeroed();
    let mut _4: T69_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T69_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T69_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T69_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::from_raw_parts<u64>`
pub unsafe fn f208_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T40_RefSlice {
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: T40_RefSlice = rt::zeroed();
    let mut _4: T40_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T40_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T40_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T40_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::pop<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f209_pop(mut _0: *mut u8) -> T18_Option {
    let mut _1: T18_Option = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T18_Option = rt::zeroed();
    let mut _6: u64 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f200_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = T18_Option::v0();
        return _5;
    }
    _7 = _0;
    _6 = f272_remove_last(_7);
    _1 = T18_Option::v1(_6);
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f210_push(mut _0: *mut u8, mut _1: T81_Slot) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T81_Slot>();
        _7 = f194_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f273_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f274_slot(_13, _4);
    _12.cast::<T81_Slot>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `wait::cases::fold_all::closure-1::FnMut::call_mut`
pub unsafe fn f211_call_mut(mut _0: *mut u8, mut _1: T82_generated_5515cc7a453fbe40) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    _2 = _1.f0;
    _3 = _1.f1;
    _5 = _3.cast::<u64>().read();
    _4 = f75_fold(_2, _5);
    return _4;
}

/// `core::ops::impl-Drop-for-T::drop<wait::cases::fold_all::closure-1>`
pub unsafe fn f212_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<os::lock::RawLock, impl os::lock::RawLock::impl-Drop>`
pub unsafe fn f213_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f275_drop(_1);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<wait::table::WaitTable, impl wait::table::WaitTable::impl-Drop>`
pub unsafe fn f214_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f276_drop(_1);
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u64>`
pub unsafe fn f215_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
pub unsafe fn f216_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _5 = S0_LEDGER.get();
    _4 = _5;
    _6 = f277_give_back(_1, _2, _3);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<wait::queue::Queued<u64>, impl wait::queue::Queued::impl-Drop<u64, impl core::ops::impl-Drop-for-T<u64>>>`
pub unsafe fn f217_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f278_drop(_1);
    return ();
}

/// `core::cell::UnsafeCell::impl-Drop::drop<wait::tasks::Board, impl wait::tasks::Board::impl-Drop>`
pub unsafe fn f218_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f279_drop(_1);
    return ();
}

/// `os::lock::word::try_lock`
pub unsafe fn f219_try_lock(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    _2 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(0u32, 1u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _1 = _2 == 0u32;
    return _1;
}

/// `os::lock::contend`
pub unsafe fn f220_contend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: [u32; 2] = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: () = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[u32; 2]>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _2 = _0;
        _7 = f280_barge(_2, _1);
        if _7 {
            return ();
        }
        _3 = _0.wrapping_add(4);
        _8 = f281_stand_by(_2, _3, 16usize);
        if _8 {
            return ();
        }
        _4 = _0.wrapping_add(8);
        _9 = [0u32, 0u32];
        _5.cast::<[u32; 2]>().write(_9);
        _10 = _5;
        _6 = _10;
        _11 = f282_enqueue(_4, _6);
        _12 = f283_demand(_3);
        _13 = f284_dequeue(_4, _6);
        _14 = f285_claim(_2, 16usize);
        _15 = f223_give(_3);
    }
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f221_deref_mut(mut _0: *mut u8) -> T84_MutSlice {
    let mut _1: T84_MutSlice = rt::zeroed();
    let mut _2: T84_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T84_MutSlice = rt::zeroed();
    let mut _6: T84_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f286_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T84_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T84_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T84_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<wait::table::Waiter>>`
pub unsafe fn f222_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f287_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f288_slot(_5, _6);
                _14 = _12;
                _13 = f289_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `os::lock::word::give`
pub unsafe fn f223_give(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: u32 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(1u32, 0u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _1 = _2 == 1u32;
    if _1 {
        return ();
    }
    _4 = rt::old(core::sync::atomic::AtomicU32::from_ptr(_0.cast()).compare_exchange(2u32, 0u32, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _3 = _4 != 2u32;
    if _3 {
        _5 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).swap(3u32, core::sync::atomic::Ordering::AcqRel);
    }
    _6 = _0;
    _7 = rt::wake(_6);
    return ();
}

/// `core::algebra::impl-Element-A::new<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>`
pub unsafe fn f224_new() -> T13_Element {
    let mut _0: T13_Element = rt::zeroed();
    let mut _1: T14_PhantomData = rt::zeroed();
    _1 = T14_PhantomData {  };
    _0 = T13_Element { f0: _1 };
    return _0;
}

/// `core::mem::swap<core::algebra::Element<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>>`
pub unsafe fn f225_swap(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _2 = _0;
    _3 = _1;
    _4 = size_of::<T13_Element>();
    _5 = _4 <= 128usize;
    if _5 {
        _6 = f290_swap_values(_2, _3);
    } else {
        _7 = _2;
        _8 = _3;
        _9 = f291_swap_bytes(_7, _8, _4);
    }
    return ();
}

/// `core::algebra::impl-Element-A::split<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>`
pub unsafe fn f226_split(mut _0: T13_Element) -> T85_generated_5515cc7a453fbe40 {
    let mut _1: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _2: T13_Element = rt::zeroed();
    let mut _3: T13_Element = rt::zeroed();
    let mut _4: T14_PhantomData = rt::zeroed();
    _2 = _0;
    _4 = T14_PhantomData {  };
    _3 = T13_Element { f0: _4 };
    _1 = T85_generated_5515cc7a453fbe40 { f0: _2, f1: _3 };
    return _1;
}

/// `core::algebra::Element::impl-Drop::drop<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>`
pub unsafe fn f227_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T::new<wait::ticket::WokenTicket>`
pub unsafe fn f228_new() -> T60_Vec {
    let mut _0: T60_Vec = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T61_Header = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    _1 = f292_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T61_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T11_Global {  };
    _0 = T60_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `wait::ticket::impl-WokenTicket::new`
pub unsafe fn f229_new(mut _0: u64) -> T72_WokenTicket {
    let mut _1: T72_WokenTicket = rt::zeroed();
    _1 = T72_WokenTicket { f0: _0 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f230_push(mut _0: *mut u8, mut _1: T72_WokenTicket) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T72_WokenTicket>();
        _7 = f194_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f293_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f294_slot(_13, _4);
    _12.cast::<T72_WokenTicket>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::from_raw_parts_mut<wait::ticket::WokenTicket>`
pub unsafe fn f231_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T73_MutSlice {
    let mut _2: T73_MutSlice = rt::zeroed();
    let mut _3: T73_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T73_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T72_WokenTicket; 0]>();
    _6 = _0;
    _5 = T73_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T73_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T73_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<wait::ticket::WokenTicket>`
pub unsafe fn f232_len(mut _0: T86_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::edit::impl-MutSlice-a-T::swap_ends<wait::ticket::WokenTicket>`
pub unsafe fn f233_swap_ends(mut _0: T73_MutSlice, mut _1: usize) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: T73_MutSlice = rt::zeroed();
    let mut _4: T73_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T94_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _8: T73_MutSlice = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _23: *mut u8 = rt::zeroed();
    _2 = rt::Int::div(_1, 2usize);
    _9 = rt::Int::sub(_1, _2);
    _19 = _0.f1;
    _17 = _0.f0;
    _8 = T73_MutSlice { f0: _17, f1: _19 };
    _6 = f295_split_at_mut(_8, _9);
    _3 = _6.f0;
    _4 = _6.f1;
    _5 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _5 < _2;
            if _10 {
                _12 = _5;
                _19 = _3.f1;
                _17 = _3.f0;
                _19 = rt::Int::sub(_19, _12);
                _19 = rt::Int::sub(_19, 1usize);
                _23 = _17.cast::<T72_WokenTicket>().wrapping_add(_12).cast::<u8>();
                _11 = _23;
                _15 = rt::Int::sub(_2, 1usize);
                _14 = rt::Int::sub(_15, _5);
                _19 = _4.f1;
                _17 = _4.f0;
                _19 = rt::Int::sub(_19, _14);
                _19 = rt::Int::sub(_19, 1usize);
                _23 = _17.cast::<T72_WokenTicket>().wrapping_add(_14).cast::<u8>();
                _13 = _23;
                _16 = f296_swap(_11, _13);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f234_len(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f235_remove_last(mut _0: *mut u8) -> T72_WokenTicket {
    let mut _1: T72_WokenTicket = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f294_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T72_WokenTicket>().read();
    return _1;
}

/// `wait::export::impl-Dispatch-for-Waking::wake`
pub unsafe fn f236_wake(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: T0_MutDyn = rt::zeroed();
    let mut _3: T95_generated_f8fa5e1c5000811a = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _6 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _5 = _0.cast::<*mut u8>().read();
    _2 = T0_MutDyn { f0: _5, f1: _6 };
    _3 = T95_generated_f8fa5e1c5000811a { f0: _1 };
    _5 = _2.f0;
    _6 = _2.f1;
    _4 = dyn0(_6, _5, _3);
    return ();
}

/// `alloc::vec::buffer::deallocate_in<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f237_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T72_WokenTicket>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T72_WokenTicket>();
    _8 = f216_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A::allocator<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f238_allocator(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(12, 24));
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::with_capacity_in<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f239_with_capacity_in(mut _0: usize, mut _1: T11_Global) -> T9_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: T89_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T10_Header = rt::zeroed();
    let mut _8: T11_Global = rt::zeroed();
    let mut _9: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T11_Global>().write(_1);
        _5 = _2;
        _4 = f297_allocate_in(_5, _0);
        _13 = rt::Enum::variant_of(&_4);
        match _13 as u32 {
            0 => {
                _6 = rt::field::<_, *mut u8>(&_4, 0, 0);
                _7 = T10_Header { f0: _6, f1: _0, f2: 0usize };
                _8 = _2.cast::<T11_Global>().read();
                _3 = T9_Vec { f0: _7, f1: _8 };
            }
            1 => {
                _9 = f265_out_of_memory();
                rt::unreachable();
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f240_extend_from_slice(mut _0: *mut u8, mut _1: T76_RefSlice) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T96_closure_1 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T76_RefSlice = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    _2 = f298_clones_in_bulk();
    if _2 {
        _5 = T96_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f299_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T76_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f300_append_clones(_8, _9);
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f241_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T83_Waiter>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T83_Waiter>();
    _8 = f216_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::buffer::dangling_address<wait::table::Waiter>`
pub unsafe fn f242_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T83_Waiter>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `wait::history::impl-Ledger::compare`
pub unsafe fn f243_compare(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T13_Element = rt::zeroed();
    let mut _5: T13_Element = rt::zeroed();
    let mut _6: T13_Element = rt::zeroed();
    let mut _7: T13_Element = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _15: T13_Element = rt::zeroed();
    let mut _16: T13_Element = rt::zeroed();
    let mut _17: T13_Element = rt::zeroed();
    let mut _18: T13_Element = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    let mut _23: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T13_Element>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T13_Element>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = f224_new();
            _2.cast::<T13_Element>().write(_6);
            _7 = f224_new();
            _3.cast::<T13_Element>().write(_7);
            _8 = _0;
            _9 = _2;
            _10 = f225_swap(_8, _9);
            _11 = _1;
            _12 = _3;
            _13 = f225_swap(_11, _12);
            _15 = _2.cast::<T13_Element>().read();
            _16 = _3.cast::<T13_Element>().read();
            _14 = f301_beside(_15, _16);
            _4 = _14.f0;
            _5 = _14.f1;
            _17 = _4;
            _19 = _0;
            _23 = f227_drop(_19);
            _19.cast::<T13_Element>().write(_17);
            _18 = _5;
            _19 = _1;
            _23 = f227_drop(_19);
            _19.cast::<T13_Element>().write(_18);
        }
    }
    return ();
}

/// `alloc::vec::impl-Vec-T-A::push<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f244_push(mut _0: *mut u8, mut _1: T83_Waiter) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T83_Waiter>();
        _7 = f194_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = _2.cast::<*mut u8>().read();
        _9 = f302_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = _2.cast::<*mut u8>().read();
    _12 = f288_slot(_13, _4);
    _12.cast::<T83_Waiter>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::slice::from_raw_parts<wait::table::Waiter>`
pub unsafe fn f245_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T76_RefSlice {
    let mut _2: T76_RefSlice = rt::zeroed();
    let mut _3: T76_RefSlice = rt::zeroed();
    let mut _4: T76_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T76_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T76_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T76_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `alloc::vec::block::impl-Slots-T::as_slice<u64>`
pub unsafe fn f246_as_slice(mut _0: *mut u8) -> T87_RefSlice {
    let mut _1: T87_RefSlice = rt::zeroed();
    let mut _2: T87_RefSlice = rt::zeroed();
    let mut _3: T87_RefSlice = rt::zeroed();
    let mut _4: T87_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _6 = _0.cast::<*mut u8>().read();
    _5 = _6;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _4 = f303_from_raw_parts(_5, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T87_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T87_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T87_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `std::collections::vec_deque::ring::halves<u64>`
pub unsafe fn f247_halves(mut _0: T87_RefSlice, mut _1: usize, mut _2: usize) -> T78_generated_5515cc7a453fbe40 {
    let mut _3: T78_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _4: T87_RefSlice = rt::zeroed();
    let mut _5: T87_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T40_RefSlice = rt::zeroed();
    let mut _8: T40_RefSlice = rt::zeroed();
    let mut _9: T97_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T87_RefSlice = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: T97_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _14: T87_RefSlice = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T87_RefSlice = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T97_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _19: T40_RefSlice = rt::zeroed();
    let mut _20: T40_RefSlice = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    _9 = f304_split_at(_0, _1);
    _4 = _9.f0;
    _5 = _9.f1;
    _10 = f305_len(_5);
    _6 = f306_least(_2, _10);
    {
        let mut storage = core::mem::MaybeUninit::<T97_generated_5515cc7a453fbe40>::uninit();
        _12 = (&raw mut storage).cast::<u8>();
        _13 = f304_split_at(_5, _6);
        _12.cast::<T97_generated_5515cc7a453fbe40>().write(_13);
        _23 = _12.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _21 = _12.cast::<*mut u8>().read();
        _11 = T87_RefSlice { f0: _21, f1: _23 };
        _7 = f307_values(_11);
    }
    {
        let mut storage = core::mem::MaybeUninit::<T97_generated_5515cc7a453fbe40>::uninit();
        _15 = (&raw mut storage).cast::<u8>();
        _16 = _4;
        _17 = rt::Int::sub(_2, _6);
        _18 = f304_split_at(_16, _17);
        _15.cast::<T97_generated_5515cc7a453fbe40>().write(_18);
        _23 = _15.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _21 = _15.cast::<*mut u8>().read();
        _14 = T87_RefSlice { f0: _21, f1: _23 };
        _8 = f307_values(_14);
    }
    _23 = _7.f1;
    _21 = _7.f0;
    _19 = T40_RefSlice { f0: _21, f1: _23 };
    _23 = _8.f1;
    _21 = _8.f0;
    _20 = T40_RefSlice { f0: _21, f1: _23 };
    _3 = T78_generated_5515cc7a453fbe40 { f0: _19, f1: _20 };
    return _3;
}

/// `alloc::alloc::allocate<u64>`
pub unsafe fn f248_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    _3 = f308_checked_size(_0);
    _4 = align_of::<u64>();
    _2 = f309_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `core::slice::slots::clones_in_bulk<u64, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f249_clones_in_bulk() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: T98_MutSlice = rt::zeroed();
    let mut _3: T98_MutSlice = rt::zeroed();
    let mut _4: T40_RefSlice = rt::zeroed();
    let mut _5: T40_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _1 = f310_empty_mut();
    _5 = f311_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T40_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T98_MutSlice { f0: _6, f1: _8 };
    _0 = f312_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>, core::slice::RefSlice<u64>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>>>`
pub unsafe fn f250_replace_with(mut _0: *mut u8, mut _1: T88_closure_1) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: T88_closure_1 = rt::zeroed();
    let mut _5: T20_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T20_Vec>().read();
    _3 = f313_apply(_4, _5);
    _2.cast::<T20_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f251_append_clones(mut _0: *mut u8, mut _1: T40_RefSlice) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T40_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _2 = f314_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T40_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f315_clone_into_spare(_4, _5, _2);
    return ();
}

/// `alloc::vec::block::impl-Slots-T::from_vec<u64>`
pub unsafe fn f252_from_vec(mut _0: T20_Vec) -> T28_Slots {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T28_Slots = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T20_Vec = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T20_Vec>().write(_0);
        _3 = _1.cast::<*mut u8>().read();
        _4 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _6 = _1.cast::<T20_Vec>().read();
        _5 = ();
        _7 = size_of::<T99_Slot>();
        _8 = _3;
        _2 = T28_Slots { f0: _8, f1: _4 };
        return _2;
    }
    rt::unreachable()
}

/// `core::num::nonzero::impl-InnerUsize::number`
pub unsafe fn f253_number(mut _0: T50_InnerUsize) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f0;
    return _1;
}

/// `alloc::vec::block::impl-Slots-T-2::new<u64>`
pub unsafe fn f254_new() -> T28_Slots {
    let mut _0: T28_Slots = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _1 = f99_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _0 = T28_Slots { f0: _2, f1: 0usize };
    return _0;
}

/// `alloc::vec::block::impl-Slots-T-2::capacity<u64>`
pub unsafe fn f255_capacity(mut _0: *mut u8) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    return _1;
}

/// `std::collections::vec_deque::ring::next`
pub unsafe fn f256_next(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = rt::Int::add(_1, 1usize);
    _4 = _3 == _0;
    if _4 {
        _2 = 0usize;
    } else {
        _2 = _3;
    }
    return _2;
}

/// `alloc::vec::block::impl-Slots-T-2::take<u64>`
pub unsafe fn f257_take(mut _0: *mut u8, mut _1: usize) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: T98_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f316_as_mut_slice(_4);
    _5 = _1;
    _9 = _3.f1;
    _7 = _3.f0;
    _9 = rt::Int::sub(_9, _5);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<T99_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _13;
    _2 = f317_take(_6);
    return _2;
}

/// `std::collections::vec_deque::capacity::make_room<u64>`
pub unsafe fn f258_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T28_Slots = rt::zeroed();
    let mut _9: T28_Slots = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T28_Slots = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _18: () = rt::zeroed();
    _7 = _0;
    _6 = f255_capacity(_7);
    _5 = rt::Int::sub(_6, _2);
    _4 = _3 > _5;
    if _4 {
        _12 = f254_new();
        _11 = _0;
        _9 = f318_replace(_11, _12);
        _13 = _1.cast::<usize>().read();
        _8 = f319_grown(_9, _13, _2, _3);
        _14 = _0;
        _18 = f320_drop(_14);
        _14.cast::<T28_Slots>().write(_8);
        _1.cast::<usize>().write(0usize);
    }
    return ();
}

/// `std::collections::vec_deque::ring::position`
pub unsafe fn f259_position(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    _4 = rt::Int::sub(_0, _1);
    _5 = _2 < _4;
    if _5 {
        _3 = rt::Int::add(_1, _2);
    } else {
        _3 = rt::Int::sub(_2, _4);
    }
    return _3;
}

/// `alloc::vec::block::impl-Slots-T::put<u64>`
pub unsafe fn f260_put(mut _0: *mut u8, mut _1: usize, mut _2: u64) -> () {
    let mut _3: T98_MutSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _4 = _0;
    _3 = f316_as_mut_slice(_4);
    _5 = _1;
    _10 = _3.f1;
    _8 = _3.f0;
    _10 = rt::Int::sub(_10, _5);
    _10 = rt::Int::sub(_10, 1usize);
    _14 = _8.cast::<T99_Slot>().wrapping_add(_5).cast::<u8>();
    _6 = _14;
    _7 = f321_put(_6, _2);
    return ();
}

/// `alloc::vec::buffer::least_capacity`
pub unsafe fn f261_least_capacity(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    _2 = _0 == 1usize;
    if _2 {
        _1 = 8usize;
    } else {
        _3 = _0 <= 1024usize;
        if _3 {
            _1 = 4usize;
        } else {
            _1 = 1usize;
        }
    }
    return _1;
}

/// `core::cmp::impl-usize::max`
pub unsafe fn f262_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f263_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T100_Result = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _13: u32 = rt::zeroed();
    _7 = f322_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f265_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `alloc::vec::buffer::allocate_in<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f264_allocate_in(mut _0: *mut u8, mut _1: usize) -> T89_Result {
    let mut _2: T89_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T89_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T89_Result = rt::zeroed();
    let mut _12: T90_AllocError = rt::zeroed();
    let mut _13: T100_Result = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T90_AllocError = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        _4 = f271_dangling_address();
        _8 = core::ptr::without_provenance_mut::<u8>(0usize);
        _7 = _8.with_addr(_4);
        _6 = _7;
        _5 = T89_Result::v0(_6);
        return _5;
    }
    _10 = f323_max_count();
    _9 = _1 > _10;
    if _9 {
        _12 = T90_AllocError {  };
        _11 = T89_Result::v1(_12);
        return _11;
    }
    _15 = size_of::<T81_Slot>();
    _14 = rt::Int::mul(_1, _15);
    _16 = align_of::<T81_Slot>();
    _13 = f324_allocate(_0, _14, _16);
    _23 = rt::Enum::variant_of(&_13);
    match _23 as u32 {
        0 => {
            _17 = rt::field::<_, *mut u8>(&_13, 0, rt::pick(4, 8));
            _18 = _17;
            _2 = T89_Result::v0(_18);
        }
        1 => {
            _19 = rt::field::<_, T90_AllocError>(&_13, 1, rt::pick(4, 8));
            _2 = T89_Result::v1(_19);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::alloc::out_of_memory`
pub unsafe fn f265_out_of_memory() -> T91_generated_7f443bcd057b90f4 {
    let mut _0: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    rt::abort();
    return _0;
}

/// `core::slice::slots::clones_in_bulk<wait::tasks::Slot, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f266_clones_in_bulk() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: T101_MutSlice = rt::zeroed();
    let mut _3: T101_MutSlice = rt::zeroed();
    let mut _4: T69_RefSlice = rt::zeroed();
    let mut _5: T69_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _1 = f325_empty_mut();
    _5 = f326_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T69_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T101_MutSlice { f0: _6, f1: _8 };
    _0 = f327_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone, core::slice::RefSlice<wait::tasks::Slot>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone>>`
pub unsafe fn f267_replace_with(mut _0: *mut u8, mut _1: T92_closure_1) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T38_Vec = rt::zeroed();
    let mut _4: T92_closure_1 = rt::zeroed();
    let mut _5: T38_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T38_Vec>().read();
    _3 = f328_apply(_4, _5);
    _2.cast::<T38_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f268_append_clones(mut _0: *mut u8, mut _1: T69_RefSlice) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T69_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _2 = f329_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T69_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f330_clone_into_spare(_4, _5, _2);
    return ();
}

/// `alloc::vec::buffer::allocate_in<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f269_allocate_in(mut _0: *mut u8, mut _1: usize) -> T89_Result {
    let mut _2: T89_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T89_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T89_Result = rt::zeroed();
    let mut _12: T90_AllocError = rt::zeroed();
    let mut _13: T100_Result = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T90_AllocError = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        _4 = f99_dangling_address();
        _8 = core::ptr::without_provenance_mut::<u8>(0usize);
        _7 = _8.with_addr(_4);
        _6 = _7;
        _5 = T89_Result::v0(_6);
        return _5;
    }
    _10 = f331_max_count();
    _9 = _1 > _10;
    if _9 {
        _12 = T90_AllocError {  };
        _11 = T89_Result::v1(_12);
        return _11;
    }
    _15 = size_of::<u64>();
    _14 = rt::Int::mul(_1, _15);
    _16 = align_of::<u64>();
    _13 = f324_allocate(_0, _14, _16);
    _23 = rt::Enum::variant_of(&_13);
    match _23 as u32 {
        0 => {
            _17 = rt::field::<_, *mut u8>(&_13, 0, rt::pick(4, 8));
            _18 = _17;
            _2 = T89_Result::v0(_18);
        }
        1 => {
            _19 = rt::field::<_, T90_AllocError>(&_13, 1, rt::pick(4, 8));
            _2 = T89_Result::v1(_19);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f270_deref_mut(mut _0: *mut u8) -> T93_MutSlice {
    let mut _1: T93_MutSlice = rt::zeroed();
    let mut _2: T93_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T93_MutSlice = rt::zeroed();
    let mut _6: T93_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f332_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T93_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T93_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T93_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `alloc::vec::buffer::dangling_address<wait::tasks::Slot>`
pub unsafe fn f271_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T81_Slot>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::impl-Vec-T-A::remove_last<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f272_remove_last(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    _8 = _2.cast::<*mut u8>().read();
    _9 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = f196_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<u64>().read();
    return _1;
}

/// `alloc::vec::buffer::grow_to<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f273_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T81_Slot>();
    _6 = align_of::<T81_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<wait::tasks::Slot>`
pub unsafe fn f274_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T81_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `os::lock::RawLock::impl-Drop::drop`
pub unsafe fn f275_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `wait::table::WaitTable::impl-Drop::drop`
pub unsafe fn f276_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0.wrapping_add(40);
    _5 = f164_drop(_1);
    _1 = _0.wrapping_add(rt::pick(52, 64));
    _5 = f333_drop(_1);
    return ();
}

/// `alloc::alloc::LEDGER`
pub static S0_LEDGER: rt::Static<T102_Ledger> = rt::Static::new(unsafe { T102_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
pub unsafe fn f277_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool = rt::zeroed();
    let mut _4: () = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f334_extern_deallocate(_0, _1, _2);
    return ();
}

/// `wait::queue::Queued::impl-Drop::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f278_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f276_drop(_1);
    _1 = _0.wrapping_add(rt::pick(56, 64));
    _5 = f335_drop(_1);
    return ();
}

/// `wait::tasks::Board::impl-Drop::drop`
pub unsafe fn f279_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f336_drop(_1);
    _1 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f335_drop(_1);
    _1 = _0.wrapping_add(rt::pick(28, 56));
    _5 = f79_drop(_1);
    return ();
}

/// `os::lock::word::barge`
pub unsafe fn f280_barge(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    'b0: {
        'l1: loop {
            _3 = _1 != 0usize;
            if _3 {
                _1 = rt::Int::sub(_1, 1usize);
                _4 = 128usize;
                'b2: {
                    'l3: loop {
                        _5 = _4 != 0usize;
                        if _5 {
                            _4 = rt::Int::sub(_4, 1usize);
                            _6 = core::hint::spin_loop();
                        } else {
                            break 'b2;
                        }
                    }
                }
                'b4: {
                    'b5: {
                        _11 = _0;
                        _10 = core::sync::atomic::AtomicU32::from_ptr(_11.cast()).load(core::sync::atomic::Ordering::Acquire);
                        _8 = _10 == 0u32;
                        if _8 {
                        } else {
                            break 'b5;
                        }
                        _9 = f219_try_lock(_0);
                        if _9 {
                        } else {
                            break 'b5;
                        }
                        _7 = true;
                        break 'b4;
                    }
                    _7 = false;
                }
                if _7 {
                    return true;
                }
            } else {
                break 'b0;
            }
        }
    }
    _2 = false;
    return _2;
}

/// `os::lock::word::stand_by`
pub unsafe fn f281_stand_by(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> bool {
    let mut _3: bool = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: u32 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: u32 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    'b0: {
        'l1: loop {
            _4 = _2 != 0usize;
            if _4 {
                _2 = rt::Int::sub(_2, 1usize);
                _8 = _1;
                _7 = core::sync::atomic::AtomicU32::from_ptr(_8.cast()).load(core::sync::atomic::Ordering::Acquire);
                _6 = _7 == 0u32;
                _11 = _0;
                _10 = core::sync::atomic::AtomicU32::from_ptr(_11.cast()).load(core::sync::atomic::Ordering::Acquire);
                _9 = _10 > 1u32;
                _5 = _6 | _9;
                if _5 {
                    return false;
                }
                _12 = _0;
                _13 = rt::wait(_12, 1u32, Some(core::time::Duration::from_nanos(0u64)));
                'b2: {
                    'b3: {
                        _18 = _0;
                        _17 = core::sync::atomic::AtomicU32::from_ptr(_18.cast()).load(core::sync::atomic::Ordering::Acquire);
                        _15 = _17 == 0u32;
                        if _15 {
                        } else {
                            break 'b3;
                        }
                        _16 = f219_try_lock(_0);
                        if _16 {
                        } else {
                            break 'b3;
                        }
                        _14 = true;
                        break 'b2;
                    }
                    _14 = false;
                }
                if _14 {
                    return true;
                }
            } else {
                break 'b0;
            }
        }
    }
    _3 = false;
    return _3;
}

/// `os::lock::queue::enqueue`
pub unsafe fn f282_enqueue(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    _1.cast::<u32>().write(0u32);
    _3 = ();
    _2 = core::sync::atomic::AtomicPtr::<u8>::from_ptr(_0.cast()).swap(_1, core::sync::atomic::Ordering::AcqRel);
    _6 = _2;
    _5 = _6.addr();
    _4 = _5 == 0usize;
    if _4 {
        return ();
    }
    _7 = f337_wait_for(_2);
    _9 = _2;
    _12 = _2;
    _11 = _12.addr();
    _10 = rt::Int::add(_11, 4usize);
    _8 = _9.with_addr(_10);
    _13 = f338_signal(_8);
    return ();
}

/// `os::lock::word::demand`
pub unsafe fn f283_demand(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    'b0: {
        'l1: loop {
            _1 = f339_attempt(_0, 4u32);
            if _1 {
                return ();
            }
        }
    }
    rt::unreachable()
}

/// `os::lock::queue::dequeue`
pub unsafe fn f284_dequeue(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: () = rt::zeroed();
    let mut _15: () = rt::zeroed();
    let mut _16: () = rt::zeroed();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = rt::old(core::sync::atomic::AtomicPtr::<u8>::from_ptr(_0.cast()).compare_exchange(_1, _4, core::sync::atomic::Ordering::AcqRel, core::sync::atomic::Ordering::Acquire));
    _7 = _2;
    _6 = _7.addr();
    _9 = _1;
    _8 = _9.addr();
    _5 = _6 == _8;
    if _5 {
        return ();
    }
    _10 = _1;
    _13 = _1;
    _12 = _13.addr();
    _11 = rt::Int::add(_12, 4usize);
    _3 = _10.with_addr(_11);
    _3.cast::<u32>().write(0u32);
    _14 = ();
    _15 = f338_signal(_1);
    _16 = f337_wait_for(_3);
    return ();
}

/// `os::lock::word::claim`
pub unsafe fn f285_claim(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: () = rt::zeroed();
    'b0: {
        'l1: loop {
            _2 = _1 != 0usize;
            if _2 {
                _1 = rt::Int::sub(_1, 1usize);
                _3 = f339_attempt(_0, 2u32);
                if _3 {
                    return ();
                }
            } else {
                break 'b0;
            }
        }
    }
    _4 = f283_demand(_0);
    return ();
}

/// `core::slice::from_raw_parts_mut<wait::table::Waiter>`
pub unsafe fn f286_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T84_MutSlice {
    let mut _2: T84_MutSlice = rt::zeroed();
    let mut _3: T84_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T84_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T83_Waiter; 0]>();
    _6 = _0;
    _5 = T84_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T84_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T84_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<wait::table::Waiter>`
pub unsafe fn f287_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `alloc::vec::slot<wait::table::Waiter>`
pub unsafe fn f288_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T83_Waiter>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::ops::impl-Drop-for-T::drop<wait::table::Waiter>`
pub unsafe fn f289_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::mem::swapping::swap_values<core::algebra::Element<wait::history::Appends, impl wait::history::impl-Algebra-for-Appends>>`
pub unsafe fn f290_swap_values(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T13_Element = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T13_Element = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _3 = _0;
    _2 = _3.cast::<T13_Element>().read();
    _5 = _1;
    _4 = _5.cast::<T13_Element>().read();
    _0.cast::<T13_Element>().write(_4);
    _6 = ();
    _1.cast::<T13_Element>().write(_2);
    _7 = ();
    return ();
}

/// `core::mem::swapping::swap_bytes`
pub unsafe fn f291_swap_bytes(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: rt::Blob<{ 1 }, { 64 }> = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: *mut u8 = rt::zeroed();
    let mut _22: *mut u8 = rt::zeroed();
    let mut _23: rt::Blob<{ 1 }, { 64 }> = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: () = rt::zeroed();
    let mut _26: () = rt::zeroed();
    let mut _27: bool = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: *mut u8 = rt::zeroed();
    let mut _30: *mut u8 = rt::zeroed();
    let mut _31: rt::Blob<{ 1 }, { 8 }> = rt::zeroed();
    let mut _32: *mut u8 = rt::zeroed();
    let mut _33: *mut u8 = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: usize = rt::zeroed();
    let mut _36: *mut u8 = rt::zeroed();
    let mut _37: *mut u8 = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: usize = rt::zeroed();
    let mut _40: usize = rt::zeroed();
    let mut _41: *mut u8 = rt::zeroed();
    let mut _42: *mut u8 = rt::zeroed();
    let mut _43: rt::Blob<{ 1 }, { 8 }> = rt::zeroed();
    let mut _44: *mut u8 = rt::zeroed();
    let mut _45: () = rt::zeroed();
    let mut _46: () = rt::zeroed();
    let mut _47: bool = rt::zeroed();
    let mut _48: usize = rt::zeroed();
    let mut _49: *mut u8 = rt::zeroed();
    let mut _50: *mut u8 = rt::zeroed();
    let mut _51: rt::Blob<{ 1 }, { 1 }> = rt::zeroed();
    let mut _52: *mut u8 = rt::zeroed();
    let mut _53: *mut u8 = rt::zeroed();
    let mut _54: usize = rt::zeroed();
    let mut _55: usize = rt::zeroed();
    let mut _56: *mut u8 = rt::zeroed();
    let mut _57: *mut u8 = rt::zeroed();
    let mut _58: *mut u8 = rt::zeroed();
    let mut _59: usize = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: *mut u8 = rt::zeroed();
    let mut _62: *mut u8 = rt::zeroed();
    let mut _63: rt::Blob<{ 1 }, { 1 }> = rt::zeroed();
    let mut _64: *mut u8 = rt::zeroed();
    let mut _65: () = rt::zeroed();
    let mut _66: () = rt::zeroed();
    _3 = 0usize;
    _4 = size_of::<rt::Blob<{ 1 }, { 64 }>>();
    'b0: {
        'l1: loop {
            _8 = rt::Int::sub(_2, _3);
            _7 = _8 >= _4;
            if _7 {
                _13 = _0;
                _16 = _0;
                _15 = _16.addr();
                _14 = rt::Int::add(_15, _3);
                _12 = _13.with_addr(_14);
                _9 = _12;
                _18 = _1;
                _21 = _1;
                _20 = _21.addr();
                _19 = rt::Int::add(_20, _3);
                _17 = _18.with_addr(_19);
                _10 = _17;
                _22 = _9;
                _11 = _22.cast::<rt::Blob<{ 1 }, { 64 }>>().read();
                _24 = _10;
                _23 = _24.cast::<rt::Blob<{ 1 }, { 64 }>>().read();
                _9.cast::<rt::Blob<{ 1 }, { 64 }>>().write(_23);
                _25 = ();
                _10.cast::<rt::Blob<{ 1 }, { 64 }>>().write(_11);
                _26 = ();
                _3 = rt::Int::add(_3, _4);
            } else {
                break 'b0;
            }
        }
    }
    _5 = size_of::<rt::Blob<{ 1 }, { 8 }>>();
    'b2: {
        'l3: loop {
            _28 = rt::Int::sub(_2, _3);
            _27 = _28 >= _5;
            if _27 {
                _33 = _0;
                _36 = _0;
                _35 = _36.addr();
                _34 = rt::Int::add(_35, _3);
                _32 = _33.with_addr(_34);
                _29 = _32;
                _38 = _1;
                _41 = _1;
                _40 = _41.addr();
                _39 = rt::Int::add(_40, _3);
                _37 = _38.with_addr(_39);
                _30 = _37;
                _42 = _29;
                _31 = _42.cast::<rt::Blob<{ 1 }, { 8 }>>().read();
                _44 = _30;
                _43 = _44.cast::<rt::Blob<{ 1 }, { 8 }>>().read();
                _29.cast::<rt::Blob<{ 1 }, { 8 }>>().write(_43);
                _45 = ();
                _30.cast::<rt::Blob<{ 1 }, { 8 }>>().write(_31);
                _46 = ();
                _3 = rt::Int::add(_3, _5);
            } else {
                break 'b2;
            }
        }
    }
    _6 = size_of::<rt::Blob<{ 1 }, { 1 }>>();
    'b4: {
        'l5: loop {
            _48 = rt::Int::sub(_2, _3);
            _47 = _48 >= _6;
            if _47 {
                _53 = _0;
                _56 = _0;
                _55 = _56.addr();
                _54 = rt::Int::add(_55, _3);
                _52 = _53.with_addr(_54);
                _49 = _52;
                _58 = _1;
                _61 = _1;
                _60 = _61.addr();
                _59 = rt::Int::add(_60, _3);
                _57 = _58.with_addr(_59);
                _50 = _57;
                _62 = _49;
                _51 = _62.cast::<rt::Blob<{ 1 }, { 1 }>>().read();
                _64 = _50;
                _63 = _64.cast::<rt::Blob<{ 1 }, { 1 }>>().read();
                _49.cast::<rt::Blob<{ 1 }, { 1 }>>().write(_63);
                _65 = ();
                _50.cast::<rt::Blob<{ 1 }, { 1 }>>().write(_51);
                _66 = ();
                _3 = rt::Int::add(_3, _6);
            } else {
                break 'b4;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::dangling_address<wait::ticket::WokenTicket>`
pub unsafe fn f292_dangling_address() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    _1 = align_of::<T72_WokenTicket>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `alloc::vec::buffer::grow_to<wait::ticket::WokenTicket, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f293_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T72_WokenTicket>();
    _6 = align_of::<T72_WokenTicket>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<wait::ticket::WokenTicket>`
pub unsafe fn f294_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T72_WokenTicket>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<wait::ticket::WokenTicket>`
pub unsafe fn f295_split_at_mut(mut _0: T73_MutSlice, mut _1: usize) -> T94_generated_5515cc7a453fbe40 {
    let mut _2: T94_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T73_MutSlice = rt::zeroed();
    let mut _7: T73_MutSlice = rt::zeroed();
    let mut _8: T73_MutSlice = rt::zeroed();
    let mut _9: T73_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f340_element(_3, _1);
    _7 = T73_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T73_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T73_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T73_MutSlice { f0: _12, f1: _14 };
    _2 = T94_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::mem::swap<wait::ticket::WokenTicket>`
pub unsafe fn f296_swap(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _2 = _0;
    _3 = _1;
    _4 = size_of::<T72_WokenTicket>();
    _5 = _4 <= 128usize;
    if _5 {
        _6 = f341_swap_values(_2, _3);
    } else {
        _7 = _2;
        _8 = _3;
        _9 = f291_swap_bytes(_7, _8, _4);
    }
    return ();
}

/// The method 0 of a `dyn` of the trait `#3021f60df3e50959`
pub unsafe fn dyn0(table: *mut u8, a0: *mut u8, a1: T95_generated_f8fa5e1c5000811a) -> () {
    match rt::table(table).id {
        4294967295 => rt::no_unwind(|| { let result = (*a0.cast::<&mut dyn FnMut(u64)>())(a1.f0); result }),
        0 => f342_call_mut(a0, a1),
        _ => rt::abort(),
    }
}

/// `alloc::vec::buffer::allocate_in<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f297_allocate_in(mut _0: *mut u8, mut _1: usize) -> T89_Result {
    let mut _2: T89_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T89_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: T89_Result = rt::zeroed();
    let mut _12: T90_AllocError = rt::zeroed();
    let mut _13: T100_Result = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _19: T90_AllocError = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    _3 = _1 == 0usize;
    if _3 {
        _4 = f242_dangling_address();
        _8 = core::ptr::without_provenance_mut::<u8>(0usize);
        _7 = _8.with_addr(_4);
        _6 = _7;
        _5 = T89_Result::v0(_6);
        return _5;
    }
    _10 = f343_max_count();
    _9 = _1 > _10;
    if _9 {
        _12 = T90_AllocError {  };
        _11 = T89_Result::v1(_12);
        return _11;
    }
    _15 = size_of::<T83_Waiter>();
    _14 = rt::Int::mul(_1, _15);
    _16 = align_of::<T83_Waiter>();
    _13 = f324_allocate(_0, _14, _16);
    _23 = rt::Enum::variant_of(&_13);
    match _23 as u32 {
        0 => {
            _17 = rt::field::<_, *mut u8>(&_13, 0, rt::pick(4, 8));
            _18 = _17;
            _2 = T89_Result::v0(_18);
        }
        1 => {
            _19 = rt::field::<_, T90_AllocError>(&_13, 1, rt::pick(4, 8));
            _2 = T89_Result::v1(_19);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::slice::slots::clones_in_bulk<wait::table::Waiter, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f298_clones_in_bulk() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: T103_MutSlice = rt::zeroed();
    let mut _3: T103_MutSlice = rt::zeroed();
    let mut _4: T76_RefSlice = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _1 = f344_empty_mut();
    _5 = f345_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T76_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T103_MutSlice { f0: _6, f1: _8 };
    _0 = f346_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone, core::slice::RefSlice<wait::table::Waiter>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone>>`
pub unsafe fn f299_replace_with(mut _0: *mut u8, mut _1: T96_closure_1) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: T96_closure_1 = rt::zeroed();
    let mut _5: T9_Vec = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T9_Vec>().read();
    _3 = f347_apply(_4, _5);
    _2.cast::<T9_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f300_append_clones(mut _0: *mut u8, mut _1: T76_RefSlice) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _2 = f348_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T76_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f349_clone_into_spare(_4, _5, _2);
    return ();
}

/// `wait::history::beside`
pub unsafe fn f301_beside(mut _0: T13_Element, mut _1: T13_Element) -> T85_generated_5515cc7a453fbe40 {
    let mut _2: T85_generated_5515cc7a453fbe40 = rt::zeroed();
    _2 = T85_generated_5515cc7a453fbe40 { f0: _0, f1: _1 };
    return _2;
}

/// `alloc::vec::buffer::grow_to<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f302_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T83_Waiter>();
    _6 = align_of::<T83_Waiter>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::slice::from_raw_parts<core::slot::Slot<u64>>`
pub unsafe fn f303_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T87_RefSlice {
    let mut _2: T87_RefSlice = rt::zeroed();
    let mut _3: T87_RefSlice = rt::zeroed();
    let mut _4: T87_RefSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _0;
    _4 = T87_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T87_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T87_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<u64>>`
pub unsafe fn f304_split_at(mut _0: T87_RefSlice, mut _1: usize) -> T97_generated_5515cc7a453fbe40 {
    let mut _2: T97_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T87_RefSlice = rt::zeroed();
    let mut _7: T87_RefSlice = rt::zeroed();
    let mut _8: T87_RefSlice = rt::zeroed();
    let mut _9: T87_RefSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f350_element(_3, _1);
    _7 = T87_RefSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T87_RefSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T87_RefSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T87_RefSlice { f0: _12, f1: _14 };
    _2 = T97_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u64>>`
pub unsafe fn f305_len(mut _0: T87_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `std::collections::vec_deque::ring::least`
pub unsafe fn f306_least(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    _3 = _0 < _1;
    if _3 {
        _2 = _0;
    } else {
        _2 = _1;
    }
    return _2;
}

/// `core::slice::slots::values<u64>`
pub unsafe fn f307_values(mut _0: T87_RefSlice) -> T40_RefSlice {
    let mut _1: T40_RefSlice = rt::zeroed();
    let mut _2: T40_RefSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T40_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T99_Slot>();
    _7 = _3;
    _6 = T40_RefSlice { f0: _7, f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T40_RefSlice { f0: _8, f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T40_RefSlice { f0: _8, f1: _10 };
    return _1;
}

/// `alloc::alloc::checked_size<u64>`
pub unsafe fn f308_checked_size(mut _0: usize) -> usize {
    let mut _1: usize = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _3 = f331_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f265_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<u64>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
pub unsafe fn f309_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T100_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _11: u32 = rt::zeroed();
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f351_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f265_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::slice::views::empty_mut<core::slot::Slot<u64>>`
pub unsafe fn f310_empty_mut() -> T98_MutSlice {
    let mut _0: T98_MutSlice = rt::zeroed();
    let mut _1: T98_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T98_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T99_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T98_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T98_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T98_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<u64>`
pub unsafe fn f311_empty() -> T40_RefSlice {
    let mut _0: T40_RefSlice = rt::zeroed();
    let mut _1: T40_RefSlice = rt::zeroed();
    let mut _2: T104_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _2 = f352_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T40_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T40_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone_in_bulk<u64>`
pub unsafe fn f312_clone_in_bulk(mut _0: T98_MutSlice, mut _1: T40_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T98_MutSlice = rt::zeroed();
    let mut _5: T40_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T40_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T98_MutSlice { f0: _6, f1: _8 };
    _2 = f353_copy_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>, core::slice::RefSlice<u64>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>>>`
pub unsafe fn f313_apply(mut _0: T88_closure_1, mut _1: T20_Vec) -> T20_Vec {
    let mut _2: T20_Vec = rt::zeroed();
    let mut _3: T88_closure_1 = rt::zeroed();
    let mut _4: T105_generated_f8fa5e1c5000811a = rt::zeroed();
    _3 = _0;
    _4 = T105_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f354_call_once(_3, _4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u64>`
pub unsafe fn f314_len(mut _0: T40_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f315_clone_into_spare(mut _0: *mut u8, mut _1: T40_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: T40_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _9 = f355_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _3.cast::<*mut u8>().read();
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T40_RefSlice { f0: _18, f1: _20 };
                _11 = f356_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f196_slot(_14, _15);
                _13.cast::<u64>().write(_11);
                _16 = ();
                _7 = rt::Int::add(_7, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = rt::Int::add(_5, _2);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_17);
    return ();
}

/// `alloc::vec::block::impl-Slots-T-2::as_mut_slice<u64>`
pub unsafe fn f316_as_mut_slice(mut _0: *mut u8) -> T98_MutSlice {
    let mut _1: T98_MutSlice = rt::zeroed();
    let mut _2: T98_MutSlice = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T98_MutSlice = rt::zeroed();
    let mut _5: T98_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    _3 = size_of::<[T99_Slot; 0]>();
    _7 = _0.cast::<*mut u8>().read();
    _6 = _7;
    _8 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f357_from_raw_parts_mut(_6, _8);
    _11 = _5.f1;
    _9 = _5.f0;
    _4 = T98_MutSlice { f0: _9, f1: _11 };
    _11 = _4.f1;
    _9 = _4.f0;
    _2 = T98_MutSlice { f0: _9, f1: _11 };
    _11 = _2.f1;
    _9 = _2.f0;
    _1 = T98_MutSlice { f0: _9, f1: _11 };
    return _1;
}

/// `core::slot::impl-Slot-T-2::take<u64>`
pub unsafe fn f317_take(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    _2 = _0;
    _1 = _2.cast::<u64>().read();
    return _1;
}

/// `core::mem::replace<alloc::vec::block::Slots<u64>>`
pub unsafe fn f318_replace(mut _0: *mut u8, mut _1: T28_Slots) -> T28_Slots {
    let mut _2: T28_Slots = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T28_Slots = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T28_Slots>().read();
    _3.cast::<T28_Slots>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::vec_deque::capacity::grown<u64>`
pub unsafe fn f319_grown(mut _0: T28_Slots, mut _1: usize, mut _2: usize, mut _3: usize) -> T28_Slots {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T28_Slots = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: T28_Slots = rt::zeroed();
    let mut _8: T106_Option = rt::zeroed();
    let mut _9: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T28_Slots = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _20: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T28_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T28_Slots>().write(_0);
        'b0: {
            'b1: {
                _8 = f358_checked_add(_2, _3);
                _20 = rt::Enum::variant_of(&_8);
                match _20 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _6 = rt::field::<_, usize>(&_8, 1, rt::pick(4, 8));
                break 'b0;
            }
            _9 = f265_out_of_memory();
            rt::unreachable();
        }
        _12 = _4;
        _11 = f255_capacity(_12);
        _13 = f359_size_of();
        _10 = f360_next_capacity(_11, _6, _13);
        _7 = f361_with_capacity(_10);
        _14 = _7;
        _15 = _4;
        _16 = f362_move_to(_14, _15, _1, _2);
        _5 = _4.cast::<T28_Slots>().read();
        return _5;
    }
    rt::unreachable()
}

/// `alloc::vec::block::impl-Drop-for-Slots-T::drop<u64>`
pub unsafe fn f320_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _1 = _0;
    _4 = _1.cast::<*mut u8>().read();
    _2 = _4;
    _5 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _3 = f363_deallocate_if_any(_2, _5);
    return ();
}

/// `core::slot::impl-Slot-T::put<u64>`
pub unsafe fn f321_put(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _0;
    _2.cast::<u64>().write(_1);
    _3 = ();
    return ();
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f322_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T100_Result {
    let mut _6: T100_Result = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: T100_Result = rt::zeroed();
    let mut _14: T90_AllocError = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: bool = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: T100_Result = rt::zeroed();
    let mut _19: T90_AllocError = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: T100_Result = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _24: usize = rt::zeroed();
    _8 = _3 > 32768usize;
    _9 = _4 > 32768usize;
    _7 = _8 | _9;
    if _7 {
        _11 = !0usize;
        _10 = rt::Int::shr(_11, 1i32 as u64);
        _12 = _3 > _10;
        if _12 {
            _14 = T90_AllocError {  };
            _13 = T100_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T90_AllocError {  };
                _18 = T100_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f324_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f364_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `alloc::alloc::max_count<wait::tasks::Slot>`
pub unsafe fn f323_max_count() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T81_Slot>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
pub unsafe fn f324_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T100_Result {
    let mut _3: T100_Result = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    _5 = S0_LEDGER.get();
    _4 = _5;
    _3 = f351_take(_1, _2);
    return _3;
}

/// `core::slice::views::empty_mut<core::slot::Slot<wait::tasks::Slot>>`
pub unsafe fn f325_empty_mut() -> T101_MutSlice {
    let mut _0: T101_MutSlice = rt::zeroed();
    let mut _1: T101_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T101_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T107_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T101_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T101_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T101_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<wait::tasks::Slot>`
pub unsafe fn f326_empty() -> T69_RefSlice {
    let mut _0: T69_RefSlice = rt::zeroed();
    let mut _1: T69_RefSlice = rt::zeroed();
    let mut _2: T93_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _2 = f365_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T69_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T69_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `wait::tasks::Slot::impl-Clone::clone_in_bulk`
pub unsafe fn f327_clone_in_bulk(mut _0: T101_MutSlice, mut _1: T69_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    _2 = f366_copy_in_bulk(_0, _1);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone, core::slice::RefSlice<wait::tasks::Slot>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone>>`
pub unsafe fn f328_apply(mut _0: T92_closure_1, mut _1: T38_Vec) -> T38_Vec {
    let mut _2: T38_Vec = rt::zeroed();
    let mut _3: T92_closure_1 = rt::zeroed();
    let mut _4: T108_generated_f8fa5e1c5000811a = rt::zeroed();
    _3 = _0;
    _4 = T108_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f367_call_once(_3, _4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<wait::tasks::Slot>`
pub unsafe fn f329_len(mut _0: T69_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f330_clone_into_spare(mut _0: *mut u8, mut _1: T69_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: T81_Slot = rt::zeroed();
    let mut _12: T69_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _9 = f368_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _3.cast::<*mut u8>().read();
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T69_RefSlice { f0: _18, f1: _20 };
                _11 = f369_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f274_slot(_14, _15);
                _13.cast::<T81_Slot>().write(_11);
                _16 = ();
                _7 = rt::Int::add(_7, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = rt::Int::add(_5, _2);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_17);
    return ();
}

/// `alloc::alloc::max_count<u64>`
pub unsafe fn f331_max_count() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<u64>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `core::slice::from_raw_parts_mut<wait::tasks::Slot>`
pub unsafe fn f332_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T93_MutSlice {
    let mut _2: T93_MutSlice = rt::zeroed();
    let mut _3: T93_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T93_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T81_Slot; 0]>();
    _6 = _0;
    _5 = T93_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T93_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T93_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `wait::history::Ledger::impl-Drop::drop`
pub unsafe fn f333_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _1 = _0;
    _5 = f227_drop(_1);
    return ();
}

/// `global::extern-deallocate`
pub unsafe fn f334_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `std::collections::vec_deque::impl-Drop-for-VecDeque-T::drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f335_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _1 = _0;
    _2 = _1;
    _3 = f370_clear(_2);
    _4 = _0;
    _8 = f320_drop(_4);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<wait::tasks::Slot, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<wait::tasks::Slot>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f336_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T39_Header = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: () = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T11_Global = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _19: () = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _4 = f371_truncate(_3, 0usize);
    _2 = _1.cast::<T39_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T11_Global>().read();
        _5.cast::<T11_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f372_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T11_Global>().read();
        _12.cast::<T11_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f149_drop(_15);
    return ();
}

/// `os::lock::queue::wait_for`
pub unsafe fn f337_wait_for(mut _0: *mut u8) -> () {
    let mut _1: bool = rt::zeroed();
    let mut _2: u32 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    'b0: {
        'l1: loop {
            _3 = _0;
            _2 = core::sync::atomic::AtomicU32::from_ptr(_3.cast()).load(core::sync::atomic::Ordering::Acquire);
            _1 = _2 == 0u32;
            if _1 {
                _4 = _0;
                _5 = rt::wait(_4, 0u32, None);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `os::lock::queue::signal`
pub unsafe fn f338_signal(mut _0: *mut u8) -> () {
    let mut _1: () = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _1 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).store(1u32, core::sync::atomic::Ordering::Release);
    _2 = _0;
    _3 = rt::wake(_2);
    return ();
}

/// `os::lock::word::attempt`
pub unsafe fn f339_attempt(mut _0: *mut u8, mut _1: u32) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: u32 = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: u32 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _3 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).swap(_1, core::sync::atomic::Ordering::AcqRel);
    _5 = _3 == 0u32;
    _6 = _3 == 3u32;
    _4 = _5 | _6;
    if _4 {
        _7 = core::sync::atomic::AtomicU32::from_ptr(_0.cast()).swap(1u32, core::sync::atomic::Ordering::AcqRel);
    } else {
        _8 = _0;
        _9 = rt::wait(_8, _1, None);
    }
    _2 = _4;
    return _2;
}

/// `core::slice::element<wait::ticket::WokenTicket>`
pub unsafe fn f340_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T72_WokenTicket>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::mem::swapping::swap_values<wait::ticket::WokenTicket>`
pub unsafe fn f341_swap_values(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T72_WokenTicket = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T72_WokenTicket = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: () = rt::zeroed();
    let mut _7: () = rt::zeroed();
    _3 = _0;
    _2 = _3.cast::<T72_WokenTicket>().read();
    _5 = _1;
    _4 = _5.cast::<T72_WokenTicket>().read();
    _0.cast::<T72_WokenTicket>().write(_4);
    _6 = ();
    _1.cast::<T72_WokenTicket>().write(_2);
    _7 = ();
    return ();
}

/// `wait::cases::wait_cases::closure-1::FnMut::call_mut`
pub unsafe fn f342_call_mut(mut _0: *mut u8, mut _1: T95_generated_f8fa5e1c5000811a) -> () {
    let mut _2: u64 = rt::zeroed();
    let mut _3: u64 = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: u64 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: u64 = rt::zeroed();
    let mut _11: u64 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    _2 = _1.f0;
    _12 = _0.cast::<*mut u8>().read();
    _4 = _12.cast::<u64>().read();
    _5 = f373_wrapping_add(_2, 1u64);
    _3 = f75_fold(_4, _5);
    _12 = _0.cast::<*mut u8>().read();
    _12.cast::<u64>().write(_3);
    _12 = _0.wrapping_add(rt::pick(4, 8)).cast::<*mut u8>().read();
    _6 = _12;
    _7 = f8_cancel(_6, _2);
    _12 = _0.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
    _9 = _12;
    _8 = f23_wake(_9, _2);
    if _8 {
        _12 = _0.cast::<*mut u8>().read();
        _11 = _12.cast::<u64>().read();
        _10 = f75_fold(_11, 1u64);
        _12 = _0.cast::<*mut u8>().read();
        _12.cast::<u64>().write(_10);
    }
    return ();
}

/// `alloc::alloc::max_count<wait::table::Waiter>`
pub unsafe fn f343_max_count() -> usize {
    let mut _0: usize = rt::zeroed();
    let mut _1: usize = rt::zeroed();
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T83_Waiter>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `core::slice::views::empty_mut<core::slot::Slot<wait::table::Waiter>>`
pub unsafe fn f344_empty_mut() -> T103_MutSlice {
    let mut _0: T103_MutSlice = rt::zeroed();
    let mut _1: T103_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T103_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T109_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T103_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T103_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T103_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<wait::table::Waiter>`
pub unsafe fn f345_empty() -> T76_RefSlice {
    let mut _0: T76_RefSlice = rt::zeroed();
    let mut _1: T76_RefSlice = rt::zeroed();
    let mut _2: T84_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _2 = f374_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T76_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T76_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `wait::table::Waiter::impl-Clone::clone_in_bulk`
pub unsafe fn f346_clone_in_bulk(mut _0: T103_MutSlice, mut _1: T76_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    _2 = f375_copy_in_bulk(_0, _1);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone, core::slice::RefSlice<wait::table::Waiter>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone>>`
pub unsafe fn f347_apply(mut _0: T96_closure_1, mut _1: T9_Vec) -> T9_Vec {
    let mut _2: T9_Vec = rt::zeroed();
    let mut _3: T96_closure_1 = rt::zeroed();
    let mut _4: T110_generated_f8fa5e1c5000811a = rt::zeroed();
    _3 = _0;
    _4 = T110_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f376_call_once(_3, _4);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<wait::table::Waiter>`
pub unsafe fn f348_len(mut _0: T76_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f349_clone_into_spare(mut _0: *mut u8, mut _1: T76_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: () = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: T83_Waiter = rt::zeroed();
    let mut _12: T76_RefSlice = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: () = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: *mut u8 = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _0.wrapping_add(rt::pick(12, 24));
    _9 = f377_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _3.cast::<*mut u8>().read();
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T76_RefSlice { f0: _18, f1: _20 };
                _11 = f378_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f288_slot(_14, _15);
                _13.cast::<T83_Waiter>().write(_11);
                _16 = ();
                _7 = rt::Int::add(_7, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = rt::Int::add(_5, _2);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_17);
    return ();
}

/// `core::slice::element<core::slot::Slot<u64>>`
pub unsafe fn f350_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T99_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::alloc::take`
pub unsafe fn f351_take(mut _0: usize, mut _1: usize) -> T100_Result {
    let mut _2: T100_Result = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: T100_Result = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T100_Result::v0(_5);
        return _4;
    }
    _2 = f379_extern_allocate(_0, _1);
    return _2;
}

/// `core::slice::views::empty_mut<u64>`
pub unsafe fn f352_empty_mut() -> T104_MutSlice {
    let mut _0: T104_MutSlice = rt::zeroed();
    let mut _1: T104_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T104_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u64; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T104_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T104_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T104_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<u64>`
pub unsafe fn f353_copy_in_bulk(mut _0: T98_MutSlice, mut _1: T40_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T87_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _10: T98_MutSlice = rt::zeroed();
    let mut _11: T40_RefSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T87_RefSlice { f0: _13, f1: _15 };
    _4 = f305_len(_5);
    _6 = f314_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f314_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T40_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T98_MutSlice { f0: _13, f1: _15 };
    _12 = f380_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f354_call_once(mut _0: T88_closure_1, mut _1: T105_generated_f8fa5e1c5000811a) -> T20_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: T20_Vec = rt::zeroed();
    let mut _5: T20_Vec = rt::zeroed();
    let mut _6: T40_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T88_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T88_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _2.cast::<*mut u8>().read();
        _6 = T40_RefSlice { f0: _7, f1: _9 };
        _4 = f381_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f355_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<u64>();
        _7 = f382_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f195_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<u64, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f356_clone_at(mut _0: T40_RefSlice, mut _1: usize) -> u64 {
    let mut _2: u64 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _4 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _4);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.cast::<u64>().wrapping_add(_4).cast::<u8>();
    _3 = _11;
    _2 = f383_clone(_3);
    return _2;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u64>>`
pub unsafe fn f357_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T98_MutSlice {
    let mut _2: T98_MutSlice = rt::zeroed();
    let mut _3: T98_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T98_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T99_Slot; 0]>();
    _6 = _0;
    _5 = T98_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T98_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T98_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
pub unsafe fn f358_checked_add(mut _0: usize, mut _1: usize) -> T106_Option {
    let mut _2: T106_Option = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T106_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T106_Option::v1(_5);
    }
    return _2;
}

/// `core::mem::size_of<u64>`
pub unsafe fn f359_size_of() -> usize {
    let mut _0: usize = rt::zeroed();
    _0 = size_of::<u64>();
    return _0;
}

/// `std::collections::vec_deque::capacity::next_capacity`
pub unsafe fn f360_next_capacity(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _5 = _2 == 1usize;
    if _5 {
        _4 = 8usize;
    } else {
        _6 = _2 <= 1024usize;
        if _6 {
            _4 = 4usize;
        } else {
            _4 = 1usize;
        }
    }
    _8 = f384_saturating_add(_0, _0);
    _7 = f262_max(_1, _8);
    _3 = f262_max(_7, _4);
    return _3;
}

/// `alloc::vec::block::impl-Slots-T-2::with_capacity<u64>`
pub unsafe fn f361_with_capacity(mut _0: usize) -> T28_Slots {
    let mut _1: T28_Slots = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    _2 = f248_allocate(_0);
    _3 = size_of::<T99_Slot>();
    _4 = _2;
    _1 = T28_Slots { f0: _4, f1: _0 };
    return _1;
}

/// `std::collections::vec_deque::capacity::move_to<u64>`
pub unsafe fn f362_move_to(mut _0: T28_Slots, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T98_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: T98_MutSlice = rt::zeroed();
    let mut _10: T98_MutSlice = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: T98_MutSlice = rt::zeroed();
    let mut _13: T28_Slots = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _18: () = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T28_Slots>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T28_Slots>().write(_0);
        _7 = _4;
        _6 = f316_as_mut_slice(_7);
        _11 = _1;
        _10 = f316_as_mut_slice(_11);
        _16 = _10.f1;
        _14 = _10.f0;
        _12 = T98_MutSlice { f0: _14, f1: _16 };
        _16 = _6.f1;
        _14 = _6.f0;
        _9 = T98_MutSlice { f0: _14, f1: _16 };
        _5 = f385_move_in(_9, 0usize, 0usize, _12, _2, _3);
        _13 = _4.cast::<T28_Slots>().read();
        _14 = _1;
        _18 = f320_drop(_14);
        _14.cast::<T28_Slots>().write(_13);
        return ();
    }
    rt::unreachable()
}

/// `alloc::vec::block::deallocate_if_any<u64>`
pub unsafe fn f363_deallocate_if_any(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool = rt::zeroed();
    let mut _3: () = rt::zeroed();
    _2 = _1 == 0usize;
    if _2 {
        return ();
    }
    _3 = f386_deallocate(_0, _1);
    return ();
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
pub unsafe fn f364_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T100_Result {
    let mut _5: T100_Result = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    _7 = S0_LEDGER.get();
    _6 = _7;
    _5 = f387_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::slice::views::empty_mut<wait::tasks::Slot>`
pub unsafe fn f365_empty_mut() -> T93_MutSlice {
    let mut _0: T93_MutSlice = rt::zeroed();
    let mut _1: T93_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T93_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T81_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T93_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T93_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T93_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<wait::tasks::Slot>`
pub unsafe fn f366_copy_in_bulk(mut _0: T101_MutSlice, mut _1: T69_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T111_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _10: T101_MutSlice = rt::zeroed();
    let mut _11: T69_RefSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T111_RefSlice { f0: _13, f1: _15 };
    _4 = f388_len(_5);
    _6 = f329_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f329_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T69_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T101_MutSlice { f0: _13, f1: _15 };
    _12 = f389_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f367_call_once(mut _0: T92_closure_1, mut _1: T108_generated_f8fa5e1c5000811a) -> T38_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T38_Vec = rt::zeroed();
    let mut _4: T38_Vec = rt::zeroed();
    let mut _5: T38_Vec = rt::zeroed();
    let mut _6: T69_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T92_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T92_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _2.cast::<*mut u8>().read();
        _6 = T69_RefSlice { f0: _7, f1: _9 };
        _4 = f390_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f368_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T81_Slot>();
        _7 = f382_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f273_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<wait::tasks::Slot, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f369_clone_at(mut _0: T69_RefSlice, mut _1: usize) -> T81_Slot {
    let mut _2: T81_Slot = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _4 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _4);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.cast::<T81_Slot>().wrapping_add(_4).cast::<u8>();
    _3 = _11;
    _2 = f391_clone(_3);
    return _2;
}

/// `std::collections::vec_deque::impl-VecDeque-T-2::clear<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f370_clear(mut _0: *mut u8) -> () {
    let mut _1: T98_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _4: T98_MutSlice = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: () = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    _2 = _0;
    _1 = f316_as_mut_slice(_2);
    _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
    _10 = _1.f1;
    _8 = _1.f0;
    _4 = T98_MutSlice { f0: _8, f1: _10 };
    _7 = f392_drop_range(_4, _5, 0usize, _6);
    _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(0usize);
    _0.wrapping_add(rt::pick(12, 24)).cast::<usize>().write(0usize);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<wait::tasks::Slot>>`
pub unsafe fn f371_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: bool = rt::zeroed();
    let mut _11: bool = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    _7 = _0;
    _2 = _7;
    _3 = f393_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = _2.cast::<*mut u8>().read();
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f274_slot(_5, _6);
                _14 = _12;
                _13 = f394_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f372_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: () = rt::zeroed();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T81_Slot>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T81_Slot>();
    _8 = f216_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
pub unsafe fn f373_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::slice::views::empty_mut<wait::table::Waiter>`
pub unsafe fn f374_empty_mut() -> T84_MutSlice {
    let mut _0: T84_MutSlice = rt::zeroed();
    let mut _1: T84_MutSlice = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T84_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T83_Waiter; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T84_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T84_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T84_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<wait::table::Waiter>`
pub unsafe fn f375_copy_in_bulk(mut _0: T103_MutSlice, mut _1: T76_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _3: bool = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T112_RefSlice = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _10: T103_MutSlice = rt::zeroed();
    let mut _11: T76_RefSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T112_RefSlice { f0: _13, f1: _15 };
    _4 = f395_len(_5);
    _6 = f348_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f348_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T76_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T103_MutSlice { f0: _13, f1: _15 };
    _12 = f396_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f376_call_once(mut _0: T96_closure_1, mut _1: T110_generated_f8fa5e1c5000811a) -> T9_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: T9_Vec = rt::zeroed();
    let mut _5: T9_Vec = rt::zeroed();
    let mut _6: T76_RefSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T96_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T96_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = _2.cast::<*mut u8>().read();
        _6 = T76_RefSlice { f0: _7, f1: _9 };
        _4 = f397_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f377_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T83_Waiter>();
        _7 = f382_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f302_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<wait::table::Waiter, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f378_clone_at(mut _0: T76_RefSlice, mut _1: usize) -> T83_Waiter {
    let mut _2: T83_Waiter = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    _4 = _1;
    _7 = _0.f1;
    _5 = _0.f0;
    _7 = rt::Int::sub(_7, _4);
    _7 = rt::Int::sub(_7, 1usize);
    _11 = _5.cast::<T83_Waiter>().wrapping_add(_4).cast::<u8>();
    _3 = _11;
    _2 = f398_clone(_3);
    return _2;
}

/// `global::extern-allocate`
pub unsafe fn f379_extern_allocate(a: usize, b: usize, ) -> T100_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T100_Result::v1(rt::zeroed()) } else { T100_Result::v0(block) }
}

/// `core::slice::slots::copy_from<u64>`
pub unsafe fn f380_copy_from(mut _0: T98_MutSlice, mut _1: T40_RefSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = size_of::<[u64; 0]>();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _1.f0;
    _6 = _2;
    _7 = _4;
    _9 = size_of::<u64>();
    _8 = rt::Int::mul(_3, _9);
    _10 = core::ptr::copy_nonoverlapping::<u8>(_7, _6, _8);
    return ();
}

/// `alloc::vec::editing::with_clones<u64, alloc::alloc::Global, impl core::clone::impl-Clone-for-T<u64>, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f381_with_clones(mut _0: T20_Vec, mut _1: T40_RefSlice) -> T20_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T20_Vec = rt::zeroed();
    let mut _9: T113_Vec = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T98_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T98_MutSlice = rt::zeroed();
    let mut _20: T98_MutSlice = rt::zeroed();
    let mut _21: T40_RefSlice = rt::zeroed();
    let mut _22: T115_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T20_Vec = rt::zeroed();
    let mut _24: T113_Vec = rt::zeroed();
    let mut _25: T113_Vec = rt::zeroed();
    let mut _26: T20_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T40_RefSlice = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T20_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T113_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f200_len(_7);
                _8 = _2.cast::<T20_Vec>().read();
                _9 = f399_into_slots(_8);
                _5.cast::<T113_Vec>().write(_9);
                _12 = f314_len(_1);
                _11 = _5;
                _13 = f400_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T115_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f401_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T98_MutSlice { f0: _31, f1: _33 };
                    _22 = f402_split_at_mut(_18, _4);
                    _15.cast::<T115_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T40_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = _15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                    _20 = T98_MutSlice { f0: _31, f1: _33 };
                    _14 = f403_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T113_Vec>().read();
                    _23 = f404_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T113_Vec>().read();
                _26 = f405_first_values(_25, _4);
                _6.cast::<T20_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T40_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f251_append_clones(_28, _29);
                _3 = _6.cast::<T20_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f382_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T106_Option = rt::zeroed();
    let mut _7: T91_generated_7f443bcd057b90f4 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _14: u32 = rt::zeroed();
    'b0: {
        'b1: {
            _6 = f358_checked_add(_0, _2);
            _14 = rt::Enum::variant_of(&_6);
            match _14 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = rt::field::<_, usize>(&_6, 1, rt::pick(4, 8));
            break 'b0;
        }
        _7 = f265_out_of_memory();
        rt::unreachable();
    }
    _9 = f384_saturating_add(_1, _1);
    _8 = f262_max(_5, _9);
    _10 = f261_least_capacity(_3);
    _4 = f262_max(_8, _10);
    return _4;
}

/// `core::clone::impl-Clone-for-T::clone<u64>`
pub unsafe fn f383_clone(mut _0: *mut u8) -> u64 {
    let mut _1: u64 = rt::zeroed();
    _1 = _0.cast::<u64>().read();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
pub unsafe fn f384_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize = rt::zeroed();
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `std::collections::vec_deque::ring::move_in<u64>`
pub unsafe fn f385_move_in(mut _0: T98_MutSlice, mut _1: usize, mut _2: usize, mut _3: T98_MutSlice, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: T116_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: T87_RefSlice = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: T87_RefSlice = rt::zeroed();
    let mut _15: bool = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: usize = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: usize = rt::zeroed();
    let mut _23: usize = rt::zeroed();
    let mut _25: T98_MutSlice = rt::zeroed();
    let mut _26: T98_MutSlice = rt::zeroed();
    let mut _27: () = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    _30 = _0.f1;
    _28 = _0.f0;
    _12 = T87_RefSlice { f0: _28, f1: _30 };
    _11 = f305_len(_12);
    _30 = _3.f1;
    _28 = _3.f0;
    _14 = T87_RefSlice { f0: _28, f1: _30 };
    _13 = f305_len(_14);
    _10 = T116_generated_5515cc7a453fbe40 { f0: _11, f1: _13 };
    _7 = _10.f0;
    _8 = _10.f1;
    _9 = 0usize;
    'b0: {
        'l1: loop {
            _15 = _9 < _5;
            if _15 {
                _16 = f259_position(_8, _4, _9);
                _19 = rt::Int::add(_2, _9);
                _17 = f259_position(_7, _1, _19);
                _20 = rt::Int::sub(_5, _9);
                _22 = rt::Int::sub(_8, _16);
                _23 = rt::Int::sub(_7, _17);
                _21 = f306_least(_22, _23);
                _18 = f306_least(_20, _21);
                _30 = _3.f1;
                _28 = _3.f0;
                _26 = T98_MutSlice { f0: _28, f1: _30 };
                _30 = _0.f1;
                _28 = _0.f0;
                _25 = T98_MutSlice { f0: _28, f1: _30 };
                _27 = f406_move_piece(_25, _17, _26, _16, _18);
                _9 = rt::Int::add(_9, _18);
            } else {
                break 'b0;
            }
        }
    }
    _6 = rt::Int::add(_2, _5);
    return _6;
}

/// `alloc::alloc::deallocate<u64>`
pub unsafe fn f386_deallocate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: usize = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: () = rt::zeroed();
    _3 = size_of::<u64>();
    _2 = rt::Int::mul(_1, _3);
    _4 = _0;
    _5 = align_of::<u64>();
    _6 = f407_deallocate_bytes(_4, _2, _5);
    return ();
}

/// `alloc::alloc::resize`
pub unsafe fn f387_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T100_Result {
    let mut _4: T100_Result = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: T100_Result = rt::zeroed();
    _5 = _1 == 0usize;
    if _5 {
        _6 = f351_take(_2, _3);
        return _6;
    }
    _4 = f408_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<wait::tasks::Slot>>`
pub unsafe fn f388_len(mut _0: T111_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<wait::tasks::Slot>`
pub unsafe fn f389_copy_from(mut _0: T101_MutSlice, mut _1: T69_RefSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = size_of::<[T81_Slot; 0]>();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _1.f0;
    _6 = _2;
    _7 = _4;
    _9 = size_of::<T81_Slot>();
    _8 = rt::Int::mul(_3, _9);
    _10 = core::ptr::copy_nonoverlapping::<u8>(_7, _6, _8);
    return ();
}

/// `alloc::vec::editing::with_clones<wait::tasks::Slot, alloc::alloc::Global, impl wait::tasks::Slot::impl-Clone, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f390_with_clones(mut _0: T38_Vec, mut _1: T69_RefSlice) -> T38_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T38_Vec = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T38_Vec = rt::zeroed();
    let mut _9: T117_Vec = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T101_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T101_MutSlice = rt::zeroed();
    let mut _20: T101_MutSlice = rt::zeroed();
    let mut _21: T69_RefSlice = rt::zeroed();
    let mut _22: T119_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T38_Vec = rt::zeroed();
    let mut _24: T117_Vec = rt::zeroed();
    let mut _25: T117_Vec = rt::zeroed();
    let mut _26: T38_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T69_RefSlice = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T38_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T38_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T117_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T38_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f131_len(_7);
                _8 = _2.cast::<T38_Vec>().read();
                _9 = f409_into_slots(_8);
                _5.cast::<T117_Vec>().write(_9);
                _12 = f329_len(_1);
                _11 = _5;
                _13 = f410_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T119_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f411_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T101_MutSlice { f0: _31, f1: _33 };
                    _22 = f412_split_at_mut(_18, _4);
                    _15.cast::<T119_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T69_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = _15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                    _20 = T101_MutSlice { f0: _31, f1: _33 };
                    _14 = f413_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T117_Vec>().read();
                    _23 = f414_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T117_Vec>().read();
                _26 = f415_first_values(_25, _4);
                _6.cast::<T38_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T69_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f268_append_clones(_28, _29);
                _3 = _6.cast::<T38_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `wait::tasks::Slot::impl-Clone::clone`
pub unsafe fn f391_clone(mut _0: *mut u8) -> T81_Slot {
    let mut _1: T81_Slot = rt::zeroed();
    _1 = _0.cast::<T81_Slot>().read();
    return _1;
}

/// `std::collections::vec_deque::editing::drop_range<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f392_drop_range(mut _0: T98_MutSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: T87_RefSlice = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _19: *mut u8 = rt::zeroed();
    _7 = f416_needs_drop();
    _6 = !_7;
    if _6 {
        return ();
    }
    _15 = _0.f1;
    _13 = _0.f0;
    _8 = T87_RefSlice { f0: _13, f1: _15 };
    _4 = f305_len(_8);
    _5 = _2;
    'b0: {
        'l1: loop {
            _9 = _5 < _3;
            if _9 {
                _10 = f259_position(_4, _1, _5);
                _15 = _0.f1;
                _13 = _0.f0;
                _15 = rt::Int::sub(_15, _10);
                _15 = rt::Int::sub(_15, 1usize);
                _19 = _13.cast::<T99_Slot>().wrapping_add(_10).cast::<u8>();
                _11 = _19;
                _12 = f417_clear(_11);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<wait::tasks::Slot>`
pub unsafe fn f393_drops_nothing() -> bool {
    let mut _0: bool = rt::zeroed();
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<wait::tasks::Slot>`
pub unsafe fn f394_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<wait::table::Waiter>>`
pub unsafe fn f395_len(mut _0: T112_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<wait::table::Waiter>`
pub unsafe fn f396_copy_from(mut _0: T103_MutSlice, mut _1: T76_RefSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: () = rt::zeroed();
    _5 = size_of::<[T83_Waiter; 0]>();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _1.f0;
    _6 = _2;
    _7 = _4;
    _9 = size_of::<T83_Waiter>();
    _8 = rt::Int::mul(_3, _9);
    _10 = core::ptr::copy_nonoverlapping::<u8>(_7, _6, _8);
    return ();
}

/// `alloc::vec::editing::with_clones<wait::table::Waiter, alloc::alloc::Global, impl wait::table::Waiter::impl-Clone, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f397_with_clones(mut _0: T9_Vec, mut _1: T76_RefSlice) -> T9_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: T9_Vec = rt::zeroed();
    let mut _9: T120_Vec = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T103_MutSlice = rt::zeroed();
    let mut _17: *mut u8 = rt::zeroed();
    let mut _18: T103_MutSlice = rt::zeroed();
    let mut _20: T103_MutSlice = rt::zeroed();
    let mut _21: T76_RefSlice = rt::zeroed();
    let mut _22: T122_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _23: T9_Vec = rt::zeroed();
    let mut _24: T120_Vec = rt::zeroed();
    let mut _25: T120_Vec = rt::zeroed();
    let mut _26: T9_Vec = rt::zeroed();
    let mut _28: *mut u8 = rt::zeroed();
    let mut _29: T76_RefSlice = rt::zeroed();
    let mut _30: () = rt::zeroed();
    let mut _31: *mut u8 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T9_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T9_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T120_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T9_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f175_len(_7);
                _8 = _2.cast::<T9_Vec>().read();
                _9 = f418_into_slots(_8);
                _5.cast::<T120_Vec>().write(_9);
                _12 = f348_len(_1);
                _11 = _5;
                _13 = f419_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T122_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f420_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T103_MutSlice { f0: _31, f1: _33 };
                    _22 = f421_split_at_mut(_18, _4);
                    _15.cast::<T122_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T76_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = _15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
                    _20 = T103_MutSlice { f0: _31, f1: _33 };
                    _14 = f422_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T120_Vec>().read();
                    _23 = f423_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T120_Vec>().read();
                _26 = f424_first_values(_25, _4);
                _6.cast::<T9_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T76_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f300_append_clones(_28, _29);
                _3 = _6.cast::<T9_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `wait::table::Waiter::impl-Clone::clone`
pub unsafe fn f398_clone(mut _0: *mut u8) -> T83_Waiter {
    let mut _1: T83_Waiter = rt::zeroed();
    _1 = _0.cast::<T83_Waiter>().read();
    return _1;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f399_into_slots(mut _0: T20_Vec) -> T113_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T113_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T21_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T20_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T114_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T20_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T20_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T21_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T20_Vec>().read();
        _10 = ();
        _12 = size_of::<T99_Slot>();
        _14 = _3;
        _13 = T114_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T113_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f400_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f425_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f401_deref_mut(mut _0: *mut u8) -> T98_MutSlice {
    let mut _1: T98_MutSlice = rt::zeroed();
    let mut _2: T98_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T98_MutSlice = rt::zeroed();
    let mut _6: T98_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f357_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T98_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T98_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T98_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u64>>`
pub unsafe fn f402_split_at_mut(mut _0: T98_MutSlice, mut _1: usize) -> T115_generated_5515cc7a453fbe40 {
    let mut _2: T115_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T98_MutSlice = rt::zeroed();
    let mut _7: T98_MutSlice = rt::zeroed();
    let mut _8: T98_MutSlice = rt::zeroed();
    let mut _9: T98_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f350_element(_3, _1);
    _7 = T98_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T98_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T98_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T98_MutSlice { f0: _12, f1: _14 };
    _2 = T115_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<u64, impl core::clone::impl-Clone-for-T<u64>>`
pub unsafe fn f403_clone_in_bulk(mut _0: T98_MutSlice, mut _1: T40_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T98_MutSlice = rt::zeroed();
    let mut _5: T40_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T40_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T98_MutSlice { f0: _6, f1: _8 };
    _2 = f312_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f404_into_values(mut _0: T113_Vec) -> T20_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T20_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T114_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T113_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T21_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T113_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T113_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T114_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T113_Vec>().read();
        _10 = ();
        _12 = size_of::<T99_Slot>();
        _14 = _3;
        _13 = T21_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T20_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f405_first_values(mut _0: T113_Vec, mut _1: usize) -> T20_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T20_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T113_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T113_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T113_Vec>().write(_0);
        _4 = _2;
        _5 = f426_set_slot_count(_4, _1);
        _6 = _2.cast::<T113_Vec>().read();
        _3 = f404_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::vec_deque::ring::move_piece<u64>`
pub unsafe fn f406_move_piece(mut _0: T98_MutSlice, mut _1: usize, mut _2: T98_MutSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T98_MutSlice = rt::zeroed();
    let mut _6: T98_MutSlice = rt::zeroed();
    let mut _8: T98_MutSlice = rt::zeroed();
    let mut _9: T98_MutSlice = rt::zeroed();
    let mut _10: T98_MutSlice = rt::zeroed();
    let mut _11: T98_MutSlice = rt::zeroed();
    let mut _12: () = rt::zeroed();
    let mut _13: *mut u8 = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    _15 = _0.f1;
    _13 = _0.f0;
    _6 = T98_MutSlice { f0: _13, f1: _15 };
    _5 = f427_part(_6, _1, _4);
    _15 = _2.f1;
    _13 = _2.f0;
    _10 = T98_MutSlice { f0: _13, f1: _15 };
    _9 = f427_part(_10, _3, _4);
    _15 = _9.f1;
    _13 = _9.f0;
    _11 = T98_MutSlice { f0: _13, f1: _15 };
    _15 = _5.f1;
    _13 = _5.f0;
    _8 = T98_MutSlice { f0: _13, f1: _15 };
    _12 = f428_move_from(_8, _11);
    return ();
}

/// `alloc::alloc::deallocate_bytes`
pub unsafe fn f407_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f277_give_back(_0, _1, _2);
    return ();
}

/// `global::extern-reallocate`
pub unsafe fn f408_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T100_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T100_Result::v1(rt::zeroed()) } else { T100_Result::v0(block) }
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f409_into_slots(mut _0: T38_Vec) -> T117_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T117_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T39_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T38_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T118_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T38_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T38_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T39_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T38_Vec>().read();
        _10 = ();
        _12 = size_of::<T107_Slot>();
        _14 = _3;
        _13 = T118_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T117_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f410_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f429_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<wait::tasks::Slot>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f411_deref_mut(mut _0: *mut u8) -> T101_MutSlice {
    let mut _1: T101_MutSlice = rt::zeroed();
    let mut _2: T101_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T101_MutSlice = rt::zeroed();
    let mut _6: T101_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f430_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T101_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T101_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T101_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<wait::tasks::Slot>>`
pub unsafe fn f412_split_at_mut(mut _0: T101_MutSlice, mut _1: usize) -> T119_generated_5515cc7a453fbe40 {
    let mut _2: T119_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T101_MutSlice = rt::zeroed();
    let mut _7: T101_MutSlice = rt::zeroed();
    let mut _8: T101_MutSlice = rt::zeroed();
    let mut _9: T101_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f431_element(_3, _1);
    _7 = T101_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T101_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T101_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T101_MutSlice { f0: _12, f1: _14 };
    _2 = T119_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<wait::tasks::Slot, impl wait::tasks::Slot::impl-Clone>`
pub unsafe fn f413_clone_in_bulk(mut _0: T101_MutSlice, mut _1: T69_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T101_MutSlice = rt::zeroed();
    let mut _5: T69_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T69_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T101_MutSlice { f0: _6, f1: _8 };
    _2 = f327_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f414_into_values(mut _0: T117_Vec) -> T38_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T38_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T118_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T117_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T39_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T117_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T117_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T118_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T117_Vec>().read();
        _10 = ();
        _12 = size_of::<T107_Slot>();
        _14 = _3;
        _13 = T39_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T38_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f415_first_values(mut _0: T117_Vec, mut _1: usize) -> T38_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T38_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T117_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T117_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T117_Vec>().write(_0);
        _4 = _2;
        _5 = f432_set_slot_count(_4, _1);
        _6 = _2.cast::<T117_Vec>().read();
        _3 = f414_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::mem::needs_drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f416_needs_drop() -> bool {
    let mut _0: bool = rt::zeroed();
    let mut _1: bool = rt::zeroed();
    _1 = f215_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slot::impl-Slot-T-2::clear<u64, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f417_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: () = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    _1 = _0;
    _3 = _1;
    _2 = f190_drop(_3);
    return ();
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f418_into_slots(mut _0: T9_Vec) -> T120_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T120_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T10_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T9_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T121_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T9_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T9_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T10_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T9_Vec>().read();
        _10 = ();
        _12 = size_of::<T109_Slot>();
        _14 = _3;
        _13 = T121_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T120_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f419_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f433_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<wait::table::Waiter>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f420_deref_mut(mut _0: *mut u8) -> T103_MutSlice {
    let mut _1: T103_MutSlice = rt::zeroed();
    let mut _2: T103_MutSlice = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: T103_MutSlice = rt::zeroed();
    let mut _6: T103_MutSlice = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    _4 = _0;
    _3 = _4;
    _8 = _3.cast::<*mut u8>().read();
    _7 = _8;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = f434_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T103_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T103_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T103_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<wait::table::Waiter>>`
pub unsafe fn f421_split_at_mut(mut _0: T103_MutSlice, mut _1: usize) -> T122_generated_5515cc7a453fbe40 {
    let mut _2: T122_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: T103_MutSlice = rt::zeroed();
    let mut _7: T103_MutSlice = rt::zeroed();
    let mut _8: T103_MutSlice = rt::zeroed();
    let mut _9: T103_MutSlice = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f435_element(_3, _1);
    _7 = T103_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T103_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T103_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T103_MutSlice { f0: _12, f1: _14 };
    _2 = T122_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<wait::table::Waiter, impl wait::table::Waiter::impl-Clone>`
pub unsafe fn f422_clone_in_bulk(mut _0: T103_MutSlice, mut _1: T76_RefSlice) -> bool {
    let mut _2: bool = rt::zeroed();
    let mut _4: T103_MutSlice = rt::zeroed();
    let mut _5: T76_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T76_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T103_MutSlice { f0: _6, f1: _8 };
    _2 = f346_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f423_into_values(mut _0: T120_Vec) -> T9_Vec {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T9_Vec = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T11_Global = rt::zeroed();
    let mut _7: T121_Header = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: () = rt::zeroed();
    let mut _11: T120_Vec = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: T10_Header = rt::zeroed();
    let mut _14: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T120_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T120_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T121_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T11_Global>().read();
        _11 = _1.cast::<T120_Vec>().read();
        _10 = ();
        _12 = size_of::<T109_Slot>();
        _14 = _3;
        _13 = T10_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T9_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f424_first_values(mut _0: T120_Vec, mut _1: usize) -> T9_Vec {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T9_Vec = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: () = rt::zeroed();
    let mut _6: T120_Vec = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T120_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T120_Vec>().write(_0);
        _4 = _2;
        _5 = f436_set_slot_count(_4, _1);
        _6 = _2.cast::<T120_Vec>().read();
        _3 = f423_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f425_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T99_Slot>();
        _7 = f382_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f437_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<u64, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f426_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = _1 < _4;
    if _6 {
        _5 = _1;
    } else {
        _5 = _4;
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    return ();
}

/// `std::collections::vec_deque::ring::part<u64>`
pub unsafe fn f427_part(mut _0: T98_MutSlice, mut _1: usize, mut _2: usize) -> T98_MutSlice {
    let mut _3: T98_MutSlice = rt::zeroed();
    let mut _4: T98_MutSlice = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: T98_MutSlice = rt::zeroed();
    let mut _8: T98_MutSlice = rt::zeroed();
    let mut _9: T115_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _10: T115_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T115_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T115_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _13 = _0.f1;
            _11 = _0.f0;
            _7 = T98_MutSlice { f0: _11, f1: _13 };
            _9 = f402_split_at_mut(_7, _1);
            _6.cast::<T115_generated_5515cc7a453fbe40>().write(_9);
            _13 = _6.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _11 = _6.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read();
            _8 = T98_MutSlice { f0: _11, f1: _13 };
            _10 = f402_split_at_mut(_8, _2);
            _5.cast::<T115_generated_5515cc7a453fbe40>().write(_10);
            _13 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _11 = _5.cast::<*mut u8>().read();
            _4 = T98_MutSlice { f0: _11, f1: _13 };
        }
    }
    _13 = _4.f1;
    _11 = _4.f0;
    _3 = T98_MutSlice { f0: _11, f1: _13 };
    return _3;
}

/// `core::slice::slots::move_from<u64>`
pub unsafe fn f428_move_from(mut _0: T98_MutSlice, mut _1: T98_MutSlice) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: () = rt::zeroed();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T99_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = core::ptr::copy_nonoverlapping::<u8>(_6, _5, _7);
    return ();
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<wait::tasks::Slot>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f429_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T107_Slot>();
        _7 = f382_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f438_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<wait::tasks::Slot>>`
pub unsafe fn f430_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T101_MutSlice {
    let mut _2: T101_MutSlice = rt::zeroed();
    let mut _3: T101_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T101_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T107_Slot; 0]>();
    _6 = _0;
    _5 = T101_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T101_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T101_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<wait::tasks::Slot>>`
pub unsafe fn f431_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T107_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<wait::tasks::Slot, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f432_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = _1 < _4;
    if _6 {
        _5 = _1;
    } else {
        _5 = _4;
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    return ();
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<wait::table::Waiter>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f433_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _4 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T109_Slot>();
        _7 = f382_larger_capacity(_3, _4, _2, _8);
        _10 = _0.cast::<*mut u8>().read();
        _9 = f439_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<wait::table::Waiter>>`
pub unsafe fn f434_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T103_MutSlice {
    let mut _2: T103_MutSlice = rt::zeroed();
    let mut _3: T103_MutSlice = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: T103_MutSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    _4 = size_of::<[T109_Slot; 0]>();
    _6 = _0;
    _5 = T103_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T103_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T103_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<wait::table::Waiter>>`
pub unsafe fn f435_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T109_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<wait::table::Waiter, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f436_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _6 = _1 < _4;
    if _6 {
        _5 = _1;
    } else {
        _5 = _4;
    }
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_5);
    return ();
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f437_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T99_Slot>();
    _6 = align_of::<T99_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<wait::tasks::Slot>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f438_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T107_Slot>();
    _6 = align_of::<T107_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::buffer::grow_to<core::slot::Slot<wait::table::Waiter>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f439_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: *mut u8 = rt::zeroed();
    let mut _8: *mut u8 = rt::zeroed();
    let mut _9: *mut u8 = rt::zeroed();
    let mut _10: T11_Global = rt::zeroed();
    let mut _11: *mut u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: () = rt::zeroed();
    let mut _14: T11_Global = rt::zeroed();
    _5 = size_of::<T109_Slot>();
    _6 = align_of::<T109_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T11_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T11_Global>().read();
        _7.cast::<T11_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f263_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T11_Global>().read();
        _0.cast::<T11_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

