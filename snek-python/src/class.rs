//! The classes of Rust's types. One that crosses by value has a class whose instances each are a value. Any other has two: a `T`
//! owns a value, and a `TRef`, which every `T` is too, may borrow one. `Bytes` also has a `BytesMut`, a `&mut [u8]`.

use crate::module::add;
use crate::{Made, Obj, Object, Owned, Raised, Ref, ffi, none, raise, refused, unexpected};
use std::ffi::{CStr, c_int, c_ulong, c_void};
use std::sync::atomic::{AtomicPtr, Ordering};

/// A class of this process, or a member of one, once there is one. It is never freed.
pub struct Class(AtomicPtr<ffi::PyObject>);

impl Default for Class {
    fn default() -> Self {
        Self::new()
    }
}

impl Class {
    pub const fn new() -> Self {
        Self(AtomicPtr::new(std::ptr::null_mut()))
    }

    #[inline(always)]
    pub fn object(&self) -> Obj {
        self.0.load(Ordering::Acquire)
    }

    #[inline(always)]
    pub fn get(&self) -> *mut ffi::PyTypeObject {
        self.object().cast()
    }

    /// Have this be `object`, unless another import, which may run at the same time, was first. It never changes after that. No lock
    /// would do: what makes a class may run Python, for which the thread that waits would have to detach.
    pub(crate) fn publish(&self, object: Owned) {
        let (new, null) = (object.get(), std::ptr::null_mut());
        if (self.0)
            .compare_exchange(null, new, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            // This has the reference now.
            object.give();
        }
    }
}

/// The classes of a type whose values stay Rust's.
#[derive(Default)]
pub struct Classes {
    own: Class,
    pub(crate) lent: Class,
    pub(crate) changing: Class,
}

impl Classes {
    pub const fn new() -> Self {
        let [own, lent, changing] = [const { Class::new() }; 3];
        Self {
            own,
            lent,
            changing,
        }
    }
}

/// Such a type, for what is the same for all.
pub trait Handle: 'static {
    type Value: Send + 'static;
    const NAME: &'static str;
    /// Whether its drop runs no code of a crate, so that no thread can wait in it.
    const IS_LEAF: bool;
    fn classes() -> &'static Classes;
}

/// What an instance of those has, which never changes: a borrow, or the handle that it owns as [`Ref::owned`] has it, and what has
/// to stay for the borrow, if anything does.
struct Held {
    borrow: Ref,
    lender: Option<Owned>,
}

/// An instance's class.
#[inline(always)]
unsafe fn of(object: Obj) -> *mut ffi::PyTypeObject {
    // SAFETY: the caller's contract.
    unsafe { ffi::Py_TYPE(object) }
}

/// The class that an instance has its data from: its own, or the base that this module gave that.
unsafe fn defining(object: Obj) -> *mut ffi::PyTypeObject {
    // SAFETY: the caller's contract. Each class here is right below `object` or a class that is, and Python can't make an instance of
    // one of its own below them.
    unsafe {
        let class = of(object);
        let base = ffi::PyType_GetSlot(class, ffi::Py_tp_base);
        match base == (&raw mut ffi::PyBaseObject_Type).cast() {
            true => class,
            false => base.cast(),
        }
    }
}

/// Where the data of an instance starts, which it has from `class`, itself or a base of its own: behind its header, whose size the
/// stable ABI fixes where there is a GIL. Without one, only the interpreter knows. It is aligned for a handle, and may not be for
/// each `T`.
#[cfg(not(feature = "abi3t"))]
#[inline(always)]
pub(crate) unsafe fn data<T>(object: Obj, _: &Class) -> *mut T {
    // SAFETY: the caller's contract. `make` left room for a `T` there.
    unsafe { object.add(1).cast() }
}

#[cfg(feature = "abi3t")]
#[inline(always)]
pub(crate) unsafe fn data<T>(object: Obj, class: &Class) -> *mut T {
    // SAFETY: the caller's contract. `make` had that class ask for room for a `T`.
    unsafe { ffi::PyObject_GetTypeData(object, class.get()).cast() }
}

/// The same of any instance that has a [`Held`], whatever handle it is of.
unsafe fn any_held(object: Obj) -> *mut Held {
    // SAFETY: the caller's contract.
    unsafe {
        // Only `abi3t` reads the class.
        let class = match cfg!(feature = "abi3t") {
            true => defining(object),
            false => std::ptr::null_mut(),
        };
        data(object, &Class(AtomicPtr::new(class.cast())))
    }
}

/// The size that a class says of its instances: of all, or for `abi3t` of its data alone, as a negative number.
const fn size<T>() -> c_int {
    #[cfg(not(feature = "abi3t"))]
    let size = (size_of::<ffi::PyObject>() + size_of::<T>()) as c_int;
    #[cfg(feature = "abi3t")]
    let size = -(size_of::<T>() as c_int);
    size
}

/// What the generated code says of a class.
pub struct Spec<'a> {
    /// With its package.
    pub name: &'static CStr,
    pub docs: &'static CStr,
    pub methods: *mut ffi::PyMethodDef,
    pub slots: &'a [ffi::PyType_Slot],
}

pub const fn slot(slot: c_int, function: *mut c_void) -> ffi::PyType_Slot {
    ffi::PyType_Slot {
        slot,
        pfunc: function,
    }
}

/// Make a class unless an import before has, with room for the data that `size` says, or with that of its `base`, and with `more`
/// flags than each has.
unsafe fn make(
    class: &Class,
    spec: &Spec,
    base: Option<&Class>,
    (size, more): (c_int, c_ulong),
    dealloc: ffi::destructor,
) -> Made<()> {
    if !class.object().is_null() {
        return Ok(());
    }
    let mut all = vec![
        slot(ffi::Py_tp_dealloc, dealloc as *mut c_void),
        slot(ffi::Py_tp_methods, spec.methods.cast()),
        slot(ffi::Py_tp_doc, spec.docs.as_ptr().cast_mut().cast()),
    ];
    all.extend(spec.slots);
    all.push(slot(0, std::ptr::null_mut()));
    // Only Rust makes an instance, and nothing gives the class another method.
    let flags = ffi::Py_TPFLAGS_DEFAULT
        | ffi::Py_TPFLAGS_DISALLOW_INSTANTIATION
        | ffi::Py_TPFLAGS_IMMUTABLETYPE
        | more;
    let mut raw = ffi::PyType_Spec {
        name: spec.name.as_ptr(),
        basicsize: size,
        itemsize: 0,
        flags: u32::try_from(flags).map_err(|_| Raised)?,
        slots: all.as_mut_ptr(),
    };
    let base = base.map_or(&raw mut ffi::PyBaseObject_Type, Class::get);
    // SAFETY: the caller's contract. CPython copies the spec and its slots, and what those point to is `'static`.
    class.publish(unsafe { Owned::new(ffi::PyType_FromSpecWithBases(&mut raw, base.cast())) }?);
    Ok(())
}

/// Make a class for the runtime alone.
pub(crate) unsafe fn hidden<T>(class: &Class, spec: &Spec, dealloc: ffi::destructor) -> Made<()> {
    // SAFETY: the caller's contract.
    unsafe { make(class, spec, None, (size::<T>(), 0), dealloc) }
}

/// Make the classes of `H`, whose own is below that of its borrow.
pub unsafe fn handles<H: Handle>(
    module: Obj,
    own: &Spec,
    lent: &Spec,
    changing: Option<&Spec>,
) -> Made<()> {
    let classes = H::classes();
    // SAFETY: the caller's contract. An owned value has the data of its base.
    unsafe {
        let held = size::<Held>();
        let is_base = ffi::Py_TPFLAGS_BASETYPE;
        make(&classes.lent, lent, None, (held, is_base), drop_borrow)?;
        make(
            &classes.own,
            own,
            Some(&classes.lent),
            (0, 0),
            drop_own::<H>,
        )?;
        add(module, lent.name, &classes.lent)?;
        add(module, own.name, &classes.own)?;
        if let Some(it) = changing {
            make(&classes.changing, it, None, (held, 0), drop_borrow)?;
            add(module, it.name, &classes.changing)?;
        }
    }
    Ok(())
}

/// Make a class whose instances each are a plain value, which has no memory and no drop. Each use copies it, as if the thread that
/// made it had sent that copy, so it needs no `Sync`.
pub unsafe fn plains<T: Send + 'static>(module: Obj, class: &Class, spec: &Spec) -> Made<()> {
    // SAFETY: the caller's contract.
    unsafe {
        make(class, spec, None, (size::<T>(), 0), drop_plain)?;
        add(module, spec.name, class)
    }
}

/// Free an instance whose data has dropped, and its reference to its class.
pub(crate) unsafe fn release(object: Obj) {
    // SAFETY: the caller's contract: `object` is being deallocated, and is of a heap type that `PyType_GenericAlloc` made it of.
    unsafe {
        let class = of(object);
        let free = ffi::PyType_GetSlot(class, ffi::Py_tp_free);
        let free: ffi::freefunc = std::mem::transmute(free);
        free(object.cast());
        ffi::Py_DecRef(class.cast());
    }
}

unsafe extern "C" fn drop_plain(object: Obj) {
    // SAFETY: CPython calls this attached, once.
    unsafe { release(object) }
}

unsafe extern "C" fn drop_borrow(object: Obj) {
    // SAFETY: CPython calls this attached, once, as nothing else has the instance.
    unsafe {
        drop(any_held(object).read());
        release(object);
    }
}

unsafe extern "C" fn drop_own<H: Handle>(object: Obj) {
    // SAFETY: as above. So no call uses the handle, and no borrow or memoryview is left that needs it.
    unsafe {
        let handle = data::<Held>(object, &H::classes().lent).read().borrow.ptr;
        end::<H>(|| Object::<H::Value>::free(handle));
        release(object);
    }
}

/// Run what drops a value, which may be the crate's own code, and wait for a thread that wants the GIL.
unsafe fn end<H: Handle>(body: impl FnOnce()) {
    match H::IS_LEAF {
        true => body(),
        // SAFETY: the caller's contract.
        false => unsafe { crate::detached(body) },
    }
}

/// `free`, which drops the value now. The handle stays until the instance goes, so each later use fails as one of a value that has
/// moved.
pub unsafe extern "C" fn free<H: Handle>(object: Obj, _: Obj) -> Obj {
    crate::called(|| {
        // SAFETY: CPython calls this attached, for an instance of the class that has it as a method, which owns its value.
        unsafe {
            let handle = held(object, &H::classes().lent).ptr;
            let mut freed = Ok(());
            end::<H>(|| freed = Object::<H::Value>::close(handle, "free"));
            freed.map_err(|it| refused(&format!("{}.free", H::NAME), it))?;
            none()
        }
    })
}

/// A handle that no instance has yet, freed unless one gets it. Null is none.
pub struct Fresh<H: Handle>(*const c_void, std::marker::PhantomData<H>);

impl<H: Handle> Fresh<H> {
    pub fn new(handle: *const c_void) -> Self {
        Self(handle, std::marker::PhantomData)
    }

    /// An instance that owns it, or `None`.
    pub unsafe fn give(mut self) -> Made<Owned> {
        // SAFETY: the caller's contract. The data has no value yet.
        unsafe {
            if self.0.is_null() {
                return none();
            }
            let classes = H::classes();
            let object = Owned::new(ffi::PyType_GenericAlloc(classes.own.get(), 0))?;
            data::<Held>(object.get(), &classes.lent).write(Held {
                borrow: Ref::owned(std::mem::replace(&mut self.0, std::ptr::null())),
                lender: None,
            });
            Ok(object)
        }
    }
}

impl<H: Handle> Drop for Fresh<H> {
    fn drop(&mut self) {
        // SAFETY: it is null, or nothing else has it.
        unsafe { Object::<H::Value>::free(self.0) }
    }
}

/// An instance that borrows as `borrow` does, or `None`: a `TRef`, or for a `&mut` a `TMut`. `lender` is the argument that lent it,
/// itself a `T`, a `TRef` or a `TMut`, or null if none did.
pub unsafe fn lent<H: Handle>(borrow: Ref, is_mut: bool, lender: Obj) -> Made<Owned> {
    let class = match is_mut {
        true => &H::classes().changing,
        false => &H::classes().lent,
    };
    // SAFETY: the caller's contract.
    unsafe {
        if borrow.is_none() {
            return none();
        }
        let is_some = !lender.is_null() && lender != ffi::Py_None();
        lending(class, borrow, is_some.then(|| keeper(lender)))
    }
}

/// An instance of `class` that borrows, for which `lender` stays.
pub(crate) unsafe fn lending(class: &Class, borrow: Ref, lender: Option<Owned>) -> Made<Owned> {
    // SAFETY: the caller's contract. The data has no value yet.
    unsafe {
        let object = Owned::new(ffi::PyType_GenericAlloc(class.get(), 0))?;
        data::<Held>(object.get(), class).write(Held { borrow, lender });
        Ok(object)
    }
}

/// What has to stay for a borrow of this instance: of one that borrows itself, its own lender.
pub(crate) unsafe fn keeper(object: Obj) -> Owned {
    // SAFETY: the caller's contract.
    unsafe {
        let lender = (*any_held(object)).lender.as_ref();
        Owned::to(lender.map_or(object, Owned::get))
    }
}

/// The borrow that an instance is, which has it from `class`.
#[inline(always)]
pub(crate) unsafe fn held(object: Obj, class: &Class) -> Ref {
    // SAFETY: the caller's contract.
    unsafe { (*data::<Held>(object, class)).borrow }
}

/// The handle of a `T`, for a call that moves the value out, changes it or keeps it borrowed.
#[inline(always)]
pub unsafe fn owned<H: Handle>(object: Obj, at: &str) -> Made<*const c_void> {
    let classes = H::classes();
    // SAFETY: the caller's contract. An owned value has the data of its base.
    unsafe {
        match of(object) == classes.own.get() {
            true => Ok(held(object, &classes.lent).ptr),
            false => Err(unexpected(at, H::NAME, object)),
        }
    }
}

/// The borrow of a `T` or a `TRef`, for a call that takes a `&T`.
#[inline(always)]
pub unsafe fn borrowed<H: Handle>(object: Obj, at: &str) -> Made<Ref> {
    let classes = H::classes();
    // SAFETY: the caller's contract.
    unsafe {
        let class = of(object);
        match class == classes.own.get() || class == classes.lent.get() {
            true => Ok(held(object, &classes.lent)),
            false => Err(unexpected(at, &format!("{0} or {0}Ref", H::NAME), object)),
        }
    }
}

/// The borrow of a `BytesMut`.
pub unsafe fn changing<H: Handle>(object: Obj, at: &str) -> Made<Ref> {
    let class = &H::classes().changing;
    // SAFETY: the caller's contract.
    unsafe {
        match of(object) == class.get() {
            true => Ok(held(object, class)),
            false => Err(unexpected(at, &format!("{}Mut", H::NAME), object)),
        }
    }
}

/// A new instance of a class of [`plains`], which is this value.
pub unsafe fn value<T: Send + 'static>(class: &Class, value: T) -> Made<Owned> {
    // SAFETY: the caller's contract.
    unsafe {
        let object = Owned::new(ffi::PyType_GenericAlloc(class.get(), 0))?;
        data::<T>(object.get(), class).write_unaligned(value);
        Ok(object)
    }
}

/// The value that an instance of `class` is.
#[inline(always)]
pub unsafe fn take<T: Send + 'static>(object: Obj, class: &Class, name: &str, at: &str) -> Made<T> {
    // SAFETY: the caller's contract. Nothing writes to it after `value` did, and a plain one may be there twice.
    unsafe {
        match of(object) == class.get() {
            true => Ok(data::<T>(object, class).read_unaligned()),
            false => Err(unexpected(at, name, object)),
        }
    }
}

/// `==` and `!=`, as `equal` says of two of one class, or of a `T` and a `TRef`. Python tries the other's for any other two, and
/// then says that they differ. Of a type that Rust doesn't compare, two are never told apart by accident.
pub unsafe fn compared(
    object: Obj,
    other: Obj,
    operation: c_int,
    equal: Option<fn(Obj, Obj) -> Made<bool>>,
) -> Obj {
    crate::called(|| {
        // SAFETY: CPython calls this attached, with an instance of the class that has it.
        unsafe {
            if defining(object) != defining(other) || !matches!(operation, ffi::Py_EQ | ffi::Py_NE)
            {
                return Ok(Owned::to(ffi::Py_NotImplemented()));
            }
            let Some(equal) = equal else {
                let kind = crate::kind(object);
                let message = format!(
                    "two of {kind} can't be compared, as Rust has no `==` for them that Python could use"
                );
                return Err(raise(ffi::PyExc_TypeError, &message));
            };
            let is_equal = equal(object, other)?;
            Owned::new(ffi::PyBool_FromLong(
                (is_equal == (operation == ffi::Py_EQ)).into(),
            ))
        }
    })
}

/// `hash()`, for which -1 says that it failed.
pub unsafe fn hashed(hash: Made<u64>) -> ffi::Py_hash_t {
    match hash {
        Ok(it) => match it as ffi::Py_hash_t {
            -1 => -2,
            it => it,
        },
        Err(Raised) => -1,
    }
}
