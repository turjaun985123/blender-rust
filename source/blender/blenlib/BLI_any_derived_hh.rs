// Rust port of upstream Blender file `source/blender/blenlib/BLI_any_derived.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_any_derived.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// Type-erased holder for a derived implementation of a base trait
// (`AnyDerived<Base, InlineBufferCapacity = 24>`), as used for virtual
// arrays. Storage modes mirror upstream: owned value, non-owning
// pointer, or shared pointer.
//
// Omissions: no small-buffer optimization (owned values are boxed, so
// `InlineBufferCapacity` is kept only as a const parameter), and the
// type is not `Clone` for the owned mode — upstream copies inline values
// and shares heap ones; use [`AnyDerived::try_clone`] which succeeds for
// the shared/non-owning modes and fails for owned values.

use std::marker::PhantomData;
use std::sync::Arc;

/// Default inline capacity upstream (bytes); informational here.
pub const DEFAULT_INLINE_BUFFER_CAPACITY: usize = 24;

enum Storage<Base: ?Sized> {
    Empty,
    Owned(Box<Base>),
    Shared(Arc<Base>),
    /// Non-owning pointer; validity is the caller's responsibility,
    /// exactly like the upstream `Base *` constructor.
    Borrowed(*const Base),
}

pub struct AnyDerived<Base: ?Sized, const INLINE_BUFFER_CAPACITY: usize = 24> {
    storage: Storage<Base>,
    marker: PhantomData<*const Base>,
}

impl<Base: ?Sized, const CAP: usize> Default for AnyDerived<Base, CAP> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Base: ?Sized, const CAP: usize> AnyDerived<Base, CAP> {
    pub fn new() -> Self {
        Self { storage: Storage::Empty, marker: PhantomData }
    }
    /// Store an owned implementation (`emplace<ImplT>`), replacing any
    /// current contents. The caller boxes the implementation
    /// (`a.emplace(Box::new(Square(3.0)))`): stable Rust cannot express
    /// the `ImplT: Unsize<Base>` bound a by-value generic version would
    /// need (there is no `From<Box<ImplT>> for Box<Base>` unsizing
    /// conversion), whereas the unsizing coercion
    /// `Box<ImplT> -> Box<Base>` applies at the call site, where `Base`
    /// is concrete.
    pub fn emplace(&mut self, value: Box<Base>) {
        self.storage = Storage::Owned(value);
    }
    pub fn from_owned(value: Box<Base>) -> Self {
        Self { storage: Storage::Owned(value), marker: PhantomData }
    }
    /// Shared ownership (`std::shared_ptr<Base>` constructor). A null
    /// upstream pointer corresponds to `None` here.
    pub fn from_shared(value: Option<Arc<Base>>) -> Self {
        match value {
            Some(v) => Self { storage: Storage::Shared(v), marker: PhantomData },
            None => Self::new(),
        }
    }
    /// Non-owning pointer constructor.
    ///
    /// # Safety
    /// `ptr` must stay valid and unaliased-mutably for as long as this
    /// value (and any clone of it) is used, like upstream's raw pointer.
    pub unsafe fn from_raw(ptr: *const Base) -> Self {
        if ptr.is_null() {
            Self::new()
        } else {
            Self { storage: Storage::Borrowed(ptr), marker: PhantomData }
        }
    }
    pub fn is_some(&self) -> bool {
        !matches!(self.storage, Storage::Empty)
    }
    pub fn is_empty(&self) -> bool {
        !self.is_some()
    }
    /// The contained implementation, if any (`get()` / `operator->`).
    pub fn get(&self) -> Option<&Base> {
        match &self.storage {
            Storage::Empty => None,
            Storage::Owned(v) => Some(v.as_ref()),
            Storage::Shared(v) => Some(v.as_ref()),
            // SAFETY: validity guaranteed by `from_raw`'s contract.
            Storage::Borrowed(p) => Some(unsafe { &**p }),
        }
    }
    pub fn get_mut(&mut self) -> Option<&mut Base> {
        match &mut self.storage {
            Storage::Owned(v) => Some(v.as_mut()),
            // Shared/borrowed storage must not hand out unique access.
            _ => None,
        }
    }
    pub fn reset(&mut self) {
        self.storage = Storage::Empty;
    }
    /// Upstream copy semantics where possible: shared storage is shared,
    /// borrowed pointers are copied; owned values cannot be copied
    /// generically and yield `None`.
    pub fn try_clone(&self) -> Option<Self> {
        match &self.storage {
            Storage::Empty => Some(Self::new()),
            Storage::Shared(v) => Some(Self::from_shared(Some(Arc::clone(v)))),
            // SAFETY: same pointer, same contract as the original.
            Storage::Borrowed(p) => Some(unsafe { Self::from_raw(*p) }),
            Storage::Owned(_) => None,
        }
    }
    /// Whether the value would have fit the upstream inline buffer.
    pub fn would_inline<ImplT>(&self) -> bool {
        std::mem::size_of::<ImplT>() <= CAP
            && std::mem::align_of::<ImplT>() <= std::mem::align_of::<usize>()
    }
}

impl<Base: ?Sized, const CAP: usize> std::ops::Deref for AnyDerived<Base, CAP> {
    type Target = Base;
    fn deref(&self) -> &Base {
        self.get().expect("AnyDerived dereferenced while empty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    trait Shape {
        fn area(&self) -> f32;
    }
    struct Square(f32);
    impl Shape for Square {
        fn area(&self) -> f32 {
            self.0 * self.0
        }
    }
    #[test]
    fn owned_shared_borrowed() {
        let mut a: AnyDerived<dyn Shape> = AnyDerived::new();
        assert!(a.is_empty());
        a.emplace(Box::new(Square(3.0)));
        assert_eq!(a.area(), 9.0);
        assert!(a.try_clone().is_none());
        let shared: AnyDerived<dyn Shape> =
            AnyDerived::from_shared(Some(Arc::new(Square(2.0)) as Arc<dyn Shape>));
        assert_eq!(shared.try_clone().unwrap().area(), 4.0);
        let sq = Square(5.0);
        // SAFETY: sq outlives `borrowed`.
        let borrowed: AnyDerived<dyn Shape> =
            unsafe { AnyDerived::from_raw(&sq as *const Square as *const dyn Shape) };
        assert_eq!(borrowed.area(), 25.0);
    }
}
