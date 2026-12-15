//! Rust port of upstream Blender file `source/blender/blenlib/BLI_set_slots.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_set_slots.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 378;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Slot types for `Set`: each holds a key plus empty/occupied/removed
//! state. Key storage is uninitialized unless occupied.

/// Which key values mean empty/removed in an intrusive slot
/// (see `BLI_hash_tables.hh`).
pub trait KeyInfo<Key> {
    fn get_empty() -> Key;
    fn remove(key: &mut Key);
    fn is_empty(key: &Key) -> bool;
    fn is_removed(key: &Key) -> bool;
    fn is_not_empty_or_removed(key: &Key) -> bool {
        !Self::is_empty(key) && !Self::is_removed(key)
    }
}
/// Pointer keys: `usize::MAX` empty, `usize::MAX - 1` removed.
pub struct PointerKeyInfo;
impl<T> KeyInfo<*mut T> for PointerKeyInfo {
    fn get_empty() -> *mut T { usize::MAX as *mut T }
    fn remove(key: &mut *mut T) { *key = (usize::MAX - 1) as *mut T; }
    fn is_empty(key: &*mut T) -> bool { *key as usize == usize::MAX }
    fn is_removed(key: &*mut T) -> bool { *key as usize == usize::MAX - 1 }
    fn is_not_empty_or_removed(key: &*mut T) -> bool { (*key as usize) < usize::MAX - 1 }
}
/// Integer keys with compile-time sentinels.
pub struct TemplatedKeyInfo<const EMPTY: i64, const REMOVED: i64>;
impl<const EMPTY: i64, const REMOVED: i64> KeyInfo<i64> for TemplatedKeyInfo<EMPTY, REMOVED> {
    fn get_empty() -> i64 { EMPTY }
    fn remove(key: &mut i64) { *key = REMOVED; }
    fn is_empty(key: &i64) -> bool { *key == EMPTY }
    fn is_removed(key: &i64) -> bool { *key == REMOVED }
}
impl<const EMPTY: i64, const REMOVED: i64> KeyInfo<i32> for TemplatedKeyInfo<EMPTY, REMOVED> {
    fn get_empty() -> i32 { EMPTY as i32 }
    fn remove(key: &mut i32) { *key = REMOVED as i32; }
    fn is_empty(key: &i32) -> bool { *key == EMPTY as i32 }
    fn is_removed(key: &i32) -> bool { *key == REMOVED as i32 }
}

use std::mem::MaybeUninit;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State { Empty, Occupied, Removed }

/// Simplest set slot: separate state byte plus key buffer.
pub struct SimpleSetSlot<Key> {
    state: State,
    key_buffer: MaybeUninit<Key>,
}
impl<Key> Default for SimpleSetSlot<Key> { fn default() -> Self { Self::new() } }
impl<Key> SimpleSetSlot<Key> {
    pub fn new() -> Self { Self { state: State::Empty, key_buffer: MaybeUninit::uninit() } }
    pub fn key_ptr(&mut self) -> *mut Key { self.key_buffer.as_mut_ptr() }
    pub fn key_ptr_const(&self) -> *const Key { self.key_buffer.as_ptr() }
    /// # Safety: slot must be occupied.
    pub unsafe fn key_ref(&self) -> &Key {
        debug_assert!(self.is_occupied());
        // SAFETY: forwarded from caller.
        unsafe { &*self.key_buffer.as_ptr() }
    }
    pub fn is_occupied(&self) -> bool { self.state == State::Occupied }
    pub fn is_empty(&self) -> bool { self.state == State::Empty }
    pub fn is_removed(&self) -> bool { self.state == State::Removed }
    pub fn get_hash(&self, hash: impl Fn(&Key) -> u64) -> u64 {
        assert!(self.is_occupied());
        // SAFETY: occupied, checked above.
        hash(unsafe { self.key_ref() })
    }
    pub fn contains<ForwardKey>(
        &self, key: &ForwardKey, is_equal: impl Fn(&ForwardKey, &Key) -> bool, _hash: u64,
    ) -> bool {
        // SAFETY: key_ref only read when occupied.
        self.is_occupied() && is_equal(key, unsafe { self.key_ref() })
    }
    pub fn occupy(&mut self, key: Key, _hash: u64) {
        assert!(!self.is_occupied());
        self.key_buffer.write(key);
        self.state = State::Occupied;
    }
    pub fn remove(&mut self) {
        assert!(self.is_occupied());
        // SAFETY: occupied key initialized; state change prevents re-drop.
        unsafe { std::ptr::drop_in_place(self.key_buffer.as_mut_ptr()) }
        self.state = State::Removed;
    }
}
impl<Key: Clone> Clone for SimpleSetSlot<Key> {
    fn clone(&self) -> Self {
        let mut slot = Self::new();
        slot.state = self.state;
        if self.is_occupied() {
            // SAFETY: occupied source, uninitialized destination.
            slot.key_buffer.write(unsafe { self.key_ref() }.clone());
        }
        slot
    }
}
impl<Key> Drop for SimpleSetSlot<Key> {
    fn drop(&mut self) {
        if self.is_occupied() {
            // SAFETY: occupied key initialized, dropped once.
            unsafe { std::ptr::drop_in_place(self.key_buffer.as_mut_ptr()) }
        }
    }
}

/// Set slot that also stores the key's hash, for expensive-to-hash keys
/// such as strings.
pub struct HashedSetSlot<Key> {
    hash: u64,
    state: State,
    key_buffer: MaybeUninit<Key>,
}
impl<Key> Default for HashedSetSlot<Key> { fn default() -> Self { Self::new() } }
impl<Key> HashedSetSlot<Key> {
    pub fn new() -> Self {
        Self { hash: 0, state: State::Empty, key_buffer: MaybeUninit::uninit() }
    }
    pub fn key_ptr(&mut self) -> *mut Key { self.key_buffer.as_mut_ptr() }
    pub fn key_ptr_const(&self) -> *const Key { self.key_buffer.as_ptr() }
    /// # Safety: slot must be occupied.
    pub unsafe fn key_ref(&self) -> &Key {
        debug_assert!(self.is_occupied());
        // SAFETY: forwarded from caller.
        unsafe { &*self.key_buffer.as_ptr() }
    }
    pub fn is_occupied(&self) -> bool { self.state == State::Occupied }
    pub fn is_empty(&self) -> bool { self.state == State::Empty }
    pub fn is_removed(&self) -> bool { self.state == State::Removed }
    /// Stored hash; the hash function argument is ignored, as upstream.
    pub fn get_hash(&self, _hash: impl Fn(&Key) -> u64) -> u64 {
        assert!(self.is_occupied());
        self.hash
    }
    pub fn contains<ForwardKey>(
        &self, key: &ForwardKey, is_equal: impl Fn(&ForwardKey, &Key) -> bool, hash: u64,
    ) -> bool {
        // Hash check first: avoids the equality test on mismatch. The
        // stored hash may be stale when not occupied, which is harmless.
        if self.hash == hash && self.is_occupied() {
            // SAFETY: occupied.
            return is_equal(key, unsafe { self.key_ref() });
        }
        false
    }
    pub fn occupy(&mut self, key: Key, hash: u64) {
        assert!(!self.is_occupied());
        self.key_buffer.write(key);
        self.state = State::Occupied;
        self.hash = hash;
    }
    pub fn remove(&mut self) {
        assert!(self.is_occupied());
        // SAFETY: occupied key initialized; state change prevents re-drop.
        unsafe { std::ptr::drop_in_place(self.key_buffer.as_mut_ptr()) }
        self.state = State::Removed;
    }
}
impl<Key: Clone> Clone for HashedSetSlot<Key> {
    fn clone(&self) -> Self {
        let mut slot = Self::new();
        slot.state = self.state;
        if self.is_occupied() {
            slot.hash = self.hash;
            // SAFETY: occupied source, uninitialized destination.
            slot.key_buffer.write(unsafe { self.key_ref() }.clone());
        }
        slot
    }
}
impl<Key> Drop for HashedSetSlot<Key> {
    fn drop(&mut self) {
        if self.is_occupied() {
            // SAFETY: occupied key initialized, dropped once.
            unsafe { std::ptr::drop_in_place(self.key_buffer.as_mut_ptr()) }
        }
    }
}

/// Set slot encoding state in sentinel key values (see `KeyInfo`).
pub struct IntrusiveSetSlot<Key, Info: KeyInfo<Key>> {
    key: Key,
    _info: std::marker::PhantomData<Info>,
}
impl<Key, Info: KeyInfo<Key>> Default for IntrusiveSetSlot<Key, Info> {
    fn default() -> Self { Self::new() }
}
impl<Key, Info: KeyInfo<Key>> IntrusiveSetSlot<Key, Info> {
    pub fn new() -> Self { Self { key: Info::get_empty(), _info: std::marker::PhantomData } }
    pub fn key_ptr(&mut self) -> *mut Key { &mut self.key }
    pub fn key_ptr_const(&self) -> *const Key { &self.key }
    pub fn key_ref(&self) -> &Key { &self.key }
    pub fn is_occupied(&self) -> bool { Info::is_not_empty_or_removed(&self.key) }
    pub fn is_empty(&self) -> bool { Info::is_empty(&self.key) }
    pub fn get_hash(&self, hash: impl Fn(&Key) -> u64) -> u64 {
        assert!(self.is_occupied());
        hash(&self.key)
    }
    pub fn contains<ForwardKey>(
        &self, key: &ForwardKey, is_equal: impl Fn(&Key, &ForwardKey) -> bool, _hash: u64,
    ) -> bool {
        self.is_occupied() && is_equal(&self.key, key)
    }
    pub fn occupy(&mut self, key: Key, _hash: u64) {
        assert!(!self.is_occupied());
        assert!(Info::is_not_empty_or_removed(&key));
        self.key = key;
    }
    pub fn remove(&mut self) {
        assert!(self.is_occupied());
        Info::remove(&mut self.key);
    }
}
impl<Key: Clone, Info: KeyInfo<Key>> Clone for IntrusiveSetSlot<Key, Info> {
    fn clone(&self) -> Self {
        Self { key: self.key.clone(), _info: std::marker::PhantomData }
    }
}

/// Integer set slot with sentinel empty/removed values.
pub type IntegerSetSlot<const EMPTY: i64, const REMOVED: i64> =
    IntrusiveSetSlot<i64, TemplatedKeyInfo<EMPTY, REMOVED>>;

/// Default slot choices: simple in general, hashed for strings, intrusive
/// for pointer keys.
pub type DefaultSetSlot<Key> = SimpleSetSlot<Key>;
pub type DefaultStringSetSlot = HashedSetSlot<String>;
pub type DefaultPointerSetSlot<Key> = IntrusiveSetSlot<*mut Key, PointerKeyInfo>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_kinds() {
        let mut simple: SimpleSetSlot<String> = SimpleSetSlot::new();
        simple.occupy(String::from("a"), 0);
        assert!(simple.contains(&String::from("a"), |a, b| a == b, 0));
        simple.remove();
        assert!(simple.is_removed());

        let mut hashed: HashedSetSlot<String> = HashedSetSlot::new();
        hashed.occupy(String::from("b"), 123);
        assert_eq!(hashed.get_hash(|_| 0), 123);
        assert!(!hashed.contains(&String::from("b"), |a, b| a == b, 999));
        assert!(hashed.contains(&String::from("b"), |a, b| a == b, 123));

        let mut intrusive: IntegerSetSlot<-1, -2> = IntrusiveSetSlot::new();
        assert!(intrusive.is_empty());
        intrusive.occupy(5, 0);
        assert!(intrusive.contains(&5i64, |a, b| a == b, 0));
        intrusive.remove();
        assert!(!intrusive.is_occupied());
    }
}
