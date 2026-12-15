//! Conversion of upstream Blender file `intern/memutil/MEM_RefCounted.h`.
//!
//! Base class for reference-counted shared objects (Maarten Gribnau, 2001):
//! a fresh object has reference count 1; when the count reaches zero the
//! object destroys itself. The protected destructor prevents stack
//! allocation in C++ — objects live on the heap and are released only via
//! `decRef`.
//!
//! Safe-Rust model: [`MemRefCounted`] is the embeddable counter (the base
//! class). Self-destruction is an optional `FnOnce` callback fired exactly
//! once when the count reaches zero, after which the counter is inert.
//! [`Shared<T>`] packages counter plus payload the way a derived class
//! would: the payload is dropped at the moment the count hits zero.
//! Like the original plain `int`, the count is not atomic — this is
//! single-threaded reference counting.

pub const ORIGINAL_PATH: &str = "intern/memutil/MEM_RefCounted.h";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";

/// Reference counter with self-destruction hook (the `MEM_RefCounted`
/// base class).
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
    /// Construct a shared object: reference count starts at 1.
    pub fn new() -> Self {
        Self {
            ref_count: 1,
            on_destroy: None,
            destroyed: false,
        }
    }

    /// Construct with the self-destruction callback (the derived class
    /// destructor, in C++ terms). Fired once, when the count reaches zero.
    pub fn with_on_destroy<F>(on_destroy: F) -> Self
    where
        F: FnOnce() + 'static,
    {
        Self {
            ref_count: 1,
            on_destroy: Some(Box::new(on_destroy)),
            destroyed: false,
        }
    }

    /// Replace or clear the destruction callback before destruction.
    pub fn set_on_destroy<F>(&mut self, on_destroy: Option<F>)
    where
        F: FnOnce() + 'static,
    {
        self.on_destroy = on_destroy.map(|f| Box::new(f) as Box<dyn FnOnce()>);
    }

    /// Current reference count (`getRef`). Zero once destroyed.
    pub fn get_ref(&self) -> i32 {
        self.ref_count
    }

    /// Whether self-destruction has already happened.
    pub fn is_destroyed(&self) -> bool {
        self.destroyed
    }

    /// Increase the reference count, returning the new count (`incRef`).
    /// Incrementing a destroyed object is a use-after-free in C++; here it
    /// is a no-op returning 0.
    pub fn inc_ref(&mut self) -> i32 {
        if self.destroyed {
            return 0;
        }
        self.ref_count += 1;
        self.ref_count
    }

    /// Decrease the reference count, returning the new count (`decRef`).
    /// When the count reaches zero the object self-destructs: the
    /// destruction callback runs and 0 is returned. Further calls are
    /// no-ops returning 0 (double-`decRef` is undefined behaviour in C++).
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
}

/// Interface for types embedding a [`MemRefCounted`], mirroring derivation
/// from the C++ base class (whose methods are virtual).
pub trait RefCountedObject {
    fn ref_counted(&self) -> &MemRefCounted;
    fn ref_counted_mut(&mut self) -> &mut MemRefCounted;

    fn get_ref(&self) -> i32 {
        self.ref_counted().get_ref()
    }

    fn inc_ref(&mut self) -> i32 {
        self.ref_counted_mut().inc_ref()
    }

    fn dec_ref(&mut self) -> i32 {
        self.ref_counted_mut().dec_ref()
    }
}

/// A heap shared object: payload plus counter, with the payload dropped
/// exactly when the count reaches zero. There is deliberately no way to
/// extract the payload early — like the protected destructor, release goes
/// through `dec_ref` only. Dropping a `Shared` whose count never reached
/// zero still drops the payload (Rust ownership), which the C++ original
/// would leak; the count is observable via [`Shared::get_ref`] for audits.
#[derive(Debug)]
pub struct Shared<T> {
    counter: MemRefCounted,
    data: Option<T>,
}

impl<T> Shared<T> {
    /// Create a shared object holding `data`, reference count 1.
    pub fn new(data: T) -> Self {
        Self {
            counter: MemRefCounted::new(),
            data: Some(data),
        }
    }

    pub fn get_ref(&self) -> i32 {
        self.counter.get_ref()
    }

    pub fn inc_ref(&mut self) -> i32 {
        self.counter.inc_ref()
    }

    /// Decrement; at zero the payload is destroyed and 0 returned.
    pub fn dec_ref(&mut self) -> i32 {
        let count = self.counter.dec_ref();
        if count == 0 {
            self.data = None;
        }
        count
    }

    /// Borrow the payload while the object is alive.
    pub fn get(&self) -> Option<&T> {
        self.data.as_ref()
    }

    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.data.as_mut()
    }

    pub fn is_destroyed(&self) -> bool {
        self.counter.is_destroyed()
    }
}

// Note: `Shared<T>` intentionally does not implement `RefCountedObject`:
// the trait's default `dec_ref` would bypass payload destruction. Its
// inherent methods above are the only release path.

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn starts_at_one_and_counts() {
        let mut obj = MemRefCounted::new();
        assert_eq!(obj.get_ref(), 1);
        assert_eq!(obj.inc_ref(), 2);
        assert_eq!(obj.inc_ref(), 3);
        assert_eq!(obj.dec_ref(), 2);
        assert_eq!(obj.dec_ref(), 1);
        assert!(!obj.is_destroyed());
        assert_eq!(obj.dec_ref(), 0);
        assert!(obj.is_destroyed());
        assert_eq!(obj.get_ref(), 0);
    }

    #[test]
    fn destruction_callback_fires_exactly_once() {
        let fired = Rc::new(Cell::new(0));
        let flag = Rc::clone(&fired);
        let mut obj = MemRefCounted::with_on_destroy(move || flag.set(flag.get() + 1));
        obj.inc_ref();
        assert_eq!(obj.dec_ref(), 1);
        assert_eq!(fired.get(), 0);
        assert_eq!(obj.dec_ref(), 0);
        assert_eq!(fired.get(), 1);
        // Inert afterwards: no double destruction, no resurrection.
        assert_eq!(obj.dec_ref(), 0);
        assert_eq!(obj.inc_ref(), 0);
        assert_eq!(fired.get(), 1);
    }

    #[test]
    fn shared_payload_drops_at_zero() {
        let dropped = Rc::new(Cell::new(false));
        struct Payload(Rc<Cell<bool>>);
        impl Drop for Payload {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }
        let mut shared = Shared::new(Payload(Rc::clone(&dropped)));
        assert!(shared.get().is_some());
        shared.inc_ref();
        assert_eq!(shared.dec_ref(), 1);
        assert!(!dropped.get());
        assert!(shared.get().is_some());
        assert_eq!(shared.dec_ref(), 0);
        assert!(dropped.get());
        assert!(shared.get().is_none());
        assert!(shared.is_destroyed());
    }

    #[test]
    fn trait_object_style_access() {
        struct Derived {
            counter: MemRefCounted,
        }
        impl RefCountedObject for Derived {
            fn ref_counted(&self) -> &MemRefCounted {
                &self.counter
            }
            fn ref_counted_mut(&mut self) -> &mut MemRefCounted {
                &mut self.counter
            }
        }
        let mut derived = Derived {
            counter: MemRefCounted::new(),
        };
        assert_eq!(derived.get_ref(), 1);
        assert_eq!(derived.inc_ref(), 2);
        assert_eq!(derived.dec_ref(), 1);
    }
}
