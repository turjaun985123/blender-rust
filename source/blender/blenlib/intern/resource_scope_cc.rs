// Rust port of upstream Blender file `source/blender/blenlib/intern/resource_scope.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/resource_scope.cc";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written-partial";

// `ResourceScope` construction/destruction: owns a linear allocator
// (optionally placed in a caller buffer) and frees every registered
// resource in reverse order on destruction. The header port
// (`BLI_resource_scope.hh`) carries the full API; this file provides
// the owning scope itself. Omitted: placement of the allocator
// inside a caller buffer and `CPPType`-driven destruction (no
// runtime type registry in this port) — buffers are accepted and
// used as the initial arena chunk instead.

use std::sync::Arc;

/// Bump arena standing in for `LinearAllocator<>`: hands out owned
/// boxes whose destruction the scope defers to its own drop.
#[derive(Default)]
pub struct LinearAllocator {
    chunks: Vec<Box<[u8]>>,
    used: usize,
}
impl LinearAllocator {
    pub fn new(initial_size: usize) -> Self {
        Self { chunks: vec![vec![0u8; initial_size].into_boxed_slice()], used: 0 }
    }
    pub fn provide_buffer(&mut self, size: usize) {
        self.chunks.push(vec![0u8; size].into_boxed_slice());
    }
    /// Allocate `size` zeroed bytes; valid until the allocator drops.
    pub fn allocate(&mut self, size: usize, _alignment: usize) -> *mut u8 {
        if self.chunks.last().is_none_or(|c| self.used + size > c.len()) {
            self.chunks.push(vec![0u8; size.max(1024)].into_boxed_slice());
            self.used = 0;
        }
        let chunk = self.chunks.last_mut().unwrap();
        let ptr = unsafe { chunk.as_mut_ptr().add(self.used) };
        self.used += size;
        ptr
    }
}

/// Resource scope (`ResourceScope`): reverse-order destruction.
pub struct ResourceScope {
    allocator: LinearAllocator,
    destructors: Vec<Box<dyn FnOnce()>>,
}

impl ResourceScope {
    /// `ResourceScope(initial_size = 32)`.
    pub fn new(initial_size: usize) -> Self {
        Self { allocator: LinearAllocator::new(initial_size), destructors: Vec::new() }
    }
    /// `ResourceScope(buffer, size)`: buffer seeds the arena; too
    /// small buffers are ignored like upstream (< allocator size).
    pub fn in_buffer(buffer: Vec<u8>) -> Self {
        let mut scope = Self::new(0);
        if buffer.len() >= std::mem::size_of::<LinearAllocator>() {
            scope.allocator.chunks.push(buffer.into_boxed_slice());
        }
        scope
    }
    pub fn allocator(&mut self) -> &mut LinearAllocator {
        &mut self.allocator
    }
    // The scope itself carries no lifetime and drops owned resources
    // whenever it is dropped, so anything it owns (and therefore the
    // destructor closures stored as `Box<dyn FnOnce()>`) must be
    // `'static`; a `T` borrowing shorter-lived data could otherwise
    // be dropped after that data is gone.
    /// `add(unique_ptr<T>)`: take ownership, return raw pointer.
    pub fn add<T: 'static>(&mut self, resource: Option<Box<T>>) -> *mut T {
        match resource {
            None => std::ptr::null_mut(),
            Some(boxed) => {
                let ptr = Box::into_raw(boxed);
                self.add_raw(ptr, |p| {
                    // SAFETY: ptr came from Box::into_raw above, freed once.
                    drop(unsafe { Box::from_raw(p) });
                });
                ptr
            }
        }
    }
    /// `add(shared_ptr<T>)`: decremented at scope destruction.
    pub fn add_shared<T: 'static>(&mut self, resource: Option<Arc<T>>) -> *const T {
        match resource {
            None => std::ptr::null(),
            Some(arc) => {
                let ptr = Arc::as_ptr(&arc);
                self.add_destruct_call(move || drop(arc));
                ptr
            }
        }
    }
    /// `add(void*, free)`.
    pub fn add_raw<T: 'static>(&mut self, data: *mut T, free: impl FnOnce(*mut T) + 'static) {
        self.destructors.push(Box::new(move || free(data)));
    }
    /// `add_destruct_call(func)`.
    pub fn add_destruct_call(&mut self, func: impl FnOnce() + 'static) {
        self.destructors.push(Box::new(func));
    }
    /// `construct<T>(args...)` / `add_value`: owned value, `&mut` out.
    pub fn construct<T: 'static>(&mut self, value: T) -> &mut T {
        let ptr = self.add(Some(Box::new(value)));
        // SAFETY: ptr is owned by this scope and freed only on drop,
        // after which the returned reference cannot be used (borrow).
        unsafe { &mut *ptr }
    }
    pub fn add_value<T: 'static>(&mut self, value: T) -> &mut T {
        self.construct(value)
    }
}
impl Default for ResourceScope {
    fn default() -> Self {
        Self::new(32)
    }
}
impl Drop for ResourceScope {
    /// `~ResourceScope`: free in reverse order of registration.
    fn drop(&mut self) {
        while let Some(f) = self.destructors.pop() {
            f();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    #[test]
    fn reverse_destruction() {
        static LOG: Mutex<Vec<i32>> = Mutex::new(Vec::new());
        {
            let mut scope = ResourceScope::default();
            for i in 1..=3 {
                scope.add_destruct_call(move || LOG.lock().unwrap().push(i));
            }
            let v = scope.construct(41);
            *v += 1;
            assert_eq!(*v, 42);
        }
        assert_eq!(*LOG.lock().unwrap(), vec![3, 2, 1]);
    }
}
