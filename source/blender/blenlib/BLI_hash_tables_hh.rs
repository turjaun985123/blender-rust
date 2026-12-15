//! Rust port of upstream Blender file `source/blender/blenlib/BLI_hash_tables.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_hash_tables.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 322;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Shared building blocks for blenlib hash tables: load-factor math,
//! intrusive key-state markers, statistics, and default equality.

/// `ceil(x / y)` for non-negative values.
pub const fn ceil_division(x: i64, y: i64) -> i64 {
    assert!(x >= 0 && y > 0);
    x / y + ((x % y != 0) as i64)
}
pub const fn floor_division(x: i64, y: i64) -> i64 {
    assert!(x >= 0 && y > 0);
    x / y
}
pub const fn ceil_division_by_fraction(x: i64, numerator: i64, denominator: i64) -> i64 {
    ceil_division((x as u64 * denominator as u64) as i64, numerator)
}
pub const fn floor_multiplication_with_fraction(x: i64, numerator: i64, denominator: i64) -> i64 {
    (x as u64 * numerator as u64 / denominator as u64) as i64
}
/// Smallest power of two >= `x` (at least 1).
pub const fn power_of_2_max(x: i64) -> i64 {
    if x <= 1 { 1 } else { 1i64 << (64 - (x - 1).leading_zeros()) }
}
pub const fn total_slot_amount_for_usable_slots(
    min_usable_slots: i64, numerator: i64, denominator: i64,
) -> i64 {
    power_of_2_max(ceil_division_by_fraction(min_usable_slots, numerator, denominator))
}

/// Fractional maximum load factor of a power-of-two-sized table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadFactor { numerator: u8, denominator: u8 }
impl LoadFactor {
    pub const fn new(numerator: u8, denominator: u8) -> Self {
        assert!(numerator > 0 && numerator < denominator);
        Self { numerator, denominator }
    }
    /// Returns `(total_slots, usable_slots)` honoring both minimums.
    pub const fn compute_total_and_usable_slots(
        &self, min_total_slots: i64, min_usable_slots: i64,
    ) -> (i64, i64) {
        assert!(min_total_slots > 0 && (min_total_slots & (min_total_slots - 1)) == 0);
        let mut total = Self::compute_total_slots(min_usable_slots, self.numerator, self.denominator);
        if total < min_total_slots { total = min_total_slots; }
        let usable = floor_multiplication_with_fraction(
            total, self.numerator as i64, self.denominator as i64);
        assert!(min_usable_slots <= usable);
        (total, usable)
    }
    pub const fn compute_total_slots(min_usable_slots: i64, numerator: u8, denominator: u8) -> i64 {
        total_slot_amount_for_usable_slots(min_usable_slots, numerator as i64, denominator as i64)
    }
}

/// Tells an intrusive slot which key values mean empty/removed.
pub trait KeyInfo<Key> {
    fn get_empty() -> Key;
    fn remove(key: &mut Key);
    fn is_empty(key: &Key) -> bool;
    fn is_removed(key: &Key) -> bool;
    fn is_not_empty_or_removed(key: &Key) -> bool { !Self::is_empty(key) && !Self::is_removed(key) }
}

/// Key info with compile-time sentinel values.
pub struct TemplatedKeyInfo<const EMPTY: i64, const REMOVED: i64>;
impl<const EMPTY: i64, const REMOVED: i64> KeyInfo<i64> for TemplatedKeyInfo<EMPTY, REMOVED> {
    fn get_empty() -> i64 { EMPTY }
    fn remove(key: &mut i64) { *key = REMOVED; }
    fn is_empty(key: &i64) -> bool { *key == EMPTY }
    fn is_removed(key: &i64) -> bool { *key == REMOVED }
}
macro_rules! templated_key_info { ($($t:ty),*) => {$( impl<const EMPTY: i64, const REMOVED: i64>
    KeyInfo<$t> for TemplatedKeyInfo<EMPTY, REMOVED> {
    fn get_empty() -> $t { EMPTY as $t }
    fn remove(key: &mut $t) { *key = REMOVED as $t; }
    fn is_empty(key: &$t) -> bool { *key == EMPTY as $t }
    fn is_removed(key: &$t) -> bool { *key == REMOVED as $t }
} )*} }
templated_key_info!(i32, u32, u64, usize);

/// Pointer keys: `usize::MAX` is empty, `usize::MAX - 1` is removed, so a
/// single comparison tells whether a slot is occupied.
pub struct PointerKeyInfo;
impl<T> KeyInfo<*mut T> for PointerKeyInfo {
    fn get_empty() -> *mut T { usize::MAX as *mut T }
    fn remove(key: &mut *mut T) { *key = (usize::MAX - 1) as *mut T; }
    fn is_empty(key: &*mut T) -> bool { *key as usize == usize::MAX }
    fn is_removed(key: &*mut T) -> bool { *key as usize == usize::MAX - 1 }
    fn is_not_empty_or_removed(key: &*mut T) -> bool { (*key as usize) < usize::MAX - 1 }
}
impl<T> KeyInfo<*const T> for PointerKeyInfo {
    fn get_empty() -> *const T { usize::MAX as *const T }
    fn remove(key: &mut *const T) { *key = (usize::MAX - 1) as *const T; }
    fn is_empty(key: &*const T) -> bool { *key as usize == usize::MAX }
    fn is_removed(key: &*const T) -> bool { *key as usize == usize::MAX - 1 }
    fn is_not_empty_or_removed(key: &*const T) -> bool { (*key as usize) < usize::MAX - 1 }
}

/// Interface a hash table exposes for statistics gathering.
pub trait HashTableForStats<Key> {
    fn count_collisions(&self, key: &Key) -> i64;
    fn size(&self) -> i64;
    fn capacity(&self) -> i64;
    fn removed_amount(&self) -> i64;
    fn size_per_element(&self) -> i64;
    fn size_in_bytes(&self) -> i64;
}

#[derive(Clone, Debug)]
pub struct HashTableStats {
    pub keys_by_collision_count: Vec<i64>,
    pub total_collisions: i64,
    pub average_collisions: f32,
    pub size: i64,
    pub capacity: i64,
    pub removed_amount: i64,
    pub load_factor: f32,
    pub removed_load_factor: f32,
    pub size_per_element: i64,
    pub size_in_bytes: i64,
    pub address: usize,
}
impl HashTableStats {
    pub fn new<Key, Table: HashTableForStats<Key>>(table: &Table, keys: &[Key]) -> Self {
        let mut stats = Self {
            keys_by_collision_count: Vec::new(),
            total_collisions: 0,
            average_collisions: 0.0,
            size: table.size(),
            capacity: table.capacity(),
            removed_amount: table.removed_amount(),
            load_factor: 0.0,
            removed_load_factor: 0.0,
            size_per_element: table.size_per_element(),
            size_in_bytes: table.size_in_bytes(),
            address: table as *const Table as usize,
        };
        for key in keys {
            let collisions = table.count_collisions(key);
            if stats.keys_by_collision_count.len() as i64 <= collisions {
                stats.keys_by_collision_count
                    .resize(collisions as usize + 1, 0);
            }
            stats.keys_by_collision_count[collisions as usize] += 1;
            stats.total_collisions += collisions;
        }
        stats.average_collisions = if stats.size == 0 { 0.0 }
            else { stats.total_collisions as f32 / stats.size as f32 };
        stats.load_factor = stats.size as f32 / stats.capacity as f32;
        stats.removed_load_factor = stats.removed_amount as f32 / stats.capacity as f32;
        stats
    }
    /// Human-readable report, same layout as upstream `print`.
    pub fn print(&self, name: &str) -> String {
        let mut out = String::new();
        out += &format!("Hash Table Stats: {name}\n");
        out += &format!("  Address: {:#x}\n", self.address);
        out += &format!("  Total Slots: {}\n", self.capacity);
        out += &format!("  Occupied Slots:  {} ({} %)\n", self.size, self.load_factor * 100.0);
        out += &format!("  Removed Slots: {} ({} %)\n",
                        self.removed_amount, self.removed_load_factor * 100.0);
        out += &format!("  Size: ~{} bytes\n", self.size_in_bytes);
        out += &format!("  Size per Slot: {} bytes\n", self.size_per_element);
        out += &format!("  Average Collisions: {}\n", self.average_collisions);
        for (count, keys) in self.keys_by_collision_count.iter().enumerate() {
            out += &format!("  {count} Collisions: {keys}\n");
        }
        out
    }
}

/// Default equality: plain `==`, generic over both sides so heterogeneous
/// lookups work.
pub fn default_equality<A: PartialEq<B>, B>(a: &A, b: &B) -> bool { a == b }
/// Compare smart/raw pointers by address.
pub fn pointer_comparison<T>(a: *const T, b: *const T) -> bool { a == b }
/// Compare two sequences element-wise.
pub fn sequence_comparison<T: PartialEq>(a: &[T], b: &[T]) -> bool { a == b }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn load_factor_math() {
        let lf = LoadFactor::new(1, 2);
        assert_eq!(lf.compute_total_and_usable_slots(4, 3), (8, 4));
        assert_eq!(lf.compute_total_and_usable_slots(16, 3), (16, 8));
        assert_eq!(ceil_division(7, 2), 4);
        assert_eq!(power_of_2_max(5), 8);
        assert_eq!(power_of_2_max(1), 1);
    }
    #[test]
    fn key_info_sentinels() {
        type Info = TemplatedKeyInfo<-1, -2>;
        assert!(Info::is_empty(&-1i64));
        let mut k = 5i64;
        Info::remove(&mut k);
        assert!(Info::is_removed(&k));
        assert!(<PointerKeyInfo as KeyInfo<*mut u8>>::is_empty(&(usize::MAX as *mut u8)));
        assert!(<PointerKeyInfo as KeyInfo<*mut u8>>::is_not_empty_or_removed(
            &(0x1000usize as *mut u8)));
    }
}
