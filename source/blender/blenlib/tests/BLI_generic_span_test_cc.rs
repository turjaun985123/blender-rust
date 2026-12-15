//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_generic_span_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (GSpan / GMutableSpan over raw
//! pointers; upstream `register_cpp_types()` setup is not needed here)
//! below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_generic_span_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Type-erased immutable span: element type is carried by size only.
pub struct GSpan {
    data: *const (),
    len: usize,
    elem_size: usize,
}
impl GSpan {
    /// Upstream `GSpan(CPPType::get<T>())`: empty span of type `T`.
    pub fn empty<T>() -> Self {
        Self {
            data: std::ptr::null(),
            len: 0,
            elem_size: std::mem::size_of::<T>(),
        }
    }
    /// Upstream `GSpan(CPPType::get<T>(), buffer, size)`.
    pub fn from_buffer<T>(buffer: *const T, size: usize) -> Self {
        Self {
            data: buffer.cast(),
            len: size,
            elem_size: std::mem::size_of::<T>(),
        }
    }
    pub fn size(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn typed<T>(&self) -> &[T] {
        assert_eq!(self.elem_size, std::mem::size_of::<T>());
        if self.len == 0 {
            return &[];
        }
        // SAFETY: caller constructed the span from a live buffer of `len`
        // elements of this type, as in upstream.
        unsafe { std::slice::from_raw_parts(self.data.cast::<T>(), self.len) }
    }
}
impl std::ops::Index<usize> for GSpan {
    type Output = *const ();
    fn index(&self, index: usize) -> &*const () {
        // SAFETY: index is in bounds in the tests; leak-free via thread-local
        // is overkill, so store through a raw read into a static slot is
        // avoided by returning a reference to a computed pointer kept in a
        // small thread-local cell.
        thread_local! {
            static SLOT: std::cell::Cell<*const ()> = const { std::cell::Cell::new(std::ptr::null()) };
        }
        assert!(index < self.len);
        let ptr = unsafe { self.data.cast::<u8>().add(index * self.elem_size).cast::<()>() };
        SLOT.with(|slot| {
            slot.set(ptr);
            // SAFETY: single-threaded test access; the cell outlives the call.
            unsafe { &*slot.as_ptr() }
        })
    }
}

/// Type-erased mutable span.
pub struct GMutableSpan {
    data: *mut (),
    len: usize,
    elem_size: usize,
}
impl GMutableSpan {
    pub fn empty<T>() -> Self {
        Self {
            data: std::ptr::null_mut(),
            len: 0,
            elem_size: std::mem::size_of::<T>(),
        }
    }
    pub fn from_buffer<T>(buffer: *mut T, size: usize) -> Self {
        Self {
            data: buffer.cast(),
            len: size,
            elem_size: std::mem::size_of::<T>(),
        }
    }
    pub fn size(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn typed_mut<T>(&mut self) -> &mut [T] {
        assert_eq!(self.elem_size, std::mem::size_of::<T>());
        if self.len == 0 {
            return &mut [];
        }
        // SAFETY: caller constructed the span from a live mutable buffer.
        unsafe { std::slice::from_raw_parts_mut(self.data.cast::<T>(), self.len) }
    }
    /// Upstream `span[i]` returning `void *`.
    pub fn at(&self, index: usize) -> *mut () {
        assert!(index < self.len);
        unsafe { self.data.cast::<u8>().add(index * self.elem_size).cast::<()>() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_constructor() {
        let span = GSpan::empty::<f32>();
        assert_eq!(span.size(), 0);
        assert_eq!(span.typed::<f32>().len(), 0);
        assert!(span.is_empty());
    }

    #[test]
    fn buffer_and_size_constructor() {
        let values: [i32; 4] = [6, 7, 3, 2];
        let buffer = values.as_ptr();
        let span = GSpan::from_buffer(buffer, 4);
        assert_eq!(span.size(), 4);
        assert!(!span.is_empty());
        assert_eq!(span.typed::<i32>().len(), 4);
        assert_eq!(span[0], (&values[0] as *const i32).cast::<()>());
        assert_eq!(span[1], (&values[1] as *const i32).cast::<()>());
        assert_eq!(span[2], (&values[2] as *const i32).cast::<()>());
        assert_eq!(span[3], (&values[3] as *const i32).cast::<()>());
    }

    #[test]
    fn mutable_type_constructor() {
        let span = GMutableSpan::empty::<i32>();
        assert_eq!(span.size(), 0);
        assert!(span.is_empty());
    }

    #[test]
    fn mutable_buffer_and_size_constructor() {
        let mut values: [i32; 4] = [4, 7, 3, 5];
        let buffer = values.as_mut_ptr();
        let mut span = GMutableSpan::from_buffer(buffer, 4);
        assert_eq!(span.size(), 4);
        assert!(!span.is_empty());
        assert_eq!(span.typed_mut::<i32>().len(), 4);
        assert_eq!(values[2], 3);
        // SAFETY: span[2] points at values[2], as upstream `*static_cast<int *>(span[2])`.
        unsafe { *span.at(2).cast::<i32>() = 10 };
        assert_eq!(values[2], 10);
        span.typed_mut::<i32>()[2] = 20;
        assert_eq!(values[2], 20);
    }
}
