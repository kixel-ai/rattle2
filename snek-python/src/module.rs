//! The extension module: how CPython finds it, and what it makes as it loads.

use crate::{Class, Made, Obj, Owned, Raised, ffi, raise, view};
use std::cell::UnsafeCell;
use std::ffi::{CStr, c_int, c_void};

pub(crate) static BORROW_ERROR: Class = Class::new();

/// What CPython takes by a pointer that could write, though it only reads.
#[repr(transparent)]
pub struct Table<T, const N: usize>(UnsafeCell<[T; N]>);

// SAFETY: only CPython has the pointer, and it does the same with its own static tables.
unsafe impl<T, const N: usize> Sync for Table<T, N> {}

impl<T, const N: usize> Table<T, N> {
    pub const fn new(items: [T; N]) -> Self {
        Self(UnsafeCell::new(items))
    }

    pub const fn get(&self) -> *mut T {
        self.0.get().cast()
    }
}

/// How CPython calls a function of the extension.
#[derive(Clone, Copy)]
pub enum Method {
    /// With `self` alone, or nothing.
    Alone(ffi::PyCFunction),
    /// With an array of arguments, and the names of the last ones.
    Fast(ffi::PyCFunctionFastWithKeywords),
}

impl Method {
    /// Its entry in a [`Table`], with its signature and documentation in CPython's own form.
    pub const fn entry(
        self,
        name: &'static CStr,
        documentation: &'static CStr,
        is_static: bool,
    ) -> ffi::PyMethodDef {
        let (function, flags) = match self {
            Self::Alone(it) => (
                ffi::PyMethodDefPointer { PyCFunction: it },
                ffi::METH_NOARGS,
            ),
            Self::Fast(it) => (
                ffi::PyMethodDefPointer {
                    PyCFunctionFastWithKeywords: it,
                },
                ffi::METH_FASTCALL | ffi::METH_KEYWORDS,
            ),
        };
        ffi::PyMethodDef {
            ml_name: name.as_ptr(),
            ml_meth: function,
            ml_flags: if is_static {
                flags | ffi::METH_STATIC
            } else {
                flags
            },
            ml_doc: documentation.as_ptr(),
        }
    }
}

/// Have the classes and members that `__init__.py` passes be those that the calls make values of, in the order that both were
/// written in. `contract` is what the two have to agree on.
pub unsafe fn contract(
    contract: u64,
    classes: &[Class],
    given: *const Obj,
    count: ffi::Py_ssize_t,
) -> Made<()> {
    let count = count.cast_unsigned();
    // SAFETY: the caller's contract: CPython passes `count` arguments.
    unsafe {
        let is_ours = count == classes.len() + 1
            && crate::integer::<u64>(*given, "the contract")? == contract;
        if !is_ours {
            let message = "this extension and its __init__.py are of different versions";
            return Err(raise(ffi::PyExc_ImportError, message));
        }
        for (n, class) in classes.iter().enumerate() {
            class.set(Owned::to(*given.add(n + 1)));
        }
        Ok(())
    }
}

/// Give a class of `__init__.py` the methods in a table that ends with a null name.
pub unsafe fn methods(class: &Class, mut table: *mut ffi::PyMethodDef) -> Made<()> {
    // SAFETY: the caller's contract. The table is `'static`, and what CPython makes of an entry keeps its address.
    unsafe {
        while !(*table).ml_name.is_null() {
            // A function isn't bound to an instance, as a method descriptor is.
            let method = match (*table).ml_flags & ffi::METH_STATIC {
                0 => ffi::PyDescr_NewMethod(class.get(), table),
                _ => ffi::PyCFunction_NewEx(table, std::ptr::null_mut(), std::ptr::null_mut()),
            };
            let method = Owned::new(method)?;
            if ffi::PyObject_SetAttrString(class.object(), (*table).ml_name, method.get()) != 0 {
                return Err(Raised);
            }
            table = table.add(1);
        }
        Ok(())
    }
}

/// Add a class to the module.
pub unsafe fn define(module: Obj, name: &CStr, class: &Class) -> Made<()> {
    // SAFETY: the caller's contract. This one takes no reference.
    match unsafe { ffi::PyModule_AddObjectRef(module, name.as_ptr(), class.object()) } {
        0 => Ok(()),
        _ => Err(Raised),
    }
}

/// `Py_mod_exec`: make what every extension has, and then with `make` its own classes. `name` is that of its `BorrowError`.
pub unsafe fn executed(module: Obj, name: &'static CStr, make: impl FnOnce() -> Made<()>) -> c_int {
    let all = || {
        // SAFETY: the caller's contract. The classes are of the whole process, so two interpreters can't have them.
        unsafe {
            if ffi::PyInterpreterState_GetID(ffi::PyInterpreterState_Get()) != 0 {
                let message = "it loads only in the main interpreter";
                return Err(raise(ffi::PyExc_ImportError, message));
            }
            view::define()?;
            if BORROW_ERROR.object().is_null() {
                let documentation = c"A call broke a rule of Rust's borrows, and did nothing: it wrote to a value that a \
                    memoryview still reads or that another thread uses, or used one that a call took or that was closed.";
                BORROW_ERROR.set(Owned::new(ffi::PyErr_NewExceptionWithDoc(
                    name.as_ptr(),
                    documentation.as_ptr(),
                    ffi::PyExc_RuntimeError,
                    std::ptr::null_mut(),
                ))?);
            }
            define(module, c"BorrowError", &BORROW_ERROR)?;
            make()
        }
    };
    match all() {
        Ok(()) => 0,
        Err(Raised) => -1,
    }
}

pub type Execute = unsafe extern "C" fn(Obj) -> c_int;

/// The module as CPython finds it by `PyInit_`.
#[cfg(not(feature = "abi3t"))]
pub struct Definition(Table<ffi::PyModuleDef, 1>, Table<ffi::PyModuleDef_Slot, 2>);

#[cfg(not(feature = "abi3t"))]
impl Definition {
    pub const fn new(
        name: &'static CStr,
        documentation: &'static CStr,
        functions: *mut ffi::PyMethodDef,
        execute: Execute,
    ) -> Self {
        let definition = ffi::PyModuleDef {
            m_base: ffi::PyModuleDef_HEAD_INIT,
            m_name: name.as_ptr(),
            m_doc: documentation.as_ptr(),
            m_size: 0,
            m_methods: functions,
            m_slots: std::ptr::null_mut(),
            m_traverse: None,
            m_clear: None,
            m_free: None,
        };
        let slots = [
            ffi::PyModuleDef_Slot {
                slot: ffi::Py_mod_exec,
                value: execute as *mut c_void,
            },
            ffi::PyModuleDef_Slot {
                slot: 0,
                value: std::ptr::null_mut(),
            },
        ];
        Self(Table::new([definition]), Table::new(slots))
    }
}

/// What `PyInit_` returns.
#[cfg(not(feature = "abi3t"))]
pub unsafe fn init(definition: &'static Definition) -> Obj {
    let made = definition.0.get();
    // SAFETY: CPython calls `PyInit_` attached, one at a time.
    unsafe {
        (*made).m_slots = definition.1.get();
        ffi::PyModuleDef_Init(made)
    }
}

/// The module as CPython finds it by `PyModExport_`, from 3.15 on.
#[cfg(feature = "abi3t")]
pub struct Export(Table<ffi::PySlot, 8>);

#[cfg(feature = "abi3t")]
impl Export {
    /// It leaves the GIL off, and says so.
    pub const fn new(
        name: &'static CStr,
        documentation: &'static CStr,
        functions: *mut ffi::PyMethodDef,
        execute: Execute,
    ) -> Self {
        /// CPython refuses to load it if it has another ABI.
        static ABI: Table<ffi::PyABIInfo, 1> = Table::new([ffi::PyABIInfo {
            abiinfo_major_version: 1,
            abiinfo_minor_version: 0,
            flags: ffi::PyABIInfo_STABLE | ffi::PyABIInfo_FREETHREADING_AGNOSTIC,
            build_version: 0x030f_0000,
            abi_version: 0x030f_0000,
        }]);
        // SAFETY: a function isn't null.
        let execute = unsafe { ffi::PySlot_FUNC(ffi::Py_mod_exec, execute as *mut c_void) };
        Self(Table::new([
            ffi::PySlot_STATIC_DATA(ffi::Py_mod_abi, ABI.get().cast()),
            ffi::PySlot_STATIC_DATA(ffi::Py_mod_name, name.as_ptr().cast_mut().cast()),
            ffi::PySlot_STATIC_DATA(ffi::Py_mod_doc, documentation.as_ptr().cast_mut().cast()),
            ffi::PySlot_STATIC_DATA(ffi::Py_mod_methods, functions.cast()),
            execute,
            ffi::PySlot_DATA(
                ffi::Py_mod_multiple_interpreters,
                ffi::Py_MOD_MULTIPLE_INTERPRETERS_NOT_SUPPORTED,
            ),
            ffi::PySlot_DATA(ffi::Py_mod_gil, ffi::Py_MOD_GIL_NOT_USED),
            ffi::PySlot_END(),
        ]))
    }

    /// What `PyModExport_` returns.
    pub const fn get(&'static self) -> *mut ffi::PySlot {
        self.0.get()
    }
}
