//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/gmock-nice-strict.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. `NiceMock` / `NaggyMock` / `StrictMock`
//! wrap a mock class and set its reaction to uninteresting calls
//! (allow / warn / fail) for the wrapper's lifetime; nesting a second
//! strictness modifier is a compile error in C++
//! (`HasStrictnessModifier` static_assert).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/gmock-nice-strict.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 277;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: C++ inheritance/empty-base forwarding unported (composition wrapper instead); global mock registry in spec-builders modelled locally";

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Reaction to an uninteresting call (`internal::CallReaction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallReaction {
    Allow,
    Warn,
    Fail,
}

/// Which strictness modifier, if any, wraps a mock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strictness {
    Nice,
    Naggy,
    Strict,
}
impl Strictness {
    pub fn reaction(self) -> CallReaction {
        match self {
            Strictness::Nice => CallReaction::Allow,
            Strictness::Naggy => CallReaction::Warn,
            Strictness::Strict => CallReaction::Fail,
        }
    }
}

/// Marker trait: implemented by the three wrappers, so generic code can
/// reject double-wrapping the way `HasStrictnessModifier` does. (Rust
/// cannot negative-bound, so this is a runtime-checked constructor plus
/// a trait for downstream static checks.)
pub trait HasStrictnessModifier {
    const STRICTNESS: Strictness;
}

/// Process-wide reaction registry keyed by mock id, standing in for the
/// spec-builders `Mock` registry entries the Impl classes toggle in
/// their constructors/destructors.
static REACTIONS: Mutex<Option<HashMap<usize, CallReaction>>> = Mutex::new(None);
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn set_reaction(id: usize, reaction: Option<CallReaction>) {
    let mut guard = REACTIONS.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    match reaction {
        Some(r) => { map.insert(id, r); }
        None => { map.remove(&id); }
    }
}

/// Current reaction registered for `mock_id` (default: warn, the naggy
/// default for an unwrapped mock).
pub fn reaction_for(mock_id: usize) -> CallReaction {
    let guard = REACTIONS.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().and_then(|m| m.get(&mock_id).copied())
        .unwrap_or(CallReaction::Warn)
}

/// Shared wrapper body (`NiceMockImpl`/`NaggyMockImpl`/`StrictMockImpl`
/// differ only in the reaction they install).
pub struct StrictnessImpl<M> {
    mock: M,
    id: usize,
    strictness: Strictness,
}
impl<M> StrictnessImpl<M> {
    fn new(mock: M, strictness: Strictness) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        set_reaction(id, Some(strictness.reaction()));
        Self { mock, id, strictness }
    }
    pub fn mock(&self) -> &M { &self.mock }
    pub fn mock_mut(&mut self) -> &mut M { &mut self.mock }
    pub fn into_inner(self) -> M {
        set_reaction(self.id, None);
        self.mock
    }
    pub fn id(&self) -> usize { self.id }
    pub fn strictness(&self) -> Strictness { self.strictness }
    pub fn reaction(&self) -> CallReaction { reaction_for(self.id) }
}
impl<M> Drop for StrictnessImpl<M> {
    fn drop(&mut self) { set_reaction(self.id, None); }
}
impl<M> std::ops::Deref for StrictnessImpl<M> {
    type Target = M;
    fn deref(&self) -> &M { &self.mock }
}
impl<M> std::ops::DerefMut for StrictnessImpl<M> {
    fn deref_mut(&mut self) -> &mut M { &mut self.mock }
}

macro_rules! strictness_wrapper {
    ($name:ident, $variant:expr, $doc:expr) => {
        #[doc = $doc]
        pub struct $name<M>(StrictnessImpl<M>);
        impl<M> $name<M> {
            pub fn new(mock: M) -> Self {
                Self(StrictnessImpl::new(mock, $variant))
            }
            pub fn mock(&self) -> &M { self.0.mock() }
            pub fn mock_mut(&mut self) -> &mut M { self.0.mock_mut() }
            pub fn into_inner(self) -> M { self.0.into_inner() }
            pub fn id(&self) -> usize { self.0.id() }
            pub fn reaction(&self) -> CallReaction { self.0.reaction() }
        }
        impl<M: Default> Default for $name<M> {
            fn default() -> Self { Self::new(M::default()) }
        }
        impl<M> HasStrictnessModifier for $name<M> {
            const STRICTNESS: Strictness = $variant;
        }
        impl<M> std::ops::Deref for $name<M> {
            type Target = M;
            fn deref(&self) -> &M { self.0.mock() }
        }
        impl<M> std::ops::DerefMut for $name<M> {
            fn deref_mut(&mut self) -> &mut M { self.0.mock_mut() }
        }
    };
}
strictness_wrapper!(NiceMock, Strictness::Nice,
    "`NiceMock<MockClass>`: uninteresting calls are allowed silently.");
strictness_wrapper!(NaggyMock, Strictness::Naggy,
    "`NaggyMock<MockClass>`: uninteresting calls produce warnings (the default).");
strictness_wrapper!(StrictMock, Strictness::Strict,
    "`StrictMock<MockClass>`: uninteresting calls are failures.");

/// Runtime analogue of the `HasStrictnessModifier` static_assert for
/// dynamically-typed mock handles.
pub fn ensure_not_already_wrapped(existing: Option<Strictness>) -> Result<(), String> {
    match existing {
        None => Ok(()),
        Some(s) => Err(format!(
            "mock already has a strictness modifier ({s:?}); nesting NiceMock/NaggyMock/StrictMock is not allowed")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reactions_install_and_uninstall() {
        let nice = NiceMock::new(41i32);
        assert_eq!(nice.reaction(), CallReaction::Allow);
        assert_eq!(*nice + 1, 42);
        let id = nice.id();
        drop(nice);
        assert_eq!(reaction_for(id), CallReaction::Warn);
        let strict = StrictMock::new("m");
        assert_eq!(strict.reaction(), CallReaction::Fail);
        assert_eq!(<StrictMock<i32> as HasStrictnessModifier>::STRICTNESS,
                   Strictness::Strict);
        assert!(ensure_not_already_wrapped(Some(Strictness::Nice)).is_err());
        assert!(ensure_not_already_wrapped(None).is_ok());
    }
}
