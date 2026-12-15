//! Conversion of upstream Blender file `intern/memutil/intern/MEM_RefCountedC-Api.cpp`.
//!
//! The three C functions forwarding to `MEM_RefCounted`'s methods, each
//! null-tolerant: a null shared-object pointer yields 0. The counter type
//! is duplicated here in miniature (each converted file is
//! self-contained); `Option<&mut MemRefCounted>` plays the role of the
//! possibly-null `MEM_TRefCountedObjectPtr`, and self-destruction at zero
//! is modelled by an optional callback plus a destroyed flag.

#![allow(non_snake_case)]

pub const ORIGINAL_PATH: &str = "intern/memutil/intern/MEM_RefCountedC-Api.cpp";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Miniature of `MEM_RefCounted`: count starts at 1, self-destructs
/// (callback fires, object inert) when the count reaches zero.
pub struct MemRefCounted {
    ref_count: i32,
    on_destroy: Option<Box<dyn FnOnce()>>,
    destroyed: bool,
}

impl std::fmt::Debug for MemRefCounted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemRefCounted")
            .field("ref_count", &self.ref_count)
            .field("destroyed", &self.destroyed)
            .finish_non_exhaustive()
    }
}

impl Default for MemRefCounted {
    fn default() -> Self {
        Self::new()
    }
}

impl MemRefCounted {
    pub fn new() -> Self {
        Self {
            ref_count: 1,
            on_destroy: None,
            destroyed: false,
        }
    }

    pub fn with_on_destroy<F: FnOnce() + 'static>(on_destroy: F) -> Self {
        Self {
            ref_count: 1,
            on_destroy: Some(Box::new(on_destroy)),
            destroyed: false,
        }
    }

    pub fn get_ref(&self) -> i32 {
        self.ref_count
    }

    pub fn inc_ref(&mut self) -> i32 {
        if self.destroyed {
            return 0;
        }
        self.ref_count += 1;
        self.ref_count
    }

    pub fn dec_ref(&mut self) -> i32 {
        if self.destroyed {
            return 0;
        }
        self.ref_count -= 1;
        if self.ref_count == 0 {
            self.destroyed = true;
            if let Some(on_destroy) = self.on_destroy.take() {
                on_destroy();
            }
            return 0;
        }
        self.ref_count
    }

    pub fn is_destroyed(&self) -> bool {
        self.destroyed
    }
}

/// `MEM_RefCountedGetRef`: reference count, or 0 for a null pointer.
pub fn MEM_RefCountedGetRef(shared: Option<&MemRefCounted>) -> i32 {
    shared.map_or(0, |obj| obj.get_ref())
}

/// `MEM_RefCountedIncRef`: increment and return the new count, or 0 for
/// a null pointer.
pub fn MEM_RefCountedIncRef(shared: Option<&mut MemRefCounted>) -> i32 {
    shared.map_or(0, |obj| obj.inc_ref())
}

/// `MEM_RefCountedDecRef`: decrement (destroying at zero) and return the
/// new count, or 0 for a null pointer.
pub fn MEM_RefCountedDecRef(shared: Option<&mut MemRefCounted>) -> i32 {
    shared.map_or(0, |obj| obj.dec_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn null_pointer_yields_zero() {
        assert_eq!(MEM_RefCountedGetRef(None), 0);
        assert_eq!(MEM_RefCountedIncRef(None), 0);
        assert_eq!(MEM_RefCountedDecRef(None), 0);
    }

    #[test]
    fn forwards_to_counter_methods() {
        let fired = Rc::new(Cell::new(false));
        let flag = Rc::clone(&fired);
        let mut obj = MemRefCounted::with_on_destroy(move || flag.set(true));
        assert_eq!(MEM_RefCountedGetRef(Some(&obj)), 1);
        assert_eq!(MEM_RefCountedIncRef(Some(&mut obj)), 2);
        assert_eq!(MEM_RefCountedDecRef(Some(&mut obj)), 1);
        assert!(!fired.get());
        assert_eq!(MEM_RefCountedDecRef(Some(&mut obj)), 0);
        assert!(fired.get());
        assert!(obj.is_destroyed());
        assert_eq!(MEM_RefCountedGetRef(Some(&obj)), 0);
    }
}
