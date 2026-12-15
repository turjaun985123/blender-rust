// Rust port of upstream Blender file `source/blender/blenlib/BLI_resource_scope.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_resource_scope.hh";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written-partial";

// `ResourceScope`: owns resources and destructs them in reverse
// order; allocation goes through a linear allocator it may own or
// borrow. Omitted: `allocate_owned(const CPPType&)` (runtime type
// registry) and placement inside a caller buffer (accepted as an
// initial arena chunk instead). `destruct_ptr<T>` = `Box<T>` here.

use std::sync::Arc;

/// Bump arena (`LinearAllocator<>`): chunks freed with the scope.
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
    /// Zeroed bytes valid until the allocator is dropped.
    pub fn allocate(&mut self, size: usize, _alignment: usize) -> *mut u8 {
        if self.chunks.last().is_none_or(|c| self.used + size > c.len()) {
            self.chunks.push(vec![0u8; size.max(1024)].into_boxed_slice());
            self.used = 0;
        }
        let chunk = self.chunks.last_mut().unwrap();
        // SAFETY: used+size fits the chunk by the check above.
        let ptr = unsafe { chunk.as_mut_ptr().add(self.used) };
        self.used += size;
        ptr
    }
    /// `construct<T>` in the arena (destruction is the caller's /
    /// scope's job, as with `destruct_ptr`).
    pub fn construct<T>(&mut self, value: T) -> *mut T {
        let ptr = self.allocate(
            std::mem::size_of::<T>().max(1),
            std::mem::align_of::<T>(),
        ) as *mut T;
        // SAFETY: arena memory is uninitialized and large enough;
        // alignment is best-effort for over-aligned T (documented
        // limitation of this port).
        unsafe { ptr.write(value) };
        ptr
    }
}

/// Owning scope (`ResourceScope`, non-movable upstream; `Pin` is
/// unnecessary here since destructors capture their own pointers).
pub struct ResourceScope {
    allocator: LinearAllocator,
    // Destructors run at scope drop, which may be arbitrarily late,
    // so everything they capture must be `'static` (see the `T:
    // 'static` bounds on the `add*`/`construct` methods below).
    destructors: Vec<Box<dyn FnOnce() + 'static>>,
}
impl ResourceScope {
    /// `ResourceScope(initial_size = 32)`.
    pub fn new(initial_size: usize) -> Self {
        Self { allocator: LinearAllocator::new(initial_size), destructors: Vec::new() }
    }
    /// `ResourceScope(buffer, size)` / `AlignedBuffer` form.
    pub fn in_buffer(buffer: Vec<u8>) -> Self {
        let mut scope = Self::new(0);
        if buffer.len() >= std::mem::size_of::<LinearAllocator>() {
            scope.allocator.chunks.push(buffer.into_boxed_slice());
        }
        scope
    }
    /// `ResourceScope(LinearAllocator&)`: takes the allocator over
    /// (borrowing it would need a lifetime parameter upstream hides
    /// in a reference member).
    pub fn with_allocator(allocator: LinearAllocator) -> Self {
        Self { allocator, destructors: Vec::new() }
    }
    pub fn allocator(&mut self) -> &mut LinearAllocator {
        &mut self.allocator
    }
    /// `add(unique_ptr<T>)`. `T: 'static` because the stored
    /// destructor drops the value when the scope ends, which must
    /// not happen after anything `T` borrows has died.
    pub fn add<T: 'static>(&mut self, resource: Option<Box<T>>) -> *mut T {
        match resource {
            None => std::ptr::null_mut(),
            Some(boxed) => {
                let ptr = Box::into_raw(boxed);
                self.add_raw(ptr, |p| drop(unsafe { Box::from_raw(p) }));
                ptr
            }
        }
    }
    /// `add(shared_ptr<T>)`.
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
    /// `add(destruct_ptr<T>)`: destruct in place at scope end.
    pub fn add_destruct_ptr<T: 'static>(&mut self, resource: Option<Box<T>>) -> *mut T {
        self.add(resource)
    }
    /// `add(void* userdata, void (*free)(void*))`.
    pub fn add_raw<T: 'static>(&mut self, data: *mut T, free: impl FnOnce(*mut T) + 'static) {
        self.destructors.push(Box::new(move || free(data)));
    }
    /// `add_value(T&&)`.
    pub fn add_value<T: 'static>(&mut self, value: T) -> &mut T {
        self.construct(value)
    }
    /// `add_destruct_call(Func)`.
    pub fn add_destruct_call(&mut self, func: impl FnOnce() + 'static) {
        self.destructors.push(Box::new(func));
    }
    /// `construct<T>(args...)`.
    pub fn construct<T: 'static>(&mut self, value: T) -> &mut T {
        let ptr = self.add(Some(Box::new(value)));
        // SAFETY: owned by this scope; freed only in Drop.
        unsafe { &mut *ptr }
    }
}
impl Default for ResourceScope {
    fn default() -> Self {
        Self::new(32)
    }
}
impl Drop for ResourceScope {
    fn drop(&mut self) {
        while let Some(f) = self.destructors.pop() {
            f();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scope_owns_and_frees() {
        let mut scope = ResourceScope::default();
        let v = scope.construct(String::from("hi"));
        v.push('!');
        assert_eq!(v, "hi!");
        let shared = Arc::new(7);
        let ptr = scope.add_shared(Some(Arc::clone(&shared)));
        // SAFETY: shared kept alive by `shared` and the scope.
        assert_eq!(unsafe { *ptr }, 7);
        assert!(scope.add::<i32>(None).is_null());
    }
}
