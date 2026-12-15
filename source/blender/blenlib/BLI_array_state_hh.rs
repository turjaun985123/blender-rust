//! Rust port of upstream Blender file `source/blender/blenlib/BLI_array_state.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_array_state.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 89;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Remembered array values for change detection. Omission: upstream
//! implicit-sharing info is modelled with `Rc` identity (shared ownership
//! fast path) instead of the full sharing-info refcount protocol.
use std::rc::Rc;

#[derive(Clone, Debug)]
enum Storage<T> {
    /// Shared ownership; identity comparison gives O(1) unchanged check.
    Shared(Rc<[T]>),
    /// Fallback copy when sharing is not possible.
    Cached(Vec<T>),
}
#[derive(Clone, Debug)]
pub struct ArrayState<T> { storage: Option<Storage<T>> }
impl<T> Default for ArrayState<T> { fn default() -> Self { Self { storage: None } } }
impl<T: Clone + PartialEq> ArrayState<T> {
    /// Remember `values`, taking shared ownership when `shared` is provided
    /// and points at the same data.
    pub fn new(values: &[T], shared: Option<Rc<[T]>>) -> Self {
        let storage = match shared {
            Some(rc) if rc.len() == values.len() => Storage::Shared(rc),
            _ => Storage::Cached(values.to_vec()),
        };
        Self { storage: Some(storage) }
    }
    pub fn from_shared(shared: Rc<[T]>) -> Self {
        Self { storage: Some(Storage::Shared(shared)) }
    }
    pub fn values(&self) -> &[T] {
        match &self.storage {
            None => &[],
            Some(Storage::Shared(rc)) => rc,
            Some(Storage::Cached(v)) => v,
        }
    }
    pub fn is_empty(&self) -> bool { self.values().is_empty() }
    /// True when remembered values equal `other`; O(1) if still shared.
    pub fn same_as(&self, other: &[T], other_shared: Option<&Rc<[T]>>) -> bool {
        if let (Some(Storage::Shared(rc)), Some(other_rc)) = (&self.storage, other_shared) {
            if Rc::ptr_eq(rc, other_rc) { return true; }
        }
        self.values() == other
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn same_as() {
        let rc: Rc<[i32]> = Rc::from(vec![1, 2, 3].into_boxed_slice());
        let state = ArrayState::from_shared(rc.clone());
        assert!(state.same_as(&[9, 9, 9], Some(&rc))); // shared identity wins
        assert!(state.same_as(&[1, 2, 3], None));
        assert!(!state.same_as(&[1, 2], None));
        assert!(ArrayState::<i32>::default().is_empty());
    }
}
