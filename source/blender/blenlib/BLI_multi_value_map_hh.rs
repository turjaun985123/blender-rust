// Rust port of upstream Blender file `source/blender/blenlib/BLI_multi_value_map.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_multi_value_map.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 189;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Unordered map from a key to an ordered list of values (duplicates
// allowed). Unlike a multimap, each key is stored once.

use std::collections::HashMap;
use std::hash::Hash;

#[derive(Clone, Debug)]
pub struct MultiValueMap<Key, Value> {
    map: HashMap<Key, Vec<Value>>,
}
// Manual impls: derived bounds (Key: PartialEq) are too weak for
// HashMap equality, which requires Key: Eq + Hash.
impl<Key: Eq + Hash, Value: PartialEq> PartialEq for MultiValueMap<Key, Value> {
    fn eq(&self, other: &Self) -> bool { self.map == other.map }
}
impl<Key: Eq + Hash, Value: Eq> Eq for MultiValueMap<Key, Value> {}

impl<Key, Value> Default for MultiValueMap<Key, Value> {
    fn default() -> Self { Self { map: HashMap::new() } }
}

impl<Key: Eq + Hash, Value> MultiValueMap<Key, Value> {
    pub fn new() -> Self { Self::default() }
    /// Append `value` to the list for `key`, creating the list if needed.
    pub fn add(&mut self, key: Key, value: Value) {
        self.map.entry(key).or_default().push(value);
    }
    pub fn add_as(&mut self, key: Key, value: Value) { self.add(key, value) }
    /// Append only if not already present in the key's list.
    pub fn add_non_duplicates(&mut self, key: Key, value: Value)
    where Value: PartialEq {
        let list = self.map.entry(key).or_default();
        if !list.contains(&value) { list.push(value); }
    }
    pub fn add_multiple(&mut self, key: Key, values: &[Value])
    where Value: Clone {
        self.map.entry(key).or_default().extend_from_slice(values);
    }
    /// All values for `key`, or an empty slice when absent.
    pub fn lookup(&self, key: &Key) -> &[Value] {
        self.map.get(key).map_or(&[], Vec::as_slice)
    }
    pub fn lookup_mut(&mut self, key: &Key) -> &mut [Value] {
        self.map.get_mut(key).map_or(&mut [], Vec::as_mut_slice)
    }
    /// Number of keys (a key may hold an empty list).
    pub fn size(&self) -> i64 { self.map.len() as i64 }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn items(&self) -> impl Iterator<Item = (&Key, &[Value])> {
        self.map.iter().map(|(k, v)| (k, v.as_slice()))
    }
    pub fn items_mut(&mut self) -> impl Iterator<Item = (&Key, &mut [Value])> {
        self.map.iter_mut().map(|(k, v)| (k, v.as_mut_slice()))
    }
    pub fn keys(&self) -> impl Iterator<Item = &Key> { self.map.keys() }
    pub fn values(&self) -> impl Iterator<Item = &[Value]> {
        self.map.values().map(Vec::as_slice)
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut [Value]> {
        self.map.values_mut().map(Vec::as_mut_slice)
    }
    pub fn clear(&mut self) { self.map.clear(); }
    pub fn clear_and_shrink(&mut self) { self.map.clear(); self.map.shrink_to_fit(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_values_keep_order() {
        let mut m: MultiValueMap<&str, i32> = MultiValueMap::new();
        m.add("a", 1); m.add("a", 1); m.add("b", 2);
        m.add_non_duplicates("a", 1);
        m.add_multiple("a", &[3, 4]);
        assert_eq!(m.lookup(&"a"), &[1, 1, 3, 4]);
        assert_eq!(m.lookup(&"missing"), &[] as &[i32]);
        assert_eq!(m.size(), 2);
        m.lookup_mut(&"b")[0] = 9;
        assert_eq!(m.lookup(&"b"), &[9]);
        m.clear();
        assert!(m.is_empty());
    }
}
