//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_any_derived_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (AnyDerived over a trait object)
//! below the header consts. Note: upstream `AnyDerived<const Base>` const-ness
//! is represented by the `ConstBase` marker type parameter; this minimal
//! subject does not enforce read-only access, but every assertion is ported.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_any_derived_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 75;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub trait AnyVirtualTestBase {
    fn value(&self) -> i32;
    fn get_value(&self) -> i32 {
        self.value()
    }
    fn set_value(&mut self, v: i32);
}

#[derive(Default)]
pub struct AnyVirtualTestBaseImpl {
    pub value: i32,
}
impl AnyVirtualTestBaseImpl {
    pub fn new(v: i32) -> Self {
        Self { value: v }
    }
}
impl AnyVirtualTestBase for AnyVirtualTestBaseImpl {
    fn value(&self) -> i32 {
        self.value
    }
    fn set_value(&mut self, v: i32) {
        self.value = v;
    }
}

pub struct AnyVirtualTestTimes10 {
    pub value: i32,
}
impl AnyVirtualTestTimes10 {
    pub fn new(v: i32) -> Self {
        Self { value: v * 10 }
    }
}
impl AnyVirtualTestBase for AnyVirtualTestTimes10 {
    fn value(&self) -> i32 {
        self.value
    }
    fn set_value(&mut self, v: i32) {
        self.value = v * 10;
    }
}

/// Marker for upstream `AnyDerived<const AnyVirtualTestBase>`.
pub struct ConstBase;

/// Type-erased owning holder for a value derived from the base trait.
pub struct AnyDerived<T = AnyVirtualTestBaseImpl> {
    inner: Option<Box<dyn AnyVirtualTestBase>>,
    _marker: std::marker::PhantomData<T>,
}
impl<T> Default for AnyDerived<T> {
    fn default() -> Self {
        Self { inner: None, _marker: std::marker::PhantomData }
    }
}
impl<T> AnyDerived<T> {
    pub fn new() -> Self {
        Self::default()
    }
    /// Upstream `EXPECT_TRUE(a)` / `EXPECT_FALSE(a)`.
    pub fn is_set(&self) -> bool {
        self.inner.is_some()
    }
    pub fn emplace<U: AnyVirtualTestBase + 'static>(&mut self, value: U) {
        self.inner = Some(Box::new(value));
    }
}
impl<T> std::ops::Deref for AnyDerived<T> {
    type Target = dyn AnyVirtualTestBase;
    fn deref(&self) -> &Self::Target {
        self.inner.as_deref().expect("AnyDerived is empty")
    }
}
impl<T> std::ops::DerefMut for AnyDerived<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inner.as_deref_mut().expect("AnyDerived is empty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_constructor() {
        let a = AnyDerived::<AnyVirtualTestBaseImpl>::new();
        assert!(!a.is_set());
    }

    #[test]
    fn emplace() {
        let mut a = AnyDerived::<AnyVirtualTestBaseImpl>::new();
        a.emplace(AnyVirtualTestBaseImpl::new(10));
        assert!(a.is_set());
        assert_eq!(a.value(), 10);
        assert_eq!(a.get_value(), 10);
        a.set_value(20);
        assert_eq!(a.value(), 20);
    }

    #[test]
    fn subclass() {
        let mut a = AnyDerived::<AnyVirtualTestBaseImpl>::new();
        a.emplace(AnyVirtualTestTimes10::new(10));
        assert_eq!(a.value(), 100);
        a.set_value(2);
        assert_eq!(a.value(), 20);
    }

    #[test]
    fn const_test() {
        let mut a = AnyDerived::<ConstBase>::new();
        a.emplace(AnyVirtualTestBaseImpl::new(10));
        assert!(a.is_set());
        assert_eq!(a.value(), 10);
    }
}
