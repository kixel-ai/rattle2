//! Memory that ends just before a page that nobody may touch.

use std::ops::{Deref, DerefMut};

/// A slice right before such a page. Our own code that goes past its end crashes, and the kernel says `EFAULT`.
pub struct Guarded<T: Copy> {
    map: *mut libc::c_void,
    size: usize,
    start: *mut T,
    len: usize,
}

impl<T: Copy> Guarded<T> {
    pub fn new(all: &[T]) -> Guarded<T> {
        // SAFETY: it only asks for a number.
        let page = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).expect("a size");
        let bytes = size_of_val(all);
        let data = bytes.next_multiple_of(page);
        let size = data + page;
        let access = libc::PROT_READ | libc::PROT_WRITE;
        let kind = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS;
        let anywhere = std::ptr::null_mut();
        // SAFETY: it makes a new mapping, which touches no other.
        let map = unsafe { libc::mmap(anywhere, size, access, kind, -1, 0) };
        assert_ne!(map, libc::MAP_FAILED);
        // SAFETY: the last page is within the mapping, and nothing points there.
        let status = unsafe { libc::mprotect(map.byte_add(data), page, libc::PROT_NONE) };
        assert_eq!(status, 0);
        // SAFETY: the values fit before that page. It is aligned for a `T`, whose size is a multiple of its alignment.
        let start = unsafe { map.byte_add(data - bytes) }.cast::<T>();
        // SAFETY: as above, and the two don't overlap.
        unsafe { start.copy_from_nonoverlapping(all.as_ptr(), all.len()) };
        Guarded {
            map,
            size,
            start,
            len: all.len(),
        }
    }
}

impl<T: Copy> Deref for Guarded<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // SAFETY: `new` wrote so many values there, which live as long as this.
        unsafe { std::slice::from_raw_parts(self.start, self.len) }
    }
}

impl<T: Copy> DerefMut for Guarded<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: as for `deref`, and only this owns them.
        unsafe { std::slice::from_raw_parts_mut(self.start, self.len) }
    }
}

impl<T: Copy> Drop for Guarded<T> {
    fn drop(&mut self) {
        // SAFETY: `new` made this mapping, and no reference to it outlives this.
        unsafe { libc::munmap(self.map, self.size) };
    }
}
