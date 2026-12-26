//! The extension module: how CPython finds it, and what it makes as it loads.

use crate::{Class, Made, Obj, Owned, Raised, ffi, pack, raise, str, view};
use std::cell::UnsafeCell;
use std::ffi::{CStr, c_int, c_void};
use std::ptr::null_mut;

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
    /// A static one, with its one argument.
    One(ffi::PyCFunction),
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
            Self::One(it) => (ffi::PyMethodDefPointer { PyCFunction: it }, ffi::METH_O),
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

/// Add an exception to the module, below `base`. `name` has its package.
pub unsafe fn exception(
    module: Obj,
    class: &Class,
    name: &'static CStr,
    docs: &'static CStr,
    base: Obj,
) -> Made<()> {
    // SAFETY: the caller's contract. A class that an import before made stays.
    unsafe {
        if class.object().is_null() {
            let (name, docs) = (name.as_ptr(), docs.as_ptr());
            let made = ffi::PyErr_NewExceptionWithDoc(name, docs, base, null_mut());
            class.publish(Owned::new(made)?);
        }
        add(module, name, class)
    }
}

/// The class of each error that Rust returns, and the one above them all.
pub(crate) static RUST_ERROR: Class = Class::new();

/// The class of the errors that Rust gives, for one whose type has no name.
pub fn rust_error() -> &'static Class {
    &RUST_ERROR
}

/// Add an `enum.IntEnum` to the module with these members, in the order that Rust has them, and with the functions of a table that ends
/// with zeros. `name` has its package.
pub unsafe fn enumeration<const N: usize>(
    module: Obj,
    (class, members): (&Class, &[Class; N]),
    name: &'static CStr,
    docs: &'static CStr,
    variants: [(&CStr, i64); N],
    mut functions: *mut ffi::PyMethodDef,
) -> Made<()> {
    // SAFETY: the caller's contract. An attribute is a new reference.
    unsafe {
        if class.object().is_null() {
            let items = variants.iter().map(|(name, number)| {
                let name = Owned::new(ffi::PyUnicode_FromString(name.as_ptr()))?;
                pack([Ok(name), Owned::new(ffi::PyLong_FromLongLong(*number))])
            });
            let (package, own) = split(name);
            let of = Owned::new(ffi::PyImport_ImportModule(c"enum".as_ptr()))?;
            let of = Owned::new(ffi::PyObject_GetAttrString(of.get(), c"IntEnum".as_ptr()))?;
            let named = Owned::new(ffi::PyDict_New())?;
            let made = [(c"module", str(package)?), (c"qualname", str(own)?)];
            for (name, value) in &made {
                if ffi::PyDict_SetItemString(named.get(), name.as_ptr(), value.get()) != 0 {
                    return Err(Raised);
                }
            }
            let arguments = pack([str(own), pack(items)])?;
            let made = ffi::PyObject_Call(of.get(), arguments.get(), named.get());
            let made = Owned::new(made)?;
            let docs = Owned::new(ffi::PyUnicode_FromString(docs.as_ptr()))?;
            if ffi::PyObject_SetAttrString(made.get(), c"__doc__".as_ptr(), docs.get()) != 0 {
                return Err(Raised);
            }
            while !(*functions).ml_name.is_null() {
                let it = match (*functions).ml_flags & ffi::METH_STATIC {
                    0 => ffi::PyDescr_NewMethod(made.get().cast(), functions),
                    _ => ffi::PyCFunction_NewEx(functions, null_mut(), null_mut()),
                };
                let it = Owned::new(it)?;
                if ffi::PyObject_SetAttrString(made.get(), (*functions).ml_name, it.get()) != 0 {
                    return Err(Raised);
                }
                functions = functions.add(1);
            }
            class.publish(made);
        }
        // Another import may have made the class and not be here yet. The members are those of that class for each.
        for (member, (name, _)) in members.iter().zip(&variants) {
            if member.object().is_null() {
                let it = ffi::PyObject_GetAttrString(class.object(), name.as_ptr());
                member.publish(Owned::new(it)?);
            }
        }
        add(module, name, class)
    }
}

/// The package and the own name in one such as `slab.Cache`.
fn split(name: &'static CStr) -> (&'static str, &'static str) {
    let name = name.to_str().unwrap_or_default();
    name.rsplit_once('.').unwrap_or(("", name))
}

/// Add a class to the module by its own name.
pub(crate) unsafe fn add(module: Obj, name: &'static CStr, class: &Class) -> Made<()> {
    let start = split(name).0.len() + 1;
    // SAFETY: the caller's contract. The end of a C string is one, and this takes no reference.
    unsafe {
        match ffi::PyModule_AddObjectRef(module, name.as_ptr().add(start), class.object()) {
            0 => Ok(()),
            _ => Err(Raised),
        }
    }
}

/// `Py_mod_exec`: make what every extension has, and then with `make` its own classes. The names are those of its `BorrowError` and
/// its `RustError`.
pub unsafe fn executed(
    module: Obj,
    names: [&'static CStr; 2],
    make: impl FnOnce() -> Made<()>,
) -> c_int {
    let all = || {
        // SAFETY: the caller's contract. The classes are of the whole process, so two interpreters can't have them.
        unsafe {
            if ffi::PyInterpreterState_GetID(ffi::PyInterpreterState_Get()) != 0 {
                let message = "it loads only in the main interpreter";
                return Err(raise(ffi::PyExc_ImportError, message));
            }
            view::define()?;
            let docs = c"Rust's borrow checker would refuse this call, which did nothing: the value moved into another or was \
                freed, something still borrows it, or what lent a borrow has changed since.";
            exception(
                module,
                &BORROW_ERROR,
                names[0],
                docs,
                ffi::PyExc_RuntimeError,
            )?;
            let docs = c"A call returned an `Err`, whose value is `error`. A type of error with a name has a class below this.";
            exception(module, &RUST_ERROR, names[1], docs, ffi::PyExc_Exception)?;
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
            m_slots: null_mut(),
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
                value: null_mut(),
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
