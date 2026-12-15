// Rust port of upstream Blender file `source/blender/blenlib/BLI_any.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Type-safe container for one copyable value of any type (like std::any).
// Omissions: no inline small-buffer storage (always boxed), no
// ExtraInfo/ExtraData template parameters, no uninitialized allocate().

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_any.hh";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial";

use std::any::{Any as StdAny, TypeId};

trait CloneAny: StdAny {
    // Explicit `'static` on every trait object: without it, the elided
    // lifetime bound on `dyn CloneAny` / `dyn StdAny` in return position
    // is tied to the `&self` borrow, so the cloned box (and the
    // downcast reference) would appear to borrow the source value.
    fn clone_box(&self) -> Box<dyn CloneAny + 'static>;
    fn as_any(&self) -> &(dyn StdAny + 'static);
    fn as_any_mut(&mut self) -> &mut (dyn StdAny + 'static);
}
impl<T: Clone + 'static> CloneAny for T {
    fn clone_box(&self) -> Box<dyn CloneAny + 'static> { Box::new(self.clone()) }
    fn as_any(&self) -> &(dyn StdAny + 'static) { self }
    fn as_any_mut(&mut self) -> &mut (dyn StdAny + 'static) { self }
}

/// Holds a single value of any `Clone + 'static` type, or nothing.
pub struct Any {
    value: Option<Box<dyn CloneAny + 'static>>,
    type_id: Option<TypeId>,
}
impl Default for Any {
    fn default() -> Self { Self::new() }
}
impl Clone for Any {
    fn clone(&self) -> Self {
        Self { value: self.value.as_ref().map(|v| v.clone_box()), type_id: self.type_id }
    }
}
impl Any {
    pub fn new() -> Self { Self { value: None, type_id: None } }
    pub fn from_value<T: Clone + 'static>(value: T) -> Self {
        let mut any = Self::new();
        any.emplace(value);
        any
    }
    /// Whether `T` fits the upstream inline buffer (8 bytes, align 8) —
    /// informational only; this port always boxes.
    pub fn is_inline<T>() -> bool {
        std::mem::size_of::<T>() <= 8 && std::mem::align_of::<T>() <= 8
    }
    pub fn has_value(&self) -> bool { self.value.is_some() }
    pub fn reset(&mut self) {
        self.value = None;
        self.type_id = None;
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == Some(TypeId::of::<T>()) }
    /// Replace the contents (reusing the box when the type is unchanged,
    /// mirroring upstream emplace), returning the stored value.
    pub fn emplace<T: Clone + 'static>(&mut self, value: T) -> &mut T {
        if self.is::<T>() {
            *self.get_mut::<T>() = value;
        } else {
            self.value = Some(Box::new(value));
            self.type_id = Some(TypeId::of::<T>());
        }
        self.get_mut::<T>()
    }
    /// Panics if empty or holding a different type (upstream: UB + assert).
    pub fn get<T: 'static>(&self) -> &T {
        assert!(self.is::<T>(), "Any::get with wrong type");
        self.value.as_ref().unwrap().as_any().downcast_ref::<T>().unwrap()
    }
    pub fn get_mut<T: 'static>(&mut self) -> &mut T {
        assert!(self.is::<T>(), "Any::get_mut with wrong type");
        self.value.as_mut().unwrap().as_any_mut().downcast_mut::<T>().unwrap()
    }
    pub fn try_get<T: 'static>(&self) -> Option<&T> {
        if self.is::<T>() { Some(self.get::<T>()) } else { None }
    }
}
// No blanket `impl<T> From<T> for Any`: it conflicts with the core
// `From<Any> for Any`. Use `Any::from_value` / `emplace`.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn store_clone_replace() {
        let mut any = Any::new();
        assert!(!any.has_value());
        any.emplace(42i32);
        assert!(any.is::<i32>());
        assert_eq!(*any.get::<i32>(), 42);
        let copy = any.clone();
        *any.get_mut::<i32>() = 7;
        assert_eq!(*copy.get::<i32>(), 42);
        any.emplace(String::from("hi"));
        assert_eq!(any.get::<String>(), "hi");
        assert_eq!(any.try_get::<i32>(), None);
        any.reset();
        assert!(!any.has_value());
        assert!(Any::is_inline::<i32>());
        assert!(!Any::is_inline::<[u64; 4]>());
    }
}
