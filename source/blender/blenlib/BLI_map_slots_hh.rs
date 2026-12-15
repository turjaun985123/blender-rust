//! Rust port of upstream Blender file `source/blender/blenlib/BLI_map_slots.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_map_slots.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 362;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Slot types for `Map`: each holds a key, a value, and empty/occupied/
//! removed state. Key/value storage is uninitialized unless occupied,
//! mirroring upstream's `TypedBuffer` layout.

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

/// Construct two values into uninitialized slots; if the second panics,
/// the first is destructed (upstream `initialize_pointer_pair`).
/// # Safety: both destinations are uninitialized storage.
pub unsafe fn initialize_pointer_pair<K, V>(key: K, value: V, dst_key: *mut K, dst_value: *mut V) {
    // SAFETY: forwarded from caller.
    unsafe { dst_key.write(key) }
    let guard = scopeguard_drop(dst_key);
    // SAFETY: forwarded; guard destructs the key if this panics.
    unsafe { dst_value.write(value) }
    std::mem::forget(guard);
}
fn scopeguard_drop<T>(ptr: *mut T) -> impl Drop {
    struct Guard<T>(*mut T);
    impl<T> Drop for Guard<T> {
        fn drop(&mut self) {
            // SAFETY: ptr was just initialized by initialize_pointer_pair.
            unsafe { std::ptr::drop_in_place(self.0) }
        }
    }
    Guard(ptr)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State { Empty, Occupied, Removed }

/// Simplest map slot: separate state byte plus key/value buffers.
pub struct SimpleMapSlot<Key, Value> {
    state: State,
    key_buffer: MaybeUninit<Key>,
    value_buffer: MaybeUninit<Value>,
}
impl<Key, Value> Default for SimpleMapSlot<Key, Value> { fn default() -> Self { Self::new() } }
impl<Key, Value> SimpleMapSlot<Key, Value> {
    pub fn new() -> Self {
        Self { state: State::Empty, key_buffer: MaybeUninit::uninit(),
               value_buffer: MaybeUninit::uninit() }
    }
    pub fn key_ptr(&mut self) -> *mut Key { self.key_buffer.as_mut_ptr() }
    pub fn key_ptr_const(&self) -> *const Key { self.key_buffer.as_ptr() }
    pub fn value_ptr(&mut self) -> *mut Value { self.value_buffer.as_mut_ptr() }
    pub fn value_ptr_const(&self) -> *const Value { self.value_buffer.as_ptr() }
    /// # Safety: slot must be occupied.
    pub unsafe fn key_ref(&self) -> &Key {
        debug_assert!(self.is_occupied());
        // SAFETY: forwarded from caller.
        unsafe { &*self.key_buffer.as_ptr() }
    }
    /// # Safety: slot must be occupied.
    pub unsafe fn value_ref(&self) -> &Value {
        debug_assert!(self.is_occupied());
        // SAFETY: forwarded from caller.
        unsafe { &*self.value_buffer.as_ptr() }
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
    /// Empty/removed -> occupied, constructing key and value.
    pub fn occupy(&mut self, key: Key, _hash: u64, value: Value) {
        assert!(!self.is_occupied());
        // Value first, then key, as upstream (occupy_no_value destructs the
        // value if key construction fails; here both are already values).
        self.value_buffer.write(value);
        self.occupy_no_value(key, _hash);
    }
    /// Like `occupy`, but the value buffer is already constructed.
    pub fn occupy_no_value(&mut self, key: Key, _hash: u64) {
        assert!(!self.is_occupied());
        self.key_buffer.write(key);
        self.state = State::Occupied;
    }
    /// Occupied -> removed, destructing key and value.
    pub fn remove(&mut self) {
        assert!(self.is_occupied());
        // SAFETY: occupied, so both buffers are initialized; state change
        // afterwards prevents double destruction in Drop.
        unsafe {
            std::ptr::drop_in_place(self.key_buffer.as_mut_ptr());
            std::ptr::drop_in_place(self.value_buffer.as_mut_ptr());
        }
        self.state = State::Removed;
    }
}
impl<Key: Clone, Value: Clone> Clone for SimpleMapSlot<Key, Value> {
    fn clone(&self) -> Self {
        let mut slot = Self::new();
        slot.state = self.state;
        if self.is_occupied() {
            // SAFETY: occupied source; destination buffers uninitialized.
            unsafe {
                initialize_pointer_pair(
                    self.key_ref().clone(), self.value_ref().clone(),
                    slot.key_buffer.as_mut_ptr(), slot.value_buffer.as_mut_ptr());
            }
        }
        slot
    }
}
impl<Key, Value> Drop for SimpleMapSlot<Key, Value> {
    fn drop(&mut self) {
        if self.is_occupied() {
            // SAFETY: occupied buffers are initialized, dropped once here.
            unsafe {
                std::ptr::drop_in_place(self.key_buffer.as_mut_ptr());
                std::ptr::drop_in_place(self.value_buffer.as_mut_ptr());
            }
        }
    }
}

/// Map slot that encodes state in sentinel key values (see `KeyInfo`),
/// saving the state byte. Sentinels must be trivially destructible.
pub struct IntrusiveMapSlot<Key, Value, Info: KeyInfo<Key>> {
    key: Key,
    value_buffer: MaybeUninit<Value>,
    _info: std::marker::PhantomData<Info>,
}
impl<Key, Value, Info: KeyInfo<Key>> Default for IntrusiveMapSlot<Key, Value, Info> {
    fn default() -> Self { Self::new() }
}
impl<Key, Value, Info: KeyInfo<Key>> IntrusiveMapSlot<Key, Value, Info> {
    pub fn new() -> Self {
        Self { key: Info::get_empty(), value_buffer: MaybeUninit::uninit(),
               _info: std::marker::PhantomData }
    }
    pub fn key_ptr(&mut self) -> *mut Key { &mut self.key }
    pub fn key_ptr_const(&self) -> *const Key { &self.key }
    pub fn value_ptr(&mut self) -> *mut Value { self.value_buffer.as_mut_ptr() }
    pub fn value_ptr_const(&self) -> *const Value { self.value_buffer.as_ptr() }
    pub fn key_ref(&self) -> &Key { &self.key }
    /// # Safety: slot must be occupied.
    pub unsafe fn value_ref(&self) -> &Value {
        debug_assert!(self.is_occupied());
        // SAFETY: forwarded from caller.
        unsafe { &*self.value_buffer.as_ptr() }
    }
    pub fn is_occupied(&self) -> bool { Info::is_not_empty_or_removed(&self.key) }
    pub fn is_empty(&self) -> bool { Info::is_empty(&self.key) }
    pub fn get_hash(&self, hash: impl Fn(&Key) -> u64) -> u64 {
        assert!(self.is_occupied());
        hash(&self.key)
    }
    pub fn contains<ForwardKey>(
        &self, key: &ForwardKey, is_equal: impl Fn(&ForwardKey, &Key) -> bool, _hash: u64,
    ) -> bool {
        self.is_occupied() && is_equal(key, &self.key)
    }
    pub fn occupy(&mut self, key: Key, hash: u64, value: Value) {
        assert!(!self.is_occupied());
        assert!(Info::is_not_empty_or_removed(&key));
        self.value_buffer.write(value);
        self.occupy_no_value(key, hash);
    }
    pub fn occupy_no_value(&mut self, key: Key, _hash: u64) {
        assert!(!self.is_occupied());
        assert!(Info::is_not_empty_or_removed(&key));
        self.key = key;
    }
    pub fn remove(&mut self) {
        assert!(self.is_occupied());
        // SAFETY: occupied value is initialized; sentinel key afterwards
        // prevents double destruction in Drop.
        unsafe { std::ptr::drop_in_place(self.value_buffer.as_mut_ptr()) }
        Info::remove(&mut self.key);
    }
}
impl<Key: Clone, Value: Clone, Info: KeyInfo<Key>> Clone for IntrusiveMapSlot<Key, Value, Info> {
    fn clone(&self) -> Self {
        let mut slot = Self { key: self.key.clone(), value_buffer: MaybeUninit::uninit(),
                              _info: std::marker::PhantomData };
        if slot.is_occupied() {
            // SAFETY: occupied source value, uninitialized destination.
            slot.value_buffer.write(unsafe { self.value_ref() }.clone());
        }
        slot
    }
}
impl<Key, Value, Info: KeyInfo<Key>> Drop for IntrusiveMapSlot<Key, Value, Info> {
    fn drop(&mut self) {
        if self.is_occupied() {
            // SAFETY: occupied value initialized, dropped once.
            unsafe { std::ptr::drop_in_place(self.value_buffer.as_mut_ptr()) }
        }
    }
}

/// Default slot choice: simple, except pointer keys use the intrusive slot.
pub type DefaultMapSlot<Key, Value> = SimpleMapSlot<Key, Value>;
pub type DefaultPointerMapSlot<Key, Value> = IntrusiveMapSlot<*mut Key, Value, PointerKeyInfo>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple_slot_states() {
        let mut slot: SimpleMapSlot<String, i32> = SimpleMapSlot::new();
        assert!(slot.is_empty());
        slot.occupy(String::from("k"), 0, 3);
        assert!(slot.is_occupied());
        assert!(slot.contains(&String::from("k"), |a, b| a == b, 0));
        assert_eq!(slot.get_hash(|k| k.len() as u64), 1);
        slot.remove();
        assert!(slot.is_removed());
        slot.occupy(String::from("k2"), 0, 4);
        // SAFETY: occupied.
        assert_eq!(unsafe { *slot.value_ref() }, 4);
    }
    #[test]
    fn intrusive_slot_states() {
        let mut slot: IntrusiveMapSlot<i64, String, TemplatedKeyInfo<-1, -2>> =
            IntrusiveMapSlot::new();
        assert!(slot.is_empty());
        slot.occupy(7, 0, String::from("v"));
        assert!(slot.contains(&7i64, |a, b| a == b, 0));
        slot.remove();
        assert!(!slot.is_occupied() && !slot.is_empty());
    }
}
