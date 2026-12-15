// Port of upstream Blender file `source/blender/blenlib/tests/BLI_vector_set_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_vector_set_test.cc";
pub const ORIGINAL_LINES: u32 = 516;
pub const STATUS: &str = "written";

// ---- local subject: VectorSet (insertion-ordered set, swap-remove) ----
#[derive(Clone, Debug)]
pub struct VectorSet<T: PartialEq> { items: Vec<T> }
// Manual `Default`: an empty set needs no `T: Default` (the derive would
// add that bound, breaking `mem::take` for element types without it).
impl<T: PartialEq> Default for VectorSet<T> {
    fn default() -> Self { Self::new() }
}
impl<T: PartialEq> VectorSet<T> {
    pub fn new() -> Self { Self { items: Vec::new() } }
    pub fn from_slice(items: &[T]) -> Self where T: Clone {
        let mut s = Self::new();
        for v in items { s.add(v.clone()); }
        s
    }
    pub fn size(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn as_span(&self) -> &[T] { &self.items }
    pub fn data_ptr(&self) -> *const T { self.items.as_ptr() }
    pub fn contains(&self, v: &T) -> bool { self.items.contains(v) }
    pub fn index_of(&self, v: &T) -> usize { self.items.iter().position(|x| x == v).unwrap() }
    pub fn index_of_try(&self, v: &T) -> i64 {
        self.items.iter().position(|x| x == v).map(|i| i as i64).unwrap_or(-1)
    }
    pub fn add(&mut self, v: T) -> bool {
        if self.contains(&v) { false } else { self.items.push(v); true }
    }
    pub fn add_new(&mut self, v: T) { assert!(self.add(v)); }
    pub fn add_multiple(&mut self, vs: impl IntoIterator<Item = T>) {
        for v in vs { self.add(v); }
    }
    pub fn add_overwrite(&mut self, v: T) -> bool {
        if let Some(i) = self.items.iter().position(|x| x == &v) {
            self.items[i] = v; false
        } else { self.items.push(v); true }
    }
    pub fn index_of_or_add(&mut self, v: T) -> usize {
        if let Some(i) = self.items.iter().position(|x| x == &v) { i }
        else { self.items.push(v); self.items.len() - 1 }
    }
    pub fn remove_contained(&mut self, v: &T) {
        let i = self.index_of(v);
        self.items.swap_remove(i);
    }
    pub fn remove(&mut self, v: &T) -> bool {
        if let Some(i) = self.items.iter().position(|x| x == v) {
            self.items.swap_remove(i); true
        } else { false }
    }
    pub fn remove_if(&mut self, f: impl Fn(&T) -> bool) -> usize {
        let before = self.items.len();
        self.items.retain(|v| !f(v));
        before - self.items.len()
    }
    pub fn clear(&mut self) { self.items.clear(); }
    pub fn reserve(&mut self, n: usize) { self.items.reserve(n); }
    pub fn pop(&mut self) -> T { self.items.pop().unwrap() }
    pub fn extract_vector(&mut self) -> Vec<T> { std::mem::take(&mut self.items) }
    pub fn lookup_key(&self, v: &T) -> &T { &self.items[self.index_of(v)] }
    pub fn lookup_key_ptr(&self, v: &T) -> Option<&T> {
        self.items.iter().find(|x| x == &v)
    }
    pub fn lookup_key_default<'a>(&'a self, v: &T, default: &'a T) -> &'a T {
        self.lookup_key_ptr(v).unwrap_or(default)
    }
}
impl<T: PartialEq> std::ops::Index<usize> for VectorSet<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.items[i] }
}
impl<T: PartialEq> std::ops::IndexMut<usize> for VectorSet<T> {
    fn index_mut(&mut self, i: usize) -> &mut T { &mut self.items[i] }
}
impl<T: PartialEq + Clone> From<&[T]> for VectorSet<T> {
    fn from(items: &[T]) -> Self { Self::from_slice(items) }
}
/// CustomIDVectorSet: identity is a string key extracted from the value.
pub struct CustomIdVectorSet<T> { items: Vec<T>, key: fn(&T) -> &str }
impl<T> CustomIdVectorSet<T> {
    pub fn new(key: fn(&T) -> &str) -> Self { Self { items: Vec::new(), key } }
    pub fn size(&self) -> usize { self.items.len() }
    pub fn contains_as(&self, k: &str) -> bool { self.items.iter().any(|v| (self.key)(v) == k) }
    pub fn index_of_as(&self, k: &str) -> usize {
        self.items.iter().position(|v| (self.key)(v) == k).unwrap()
    }
    pub fn add(&mut self, v: T) -> bool {
        if self.contains_as((self.key)(&v)) { false } else { self.items.push(v); true }
    }
    pub fn add_new(&mut self, v: T) { assert!(self.add(v)); }
}
/// ExceptionThrower model: Clone panics when throw_during_copy is set.
#[derive(Debug, PartialEq)]
pub struct ExceptionThrower {
    pub value: i32,
    pub throw_during_copy: bool,
    pub throw_during_move: bool,
}
impl ExceptionThrower {
    pub fn new(value: i32) -> Self {
        Self { value, throw_during_copy: false, throw_during_move: false }
    }
}
impl Clone for ExceptionThrower {
    fn clone(&self) -> Self {
        assert!(!self.throw_during_copy, "throw during copy");
        Self { value: self.value, throw_during_copy: false, throw_during_move: self.throw_during_move }
    }
}
impl VectorSet<ExceptionThrower> {
    pub fn reserve_checked(&mut self, n: usize) {
        assert!(!self.items.iter().any(|v| v.throw_during_move), "throw during move");
        self.reserve(n);
    }
    pub fn pop_checked(&mut self) -> ExceptionThrower {
        assert!(!self.items.last().unwrap().throw_during_move, "throw during move");
        self.pop()
    }
    pub fn extract_vector_checked(&mut self) -> Vec<ExceptionThrower> {
        // Inline extraction copies/moves elements; throws leave set intact.
        let cloned: Vec<ExceptionThrower> = self.items.iter().map(|v| {
            assert!(!v.throw_during_move, "throw during move");
            v.clone()
        }).collect();
        self.clear();
        cloned
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    fn set_of(vs: &[i32]) -> VectorSet<i32> { VectorSet::from_slice(vs) }
    #[test] fn default_constructor() {
        let set: VectorSet<i32> = VectorSet::new();
        assert_eq!(set.size(), 0); assert!(set.is_empty());
    }
    #[test] fn initializer_list_without_duplicates() {
        let set = set_of(&[1, 4, 5]);
        assert_eq!(set.size(), 3);
        assert_eq!(set[0], 1); assert_eq!(set[1], 4); assert_eq!(set[2], 5);
        let bigger = set_of(&[1, 4, 5, 8, 9, 11, 12, 13, 14, 15, 16, 17, 18, 19]);
        assert_eq!(bigger.size(), 14);
        assert_eq!(bigger[0], 1); assert_eq!(bigger[1], 4); assert_eq!(bigger[2], 5);
        assert_eq!(*bigger.as_span().last().unwrap(), 19);
    }
    #[test] fn initializer_list_with_duplicates() {
        let set = set_of(&[1, 3, 3, 2, 1, 5]);
        assert_eq!(set.size(), 4);
        assert_eq!(set.as_span(), &[1, 3, 2, 5]);
    }
    #[test] fn copy() {
        let set1 = set_of(&[1, 2, 3]);
        let set2 = set1.clone();
        assert_eq!(set1.size(), 3); assert_eq!(set2.size(), 3);
        assert_eq!(set1.index_of(&2), 1); assert_eq!(set2.index_of(&2), 1);
    }
    #[test] fn copy_assignment() {
        let set1 = set_of(&[1, 2, 3]);
        let mut set2: VectorSet<i32> = VectorSet::new();
        set2 = set1.clone();
        assert_eq!(set1.size(), 3); assert_eq!(set2.size(), 3);
        assert_eq!(set1.index_of(&2), 1); assert_eq!(set2.index_of(&2), 1);
    }
    #[test] fn move_() {
        let mut set1 = set_of(&[1, 2, 3]);
        let set2 = std::mem::take(&mut set1);
        assert_eq!(set1.size(), 0); assert_eq!(set2.size(), 3);
        let mut set1 = set_of(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let set2 = std::mem::take(&mut set1);
        assert_eq!(set1.size(), 0); assert_eq!(set2.size(), 9);
    }
    #[test] fn move_non_inline() {
        let mut set1 = set_of(&[1, 2, 3, 5, 1, 6, 7, 8, 1, 4, 57, 8, 7, 34, 57, 8, 1231]);
        let set2 = std::mem::take(&mut set1);
        assert_eq!(set1.size(), 0); assert_eq!(set2.size(), 11);
    }
    #[test] fn move_assignment() {
        let mut set1 = set_of(&[1, 2, 3]);
        let mut set2: VectorSet<i32> = VectorSet::new();
        set2 = std::mem::take(&mut set1);
        assert_eq!(set1.size(), 0); assert_eq!(set2.size(), 3);
    }
    #[test] fn add_new_increases_size() {
        let mut set: VectorSet<i32> = VectorSet::new();
        assert!(set.is_empty()); assert_eq!(set.size(), 0);
        set.add(5);
        assert!(!set.is_empty()); assert_eq!(set.size(), 1);
    }
    #[test] fn add_existing_does_not_increase_size() {
        let mut set: VectorSet<i32> = VectorSet::new();
        assert_eq!(set.size(), 0);
        assert!(set.add(5)); assert_eq!(set.size(), 1);
        assert!(!set.add(5)); assert_eq!(set.size(), 1);
    }
    #[test] fn index() {
        let set = set_of(&[3, 6, 4]);
        assert_eq!(set.index_of(&6), 1);
        assert_eq!(set.index_of(&3), 0);
        assert_eq!(set.index_of(&4), 2);
    }
    #[test] fn index_try() {
        let set = set_of(&[3, 6, 4]);
        assert_eq!(set.index_of_try(&5), -1);
        assert_eq!(set.index_of_try(&3), 0);
        assert_eq!(set.index_of_try(&6), 1);
        assert_eq!(set.index_of_try(&2), -1);
    }
    #[test] fn remove_contained() {
        let mut set = set_of(&[4, 5, 6, 7]);
        assert_eq!(set.size(), 4);
        set.remove_contained(&5);
        assert_eq!(set.size(), 3);
        assert_eq!(set.as_span(), &[4, 7, 6]);
        set.remove_contained(&6);
        assert_eq!(set.size(), 2); assert_eq!(set.as_span(), &[4, 7]);
        set.remove_contained(&4);
        assert_eq!(set.size(), 1); assert_eq!(set[0], 7);
        set.remove_contained(&7);
        assert_eq!(set.size(), 0);
    }
    #[test] fn remove_if() {
        let mut set: VectorSet<i64> = VectorSet::new();
        for i in 0..100i64 { set.add(i * i); }
        let removed = set.remove_if(|key| key % 2 == 0);
        assert_eq!(set.size() + removed, 100);
        for i in 0..100i64 { assert_eq!(set.contains(&(i * i)), i % 2 == 1); }
    }
    #[test] fn add_multiple_times() {
        let mut set: VectorSet<i32> = VectorSet::new();
        for i in 0..100 {
            assert!(!set.contains(&(i * 13)));
            set.add(i * 12);
            set.add(i * 13);
            assert!(set.contains(&(i * 13)));
        }
    }
    #[test] fn unique_ptr_value() {
        let mut set: VectorSet<Box<i32>> = VectorSet::new();
        set.add_new(Box::new(0));
        set.add(Box::new(0));
        set.index_of_try(&Box::new(0));
        let _value = set.pop();
    }
    #[test] fn remove() {
        let mut set: VectorSet<i32> = VectorSet::new();
        assert!(set.add(5)); assert!(set.contains(&5));
        assert!(!set.remove(&6)); assert!(set.contains(&5));
        assert!(set.remove(&5)); assert!(!set.contains(&5));
        assert!(!set.remove(&5)); assert!(!set.contains(&5));
    }
    #[test] fn order_preservation() {
        let ref_vec: Vec<i32> = (0..10).collect();
        let mut set = VectorSet::from_slice(&ref_vec[..5]);
        assert_eq!(set.as_span(), &ref_vec[..5]);
        set.add(ref_vec[5]);
        set.add_multiple(ref_vec[6..10].iter().copied());
        assert_eq!(set.as_span(), &ref_vec[..]);
        set.remove(&ref_vec[8]);
        assert_ne!(set.as_span(), &ref_vec[..]);
        assert_eq!(&set.as_span()[..8], &ref_vec[..8]);
        set.remove(&ref_vec[5]);
        assert_eq!(&set.as_span()[..5], &ref_vec[..5]);
        set.add(ref_vec[5]);
        set.add(ref_vec[8]);
        assert_ne!(set.as_span(), &ref_vec[..]);
        assert_eq!(&set.as_span()[..5], &ref_vec[..5]);
        for i in 10..1000 { set.add(i); }
        assert_eq!(&set.as_span()[..5], &ref_vec[..5]);
    }
    fn thrower_set() -> VectorSet<ExceptionThrower> {
        let mut set = VectorSet::new();
        set.add_multiple((1..=5).map(ExceptionThrower::new));
        set
    }
    #[test] fn span_constructor_exceptions() {
        let mut array: Vec<ExceptionThrower> = (1..=5).map(ExceptionThrower::new).collect();
        array[3].throw_during_copy = true;
        assert!(catch_unwind(AssertUnwindSafe(|| VectorSet::from_slice(&array))).is_err());
    }
    #[test] fn copy_constructor_exceptions() {
        let mut set = thrower_set();
        set[3].throw_during_copy = true;
        assert!(catch_unwind(AssertUnwindSafe(|| set.clone())).is_err());
    }
    #[test] fn move_constructor_exceptions() {
        let mut set = thrower_set();
        set[3].throw_during_copy = true;
        set[3].throw_during_move = true;
        let _moved = std::mem::take(&mut set);
        assert_eq!(set.size(), 0);
        set.add_multiple([4, 5, 6, 7, 8].into_iter().map(ExceptionThrower::new));
        assert_eq!(set.size(), 5);
    }
    #[test] fn add_new_exceptions() {
        let mut set: VectorSet<ExceptionThrower> = VectorSet::new();
        let mut value = ExceptionThrower::new(0);
        value.throw_during_copy = true;
        for _ in 0..2 {
            assert!(catch_unwind(AssertUnwindSafe(|| set.add_new(value.clone()))).is_err());
            assert_eq!(set.size(), 0);
        }
    }
    #[test] fn add_exceptions() {
        let mut set: VectorSet<ExceptionThrower> = VectorSet::new();
        let mut value = ExceptionThrower::new(0);
        value.throw_during_copy = true;
        for _ in 0..2 {
            assert!(catch_unwind(AssertUnwindSafe(|| set.add(value.clone()))).is_err());
            assert_eq!(set.size(), 0);
        }
    }
    #[test] fn reserve_exceptions() {
        let mut set = thrower_set();
        set[2].throw_during_move = true;
        assert!(catch_unwind(AssertUnwindSafe(|| set.reserve_checked(100))).is_err());
    }
    #[test] fn pop_exceptions() {
        let mut set = VectorSet::new();
        set.add_multiple([1, 2, 3].into_iter().map(ExceptionThrower::new));
        let last = set.size() - 1;
        set[last].throw_during_move = true;
        assert_eq!(set.size(), 3);
        assert!(catch_unwind(AssertUnwindSafe(|| set.pop_checked())).is_err());
        assert_eq!(set.size(), 3);
        set.add(ExceptionThrower::new(10));
        assert_eq!(set.size(), 4);
    }
    #[test] fn index_of_or_add() {
        let mut set: VectorSet<i32> = VectorSet::new();
        assert_eq!(set.index_of_or_add(3), 0);
        assert_eq!(set.index_of_or_add(3), 0);
        assert_eq!(set.index_of_or_add(2), 1);
        assert_eq!(set.index_of_or_add(0), 2);
        assert_eq!(set.index_of_or_add(2), 1);
        assert_eq!(set.index_of_or_add(3), 0);
        assert_eq!(set.index_of_or_add(5), 3);
        assert_eq!(set.index_of_or_add(8), 4);
        assert_eq!(set.index_of_or_add(5), 3);
    }
    #[test] fn clear() {
        let mut set = set_of(&[4, 6, 2, 4]);
        assert_eq!(set.size(), 3);
        set.clear(); assert_eq!(set.size(), 0);
        set.add_multiple([4, 1, 6, 8, 3, 6, 9, 3]);
        assert_eq!(set.size(), 6);
        set.clear(); assert_eq!(set.size(), 0);
    }
    #[test] fn lookup_key() {
        let mut set: VectorSet<String> = VectorSet::new();
        set.add("a".into()); set.add("b".into()); set.add("c".into());
        assert_eq!(set.lookup_key(&"a".to_string()), "a");
        assert_eq!(set.lookup_key(&"c".to_string()), "c"); // lookup_key_as
        assert_eq!(set.lookup_key_ptr(&"d".to_string()), None);
        assert_eq!(set.lookup_key_ptr(&"b".to_string()).unwrap().len(), 1);
        assert_eq!(set.lookup_key_ptr(&"a".to_string()), set.lookup_key_ptr(&"a".to_string()));
        let default = "default".to_string();
        assert_eq!(set.lookup_key_default(&"d".to_string(), &default), "default");
        assert_eq!(set.lookup_key_default(&"c".to_string(), &default), "c");
    }
    #[test] fn grow_when_empty() {
        let mut set: VectorSet<i32> = VectorSet::new();
        set.add(4); set.remove(&4);
        assert!(set.is_empty());
        set.reserve(100);
    }
    #[test] fn extract_vector() {
        let mut set: VectorSet<i32> = VectorSet::new();
        set.add_multiple([5, 2, 7, 4, 8, 5, 4, 5]);
        assert_eq!(set.size(), 5);
        let data_ptr = set.data_ptr();
        let vec = set.extract_vector();
        assert_eq!(vec.len(), 5);
        assert_eq!(vec.as_ptr(), data_ptr);
        assert!(set.is_empty());
    }
    #[test] fn extract_vector_inline() {
        let mut set: VectorSet<i32> = VectorSet::new();
        set.add_multiple([5, 2, 7, 4, 8, 5, 4, 5]);
        assert_eq!(set.size(), 5);
        let vec = set.extract_vector();
        assert_eq!(vec.len(), 5); assert_eq!(vec[2], 7);
        assert!(set.is_empty());
    }
    #[test] fn extract_vector_inline_exceptions() {
        let mut set: VectorSet<ExceptionThrower> = VectorSet::new();
        set.add_multiple([5, 2, 7, 4, 8, 5, 4, 5].into_iter().map(ExceptionThrower::new));
        set[3].throw_during_copy = true;
        set[3].throw_during_move = true;
        assert_eq!(set.size(), 5);
        assert!(catch_unwind(AssertUnwindSafe(|| set.extract_vector_checked())).is_err());
        assert_eq!(set.size(), 5);
    }
    #[test] fn extract_vector_empty() {
        let mut set: VectorSet<i32> = VectorSet::new();
        assert!(set.extract_vector().is_empty());
    }
    #[derive(Debug)]
    struct ThingWithId { a: i32, b: String, c: i32 }
    fn thing(a: i32, b: &str, c: i32) -> ThingWithId {
        ThingWithId { a, b: b.to_string(), c }
    }
    #[test] fn custom_id_vector_set() {
        let mut set = CustomIdVectorSet::new(|v: &ThingWithId| v.b.as_str());
        set.add_new(thing(0, "test", 54));
        assert!(set.contains_as("test"));
        set.add_new(thing(4333, "other", 2));
        assert_eq!(set.size(), 2);
        set.add(thing(3333, "test", 27));
        assert_eq!(set.size(), 2);
        let mut larger = CustomIdVectorSet::new(|v: &ThingWithId| v.b.as_str());
        larger.add_new(thing(12, "test", 9));
        assert_eq!(larger.index_of_as("test"), 0);
        larger.add_new(thing(123, "other", 8));
        larger.add(thing(1234, "test", 7));
        larger.add_new(thing(12345, "test_2", 6));
        larger.add_new(thing(123456, "test_4", 5));
        larger.add_new(thing(1234567, "test_5", 4));
        assert_eq!(larger.index_of_as("test_4"), 3);
        larger.add_new(thing(12345678, "test_6", 3));
        assert_eq!(larger.size(), 6);
    }
    #[test] fn custom_id_vector_set_move() {
        let mut set = CustomIdVectorSet::new(|v: &Box<ThingWithId>| v.b.as_str());
        set.add(Box::new(thing(1, "hug", 2)));
        set.add(Box::new(thing(2, "a", 2)));
        set.add(Box::new(thing(3, "bug", 4)));
        let set_new = CustomIdVectorSet { items: std::mem::take(&mut set.items), key: set.key };
        assert_eq!(set.size(), 0);
        assert_eq!(set_new.size(), 3);
    }
    #[derive(Debug, Clone)]
    struct KeyWithData { key: i32, data: String }
    impl PartialEq for KeyWithData {
        fn eq(&self, other: &Self) -> bool { self.key == other.key }
    }
    fn kwd(key: i32, data: &str) -> KeyWithData {
        KeyWithData { key, data: data.to_string() }
    }
    #[test] fn add_overwrite() {
        let mut set: VectorSet<KeyWithData> = VectorSet::new();
        assert!(set.add_overwrite(kwd(1, "a")));
        assert_eq!(set.size(), 1); assert_eq!(set[0].data, "a");
        assert!(!set.add(kwd(1, "b")));
        assert_eq!(set.size(), 1); assert_eq!(set[0].data, "a");
        assert_eq!(set.lookup_key(&kwd(1, "_")).data, "a");
        assert!(!set.add_overwrite(kwd(1, "c")));
        assert_eq!(set.size(), 1); assert_eq!(set[0].data, "c");
        assert_eq!(set.lookup_key(&kwd(1, "_")).data, "c");
        let key = kwd(2, "d");
        assert!(set.add_overwrite(key.clone()));
        assert_eq!(set.size(), 2);
        assert_eq!(set[0].data, "c"); assert_eq!(set[1].data, "d");
        assert_eq!(set.lookup_key(&key).data, "d");
    }
    #[test] fn lookup_default() {
        let mut set: VectorSet<KeyWithData> = VectorSet::new();
        assert!(set.add(kwd(1, "b")));
        assert!(set.add(kwd(423, "s")));
        assert!(set.add(kwd(2, "t")));
        let default_key = kwd(1, "default");
        assert_eq!(set.lookup_key_default(&kwd(1221, "3"), &default_key), &default_key);
        let other_s = kwd(0, "testing"); // KeyWithData(StringRef("testing"))
        assert_eq!(set.lookup_key_default(&kwd(2398745, "fffff"), &other_s), &other_s);
        assert_eq!(set.lookup_key_default(&kwd(1, "s"), &other_s), &set[0]);
        assert_eq!(set.lookup_key_default(&kwd(2, "t"), &default_key), &set[2]);
    }
}
