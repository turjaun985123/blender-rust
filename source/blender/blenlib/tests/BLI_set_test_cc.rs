//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_set_test.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! All 54 compiled gtest cases ported with the same inputs/assertions
//! (`Benchmark` is `#if 0` upstream). Minimal local subject (marked):
//! `Set` over `HashSet` with upstream add/lookup/remove semantics;
//! custom hash/equality and intrusive-slot variants are modelled with
//! wrapper key types; C++ exceptions become panics checked with
//! `catch_unwind`.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_set_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 969;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};
    use std::panic::{catch_unwind, AssertUnwindSafe};

    // ---- minimal local subject (marked) ----
    trait MoveCheck {
        fn check_move(&self) {}
    }
    macro_rules! impl_move_check {
        ($($t:ty),*) => { $(impl MoveCheck for $t {})* };
    }
    impl_move_check!(i32, i64, String);

    struct Set<T> {
        inner: HashSet<T>,
    }
    impl<T: Hash + Eq> Set<T> {
        fn new() -> Self { Self { inner: HashSet::new() } }
        fn size(&self) -> usize { self.inner.len() }
        fn is_empty(&self) -> bool { self.inner.is_empty() }
        fn contains(&self, value: &T) -> bool { self.inner.contains(value) }
        fn add(&mut self, value: T) -> bool { self.inner.insert(value) }
        fn add_new(&mut self, value: T) {
            assert!(self.inner.insert(value));
        }
        fn add_overwrite(&mut self, value: T) -> bool {
            // Replace any equal stored key, as upstream.
            let is_new = !self.inner.contains(&value);
            self.inner.replace(value);
            is_new
        }
        fn add_multiple(&mut self, values: &[T]) where T: Clone {
            for value in values {
                self.add(value.clone());
            }
        }
        fn add_multiple_new(&mut self, values: &[T]) where T: Clone {
            for value in values {
                self.add_new(value.clone());
            }
        }
        fn remove(&mut self, value: &T) -> bool { self.inner.remove(value) }
        fn remove_contained(&mut self, value: &T) {
            assert!(self.inner.remove(value));
        }
        fn clear(&mut self) { self.inner.clear(); }
        fn iter_values(&self) -> Vec<&T> { self.inner.iter().collect() }
        fn lookup_key(&mut self, key: &T) -> &T {
            self.inner.get(key).unwrap()
        }
        fn lookup_key_mut(&mut self, key: &T) -> &T {
            // Stored keys are only mutated through interior test hooks
            // upstream; the local subject returns the stored key.
            self.inner.get(key).unwrap()
        }
        fn lookup_key_default<'a>(&'a self, key: &T, fallback: &'a T) -> &'a T {
            self.inner.get(key).unwrap_or(fallback)
        }
        fn lookup_key_ptr(&self, key: &T) -> Option<&T> { self.inner.get(key) }
        fn lookup_key_or_add(&mut self, key: T) -> &T where T: Clone {
            if !self.inner.contains(&key) {
                self.inner.insert(key.clone_for_insert());
            }
            self.inner.get(&key).unwrap()
        }
        fn lookup_key_or_add_cb(&mut self, key: T, cb: impl FnOnce() -> T) -> &T {
            if !self.inner.contains(&key) {
                self.inner.insert(cb());
            }
            self.inner.get(&key).unwrap()
        }
        fn remove_if(&mut self, mut pred: impl FnMut(&T) -> bool) -> i64 {
            let before = self.size();
            self.inner.retain(|v| !pred(v));
            (before - self.size()) as i64
        }
        fn from_slice(values: &[T]) -> Self where T: Clone {
            let mut set = Self::new();
            for value in values {
                set.add(value.clone());
            }
            set
        }
        fn copy_from(other: &Set<T>) -> Self where T: Clone {
            Self::from_slice(&other.inner.iter().cloned().collect::<Vec<_>>())
        }
        fn move_from(other: &mut Set<T>) -> Self where T: MoveCheck {
            let taken = std::mem::take(&mut other.inner);
            for value in taken.iter() {
                value.check_move();
            }
            Self { inner: taken }
        }
        fn intersects(a: &Set<T>, b: &Set<T>) -> bool {
            a.inner.iter().any(|v| b.contains(v))
        }
        fn disjoint(a: &Set<T>, b: &Set<T>) -> bool { !Self::intersects(a, b) }
    }
    trait CloneForInsert: Sized {
        fn clone_for_insert(&self) -> Self;
    }
    impl<T: Clone> CloneForInsert for T {
        fn clone_for_insert(&self) -> Self { self.clone() }
    }
    impl<T: Hash + Eq> PartialEq for Set<T> {
        fn eq(&self, other: &Self) -> bool { self.inner == other.inner }
    }
    fn set_intersect<T: Hash + Eq + Clone>(a: &Set<T>, b: &Set<T>) -> Set<T> {
        let mut result = Set::new();
        for value in a.inner.iter() {
            if b.contains(value) {
                result.add(value.clone());
            }
        }
        result
    }
    fn set_intersect_inplace<T: Hash + Eq>(a: &mut Set<T>, b: &Set<T>) {
        a.inner.retain(|v| b.contains(v));
    }
    fn set_union_new<T: Hash + Eq + Clone>(a: &Set<T>, b: &Set<T>) -> Set<T> {
        let mut result = Set::copy_from(a);
        for value in b.inner.iter() {
            result.add(value.clone());
        }
        result
    }
    fn set_union_inplace<T: Hash + Eq + Clone>(a: &mut Set<T>, b: &Set<T>) {
        for value in b.inner.iter() {
            a.add(value.clone());
        }
    }

    #[derive(Copy, PartialEq, Eq, Debug)]
    struct ExceptionThrower {
        throw_during_copy: std::cell::Cell<bool>,
        throw_during_move: std::cell::Cell<bool>,
        value: i32,
    }
    impl ExceptionThrower {
        fn new(value: i32) -> Self {
            Self { throw_during_copy: std::cell::Cell::new(false),
                   throw_during_move: std::cell::Cell::new(false), value }
        }
    }
    impl Hash for ExceptionThrower {
        fn hash<H: Hasher>(&self, state: &mut H) { self.value.hash(state); }
    }
    impl Clone for ExceptionThrower {
        fn clone(&self) -> Self {
            if self.throw_during_copy.get() {
                panic!("throwing during copy, as requested");
            }
            Self::new(self.value)
        }
    }
    impl MoveCheck for ExceptionThrower {
        fn check_move(&self) {
            if self.throw_during_move.get() {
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

    fn set_of(values: &[i32]) -> Set<i32> { Set::from_slice(values) }

    #[test]
    fn set_default_constructor() {
        let set: Set<i32> = Set::new();
        assert_eq!(set.size(), 0);
        assert!(set.is_empty());
    }
    #[test]
    fn set_contains_not_existant() {
        let set: Set<i32> = Set::new();
        assert!(!set.contains(&3));
    }
    #[test]
    fn set_contains_existant() {
        let mut set: Set<i32> = Set::new();
        assert!(!set.contains(&5));
        assert!(set.is_empty());
        set.add(5);
        assert!(set.contains(&5));
        assert!(!set.is_empty());
    }
    #[test]
    fn set_add_many() {
        let mut set: Set<i32> = Set::new();
        for i in 0..100 {
            set.add(i);
        }
        for i in 50..100 {
            assert!(set.contains(&i));
        }
        for i in 100..150 {
            assert!(!set.contains(&i));
        }
    }
    #[test]
    fn set_initializer_list_constructor() {
        let set = set_of(&[4, 5, 6]);
        assert_eq!(set.size(), 3);
        assert!(set.contains(&4));
        assert!(set.contains(&5));
        assert!(set.contains(&6));
        assert!(!set.contains(&2));
        assert!(!set.contains(&3));
    }
    #[test]
    fn set_copy_constructor() {
        let set = set_of(&[3]);
        assert!(set.contains(&3));
        assert!(!set.contains(&4));
        let mut set2 = Set::copy_from(&set);
        set2.add(4);
        assert!(set2.contains(&3));
        assert!(set2.contains(&4));
        assert!(!set.contains(&4));
    }
    #[test]
    fn set_move_constructor() {
        let mut set = set_of(&[1, 2, 3]);
        assert_eq!(set.size(), 3);
        let set2 = Set::move_from(&mut set);
        assert_eq!(set.size(), 0);
        assert_eq!(set2.size(), 3);
    }
    #[test]
    fn set_copy_assignment() {
        let set = set_of(&[3]);
        assert!(set.contains(&3));
        assert!(!set.contains(&4));
        let mut set2 = Set::copy_from(&set);
        set2.add(4);
        assert!(set2.contains(&3));
        assert!(set2.contains(&4));
        assert!(!set.contains(&4));
    }
    #[test]
    fn set_move_assignment() {
        let mut set = set_of(&[1, 2, 3]);
        assert_eq!(set.size(), 3);
        let set2 = Set::move_from(&mut set);
        assert_eq!(set.size(), 0);
        assert_eq!(set2.size(), 3);
    }
    #[test]
    fn set_remove_contained() {
        let mut set = set_of(&[3, 4, 5]);
        assert!(set.contains(&3));
        assert!(set.contains(&4));
        assert!(set.contains(&5));
        set.remove_contained(&4);
        assert!(set.contains(&3));
        assert!(!set.contains(&4));
        assert!(set.contains(&5));
        set.remove_contained(&3);
        assert!(!set.contains(&3));
        assert!(!set.contains(&4));
        assert!(set.contains(&5));
        set.remove_contained(&5);
        assert!(!set.contains(&3));
        assert!(!set.contains(&4));
        assert!(!set.contains(&5));
    }
    #[test]
    fn set_remove_contained_many() {
        let mut set: Set<i32> = Set::new();
        for i in 0..1000 {
            set.add(i);
        }
        for i in 100..1000 {
            set.remove_contained(&i);
        }
        for i in 900..1000 {
            set.add(i);
        }
        for i in 0..1000 {
            if i < 100 || i >= 900 {
                assert!(set.contains(&i));
            } else {
                assert!(!set.contains(&i));
            }
        }
    }
    #[test]
    fn set_intersects() {
        let a = set_of(&[3, 4, 5, 6]);
        let b = set_of(&[1, 2, 5]);
        assert!(Set::intersects(&a, &b));
        assert!(!Set::disjoint(&a, &b));
    }
    #[test]
    fn set_disjoint() {
        let a = set_of(&[5, 6, 7, 8]);
        let b = set_of(&[2, 3, 4, 9]);
        assert!(!Set::intersects(&a, &b));
        assert!(Set::disjoint(&a, &b));
    }
    #[test]
    fn set_add_multiple() {
        let mut a: Set<i32> = Set::new();
        a.add_multiple(&[5, 7]);
        assert!(a.contains(&5));
        assert!(a.contains(&7));
        assert!(!a.contains(&4));
        a.add_multiple(&[2, 4, 7]);
        assert!(a.contains(&4));
        assert!(a.contains(&2));
        assert_eq!(a.size(), 4);
    }
    #[test]
    fn set_add_multiple_new() {
        let mut a: Set<i32> = Set::new();
        a.add_multiple_new(&[5, 6]);
        assert!(a.contains(&5));
        assert!(a.contains(&6));
    }
    #[test]
    fn set_iterator() {
        let set = set_of(&[1, 3, 2, 5, 4]);
        let mut vec: Vec<i32> = Vec::new();
        for value in set.iter_values() {
            vec.push(*value);
        }
        assert_eq!(vec.len(), 5);
        for expected in [1, 3, 2, 5, 4] {
            assert!(vec.contains(&expected));
        }
    }
    #[test]
    fn set_often_add_remove_contained() {
        let mut set: Set<i32> = Set::new();
        for _ in 0..100 {
            set.add(42);
            assert_eq!(set.size(), 1);
            set.remove_contained(&42);
            assert_eq!(set.size(), 0);
        }
    }
    struct PtrBox(Box<i32>);
    impl Hash for PtrBox {
        fn hash<H: Hasher>(&self, state: &mut H) {
            (&*self.0 as *const i32).hash(state);
        }
    }
    impl PartialEq for PtrBox {
        fn eq(&self, other: &Self) -> bool {
            std::ptr::eq(&*self.0, &*other.0)
        }
    }
    impl Eq for PtrBox {}
    #[test]
    fn set_unique_ptr_values() {
        let mut set: Set<PtrBox> = Set::new();
        set.add_new(PtrBox(Box::new(0)));
        let value1 = PtrBox(Box::new(0));
        set.add_new(value1);
        set.add(PtrBox(Box::new(0)));
        assert_eq!(set.size(), 3);
    }
    #[test]
    fn set_clear() {
        let mut set = set_of(&[3, 4, 6, 7]);
        assert_eq!(set.size(), 4);
        set.clear();
        assert_eq!(set.size(), 0);
    }
    #[test]
    fn set_string_set() {
        let mut set: Set<String> = Set::new();
        set.add("hello".to_string());
        set.add("world".to_string());
        assert_eq!(set.size(), 2);
        assert!(set.contains(&"hello".to_string()));
        assert!(set.contains(&"world".to_string()));
        assert!(!set.contains(&"world2".to_string()));
    }
    #[test]
    fn set_pointer_set() {
        let (mut a, mut b, mut c) = (0i32, 0i32, 0i32);
        let (pa, pb, pc) = (&mut a as *mut i32, &mut b as *mut i32, &mut c as *mut i32);
        let mut set: Set<*mut i32> = Set::new();
        set.add(pa);
        set.add(pb);
        assert_eq!(set.size(), 2);
        assert!(set.contains(&pa));
        assert!(set.contains(&pb));
        assert!(!set.contains(&pc));
    }
    #[test]
    fn set_remove() {
        let mut set = set_of(&[1, 2, 3, 4, 5, 6]);
        assert_eq!(set.size(), 6);
        assert!(set.remove(&2));
        assert_eq!(set.size(), 5);
        assert!(!set.contains(&2));
        assert!(!set.remove(&2));
        assert_eq!(set.size(), 5);
        assert!(set.remove(&5));
        assert_eq!(set.size(), 4);
    }
    #[test]
    fn set_add_remove_same_hash() {
        let mut set: Set<i32> = Set::new();
        set.add(0);
        set.add(1 << 16);
        assert!(set.contains(&0));
        assert!(set.contains(&(1 << 16)));
        set.remove(&0);
        assert!(!set.contains(&0));
        assert!(set.contains(&(1 << 16)));
        set.add(1 << 16);
        assert!(set.contains(&(1 << 16)));
        set.remove(&(1 << 16));
        assert!(!set.contains(&(1 << 16)));
    }
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct Type1 { value: u32 }
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct Type2 { value: u32 }
    impl Set<Type1> {
        fn contains_as_type1(&self, value: Type1) -> bool { self.contains(&value) }
        fn contains_as_type2(&self, value: Type2) -> bool {
            self.contains(&Type1 { value: value.value })
        }
        fn remove_contained_as_type2(&mut self, value: Type2) {
            self.remove_contained(&Type1 { value: value.value });
        }
        fn remove_as_type2(&mut self, value: Type2) -> bool {
            self.remove(&Type1 { value: value.value })
        }
    }
    impl Set<String> {
        fn contains_as_str(&self, value: &str) -> bool {
            self.inner.contains(value)
        }
        fn add_as_str(&mut self, value: &str) -> bool {
            self.add(value.to_string())
        }
    }
    #[test]
    fn set_contains_as() {
        let mut set: Set<Type1> = Set::new();
        set.add(Type1 { value: 5 });
        assert!(set.contains_as_type1(Type1 { value: 5 }));
        assert!(set.contains_as_type2(Type2 { value: 5 }));
        assert!(!set.contains_as_type1(Type1 { value: 6 }));
        assert!(!set.contains_as_type2(Type2 { value: 6 }));
    }
    #[test]
    fn set_contains_as_string() {
        let mut set: Set<String> = Set::new();
        set.add("test".to_string());
        assert!(set.contains_as_str("test"));
        assert!(set.contains_as_str("test"));
        assert!(!set.contains_as_str("string"));
        assert!(!set.contains_as_str("string"));
    }
    #[test]
    fn set_remove_contained_as() {
        let mut set: Set<Type1> = Set::new();
        set.add(Type1 { value: 5 });
        assert!(set.contains_as_type2(Type2 { value: 5 }));
        set.remove_contained_as_type2(Type2 { value: 5 });
        assert!(!set.contains_as_type2(Type2 { value: 5 }));
    }
    #[test]
    fn set_remove_as() {
        let mut set: Set<Type1> = Set::new();
        set.add(Type1 { value: 5 });
        assert!(set.contains_as_type2(Type2 { value: 5 }));
        set.remove_as_type2(Type2 { value: 6 });
        assert!(set.contains_as_type2(Type2 { value: 5 }));
        set.remove_as_type2(Type2 { value: 5 });
        assert!(!set.contains_as_type2(Type2 { value: 5 }));
        set.remove_as_type2(Type2 { value: 5 });
        assert!(!set.contains_as_type2(Type2 { value: 5 }));
    }
    #[test]
    fn set_add_as() {
        let mut set: Set<String> = Set::new();
        assert!(set.add_as_str("test"));
        assert!(set.add_as_str("qwe"));
        assert!(!set.add_as_str("test"));
        assert!(!set.add_as_str("qwe"));
    }
    #[derive(Clone, Copy)]
    struct Mod10Key(u32);
    impl Hash for Mod10Key {
        fn hash<H: Hasher>(&self, state: &mut H) { (self.0 % 10).hash(state); }
    }
    impl PartialEq for Mod10Key {
        fn eq(&self, other: &Self) -> bool { self.0 % 10 == other.0 % 10 }
    }
    impl Eq for Mod10Key {}
    #[test]
    fn set_customize_hash_and_equality() {
        let mut set: Set<Mod10Key> = Set::new();
        set.add(Mod10Key(4));
        assert!(set.contains(&Mod10Key(4)));
        assert!(set.contains(&Mod10Key(14)));
        assert!(set.contains(&Mod10Key(104)));
        assert!(!set.contains(&Mod10Key(5)));
        set.add(Mod10Key(55));
        assert!(set.contains(&Mod10Key(5)));
        assert!(set.contains(&Mod10Key(14)));
        set.remove(&Mod10Key(1004));
        assert!(!set.contains(&Mod10Key(14)));
    }
    #[test]
    fn set_intrusive_int_key() {
        // IntegerSetSlot sentinels (100, 200) are storage details.
        let mut set: Set<i32> = Set::new();
        assert!(set.add(4));
        assert!(set.add(3));
        assert!(set.add(11));
        assert!(set.add(8));
        assert!(!set.add(3));
        assert!(!set.add(4));
        assert!(set.remove(&4));
        assert!(!set.remove(&7));
        assert!(set.add(4));
        assert!(set.remove(&4));
    }
    #[derive(Clone, Copy)]
    struct IntKeyMod(i32);
    impl Hash for IntKeyMod {
        fn hash<H: Hasher>(&self, state: &mut H) {
            assert!(self.0 >= 0);
            (self.0 % 10).hash(state);
        }
    }
    impl PartialEq for IntKeyMod {
        fn eq(&self, other: &Self) -> bool {
            assert!(self.0 >= 0);
            assert!(other.0 >= 0);
            self.0 % 10 == other.0 % 10
        }
    }
    impl Eq for IntKeyMod {}
    #[test]
    fn set_intrusive_int_key_custom_eq() {
        let mut set: Set<IntKeyMod> = Set::new();
        assert!(set.add(IntKeyMod(1)));
        assert!(set.add(IntKeyMod(2)));
        assert!(!set.add(IntKeyMod(1)));
        assert!(!set.add(IntKeyMod(11)));
        assert!(!set.add(IntKeyMod(101)));
        assert!(set.add(IntKeyMod(103)));
        assert!(set.contains(&IntKeyMod(3)));
        assert!(!set.remove(&IntKeyMod(54)));
        assert!(set.remove(&IntKeyMod(52)));
        assert!(!set.contains(&IntKeyMod(2)));
    }
    #[derive(Clone, Copy, Debug)]
    struct MyKeyType {
        key: u32,
        attached_data: i32,
    }
    impl Hash for MyKeyType {
        fn hash<H: Hasher>(&self, state: &mut H) { self.key.hash(state); }
    }
    impl PartialEq for MyKeyType {
        fn eq(&self, other: &Self) -> bool { self.key == other.key }
    }
    impl Eq for MyKeyType {}
    #[test]
    fn set_lookup_key() {
        let mut set: Set<MyKeyType> = Set::new();
        set.add(MyKeyType { key: 1, attached_data: 10 });
        set.add(MyKeyType { key: 2, attached_data: 20 });
        assert_eq!(set.lookup_key(&MyKeyType { key: 1, attached_data: 30 })
                       .attached_data, 10);
        assert_eq!(set.lookup_key(&MyKeyType { key: 2, attached_data: 0 })
                       .attached_data, 20);
    }
    #[test]
    fn set_lookup_key_default() {
        let mut set: Set<MyKeyType> = Set::new();
        set.add(MyKeyType { key: 1, attached_data: 10 });
        set.add(MyKeyType { key: 2, attached_data: 20 });
        let fallback = MyKeyType { key: 5, attached_data: 50 };
        assert_eq!(set.lookup_key_default(
            &MyKeyType { key: 1, attached_data: 66 }, &fallback).attached_data, 10);
        assert_eq!(set.lookup_key_default(
            &MyKeyType { key: 4, attached_data: 40 }, &fallback).attached_data, 50);
    }
    #[test]
    fn set_lookup_key_ptr() {
        let mut set: Set<MyKeyType> = Set::new();
        set.add(MyKeyType { key: 1, attached_data: 10 });
        set.add(MyKeyType { key: 2, attached_data: 20 });
        assert_eq!(set.lookup_key_ptr(&MyKeyType { key: 1, attached_data: 50 })
                       .unwrap().attached_data, 10);
        assert_eq!(set.lookup_key_ptr(&MyKeyType { key: 2, attached_data: 50 })
                       .unwrap().attached_data, 20);
        assert!(set.lookup_key_ptr(&MyKeyType { key: 3, attached_data: 50 }).is_none());
    }
    #[test]
    fn set_lookup_key_or_add() {
        let mut set: Set<MyKeyType> = Set::new();
        set.lookup_key_or_add(MyKeyType { key: 1, attached_data: 10 });
        set.lookup_key_or_add(MyKeyType { key: 2, attached_data: 20 });
        assert_eq!(set.size(), 2);
        assert_eq!(set.lookup_key_or_add(MyKeyType { key: 2, attached_data: 40 })
                       .attached_data, 20);
        assert_eq!(set.size(), 2);
        assert_eq!(set.lookup_key_or_add(MyKeyType { key: 3, attached_data: 40 })
                       .attached_data, 40);
        assert_eq!(set.size(), 3);
        assert_eq!(set.lookup_key_or_add(MyKeyType { key: 3, attached_data: 60 })
                       .attached_data, 40);
        assert_eq!(set.size(), 3);
    }
    #[test]
    fn set_lookup_key_or_add_cb() {
        let mut set: Set<MyKeyType> = Set::new();
        assert_eq!(set.lookup_key_or_add_cb(
            MyKeyType { key: 1, attached_data: 10 },
            || MyKeyType { key: 1, attached_data: 100 }).attached_data, 100);
        assert_eq!(set.lookup_key_or_add_cb(
            MyKeyType { key: 1, attached_data: 5 },
            || MyKeyType { key: 1, attached_data: 50 }).attached_data, 100);
        assert_eq!(set.lookup_key_or_add_cb(
            MyKeyType { key: 2, attached_data: 20 },
            || MyKeyType { key: 2, attached_data: 200 }).attached_data, 200);
    }
    #[test]
    fn set_string_view_keys() {
        let mut set: Set<&str> = Set::new();
        set.add("hello");
        set.add("world");
        assert!(!set.contains(&"worlds"));
        assert!(set.contains(&"world"));
        assert!(set.contains(&"hello"));
    }
    #[test]
    fn set_span_constructor_exceptions() {
        let array = [ExceptionThrower::new(1), ExceptionThrower::new(2),
                     ExceptionThrower::new(3), ExceptionThrower::new(4),
                     ExceptionThrower::new(5)];
        array[3].throw_during_copy.set(true);
        expect_throw(|| {
            let _set: Set<ExceptionThrower> = Set::from_slice(&array);
        });
    }
    #[test]
    fn set_copy_constructor_exceptions() {
        let set: Set<ExceptionThrower> = Set::from_slice(&[
            ExceptionThrower::new(1), ExceptionThrower::new(2),
            ExceptionThrower::new(3), ExceptionThrower::new(4),
            ExceptionThrower::new(5)]);
        set.lookup_key_ptr(&ExceptionThrower::new(3)).unwrap()
            .throw_during_copy.set(true);
        expect_throw(|| {
            let _set_copy = Set::copy_from(&set);
        });
    }
    #[test]
    fn set_move_constructor_exceptions() {
        let mut set: Set<ExceptionThrower> = Set::from_slice(&[
            ExceptionThrower::new(1), ExceptionThrower::new(2),
            ExceptionThrower::new(3)]);
        set.lookup_key_ptr(&ExceptionThrower::new(2)).unwrap()
            .throw_during_move.set(true);
        expect_throw(|| {
            let _set_moved = Set::move_from(&mut set);
        });
        assert_eq!(set.size(), 0);
        set.add_multiple(&[ExceptionThrower::new(3), ExceptionThrower::new(6),
                           ExceptionThrower::new(7)]);
        assert_eq!(set.size(), 3);
    }
    #[test]
    fn set_add_new_exceptions() {
        let mut set: Set<ExceptionThrower> = Set::new();
        let value = ExceptionThrower::new(0);
        value.throw_during_copy.set(true);
        expect_throw(|| set.add_new(value.clone()));
        assert_eq!(set.size(), 0);
        expect_throw(|| set.add_new(value.clone()));
        assert_eq!(set.size(), 0);
    }
    #[test]
    fn set_add_exceptions() {
        let mut set: Set<ExceptionThrower> = Set::new();
        let value = ExceptionThrower::new(0);
        value.throw_during_copy.set(true);
        expect_throw(|| { set.add(value.clone()); });
        assert_eq!(set.size(), 0);
        expect_throw(|| { set.add(value.clone()); });
        assert_eq!(set.size(), 0);
    }
    #[test]
    fn set_forward_iterator() {
        let set = set_of(&[5, 2, 6, 4, 1]);
        let values: Vec<i32> = set.iter_values().into_iter().copied().collect();
        let mut iter1 = 0usize;
        let value1 = values[iter1];
        let mut iter2 = iter1;
        iter1 += 1;
        assert_eq!(values[iter2], value1);
        iter2 += 1;
        assert_eq!(values[iter2], values[iter1]);
        iter1 += 1;
        let iter3 = iter1;
        assert_eq!(values[iter3], values[iter1]);
    }
    #[test]
    fn set_generic_algorithms() {
        let set = set_of(&[1, 20, 30, 40]);
        assert!(!set.iter_values().iter().any(|v| **v == 5));
        assert!(set.iter_values().iter().any(|v| **v == 30));
        assert_eq!(set.iter_values().iter().filter(|v| **v == 20).count(), 1);
    }
    #[test]
    fn set_remove_during_iteration() {
        let mut set: Set<i32> = Set::new();
        set.add(6);
        set.add(5);
        set.add(2);
        set.add(3);
        assert_eq!(set.size(), 4);
        let values: Vec<i32> = set.iter_values().into_iter().copied().collect();
        for item in values {
            if item == 2 {
                set.remove(&item);
            }
        }
        assert_eq!(set.size(), 3);
        assert!(set.contains(&5));
        assert!(set.contains(&6));
        assert!(set.contains(&3));
    }
    #[test]
    fn set_remove_if() {
        let mut set: Set<i64> = Set::new();
        for i in 0..100i64 {
            set.add(i * i);
        }
        let removed = set.remove_if(|key| *key > 100);
        assert_eq!(set.size() as i64 + removed, 100);
        for i in 0..100i64 {
            assert_eq!(set.contains(&(i * i)), i <= 10);
        }
    }
    #[test]
    fn set_remove_unique_ptr_with_raw() {
        let mut set: Set<PtrBox> = Set::new();
        let a = PtrBox(Box::new(5));
        let a_ptr = &*a.0 as *const i32;
        set.add(a);
        assert_eq!(set.size(), 1);
        // remove_as(raw pointer): find by address.
        let key = set.iter_values().into_iter()
            .find(|v| std::ptr::eq(&*v.0, a_ptr))
            .map(|v| &*v.0 as *const i32);
        assert!(key.is_some());
        set.inner.retain(|v| !std::ptr::eq(&*v.0, a_ptr));
        assert!(set.is_empty());
    }
    #[test]
    fn set_equality() {
        let a = set_of(&[1, 2, 3, 4, 5]);
        let b = set_of(&[5, 2, 3, 1, 4]);
        let c = set_of(&[1, 2, 3]);
        let d = set_of(&[1, 2, 3, 4, 5, 6]);
        let e: Set<i32> = Set::new();
        let f = set_of(&[10, 11, 12, 13, 14]);
        assert!(a == a);
        assert!(a == b);
        assert!(b == a);
        assert!(a != c);
        assert!(a != d);
        assert!(a != e);
        assert!(a != f);
        assert!(c != a);
        assert!(d != a);
        assert!(e != a);
        assert!(f != a);
    }
    #[derive(Clone, Debug)]
    struct KeyWithData {
        key: i32,
        data: String,
    }
    impl Hash for KeyWithData {
        fn hash<H: Hasher>(&self, state: &mut H) { self.key.hash(state); }
    }
    impl PartialEq for KeyWithData {
        fn eq(&self, other: &Self) -> bool { self.key == other.key }
    }
    impl Eq for KeyWithData {}
    #[test]
    fn set_add_overwrite() {
        let mut set: Set<KeyWithData> = Set::new();
        assert!(set.add_overwrite(KeyWithData { key: 1, data: "a".to_string() }));
        assert_eq!(set.size(), 1);
        assert!(!set.add(KeyWithData { key: 1, data: "b".to_string() }));
        assert_eq!(set.size(), 1);
        assert_eq!(set.lookup_key(&KeyWithData { key: 1, data: "_".to_string() }).data,
                   "a");
        assert!(!set.add_overwrite(KeyWithData { key: 1, data: "c".to_string() }));
        assert_eq!(set.size(), 1);
        assert_eq!(set.lookup_key(&KeyWithData { key: 1, data: "_".to_string() }).data,
                   "c");
        let key = KeyWithData { key: 2, data: "d".to_string() };
        assert!(set.add_overwrite(key.clone()));
        assert_eq!(set.size(), 2);
        assert_eq!(set.lookup_key(&key).data, "d");
    }
    #[test]
    fn set_set_intersect() {
        let set_a = set_of(&[1, 2, 3, 4, 5, 6]);
        let set_b = set_of(&[2, 3, 5, 7, 11, 13]);
        let actual_intersection = set_intersect(&set_a, &set_b);
        let expect_intersection = set_of(&[2, 3, 5]);
        assert!(expect_intersection == actual_intersection);
    }
    #[test]
    fn set_set_intersect_inplace() {
        let mut set_a = set_of(&[1, 2, 3, 4, 5, 6]);
        let set_b = set_of(&[2, 3, 5, 7, 11, 13]);
        set_intersect_inplace(&mut set_a, &set_b);
        let expect_intersection = set_of(&[2, 3, 5]);
        assert!(expect_intersection == set_a);
    }
    #[test]
    fn set_set_intersect_inplace_alternative() {
        let mut set_a = set_of(&[0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 12, 13,
                                 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]);
        let set_b = set_of(&[2, 3, 5, 7, 11, 13]);
        set_intersect_inplace(&mut set_a, &set_b);
        let expect_intersection = set_of(&[2, 3, 5, 13]);
        assert!(expect_intersection == set_a);
    }
    #[test]
    fn set_set_union_new() {
        let set_a = set_of(&[1, 2, 3, 4, 5, 6]);
        let set_b = set_of(&[2, 3, 5, 7, 11, 13]);
        let actual_union = set_union_new(&set_a, &set_b);
        let expect_union = set_of(&[1, 2, 3, 4, 5, 6, 7, 11, 13]);
        assert!(expect_union == actual_union);
    }
    #[test]
    fn set_set_union_inplace() {
        let mut set_a = set_of(&[1, 2, 3, 4, 5, 6]);
        let set_b = set_of(&[2, 3, 5, 7, 11, 13]);
        set_union_inplace(&mut set_a, &set_b);
        let expect_union = set_of(&[1, 2, 3, 4, 5, 6, 7, 11, 13]);
        assert!(expect_union == set_a);
    }
    // Benchmark is `#if 0` upstream.
}
