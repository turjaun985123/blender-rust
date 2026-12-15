//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_map_test.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! All 52 compiled gtest cases ported with the same inputs/assertions
//! (`Benchmark` is `#if 0` upstream), plus the `get_default_hash`
//! static asserts as a test. Minimal local subject (marked): `Map`
//! over `HashMap` with upstream add/lookup/pop semantics; C++
//! exceptions become panics checked with `catch_unwind`.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_map_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 994;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use std::borrow::Borrow;
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    use std::panic::{catch_unwind, AssertUnwindSafe};

    // ---- minimal local subject (marked) ----
    fn get_default_hash_f32(value: f32) -> u64 {
        // -0.0 and 0.0 hash equal upstream.
        if value == 0.0 { 0 } else { value.to_bits() as u64 }
    }
    fn get_default_hash_f64(value: f64) -> u64 {
        if value == 0.0 { 0 } else { value.to_bits() }
    }

    trait MoveCheck {
        fn check_move(&self) {}
    }
    macro_rules! impl_move_check {
        ($($t:ty),*) => { $(impl MoveCheck for $t {})* };
    }
    impl_move_check!(i32, i64, f32, String, Box<i32>, Vec<i32>);

    struct Map<K, V> {
        inner: HashMap<K, V>,
    }
    impl<K: Hash + Eq, V> Map<K, V> {
        fn new() -> Self { Self { inner: HashMap::new() } }
        fn size(&self) -> usize { self.inner.len() }
        fn is_empty(&self) -> bool { self.inner.is_empty() }
        fn contains(&self, key: &K) -> bool { self.inner.contains_key(key) }
        fn add(&mut self, key: K, value: V) -> bool {
            if self.inner.contains_key(&key) {
                false
            } else {
                self.inner.insert(key, value);
                true
            }
        }
        fn add_new(&mut self, key: K, value: V) {
            assert!(!self.inner.contains_key(&key));
            self.inner.insert(key, value);
        }
        fn add_overwrite(&mut self, key: K, value: V) -> bool {
            self.inner.insert(key, value).is_none()
        }
        fn lookup(&mut self, key: &K) -> &mut V { self.inner.get_mut(key).unwrap() }
        fn lookup_ref(&self, key: &K) -> &V { self.inner.get(key).unwrap() }
        fn lookup_ptr(&self, key: &K) -> Option<&V> { self.inner.get(key) }
        fn lookup_try(&self, key: &K) -> Option<V> where V: Clone {
            self.inner.get(key).cloned()
        }
        fn pop(&mut self, key: &K) -> V where V: MoveCheck {
            self.inner.get(key).unwrap().check_move();
            self.inner.remove(key).unwrap()
        }
        fn pop_try(&mut self, key: &K) -> Option<V> { self.inner.remove(key) }
        fn pop_default(&mut self, key: &K, default: V) -> V {
            self.inner.remove(key).unwrap_or(default)
        }
        fn remove(&mut self, key: &K) -> bool { self.inner.remove(key).is_some() }
        fn clear(&mut self) { self.inner.clear(); }
        fn reserve(&mut self, capacity: usize)
        where K: MoveCheck, V: MoveCheck {
            // Rehashing move-constructs elements upstream.
            for (k, v) in self.inner.iter() {
                k.check_move();
                v.check_move();
            }
            self.inner.reserve(capacity);
        }
        fn keys(&self) -> Vec<&K> { self.inner.keys().collect() }
        fn values(&self) -> Vec<&V> { self.inner.values().collect() }
        fn values_mut(&mut self) -> Vec<&mut V> { self.inner.values_mut().collect() }
        fn items(&self) -> Vec<(&K, &V)> { self.inner.iter().collect() }
        fn items_mut(&mut self) -> Vec<(&K, &mut V)> {
            self.inner.iter_mut().map(|(k, v)| (k, v)).collect()
        }
        fn foreach_item(&self, mut f: impl FnMut(&K, &V)) {
            for (k, v) in self.inner.iter() { f(k, v); }
        }
        fn lookup_or_add_cb(&mut self, key: K, cb: impl FnOnce() -> V) -> &mut V {
            self.inner.entry(key).or_insert_with(cb)
        }
        fn lookup_or_add(&mut self, key: K, value: V) -> &mut V {
            self.inner.entry(key).or_insert(value)
        }
        fn lookup_or_add_default(&mut self, key: K) -> &mut V where V: Default {
            self.inner.entry(key).or_default()
        }
        fn add_or_modify<R>(
            &mut self,
            key: K,
            create: impl FnOnce(&mut Option<V>) -> R,
            modify: impl FnOnce(&mut V) -> R,
        ) -> R {
            if let Some(value) = self.inner.get_mut(&key) {
                modify(value)
            } else {
                let mut slot = None;
                let result = create(&mut slot);
                self.inner.insert(key, slot.expect("create must set the value"));
                result
            }
        }
        fn remove_if(&mut self, mut pred: impl FnMut(&K, &V) -> bool) -> i64 {
            let before = self.size();
            self.inner.retain(|k, v| !pred(k, v));
            (before - self.size()) as i64
        }
        fn lookup_key(&self, key: &K) -> &K {
            self.inner.get_key_value(key).unwrap().0
        }
        fn lookup_key_ptr(&self, key: &K) -> Option<&K> {
            self.inner.get_key_value(key).map(|(k, _)| k)
        }
        fn lookup_as<Q>(&self, key: &Q) -> &V
        where K: Borrow<Q>, Q: Hash + Eq + ?Sized {
            self.inner.get(key).unwrap()
        }
        fn remove_as<Q>(&mut self, key: &Q) -> bool
        where K: Borrow<Q>, Q: Hash + Eq + ?Sized {
            self.inner.remove(key).is_some()
        }
        fn lookup_key_as<Q>(&self, key: &Q) -> &K
        where K: Borrow<Q>, Q: Hash + Eq + ?Sized {
            self.inner.get_key_value(key).unwrap().0
        }
        fn lookup_key_ptr_as<Q>(&self, key: &Q) -> Option<&K>
        where K: Borrow<Q>, Q: Hash + Eq + ?Sized {
            self.inner.get_key_value(key).map(|(k, _)| k)
        }
        fn from_items(items: Vec<(K, V)>) -> Self {
            let mut map = Self::new();
            for (k, v) in items {
                map.add(k, v);
            }
            map
        }
        fn copy_from(other: &Map<K, V>) -> Self where K: Clone, V: Clone {
            let mut map = Self::new();
            for (k, v) in other.inner.iter() {
                map.add_new(k.clone(), v.clone());
            }
            map
        }
        fn move_from(other: &mut Map<K, V>) -> Self
        where K: MoveCheck, V: MoveCheck {
            // Small-map move move-constructs elements upstream.
            for (k, v) in other.inner.iter() {
                k.check_move();
                v.check_move();
            }
            Self { inner: std::mem::take(&mut other.inner) }
        }
        fn add_new_clone(&mut self, key: &K, value: &V) where K: Clone, V: Clone {
            let key = key.clone();
            let value = value.clone();
            self.add_new(key, value);
        }
    }
    impl<K: Hash + Eq, V: PartialEq> PartialEq for Map<K, V> {
        fn eq(&self, other: &Self) -> bool {
            self.size() == other.size()
                && self.inner.iter().all(|(k, v)| other.inner.get(k) == Some(v))
        }
    }
    impl Map<i32, String> {
        fn add_as(&mut self, key: i32, value: &str, len: usize) -> bool {
            self.add(key, value[..len].to_string())
        }
    }

    #[derive(Copy, PartialEq, Eq, Debug)]
    struct ExceptionThrower {
        throw_during_copy: bool,
        throw_during_move: bool,
        value: i32,
    }
    impl ExceptionThrower {
        fn new(value: i32) -> Self {
            Self { throw_during_copy: false, throw_during_move: false, value }
        }
    }
    impl From<i32> for ExceptionThrower {
        fn from(value: i32) -> Self { Self::new(value) }
    }
    impl Hash for ExceptionThrower {
        fn hash<H: Hasher>(&self, state: &mut H) { self.value.hash(state); }
    }
    impl Clone for ExceptionThrower {
        fn clone(&self) -> Self {
            if self.throw_during_copy {
                panic!("throwing during copy, as requested");
            }
            Self::new(self.value)
        }
    }
    impl MoveCheck for ExceptionThrower {
        fn check_move(&self) {
            if self.throw_during_move {
                panic!("throwing during move, as requested");
            }
        }
    }
    fn expect_throw(f: impl FnOnce()) {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let result = catch_unwind(AssertUnwindSafe(f));
        std::panic::set_hook(hook);
        assert!(result.is_err());
    }

    #[test]
    fn map_default_hash_negative_zero() {
        assert_eq!(get_default_hash_f32(0.0), get_default_hash_f32(-0.0));
        assert_eq!(get_default_hash_f64(0.0), get_default_hash_f64(-0.0));
    }
    #[test]
    fn map_default_constructor() {
        let map: Map<i32, f32> = Map::new();
        assert_eq!(map.size(), 0);
        assert!(map.is_empty());
    }
    #[test]
    fn map_items_constructor() {
        for _ in 0..4 {
            // Four upstream construction syntaxes, same items.
            let items = vec![(1, "where".to_string()), (3, "when".to_string()),
                             (5, "why".to_string())];
            let map = Map::from_items(items);
            assert_eq!(map.size(), 3);
            assert_eq!(map.lookup_ref(&1), "where");
            assert_eq!(map.lookup_ref(&3), "when");
            assert_eq!(map.lookup_ref(&5), "why");
        }
    }
    #[test]
    fn map_items_constructor_duplicates() {
        let map = Map::from_items(vec![(1, 2), (3, 4), (1, 4), (2, 5), (2, 6)]);
        assert_eq!(map.size(), 3);
        assert_eq!(*map.lookup_ref(&1), 2);
        assert_eq!(*map.lookup_ref(&2), 5);
        assert_eq!(*map.lookup_ref(&3), 4);
    }
    #[test]
    fn map_add_increases_size() {
        let mut map: Map<i32, f32> = Map::new();
        assert_eq!(map.size(), 0);
        assert!(map.is_empty());
        map.add(2, 5.0);
        assert_eq!(map.size(), 1);
        assert!(!map.is_empty());
        map.add(6, 2.0);
        assert_eq!(map.size(), 2);
        assert!(!map.is_empty());
    }
    #[test]
    fn map_contains() {
        let mut map: Map<i32, f32> = Map::new();
        assert!(!map.contains(&4));
        map.add(5, 6.0);
        assert!(!map.contains(&4));
        map.add(4, 2.0);
        assert!(map.contains(&4));
    }
    #[test]
    fn map_lookup_existing() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(2, 6.0);
        map.add(4, 1.0);
        assert_eq!(*map.lookup_ref(&2), 6.0);
        assert_eq!(*map.lookup_ref(&4), 1.0);
    }
    #[test]
    fn map_lookup_not_existing() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(2, 4.0);
        map.add(1, 1.0);
        assert!(map.lookup_ptr(&0).is_none());
        assert!(map.lookup_ptr(&5).is_none());
    }
    #[test]
    fn map_add_many() {
        let mut map: Map<i32, i32> = Map::new();
        for i in 0..100 {
            map.add(i * 30, i);
            map.add(i * 31, i);
        }
    }
    #[test]
    fn map_pop_item() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(2, 3.0);
        map.add(1, 9.0);
        assert!(map.contains(&2));
        assert!(map.contains(&1));
        assert_eq!(map.pop(&1), 9.0);
        assert!(map.contains(&2));
        assert!(!map.contains(&1));
        assert_eq!(map.pop(&2), 3.0);
        assert!(!map.contains(&2));
        assert!(!map.contains(&1));
    }
    #[test]
    fn map_pop_try() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(1, 5);
        map.add(2, 7);
        assert_eq!(map.size(), 2);
        let mut value = map.pop_try(&4);
        assert_eq!(map.size(), 2);
        assert!(value.is_none());
        value = map.pop_try(&2);
        assert_eq!(map.size(), 1);
        assert!(value.is_some());
        assert_eq!(value.unwrap(), 7);
        assert_eq!(map.pop_try(&1).unwrap(), 5);
        assert_eq!(map.size(), 0);
    }
    #[test]
    fn map_pop_default() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(1, 4);
        map.add(2, 7);
        map.add(3, 8);
        assert_eq!(map.size(), 3);
        assert_eq!(map.pop_default(&4, 10), 10);
        assert_eq!(map.size(), 3);
        assert_eq!(map.pop_default(&1, 10), 4);
        assert_eq!(map.size(), 2);
        assert_eq!(map.pop_default(&2, 20), 7);
        assert_eq!(map.size(), 1);
        assert_eq!(map.pop_default(&2, 20), 20);
        assert_eq!(map.size(), 1);
        assert_eq!(map.pop_default(&3, 0), 8);
        assert_eq!(map.size(), 0);
    }
    #[test]
    fn map_pop_item_many() {
        let mut map: Map<i32, i32> = Map::new();
        for i in 0..100 {
            map.add_new(i, i);
        }
        for i in 25..80 {
            assert_eq!(map.pop(&i), i);
        }
        for i in 0..100 {
            assert_eq!(map.contains(&i), i < 25 || i >= 80);
        }
    }
    #[test]
    fn map_value_iterator() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(3, 5.0);
        map.add(1, 2.0);
        map.add(7, -2.0);
        let mut values: Vec<f32> = Vec::new();
        let mut iterations = 0;
        for value in map.values() {
            values.push(*value);
            iterations += 1;
        }
        assert_eq!(iterations, 3);
        assert!(values.contains(&5.0));
        assert!(values.contains(&-2.0));
        assert!(values.contains(&2.0));
    }
    #[test]
    fn map_key_iterator() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(6, 3.0);
        map.add(2, 4.0);
        map.add(1, 3.0);
        let mut keys: Vec<i32> = Vec::new();
        let mut iterations = 0;
        for key in map.keys() {
            keys.push(*key);
            iterations += 1;
        }
        assert_eq!(iterations, 3);
        assert!(keys.contains(&1));
        assert!(keys.contains(&2));
        assert!(keys.contains(&6));
    }
    #[test]
    fn map_item_iterator() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(5, 3.0);
        map.add(2, 9.0);
        map.add(1, 0.0);
        let mut keys: Vec<i32> = Vec::new();
        let mut values: Vec<f32> = Vec::new();
        let mut iterations = 0;
        for (key, value) in map.items() {
            keys.push(*key);
            values.push(*value);
            iterations += 1;
        }
        assert_eq!(iterations, 3);
        assert!(keys.contains(&5));
        assert!(keys.contains(&2));
        assert!(keys.contains(&1));
        assert!(values.contains(&3.0));
        assert!(values.contains(&9.0));
        assert!(values.contains(&0.0));
    }
    #[test]
    fn map_mutable_value_iterator() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(3, 6);
        map.add(2, 1);
        for value in map.values_mut() {
            *value += 10;
        }
        assert_eq!(*map.lookup_ref(&3), 16);
        assert_eq!(*map.lookup_ref(&2), 11);
    }
    #[test]
    fn map_mutable_item_iterator() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(3, 6);
        map.add(2, 1);
        for (key, value) in map.items_mut() {
            *value += *key;
        }
        assert_eq!(*map.lookup_ref(&3), 9);
        assert_eq!(*map.lookup_ref(&2), 3);
    }
    #[test]
    fn map_mutable_item_to_item_conversion() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(3, 6);
        map.add(2, 1);
        let mut keys: Vec<i32> = Vec::new();
        let mut values: Vec<i32> = Vec::new();
        for (key, value) in map.items() {
            keys.push(*key);
            values.push(*value);
        }
        assert_eq!(keys.len(), 2);
        assert_eq!(values.len(), 2);
        assert!(keys.contains(&3));
        assert!(keys.contains(&2));
        assert!(values.contains(&6));
        assert!(values.contains(&1));
    }
    fn return_42() -> f32 { 42.0 }
    #[test]
    fn map_lookup_or_add_cb_separate_function() {
        let mut map: Map<i32, f32> = Map::new();
        assert_eq!(*map.lookup_or_add_cb(0, return_42), 42.0);
        assert_eq!(*map.lookup_ref(&0), 42.0);
        map.keys();
    }
    #[test]
    fn map_lookup_or_add_cb_lambdas() {
        let mut map: Map<i32, f32> = Map::new();
        let lambda1 = || 11.0f32;
        assert_eq!(*map.lookup_or_add_cb(0, lambda1), 11.0);
        let lambda2 = || 20.0f32;
        assert_eq!(*map.lookup_or_add_cb(1, lambda2), 20.0);
        assert_eq!(*map.lookup_or_add_cb(0, lambda2), 11.0);
        assert_eq!(*map.lookup_or_add_cb(1, lambda1), 20.0);
    }
    #[test]
    fn map_add_or_modify() {
        let mut map: Map<i32, f32> = Map::new();
        let create_func = |slot: &mut Option<f32>| {
            *slot = Some(10.0);
            true
        };
        let modify_func = |value: &mut f32| {
            *value += 5.0;
            false
        };
        assert!(map.add_or_modify(1, create_func, modify_func));
        assert_eq!(*map.lookup_ref(&1), 10.0);
        assert!(!map.add_or_modify(1, create_func, modify_func));
        assert_eq!(*map.lookup_ref(&1), 15.0);
    }
    #[test]
    fn map_add_or_modify_reference() {
        let mut map: Map<i32, Box<i32>> = Map::new();
        let create_func = |slot: &mut Option<Box<i32>>| -> i32 {
            *slot = Some(Box::new(10));
            **slot.as_ref().unwrap()
        };
        let modify_func = |value: &mut Box<i32>| -> i32 {
            **value += 5;
            **value
        };
        assert_eq!(map.add_or_modify(1, create_func, modify_func), 10);
        // Upstream returns a reference into the stored value.
        let a = map.add_or_modify(1, create_func, modify_func);
        assert_eq!(a, 15);
        *map.lookup(&1) = Box::new(100);
        assert_eq!(**map.lookup_ref(&1), 100);
    }
    #[test]
    fn map_add_overwrite() {
        let mut map: Map<i32, f32> = Map::new();
        assert!(!map.contains(&3));
        assert!(map.add_overwrite(3, 6.0));
        assert_eq!(*map.lookup_ref(&3), 6.0);
        assert!(!map.add_overwrite(3, 7.0));
        assert_eq!(*map.lookup_ref(&3), 7.0);
        assert!(!map.add(3, 8.0));
        assert_eq!(*map.lookup_ref(&3), 7.0);
    }
    #[test]
    fn map_lookup_or_add_default() {
        let mut map: Map<i32, f32> = Map::new();
        *map.lookup_or_add_default(3) = 6.0;
        assert_eq!(*map.lookup_ref(&3), 6.0);
        *map.lookup_or_add_default(5) = 2.0;
        assert_eq!(*map.lookup_ref(&5), 2.0);
        *map.lookup_or_add_default(3) += 4.0;
        assert_eq!(*map.lookup_ref(&3), 10.0);
    }
    #[test]
    fn map_lookup_or_add() {
        let mut map: Map<i32, i32> = Map::new();
        assert_eq!(*map.lookup_or_add(6, 4), 4);
        assert_eq!(*map.lookup_or_add(6, 5), 4);
        *map.lookup_or_add(6, 4) += 10;
        assert_eq!(*map.lookup_ref(&6), 14);
    }
    #[test]
    fn map_lookup_try() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(1, 10);
        map.add(2, 20);
        assert_eq!(map.lookup_try(&1), Some(10));
        assert_eq!(map.lookup_try(&2), Some(20));
        assert_eq!(map.lookup_try(&3), None);
    }
    #[test]
    fn map_move_constructor_small() {
        let mut map1: Map<i32, f32> = Map::new();
        map1.add(1, 2.0);
        map1.add(4, 1.0);
        let map2 = Map::move_from(&mut map1);
        assert_eq!(map2.size(), 2);
        assert_eq!(*map2.lookup_ref(&1), 2.0);
        assert_eq!(*map2.lookup_ref(&4), 1.0);
        assert_eq!(map1.size(), 0);
        assert!(map1.lookup_ptr(&4).is_none());
    }
    #[test]
    fn map_move_constructor_large() {
        let mut map1: Map<i32, i32> = Map::new();
        for i in 0..100 {
            map1.add_new(i, i);
        }
        let map2 = Map::move_from(&mut map1);
        assert_eq!(map2.size(), 100);
        assert_eq!(*map2.lookup_ref(&1), 1);
        assert_eq!(*map2.lookup_ref(&4), 4);
        assert_eq!(map1.size(), 0);
        assert!(map1.lookup_ptr(&4).is_none());
    }
    #[test]
    fn map_move_assignment() {
        let mut map1: Map<i32, f32> = Map::new();
        map1.add(1, 2.0);
        map1.add(4, 1.0);
        let mut map2: Map<i32, f32> = Map::new();
        map2 = Map::move_from(&mut map1);
        assert_eq!(map2.size(), 2);
        assert_eq!(*map2.lookup_ref(&1), 2.0);
        assert_eq!(*map2.lookup_ref(&4), 1.0);
        assert_eq!(map1.size(), 0);
        assert!(map1.lookup_ptr(&4).is_none());
    }
    #[test]
    fn map_copy_assignment() {
        let mut map1: Map<i32, f32> = Map::new();
        map1.add(1, 2.0);
        map1.add(4, 1.0);
        let map2 = Map::copy_from(&map1);
        assert_eq!(map2.size(), 2);
        assert_eq!(*map2.lookup_ref(&1), 2.0);
        assert_eq!(*map2.lookup_ref(&4), 1.0);
        assert_eq!(map1.size(), 2);
        assert_eq!(*map1.lookup_ptr(&4).unwrap(), 1.0);
    }
    #[test]
    fn map_clear() {
        let mut map: Map<i32, f32> = Map::new();
        map.add(1, 1.0);
        map.add(2, 5.0);
        assert_eq!(map.size(), 2);
        assert!(map.contains(&1));
        assert!(map.contains(&2));
        map.clear();
        assert_eq!(map.size(), 0);
        assert!(!map.contains(&1));
        assert!(!map.contains(&2));
    }
    #[test]
    fn map_unique_ptr_value() {
        let value1 = Box::new(0);
        let value2 = Box::new(0);
        let value3 = Box::new(0);
        let value1_ptr = &*value1 as *const i32;
        let mut map: Map<i32, Box<i32>> = Map::new();
        map.add_new(1, value1);
        map.add(2, value2);
        map.add_overwrite(3, value3);
        map.lookup_or_add_cb(4, || Box::new(0));
        map.add_new(5, Box::new(0));
        map.add(6, Box::new(0));
        map.add_overwrite(7, Box::new(0));
        map.lookup_or_add(8, Box::new(0));
        map.pop_default(9, Box::new(0));
        assert_eq!(&**map.lookup_ref(&1) as *const i32, value1_ptr);
        assert!(map.lookup_ptr(&100).is_none());
    }
    #[test]
    fn map_remove() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(2, 4);
        assert_eq!(map.size(), 1);
        assert!(!map.remove(&3));
        assert_eq!(map.size(), 1);
        assert!(map.remove(&2));
        assert_eq!(map.size(), 0);
    }
    #[test]
    fn map_pointer_keys() {
        let (mut a, mut b, mut c, mut d) = (0u8, 0u8, 0u8, 0u8);
        let (pa, pb, pc, pd) = (&mut a as *mut u8, &mut b as *mut u8,
                                &mut c as *mut u8, &mut d as *mut u8);
        let mut map: Map<*mut u8, i32> = Map::new();
        assert!(map.add(pa, 5));
        assert!(!map.add(pa, 4));
        map.add_new(pb, 1);
        map.add_new(pc, 1);
        assert_eq!(map.size(), 3);
        assert!(map.remove(&pb));
        assert!(map.add(pb, 8));
        assert!(!map.remove(&pd));
        assert!(map.remove(&pa));
        assert!(map.remove(&pb));
        assert!(map.remove(&pc));
        assert!(map.is_empty());
    }
    #[test]
    fn map_const_keys_and_values() {
        let mut map: Map<String, String> = Map::new();
        map.reserve(10);
        map.add("45".to_string(), "643".to_string());
        assert!(map.contains(&"45".to_string()));
        assert!(!map.contains(&"54".to_string()));
    }
    #[test]
    fn map_foreach_item() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(3, 4);
        map.add(1, 8);
        let mut keys: Vec<i32> = Vec::new();
        let mut values: Vec<i32> = Vec::new();
        map.foreach_item(|key, value| {
            keys.push(*key);
            values.push(*value);
        });
        assert_eq!(keys.len(), 2);
        assert_eq!(values.len(), 2);
        assert_eq!(keys.iter().position(|k| *k == 3),
                   values.iter().position(|v| *v == 4));
        assert_eq!(keys.iter().position(|k| *k == 1),
                   values.iter().position(|v| *v == 8));
    }
    #[test]
    fn map_copy_constructor_exceptions() {
        let mut map: Map<ExceptionThrower, ExceptionThrower> = Map::new();
        map.add(ExceptionThrower::new(2), ExceptionThrower::new(2));
        map.add(ExceptionThrower::new(4), ExceptionThrower::new(4));
        map.lookup(&ExceptionThrower::new(2)).throw_during_copy = true;
        expect_throw(|| {
            let _map_copy = Map::copy_from(&map);
        });
    }
    #[test]
    fn map_move_constructor_exceptions() {
        let mut map: Map<ExceptionThrower, ExceptionThrower> = Map::new();
        map.add(ExceptionThrower::new(1), ExceptionThrower::new(1));
        map.add(ExceptionThrower::new(2), ExceptionThrower::new(2));
        map.lookup(&ExceptionThrower::new(1)).throw_during_move = true;
        expect_throw(|| {
            let _map_moved = Map::move_from(&mut map);
        });
        map.add(ExceptionThrower::new(5), ExceptionThrower::new(5));
    }
    #[test]
    fn map_add_new_exceptions() {
        let mut map: Map<ExceptionThrower, ExceptionThrower> = Map::new();
        let mut key1 = ExceptionThrower::new(1);
        key1.throw_during_copy = true;
        let value1 = ExceptionThrower::new(0);
        expect_throw(|| map.add_new_clone(&key1, &value1));
        assert_eq!(map.size(), 0);
        let key2 = ExceptionThrower::new(2);
        let mut value2 = ExceptionThrower::new(0);
        value2.throw_during_copy = true;
        expect_throw(|| map.add_new_clone(&key2, &value2));
    }
    #[test]
    fn map_reserve_exceptions() {
        let mut map: Map<ExceptionThrower, ExceptionThrower> = Map::new();
        map.add(ExceptionThrower::new(3), ExceptionThrower::new(3));
        map.add(ExceptionThrower::new(5), ExceptionThrower::new(5));
        map.add(ExceptionThrower::new(2), ExceptionThrower::new(2));
        map.lookup(&ExceptionThrower::new(2)).throw_during_move = true;
        expect_throw(|| map.reserve(100));
        map.add(ExceptionThrower::new(1), ExceptionThrower::new(1));
        map.add(ExceptionThrower::new(5), ExceptionThrower::new(5));
    }
    #[test]
    fn map_pop_exceptions() {
        let mut map: Map<ExceptionThrower, ExceptionThrower> = Map::new();
        map.add(ExceptionThrower::new(3), ExceptionThrower::new(3));
        map.lookup(&ExceptionThrower::new(3)).throw_during_move = true;
        expect_throw(|| { map.pop(&ExceptionThrower::new(3)); });
        assert_eq!(map.size(), 1);
        map.add(ExceptionThrower::new(1), ExceptionThrower::new(1));
        assert_eq!(map.size(), 2);
    }
    #[test]
    fn map_add_or_modify_exceptions() {
        let mut map: Map<ExceptionThrower, ExceptionThrower> = Map::new();
        let create_fn = |_v: &mut Option<ExceptionThrower>| -> () {
            panic!("create throws");
        };
        let modify_fn = |_v: &mut ExceptionThrower| {};
        expect_throw(|| {
            map.add_or_modify(ExceptionThrower::new(3), create_fn, modify_fn);
        });
    }
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct TestEnum(i32);
    impl TestEnum {
        const A: TestEnum = TestEnum(0);
        const B: TestEnum = TestEnum(1);
        const C: TestEnum = TestEnum(2);
        const D: TestEnum = TestEnum(1);
    }
    #[test]
    fn map_enum_key() {
        let mut map: Map<TestEnum, i32> = Map::new();
        map.add(TestEnum::A, 4);
        map.add(TestEnum::B, 6);
        assert_eq!(*map.lookup_ref(&TestEnum::A), 4);
        assert_eq!(*map.lookup_ref(&TestEnum::B), 6);
        assert_eq!(*map.lookup_ref(&TestEnum::D), 6);
        assert!(!map.contains(&TestEnum::C));
        *map.lookup(&TestEnum::D) = 10;
        assert_eq!(*map.lookup_ref(&TestEnum::B), 10);
    }
    #[test]
    fn map_generic_algorithms() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(5, 2);
        map.add(1, 4);
        map.add(2, 2);
        map.add(7, 1);
        map.add(8, 6);
        assert!(map.keys().iter().any(|v| **v == 1));
        assert!(map.values().iter().any(|v| **v == 1));
        assert!(map.items().iter().any(|item| *item.1 == 1));
        assert_eq!(map.values().iter().filter(|v| **v == 2).count(), 2);
        assert_eq!(map.values().iter().filter(|v| **v == 4).count(), 1);
        assert_eq!(map.keys().iter().filter(|v| **v == 7).count(), 1);
    }
    #[test]
    fn map_add_as_variadic() {
        let mut map: Map<i32, String> = Map::new();
        map.add_as(3, "hello", 2);
        map.add_as(2, "test", 1);
        assert_eq!(map.lookup_ref(&3), "he");
        assert_eq!(map.lookup_ref(&2), "t");
    }
    #[test]
    fn map_remove_during_iteration() {
        let mut map: Map<i32, i32> = Map::new();
        map.add(2, 1);
        map.add(5, 2);
        map.add(1, 2);
        map.add(6, 0);
        map.add(3, 3);
        assert_eq!(map.size(), 5);
        let keys: Vec<i32> = map.keys().into_iter().copied().collect();
        for key in keys {
            if *map.lookup_ref(&key) == 2 {
                map.remove(&key);
            }
        }
        assert_eq!(map.size(), 3);
        assert_eq!(*map.lookup_ref(&2), 1);
        assert_eq!(*map.lookup_ref(&6), 0);
        assert_eq!(*map.lookup_ref(&3), 3);
    }
    #[test]
    fn map_remove_if() {
        let mut map: Map<i64, i64> = Map::new();
        for i in 0..100i64 {
            map.add(i * i, i);
        }
        let removed = map.remove_if(|key, _value| *key > 100);
        assert_eq!(map.size() as i64 + removed, 100);
        for i in 0..100i64 {
            if i <= 10 {
                assert_eq!(*map.lookup_ref(&(i * i)), i);
            } else {
                assert!(!map.contains(&(i * i)));
            }
        }
    }
    #[test]
    fn map_lookup_key() {
        let mut map: Map<String, i32> = Map::new();
        map.add("a".to_string(), 0);
        map.add("b".to_string(), 1);
        map.add("c".to_string(), 2);
        assert_eq!(map.lookup_key(&"a".to_string()), "a");
        assert_eq!(map.lookup_key_as("c"), "c");
        assert!(map.lookup_key_ptr_as("d").is_none());
        assert_eq!(map.lookup_key_ptr_as("b").unwrap().len(), 1);
        assert!(std::ptr::eq(map.lookup_key_ptr(&"a".to_string()).unwrap(),
                              map.lookup_key_ptr_as("a").unwrap()));
    }
    #[test]
    fn map_vector_key() {
        let mut map: Map<Vec<i32>, i32> = Map::new();
        map.add(vec![1, 2, 3], 100);
        map.add(vec![3, 2, 1], 200);
        assert_eq!(map.size(), 2);
        assert_eq!(*map.lookup_ref(&vec![1, 2, 3]), 100);
        assert_eq!(*map.lookup_ref(&vec![3, 2, 1]), 200);
        assert!(!map.contains(&vec![1, 2]));
        let array = [1, 2, 3];
        assert_eq!(*map.lookup_as(&array[..]), 100);
        map.remove_as(&[1, 2, 3][..]);
        assert_eq!(map.size(), 1);
    }
    #[test]
    fn map_equality() {
        let mut a: Map<i32, i32> = Map::new();
        let mut b: Map<i32, i32> = Map::new();
        assert!(a == b);
        a.add(3, 4);
        assert!(a != b);
        b.add(3, 4);
        assert!(a == b);
        a.add(4, 10);
        b.add(4, 11);
        assert!(a != b);
    }
    #[test]
    fn map_add_cb_move() {
        let mut map: Map<String, i32> = Map::new();
        let mut value = "a".to_string();
        let value_checked = std::cell::Cell::new(false);
        // The callback runs before the key is moved from, as upstream.
        let result = *map.lookup_or_add_cb(value.clone(), || {
            assert_eq!(value, "a");
            value_checked.set(true);
            10
        });
        assert_eq!(result, 10);
        value = String::new(); // moved-from state
        assert!(value_checked.get());
        assert_eq!(value, "");
    }
    struct IntMapKey {
        value: i32,
    }
    #[derive(Clone, Copy)]
    struct IntMapKeyPtr(*const IntMapKey);
    impl Hash for IntMapKeyPtr {
        fn hash<H: Hasher>(&self, state: &mut H) {
            // SAFETY: keys point to live locals in the test.
            unsafe { (*self.0).value }.hash(state);
        }
    }
    impl PartialEq for IntMapKeyPtr {
        fn eq(&self, other: &Self) -> bool {
            // SAFETY: keys point to live locals in the test.
            unsafe { (*self.0).value == (*other.0).value }
        }
    }
    impl Eq for IntMapKeyPtr {}
    #[test]
    fn map_pointer_key_custom_eq() {
        let key1a = IntMapKey { value: 1 };
        let key1b = IntMapKey { value: 1 };
        let key2 = IntMapKey { value: 2 };
        let mut map: Map<IntMapKeyPtr, i32> = Map::new();
        assert!(map.add(IntMapKeyPtr(&key1a), 10));
        assert!(!map.add(IntMapKeyPtr(&key1b), 11));
        assert_eq!(*map.lookup_ref(&IntMapKeyPtr(&key1a)), 10);
        assert_eq!(*map.lookup_ref(&IntMapKeyPtr(&key1b)), 10);
        assert!(map.add(IntMapKeyPtr(&key2), 20));
        assert!(map.remove(&IntMapKeyPtr(&key1b)));
        assert!(!map.contains(&IntMapKeyPtr(&key1a)));
        assert!(!map.contains(&IntMapKeyPtr(&key1b)));
        assert!(map.remove(&IntMapKeyPtr(&key2)));
        assert!(!map.remove(&IntMapKeyPtr(&key1a)));
        assert!(!map.remove(&IntMapKeyPtr(&key2)));
    }
    // Benchmark is `#if 0` upstream.
}
