//! Rust port of upstream Blender file `source/blender/blenlib/BLI_alloca.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Upstream defines `BLI_array_alloca(arr, realsize)`: stack-allocate an
//! array of `realsize` elements of `arr`'s element type via `alloca`.
//! Safe Rust has no alloca; the idiomatic equivalents are a fixed-size
//! stack array for compile-time sizes and a small-buffer type that stays
//! on the stack up to a capacity and spills to the heap beyond it.
//! Omission: true dynamic stack allocation (and its no-failure-check,
//! lifetime-to-function-exit semantics) is not reproduced; large requests
//! heap-allocate instead of overflowing the stack.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_alloca.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 19;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Byte size `BLI_array_alloca` would request for `realsize` elements of
/// `T`: `sizeof(T) * realsize`, with overflow reported as `None`
/// (upstream would silently wrap / crash).
pub fn array_alloca_bytes<T>(realsize: usize) -> Option<usize> {
    std::mem::size_of::<T>().checked_mul(realsize)
}

/// Small-buffer array: the safe stand-in for `BLI_array_alloca`.
/// Holds up to `CAP` elements inline (stack) and spills to a `Vec`
/// beyond that, so callers get one contiguous mutable slice either way.
pub enum ArrayAlloca<T: Copy, const CAP: usize> {
    Inline { buf: [T; CAP], len: usize },
    Heap(Vec<T>),
}

impl<T: Copy, const CAP: usize> ArrayAlloca<T, CAP> {
    /// Array of `len` copies of `init` (upstream leaves memory
    /// uninitialised; Rust requires a value, so one is supplied).
    pub fn new(len: usize, init: T) -> Self {
        if len <= CAP {
            Self::Inline { buf: [init; CAP], len }
        } else {
            Self::Heap(vec![init; len])
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::Inline { len, .. } => *len,
            Self::Heap(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Whether storage stayed inline, as `alloca` would have.
    pub fn is_inline(&self) -> bool {
        matches!(self, Self::Inline { .. })
    }
    pub fn as_slice(&self) -> &[T] {
        match self {
            Self::Inline { buf, len } => &buf[..*len],
            Self::Heap(v) => v,
        }
    }
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        match self {
            Self::Inline { buf, len } => &mut buf[..*len],
            Self::Heap(v) => v,
        }
    }
}

impl<T: Copy, const CAP: usize> std::ops::Deref for ArrayAlloca<T, CAP> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: Copy, const CAP: usize> std::ops::DerefMut for ArrayAlloca<T, CAP> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inline_and_heap_paths() {
        assert_eq!(array_alloca_bytes::<f32>(4), Some(16));
        assert_eq!(array_alloca_bytes::<u64>(usize::MAX), None);
        let mut small = ArrayAlloca::<i32, 4>::new(3, 7);
        assert!(small.is_inline());
        assert_eq!(small.as_slice(), [7, 7, 7]);
        small[1] = 9;
        assert_eq!(small.as_slice(), [7, 9, 7]);
        let big = ArrayAlloca::<i32, 4>::new(10, 1);
        assert!(!big.is_inline());
        assert_eq!(big.len(), 10);
        assert!(ArrayAlloca::<i32, 4>::new(0, 0).is_empty());
    }
}
