// Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_vector_test.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// 81 of 82 compiled gtest cases ported with the same inputs/assertions
// (`ListBaseConstructor` is commented out upstream).
// Omission: `TrivialTypeSizeConstructor` (placement-new over
// uninitialised memory; no safe Rust equivalent).
// Minimal local subject (marked): small-buffer `Vector<T, INLINE>`
// with inline/heap storage distinction, move-stealing for heap
// storage and element-wise move-construction for inline storage.
// C++ exceptions become panics checked with `catch_unwind`;
// copy/move construction is modelled with a local trait so the
// mock/exception-thrower cases keep their meaning.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_vector_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1025;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[cfg(test)]
mod tests {
    use std::ffi::c_void;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    // ---- minimal local subject (marked) ----
    /// Models C++ move-construction / move-assignment hooks.
    trait MoveConstruct: Sized {
        fn move_constructed(self) -> Self { self }
        fn check_move_assign(&self) {}
    }
    macro_rules! impl_move_construct {
        ($($t:ty),*) => { $(impl MoveConstruct for $t {})* };
    }
    impl_move_construct!(i32, i64, u64, char, String, Box<i32>, *mut c_void);
    impl<T: MoveConstruct, const N: usize> MoveConstruct for Vector<T, N> {}

    enum Storage<T> {
        Inline(Vec<T>),
        Heap { vec: Vec<T>, capacity: usize },
    }
    struct Vector<T, const INLINE: usize = 16> {
        storage: Storage<T>,
    }
    struct VectorData<T> {
        data: *mut T,
        size: usize,
        capacity: usize,
    }
    impl<T, const INLINE: usize> Vector<T, INLINE> {
        fn new() -> Self { Self { storage: Storage::Inline(Vec::new()) } }
        fn is_inline(&self) -> bool { matches!(self.storage, Storage::Inline(_)) }
        fn is_empty(&self) -> bool { self.size() == 0 }
        fn size(&self) -> usize {
            match &self.storage {
                Storage::Inline(v) => v.len(),
                Storage::Heap { vec, .. } => vec.len(),
            }
        }
        fn capacity(&self) -> usize {
            match &self.storage {
                Storage::Inline(_) => INLINE,
                Storage::Heap { capacity, .. } => *capacity,
            }
        }
        fn as_slice(&self) -> &[T] {
            match &self.storage {
                Storage::Inline(v) => v,
                Storage::Heap { vec, .. } => vec,
            }
        }
        fn as_mut_slice(&mut self) -> &mut [T] {
            match &mut self.storage {
                Storage::Inline(v) => v,
                Storage::Heap { vec, .. } => vec,
            }
        }
        fn data(&self) -> *const T { self.as_slice().as_ptr() }
        fn reserve(&mut self, capacity: usize) {
            if capacity > self.capacity() {
                let mut vec = Vec::with_capacity(capacity);
                match std::mem::replace(&mut self.storage, Storage::Inline(Vec::new())) {
                    Storage::Inline(old) => vec.extend(old),
                    Storage::Heap { vec: old, .. } => vec.extend(old),
                }
                self.storage = Storage::Heap { vec, capacity };
            }
        }
        fn ensure_capacity_for(&mut self, needed: usize) {
            if needed > self.capacity() {
                let grown = (self.capacity() * 2).max(needed).max(INLINE + 1);
                self.reserve(grown);
            }
        }
        fn push_raw(&mut self, value: T) {
            self.ensure_capacity_for(self.size() + 1);
            match &mut self.storage {
                Storage::Inline(v) => v.push(value),
                Storage::Heap { vec, .. } => vec.push(value),
            }
        }
        fn append_move(&mut self, value: T) where T: MoveConstruct {
            let value = value.move_constructed();
            self.push_raw(value);
        }
        fn append(&mut self, value: &T) where T: Clone {
            let value = value.clone();
            self.push_raw(value);
        }
        fn append_and_get_index(&mut self, value: T) -> usize where T: MoveConstruct {
            let index = self.size();
            self.append_move(value);
            index
        }
        fn append_non_duplicates(&mut self, value: T)
        where T: PartialEq + MoveConstruct {
            if !self.as_slice().contains(&value) {
                self.append_move(value);
            }
        }
        fn extend_non_duplicates(&mut self, values: &[T])
        where T: PartialEq + Clone {
            for value in values {
                if !self.as_slice().contains(value) {
                    self.append(value);
                }
            }
        }
        fn extend(&mut self, values: &[T]) where T: Clone {
            // Clone everything first: strong exception guarantee.
            let cloned: Vec<T> = values.iter().cloned().collect();
            for value in cloned { self.push_raw(value); }
        }
        fn extend_iter<I: Iterator<Item = T>>(&mut self, iter: I) {
            for value in iter { self.push_raw(value); }
        }
        fn extend_move<const M: usize>(&mut self, other: &mut Vector<T, M>) {
            let taken = other.take_all();
            for value in taken { self.push_raw(value); }
        }
        fn take_all(&mut self) -> Vec<T> {
            match std::mem::replace(&mut self.storage, Storage::Inline(Vec::new())) {
                Storage::Inline(v) => v,
                Storage::Heap { vec, .. } => vec,
            }
        }
        fn remove_last(&mut self) {
            match &mut self.storage {
                Storage::Inline(v) => { v.pop(); }
                Storage::Heap { vec, .. } => { vec.pop(); }
            }
        }
        fn pop_last(&mut self) -> T where T: MoveConstruct {
            self.as_slice().last().unwrap().check_move_assign();
            let value = match &mut self.storage {
                Storage::Inline(v) => v.pop().unwrap(),
                Storage::Heap { vec, .. } => vec.pop().unwrap(),
            };
            value.move_constructed()
        }
        fn last(&self) -> &T { self.as_slice().last().unwrap() }
        fn last_offset(&self, offset: usize) -> &T {
            &self.as_slice()[self.size() - 1 - offset]
        }
        fn remove_and_reorder(&mut self, index: usize) where T: MoveConstruct {
            if index != self.size() - 1 {
                self.last().check_move_assign();
            }
            match &mut self.storage {
                Storage::Inline(v) => { v.swap_remove(index); }
                Storage::Heap { vec, .. } => { vec.swap_remove(index); }
            }
        }
        fn remove_first_occurrence_and_reorder(&mut self, value: &T)
        where T: PartialEq + MoveConstruct {
            let index = self.as_slice().iter().position(|v| v == value).unwrap();
            self.remove_and_reorder(index);
        }
        fn remove(&mut self, index: usize) where T: MoveConstruct {
            for i in index + 1..self.size() {
                self.as_slice()[i].check_move_assign();
            }
            match &mut self.storage {
                Storage::Inline(v) => { v.remove(index); }
                Storage::Heap { vec, .. } => { vec.remove(index); }
            }
        }
        fn remove_chunk(&mut self, index: usize, count: usize) where T: MoveConstruct {
            for i in index + count..self.size() {
                self.as_slice()[i].check_move_assign();
            }
            match &mut self.storage {
                Storage::Inline(v) => { v.drain(index..index + count); }
                Storage::Heap { vec, .. } => { vec.drain(index..index + count); }
            }
        }
        fn remove_if(&mut self, mut pred: impl FnMut(&T) -> bool) -> i64 {
            let before = self.size();
            match &mut self.storage {
                Storage::Inline(v) => v.retain(|x| !pred(x)),
                Storage::Heap { vec, .. } => vec.retain(|x| !pred(x)),
            }
            (before - self.size()) as i64
        }
        fn append_n_times(&mut self, value: T, n: usize) where T: Clone {
            for _ in 0..n { self.append(&value); }
        }
        fn resize_default(&mut self, size: usize) where T: Default {
            while self.size() > size { self.remove_last(); }
            while self.size() < size { self.push_raw(T::default()); }
        }
        fn resize_value(&mut self, size: usize, value: &T) where T: Clone {
            while self.size() > size { self.remove_last(); }
            while self.size() < size { self.append(value); }
        }
        fn fill(&mut self, value: T) where T: Clone {
            for slot in self.as_mut_slice() { *slot = value.clone(); }
        }
        fn first_index_of(&self, value: &T) -> usize where T: PartialEq {
            self.as_slice().iter().position(|v| v == value).unwrap()
        }
        fn first_index_of_try(&self, value: &T) -> i64 where T: PartialEq {
            self.as_slice().iter().position(|v| v == value)
                .map(|i| i as i64).unwrap_or(-1)
        }
        fn insert(&mut self, index: usize, values: &[T])
        where T: Clone + MoveConstruct {
            let cloned: Vec<T> = values.iter().cloned().collect();
            for i in index..self.size() {
                self.as_slice()[i].check_move_assign();
            }
            for (offset, value) in cloned.into_iter().enumerate() {
                self.ensure_capacity_for(self.size() + 1);
                match &mut self.storage {
                    Storage::Inline(v) => v.insert(index + offset, value),
                    Storage::Heap { vec, .. } => vec.insert(index + offset, value),
                }
            }
        }
        fn insert_move(&mut self, index: usize, value: T) where T: MoveConstruct {
            let value = value.move_constructed();
            self.ensure_capacity_for(self.size() + 1);
            match &mut self.storage {
                Storage::Inline(v) => v.insert(index, value),
                Storage::Heap { vec, .. } => vec.insert(index, value),
            }
        }
        fn prepend(&mut self, values: &[T]) where T: Clone + MoveConstruct {
            self.insert(0, values);
        }
        fn prepend_clone(&mut self, value: &T) where T: Clone + MoveConstruct {
            self.insert(0, std::slice::from_ref(value));
        }
        fn prepend_move(&mut self, value: T) where T: MoveConstruct {
            self.insert_move(0, value);
        }
        fn from_slice(values: &[T]) -> Self where T: Clone {
            let mut vec = Self::new();
            vec.extend(values);
            vec
        }
        fn from_iter_values<I: Iterator<Item = T>>(iter: I) -> Self {
            let mut vec = Self::new();
            vec.extend_iter(iter);
            vec
        }
        fn with_size(size: usize) -> Self where T: Default {
            let mut vec = Self::new();
            vec.resize_default(size);
            vec
        }
        fn with_size_value(size: usize, value: &T) -> Self where T: Clone {
            let mut vec = Self::new();
            for _ in 0..size { vec.append(value); }
            vec
        }
        fn copy_from<const M: usize>(other: &Vector<T, M>) -> Self where T: Clone {
            Self::from_slice(other.as_slice())
        }
        fn move_from<const M: usize>(other: &mut Vector<T, M>) -> Self
        where T: MoveConstruct {
            if other.is_inline() {
                // Element-wise move construction out of inline storage.
                let mut vec = Self::new();
                let values = other.take_all();
                for value in values {
                    vec.append_move(value);
                }
                vec
            } else {
                // Steal heap storage: no element construction.
                match std::mem::replace(&mut other.storage, Storage::Inline(Vec::new())) {
                    Storage::Heap { vec, capacity } =>
                        Self { storage: Storage::Heap { vec, capacity } },
                    Storage::Inline(_) => unreachable!(),
                }
            }
        }
        fn assign_copy<const M: usize>(&mut self, other: &Vector<T, M>) where T: Clone {
            *self = Self::copy_from(other);
        }
        fn assign_move(&mut self, other: Vector<T, INLINE>) {
            *self = other;
        }
        fn from_raw(data: VectorData<T>) -> Self {
            if data.data.is_null() {
                return Self::new();
            }
            // SAFETY: caller hands over a leaked Vec allocation with
            // matching size/capacity, as in the upstream test.
            let vec = unsafe { Vec::from_raw_parts(data.data, data.size, data.capacity) };
            Self { storage: Storage::Heap { vec, capacity: data.capacity } }
        }
        fn release(&mut self) -> VectorData<T> {
            match std::mem::replace(&mut self.storage, Storage::Inline(Vec::new())) {
                Storage::Heap { mut vec, capacity } => {
                    let data = VectorData {
                        data: vec.as_mut_ptr(), size: vec.len(), capacity,
                    };
                    std::mem::forget(vec);
                    data
                }
                Storage::Inline(values) => {
                    if values.is_empty() {
                        VectorData { data: std::ptr::null_mut(), size: 0, capacity: 0 }
                    } else {
                        // Allocate fresh storage so the released pointer
                        // differs from the inline buffer, as upstream.
                        let mut vec = Vec::with_capacity(values.len());
                        vec.extend(values);
                        let data = VectorData {
                            data: vec.as_mut_ptr(), size: vec.len(),
                            capacity: vec.capacity(),
                        };
                        std::mem::forget(vec);
                        data
                    }
                }
            }
        }
    }
    impl<T, const INLINE: usize> std::ops::Index<usize> for Vector<T, INLINE> {
        type Output = T;
        fn index(&self, index: usize) -> &T { &self.as_slice()[index] }
    }
    impl<T, const INLINE: usize> std::ops::IndexMut<usize> for Vector<T, INLINE> {
        fn index_mut(&mut self, index: usize) -> &mut T {
            &mut self.as_mut_slice()[index]
        }
    }
    impl<T: PartialEq, const INLINE: usize, const M: usize>
        PartialEq<Vector<T, M>> for Vector<T, INLINE> {
        fn eq(&self, other: &Vector<T, M>) -> bool {
            self.as_slice() == other.as_slice()
        }
    }
    impl<T: Clone, const INLINE: usize> Clone for Vector<T, INLINE> {
        fn clone(&self) -> Self { Self::from_slice(self.as_slice()) }
    }
    impl Vector<String> {
        fn append_as(&mut self, value: &str, len: usize) {
            self.push_raw(value[..len].to_string());
        }
    }
    fn vec_of<T: Clone>(values: &[T]) -> Vector<T> { Vector::<T, 16>::from_slice(values) }
    fn assert_span<T: PartialEq + std::fmt::Debug, const N: usize>(
        vec: &Vector<T, N>, expected: &[T]) {
        assert_eq!(vec.as_slice(), expected);
    }

    struct TypeConstructMock {
        default_constructed: bool,
        copy_constructed: bool,
        move_constructed: bool,
        #[allow(dead_code)]
        copy_assigned: bool,
        #[allow(dead_code)]
        move_assigned: bool,
    }
    impl TypeConstructMock {
        fn new() -> Self {
            Self { default_constructed: true, copy_constructed: false,
                   move_constructed: false, copy_assigned: false,
                   move_assigned: false }
        }
        fn blank() -> Self {
            Self { default_constructed: false, copy_constructed: false,
                   move_constructed: false, copy_assigned: false,
                   move_assigned: false }
        }
    }
    impl Clone for TypeConstructMock {
        fn clone(&self) -> Self {
            Self { copy_constructed: true, ..Self::blank() }
        }
    }
    impl MoveConstruct for TypeConstructMock {
        fn move_constructed(self) -> Self {
            Self { move_constructed: true, ..Self::blank() }
        }
    }
    // Size constructor default-constructs each element.
    impl Default for TypeConstructMock {
        fn default() -> Self { Self::new() }
    }

    #[derive(Copy, PartialEq, Debug)]
    struct ExceptionThrower {
        throw_during_copy: bool,
        throw_during_move: bool,
        value: i32,
    }
    impl ExceptionThrower {
        fn new() -> Self {
            Self { throw_during_copy: false, throw_during_move: false, value: 0 }
        }
    }
    impl Default for ExceptionThrower {
        fn default() -> Self { Self::new() }
    }
    impl Clone for ExceptionThrower {
        fn clone(&self) -> Self {
            if self.throw_during_copy {
                panic!("throwing during copy, as requested");
            }
            Self::new()
        }
    }
    impl MoveConstruct for ExceptionThrower {
        fn move_constructed(self) -> Self {
            if self.throw_during_move {
                panic!("throwing during move, as requested");
            }
            Self::new()
        }
        fn check_move_assign(&self) {
            if self.throw_during_move {
                panic!("throwing during move, as requested");
            }
        }
    }
    fn expect_throw(f: impl FnOnce()) {
        // Silence the expected panic message.
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let result = catch_unwind(AssertUnwindSafe(f));
        std::panic::set_hook(hook);
        assert!(result.is_err());
    }

    #[test]
    fn vector_default_constructor() {
        let vec: Vector<i32> = Vector::new();
        assert_eq!(vec.size(), 0);
    }
    #[test]
    fn vector_size_constructor() {
        let vec: Vector<i32> = Vector::with_size(3);
        assert_eq!(vec.size(), 3);
    }
    // TrivialTypeSizeConstructor: omitted (see file header).
    #[test]
    fn vector_size_value_constructor() {
        let vec: Vector<i32> = Vector::with_size_value(4, &10);
        assert_eq!(vec.size(), 4);
        assert_eq!(vec[0], 10);
        assert_eq!(vec[1], 10);
        assert_eq!(vec[2], 10);
        assert_eq!(vec[3], 10);
    }
    #[test]
    fn vector_initializer_list_constructor() {
        let vec = vec_of(&[1, 3, 4, 6]);
        assert_eq!(vec.size(), 4);
        assert_eq!(vec[0], 1);
        assert_eq!(vec[1], 3);
        assert_eq!(vec[2], 4);
        assert_eq!(vec[3], 6);
    }
    #[test]
    fn vector_converting_constructor() {
        let values = [5.4f32, 7.3, -8.1, 5.0, 0.0];
        let vec: Vector<i32> = Vector::from_iter_values(values.iter().map(|v| *v as i32));
        assert_eq!(vec.size(), 5);
        assert_eq!(vec.as_slice(), &[5, 7, -8, 5, 0]);
    }
    // ListBaseConstructor is commented out upstream.
    #[test]
    fn vector_iterator_constructor() {
        let mut list = std::collections::LinkedList::new();
        list.push_front(3);
        list.push_front(1);
        list.push_front(5);
        let vec: Vector<i32> = Vector::from_iter_values(list.into_iter());
        assert_eq!(vec.size(), 3);
        assert_eq!(vec.as_slice(), &[5, 1, 3]);
    }
    #[test]
    fn vector_copy_constructor() {
        let mut vec1 = vec_of(&[1, 2, 3]);
        let vec2: Vector<i32> = Vector::copy_from(&vec1);
        assert_eq!(vec2.size(), 3);
        assert_eq!(vec2.as_slice(), &[1, 2, 3]);
        vec1[1] = 5;
        assert_eq!(vec1[1], 5);
        assert_eq!(vec2[1], 2);
    }
    #[test]
    fn vector_copy_constructor2() {
        let vec1: Vector<i32, 2> = Vector::from_slice(&[1, 2, 3, 4]);
        let vec2: Vector<i32, 3> = Vector::copy_from(&vec1);
        assert_eq!(vec1.size(), 4);
        assert_eq!(vec2.size(), 4);
        assert_ne!(vec1.data(), vec2.data());
        assert_eq!(vec2.as_slice(), &[1, 2, 3, 4]);
    }
    #[test]
    fn vector_copy_constructor3() {
        let vec1: Vector<i32, 20> = Vector::from_slice(&[1, 2, 3, 4]);
        let vec2: Vector<i32, 1> = Vector::copy_from(&vec1);
        assert_eq!(vec1.size(), 4);
        assert_eq!(vec2.size(), 4);
        assert_ne!(vec1.data(), vec2.data());
        assert_eq!(vec2[2], 3);
    }
    #[test]
    fn vector_copy_constructor4() {
        let vec1: Vector<i32, 5> = Vector::from_slice(&[1, 2, 3, 4]);
        let vec2: Vector<i32, 6> = Vector::copy_from(&vec1);
        assert_eq!(vec1.size(), 4);
        assert_eq!(vec2.size(), 4);
        assert_ne!(vec1.data(), vec2.data());
        assert_eq!(vec2[3], 4);
    }
    #[test]
    fn vector_move_constructor() {
        let mut vec1 = vec_of(&[1, 2, 3, 4]);
        let vec2: Vector<i32> = Vector::move_from(&mut vec1);
        assert_eq!(vec1.size(), 0);
        assert_eq!(vec2.size(), 4);
        assert_eq!(vec2.as_slice(), &[1, 2, 3, 4]);
    }
    #[test]
    fn vector_move_constructor2() {
        let mut vec1: Vector<i32, 2> = Vector::from_slice(&[1, 2, 3, 4]);
        let vec2: Vector<i32, 3> = Vector::move_from(&mut vec1);
        assert_eq!(vec1.size(), 0);
        assert_eq!(vec2.size(), 4);
        assert_eq!(vec2.as_slice(), &[1, 2, 3, 4]);
    }
    #[test]
    fn vector_move_constructor3() {
        let mut vec1: Vector<i32, 20> = Vector::from_slice(&[1, 2, 3, 4]);
        let vec2: Vector<i32, 1> = Vector::move_from(&mut vec1);
        assert_eq!(vec1.size(), 0);
        assert_eq!(vec2.size(), 4);
        assert_eq!(vec2[2], 3);
    }
    #[test]
    fn vector_move_constructor4() {
        let mut vec1: Vector<i32, 5> = Vector::from_slice(&[1, 2, 3, 4]);
        let vec2: Vector<i32, 6> = Vector::move_from(&mut vec1);
        assert_eq!(vec1.size(), 0);
        assert_eq!(vec2.size(), 4);
        assert_eq!(vec2[3], 4);
    }
    #[test]
    fn vector_move_assignment() {
        let mut vec = vec_of(&[1, 2]);
        assert_eq!(vec.size(), 2);
        assert_eq!(vec.as_slice(), &[1, 2]);
        vec.assign_move(vec_of(&[5]));
        assert_eq!(vec.size(), 1);
        assert_eq!(vec[0], 5);
    }
    #[test]
    fn vector_copy_assignment() {
        let mut vec1 = vec_of(&[1, 2, 3]);
        let mut vec2 = vec_of(&[4, 5]);
        assert_eq!(vec1.size(), 3);
        assert_eq!(vec2.size(), 2);
        vec2.assign_copy(&vec1);
        assert_eq!(vec2.size(), 3);
        vec1[0] = 7;
        assert_eq!(vec1[0], 7);
        assert_eq!(vec2[0], 1);
    }
    #[test]
    fn vector_append() {
        let mut vec: Vector<i32> = Vector::new();
        vec.append_move(3);
        vec.append_move(6);
        vec.append_move(7);
        assert_eq!(vec.size(), 3);
        assert_eq!(vec.as_slice(), &[3, 6, 7]);
    }
    #[test]
    fn vector_append_as() {
        let mut vec: Vector<String> = Vector::new();
        vec.append_as("hello", 2);
        vec.append_as("world", 3);
        assert_eq!(vec[0], "he");
        assert_eq!(vec[1], "wor");
    }
    #[test]
    fn vector_append_and_get_index() {
        let mut vec: Vector<i32> = Vector::new();
        assert_eq!(vec.append_and_get_index(10), 0);
        assert_eq!(vec.append_and_get_index(10), 1);
        assert_eq!(vec.append_and_get_index(10), 2);
        vec.append_move(10);
        let value = 10;
        assert_eq!(vec.append_and_get_index(value), 4);
    }
    #[test]
    fn vector_append_non_duplicates() {
        let mut vec: Vector<i32> = Vector::new();
        vec.append_non_duplicates(4);
        assert_eq!(vec.size(), 1);
        vec.append_non_duplicates(5);
        assert_eq!(vec.size(), 2);
        vec.append_non_duplicates(4);
        assert_eq!(vec.size(), 2);
    }
    #[test]
    fn vector_extend_non_duplicates() {
        let mut vec: Vector<i32> = Vector::new();
        vec.extend_non_duplicates(&[1, 2]);
        assert_eq!(vec.size(), 2);
        vec.extend_non_duplicates(&[3, 4]);
        assert_eq!(vec.size(), 4);
        vec.extend_non_duplicates(&[0, 1, 2, 3]);
        assert_eq!(vec.size(), 5);
    }
    #[test]
    fn vector_extend_iterator() {
        let mut vec = vec_of(&[3, 4, 5]);
        let list = std::collections::LinkedList::from([8, 9]);
        vec.extend_iter(list.into_iter());
        assert_eq!(vec.size(), 5);
        assert_span(&vec, &[3, 4, 5, 8, 9]);
    }
    #[test]
    fn vector_iterator() {
        let vec = vec_of(&[1, 4, 9, 16]);
        let mut i = 1;
        for value in vec.as_slice() {
            assert_eq!(*value, i * i);
            i += 1;
        }
    }
    #[test]
    fn vector_become_large() {
        let mut vec: Vector<i32, 4> = Vector::new();
        for i in 0..100 {
            vec.append_move(i * 5);
        }
        assert_eq!(vec.size(), 100);
        for i in 0..100 {
            assert_eq!(vec[i as usize], i * 5);
        }
    }
    fn return_by_value_helper() -> Vector<i32> { vec_of(&[3, 5, 1]) }
    #[test]
    fn vector_return_by_value() {
        let vec = return_by_value_helper();
        assert_eq!(vec.size(), 3);
        assert_eq!(vec.as_slice(), &[3, 5, 1]);
    }
    #[test]
    fn vector_vector_of_vectors_append() {
        let mut vec: Vector<Vector<i32>> = Vector::new();
        assert_eq!(vec.size(), 0);
        let v = vec_of(&[1, 2]);
        vec.append(&v);
        vec.append_move(vec_of(&[7, 8]));
        assert_eq!(vec.size(), 2);
        assert_eq!(vec[0][0], 1);
        assert_eq!(vec[0][1], 2);
        assert_eq!(vec[1][0], 7);
        assert_eq!(vec[1][1], 8);
    }
    #[test]
    fn vector_remove_last() {
        let mut vec = vec_of(&[5, 6]);
        assert_eq!(vec.size(), 2);
        vec.remove_last();
        assert_eq!(vec.size(), 1);
        vec.remove_last();
        assert_eq!(vec.size(), 0);
    }
    #[test]
    fn vector_is_empty() {
        let mut vec: Vector<i32> = Vector::new();
        assert!(vec.is_empty());
        vec.append_move(1);
        assert!(!vec.is_empty());
        vec.remove_last();
        assert!(vec.is_empty());
    }
    #[test]
    fn vector_remove_reorder() {
        let mut vec = vec_of(&[4, 5, 6, 7]);
        vec.remove_and_reorder(1);
        assert_eq!(vec.as_slice(), &[4, 7, 6]);
        vec.remove_and_reorder(2);
        assert_eq!(vec.as_slice(), &[4, 7]);
        vec.remove_and_reorder(0);
        assert_eq!(vec.as_slice(), &[7]);
        vec.remove_and_reorder(0);
        assert!(vec.is_empty());
    }
    #[test]
    fn vector_remove_first_occurrence_and_reorder() {
        let mut vec = vec_of(&[4, 5, 6, 7]);
        vec.remove_first_occurrence_and_reorder(&5);
        assert_eq!(vec.as_slice(), &[4, 7, 6]);
        vec.remove_first_occurrence_and_reorder(&6);
        assert_eq!(vec.as_slice(), &[4, 7]);
        vec.remove_first_occurrence_and_reorder(&4);
        assert_eq!(vec.as_slice(), &[7]);
        vec.remove_first_occurrence_and_reorder(&7);
        assert_eq!(vec.size(), 0);
    }
    #[test]
    fn vector_remove() {
        let mut vec = vec_of(&[1, 2, 3, 4, 5, 6]);
        vec.remove(3);
        assert_eq!(vec.as_slice(), &[1, 2, 3, 5, 6]);
        vec.remove(0);
        assert_eq!(vec.as_slice(), &[2, 3, 5, 6]);
        vec.remove(3);
        assert_eq!(vec.as_slice(), &[2, 3, 5]);
        vec.remove(1);
        assert_eq!(vec.as_slice(), &[2, 5]);
        vec.remove(1);
        assert_eq!(vec.as_slice(), &[2]);
        vec.remove(0);
        assert!(vec.is_empty());
    }
    #[test]
    fn vector_remove_if() {
        let mut vec = vec_of(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let removed = vec.remove_if(|x| x % 2 == 0);
        assert_eq!(vec.size() as i64 + removed, 8);
        let expected_vec = vec_of(&[1, 3, 5, 7]);
        assert_eq!(vec.size(), expected_vec.size());
        assert_span(&vec, expected_vec.as_slice());
    }
    #[test]
    fn vector_remove_if_non_trivial_destructible() {
        let mut vec: Vector<Vector<i32, 0>> = Vector::new();
        for _ in 0..10 {
            vec.append_move(Vector::<i32, 0>::with_size(100));
        }
        vec.remove_if(|_| true);
        assert!(vec.is_empty());
    }
    #[test]
    fn vector_extend_small_vector() {
        let a = vec_of(&[2, 3, 4]);
        let mut b = vec_of(&[11, 12]);
        b.extend(a.as_slice());
        assert_eq!(b.size(), 5);
        assert_eq!(b.as_slice(), &[11, 12, 2, 3, 4]);
    }
    #[test]
    fn vector_extend_array() {
        let array = [3, 4, 5, 6];
        let mut a: Vector<i32> = Vector::new();
        a.extend(&array[..2]);
        assert_eq!(a.size(), 2);
        assert_eq!(a.as_slice(), &[3, 4]);
    }
    #[test]
    fn vector_extend_move_from_small_vector() {
        let mut a: Vector<Vector<u64, 0>> = Vector::from_iter_values(
            [vec![1, 2, 3, 4, 5], vec![6, 7, 8]].into_iter()
                .map(|v| Vector::<u64, 0>::from_slice(&v)));
        let mut b: Vector<Vector<u64, 0>> = Vector::from_iter_values(
            [vec![9, 10, 11, 12], vec![13, 14, 15, 16]].into_iter()
                .map(|v| Vector::<u64, 0>::from_slice(&v)));
        let c: Vector<Vector<u64, 0>> = Vector::from_iter_values(
            [vec![1, 2, 3, 4, 5], vec![6, 7, 8], vec![9, 10, 11, 12],
             vec![13, 14, 15, 16]].into_iter().map(|v| Vector::<u64, 0>::from_slice(&v)));
        a.extend_move(&mut b);
        assert!(a == c);
        assert!(b.is_empty());
    }
    #[test]
    fn vector_extend_move_from_unique_ptr_vector() {
        let mut ptr_vec: Vector<*const i32> = Vector::new();
        let mut a: Vector<Box<i32>> = Vector::new();
        a.append_move(Box::new(0));
        a.append_move(Box::new(1));
        a.append_move(Box::new(2));
        for i in a.as_slice() {
            ptr_vec.push_raw(&**i as *const i32);
        }
        let mut b: Vector<Box<i32>> = Vector::new();
        b.append_move(Box::new(7));
        b.append_move(Box::new(8));
        b.append_move(Box::new(9));
        b.append_move(Box::new(20));
        for i in b.as_slice() {
            ptr_vec.push_raw(&**i as *const i32);
        }
        assert_eq!(a.size(), 3);
        assert_eq!(b.size(), 4);
        a.extend_move(&mut b);
        let values = [0, 1, 2, 7, 8, 9, 20];
        assert_eq!(a.size(), values.len());
        assert!(b.is_empty());
        assert_eq!(a.size(), ptr_vec.size());
        for i in 0..a.size() {
            assert_eq!(*a[i], values[i]);
            assert_eq!(&*a[i] as *const i32, ptr_vec[i]);
        }
    }
    #[test]
    fn vector_last() {
        let a = vec_of(&[3, 5, 7]);
        assert_eq!(*a.last(), 7);
        assert_eq!(*a.last_offset(0), 7);
        assert_eq!(*a.last_offset(1), 5);
        assert_eq!(*a.last_offset(2), 3);
    }
    #[test]
    fn vector_append_n_times() {
        let mut a: Vector<i32> = Vector::new();
        a.append_n_times(5, 3);
        a.append_n_times(2, 2);
        assert_eq!(a.size(), 5);
        assert_eq!(a.as_slice(), &[5, 5, 5, 2, 2]);
    }
    #[test]
    fn vector_unique_ptr_value() {
        let mut vec: Vector<Box<i32>> = Vector::new();
        for _ in 0..4 {
            vec.append_move(Box::new(0));
        }
        assert_eq!(vec.size(), 4);
        let _a = vec.last();
        let _b = vec.pop_last();
        vec.remove_and_reorder(0);
        vec.remove(0);
        assert_eq!(vec.size(), 1);
        assert_eq!(vec.append_and_get_index(Box::new(4)), 1);
    }
    #[test]
    fn vector_size_constructor_calls_default_constructor() {
        let vec: Vector<TypeConstructMock> = Vector::with_size(3);
        assert!(vec[0].default_constructed);
        assert!(vec[1].default_constructed);
        assert!(vec[2].default_constructed);
    }
    #[test]
    fn vector_size_value_constructor_calls_copy_constructor() {
        let vec: Vector<TypeConstructMock> =
            Vector::with_size_value(3, &TypeConstructMock::new());
        assert!(vec[0].copy_constructed);
        assert!(vec[1].copy_constructed);
        assert!(vec[2].copy_constructed);
    }
    #[test]
    fn vector_append_calls_copy_constructor() {
        let mut vec: Vector<TypeConstructMock> = Vector::new();
        let value = TypeConstructMock::new();
        vec.append(&value);
        assert!(vec[0].copy_constructed);
    }
    #[test]
    fn vector_append_calls_move_constructor() {
        let mut vec: Vector<TypeConstructMock> = Vector::new();
        vec.append_move(TypeConstructMock::new());
        assert!(vec[0].move_constructed);
    }
    #[test]
    fn vector_small_vector_copy_calls_copy_constructor() {
        let src: Vector<TypeConstructMock, 2> = Vector::with_size(2);
        let dst: Vector<TypeConstructMock, 2> = Vector::copy_from(&src);
        assert!(dst[0].copy_constructed);
        assert!(dst[1].copy_constructed);
    }
    #[test]
    fn vector_large_vector_copy_calls_copy_constructor() {
        let src: Vector<TypeConstructMock, 2> = Vector::with_size(5);
        let dst: Vector<TypeConstructMock, 2> = Vector::copy_from(&src);
        assert!(dst[0].copy_constructed);
        assert!(dst[1].copy_constructed);
    }
    #[test]
    fn vector_small_vector_move_calls_move_constructor() {
        let mut src: Vector<TypeConstructMock, 2> = Vector::with_size(2);
        let dst: Vector<TypeConstructMock, 2> = Vector::move_from(&mut src);
        assert!(dst[0].move_constructed);
        assert!(dst[1].move_constructed);
    }
    #[test]
    fn vector_large_vector_move_calls_no_constructor() {
        let mut src: Vector<TypeConstructMock, 2> = Vector::with_size(5);
        let dst: Vector<TypeConstructMock, 2> = Vector::move_from(&mut src);
        assert!(dst[0].default_constructed);
        assert!(!dst[0].move_constructed);
        assert!(!dst[0].copy_constructed);
    }
    #[test]
    fn vector_resize() {
        let long_string = "012345678901234567890123456789".to_string();
        let mut vec: Vector<String> = Vector::new();
        assert_eq!(vec.size(), 0);
        vec.resize_default(2);
        assert_eq!(vec.size(), 2);
        assert_eq!(vec[0], "");
        assert_eq!(vec[1], "");
        vec.resize_value(5, &long_string);
        assert_eq!(vec.size(), 5);
        assert_eq!(vec[0], "");
        assert_eq!(vec[1], "");
        assert_eq!(vec[2], long_string);
        assert_eq!(vec[3], long_string);
        assert_eq!(vec[4], long_string);
        vec.resize_default(1);
        assert_eq!(vec.size(), 1);
        assert_eq!(vec[0], "");
    }
    #[test]
    fn vector_first_index_of() {
        let vec = vec_of(&[2, 3, 5, 7, 5, 9]);
        assert_eq!(vec.first_index_of(&2), 0);
        assert_eq!(vec.first_index_of(&5), 2);
        assert_eq!(vec.first_index_of(&9), 5);
    }
    #[test]
    fn vector_first_index_try_of() {
        let vec = vec_of(&[2, 3, 5, 7, 5, 9]);
        assert_eq!(vec.first_index_of_try(&2), 0);
        assert_eq!(vec.first_index_of_try(&4), -1);
        assert_eq!(vec.first_index_of_try(&5), 2);
        assert_eq!(vec.first_index_of_try(&9), 5);
        assert_eq!(vec.first_index_of_try(&1), -1);
    }
    #[test]
    fn vector_overaligned_values() {
        #[repr(align(512))]
        struct AlignedBuffer([u8; 1]);
        impl MoveConstruct for AlignedBuffer {}
        let mut vec: Vector<AlignedBuffer, 2> = Vector::new();
        for _ in 0..100 {
            vec.append_move(AlignedBuffer([0]));
            assert_eq!(vec.last() as *const AlignedBuffer as usize % 512, 0);
        }
    }
    #[test]
    fn vector_construct_void_pointer_vector() {
        let mut a = 0i32;
        let mut b = 0f32;
        let mut c = 0f64;
        let vec: Vector<*mut c_void> = Vector::from_slice(&[
            &mut a as *mut i32 as *mut c_void,
            &mut b as *mut f32 as *mut c_void,
            &mut c as *mut f64 as *mut c_void,
        ]);
        assert_eq!(vec.size(), 3);
    }
    #[test]
    fn vector_fill() {
        let mut vec: Vector<i32> = Vector::with_size(5);
        vec.fill(3);
        assert_eq!(vec.size(), 5);
        assert_eq!(vec.as_slice(), &[3, 3, 3, 3, 3]);
    }
    #[test]
    fn vector_insert_at_beginning() {
        let mut vec = vec_of(&[1, 2, 3]);
        vec.insert(0, &[6, 7]);
        assert_eq!(vec.size(), 5);
        assert_span(&vec, &[6, 7, 1, 2, 3]);
    }
    #[test]
    fn vector_insert_at_end() {
        let mut vec = vec_of(&[1, 2, 3]);
        vec.insert(3, &[6, 7]);
        assert_eq!(vec.size(), 5);
        assert_span(&vec, &[1, 2, 3, 6, 7]);
    }
    #[test]
    fn vector_insert_in_middle() {
        let mut vec = vec_of(&[1, 2, 3]);
        vec.insert(1, &[6, 7]);
        assert_eq!(vec.size(), 5);
        assert_span(&vec, &[1, 6, 7, 2, 3]);
    }
    #[test]
    fn vector_insert_at_iterator() {
        let mut vec: Vector<String> = Vector::from_slice(
            &["1".to_string(), "2".to_string(), "3".to_string()]);
        let other_vec: Vector<String> = Vector::from_slice(
            &["hello".to_string(), "world".to_string()]);
        vec.insert(1, other_vec.as_slice());
        assert_eq!(vec.size(), 5);
        assert_span(&vec, &["1".to_string(), "hello".to_string(),
                            "world".to_string(), "2".to_string(), "3".to_string()]);
    }
    #[test]
    fn vector_insert_move_only_type() {
        let mut vec: Vector<Box<i32>> = Vector::new();
        vec.append_move(Box::new(1));
        vec.append_move(Box::new(2));
        vec.insert_move(1, Box::new(30));
        assert_eq!(vec.size(), 3);
        assert_eq!(*vec[0], 1);
        assert_eq!(*vec[1], 30);
        assert_eq!(*vec[2], 2);
    }
    #[test]
    fn vector_prepend() {
        let mut vec = vec_of(&[1, 2, 3]);
        vec.prepend(&[7, 8]);
        assert_eq!(vec.size(), 5);
        assert_span(&vec, &[7, 8, 1, 2, 3]);
    }
    #[test]
    fn vector_prepend_string() {
        let s = "test".to_string();
        let mut vec: Vector<String> = Vector::new();
        vec.prepend_clone(&s);
        vec.prepend_move(s);
        assert_eq!(vec.size(), 2);
        assert_eq!(vec[0], "test");
        assert_eq!(vec[1], "test");
    }
    #[test]
    fn vector_reverse_iterator() {
        let vec = vec_of(&[4, 5, 6, 7]);
        let mut reversed_vec: Vector<i32> = Vector::new();
        for value in vec.as_slice().iter().rev() {
            reversed_vec.append_move(*value);
        }
        assert_eq!(reversed_vec.size(), 4);
        assert_span(&reversed_vec, &[7, 6, 5, 4]);
    }
    #[test]
    fn vector_size_value_constructor_exceptions() {
        let mut value = ExceptionThrower::new();
        value.throw_during_copy = true;
        expect_throw(|| {
            let _vec: Vector<ExceptionThrower> = Vector::with_size_value(5, &value);
        });
    }
    #[test]
    fn vector_span_constructor_exceptions() {
        let mut values = [ExceptionThrower::new(); 5];
        values[3].throw_during_copy = true;
        expect_throw(|| {
            let _vec: Vector<ExceptionThrower> = Vector::from_slice(&values);
        });
    }
    #[test]
    fn vector_move_constructor_exceptions() {
        let mut vec: Vector<ExceptionThrower, 4> = Vector::with_size(3);
        vec[2].throw_during_move = true;
        expect_throw(|| {
            let _moved: Vector<ExceptionThrower> = Vector::move_from(&mut vec);
        });
    }
    #[test]
    fn vector_append_exceptions() {
        let mut vec: Vector<ExceptionThrower, 4> = Vector::with_size(2);
        let ptr1 = vec.last() as *const ExceptionThrower;
        let mut value = ExceptionThrower::new();
        value.throw_during_copy = true;
        expect_throw(|| vec.append(&value));
        assert_eq!(vec.size(), 2);
        let ptr2 = vec.last() as *const ExceptionThrower;
        assert_eq!(ptr1, ptr2);
    }
    #[test]
    fn vector_extend_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(5);
        let mut values = [ExceptionThrower::new(); 10];
        values[6].throw_during_copy = true;
        expect_throw(|| vec.extend(&values));
        assert_eq!(vec.size(), 5);
    }
    #[test]
    fn vector_insert1_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(10);
        let mut values = [ExceptionThrower::new(); 5];
        values[3].throw_during_copy = true;
        expect_throw(|| vec.insert(7, &values));
    }
    #[test]
    fn vector_insert2_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(10);
        vec.reserve(100);
        vec[8].throw_during_move = true;
        let values = [ExceptionThrower::new(); 5];
        expect_throw(|| vec.insert(3, &values));
    }
    #[test]
    fn vector_pop_last_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(10);
        vec.as_mut_slice().last_mut().unwrap().throw_during_move = true;
        expect_throw(|| { vec.pop_last(); });
        assert_eq!(vec.size(), 10);
    }
    #[test]
    fn vector_remove_and_reorder_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(10);
        vec.as_mut_slice().last_mut().unwrap().throw_during_move = true;
        expect_throw(|| vec.remove_and_reorder(3));
        assert_eq!(vec.size(), 10);
    }
    #[test]
    fn vector_remove_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(10);
        vec[8].throw_during_move = true;
        expect_throw(|| vec.remove(2));
        assert_eq!(vec.size(), 10);
    }
    #[test]
    fn vector_remove_chunk() {
        let mut vec = vec_of(&[2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(vec.size(), 7);
        vec.remove_chunk(2, 4);
        assert_eq!(vec.size(), 3);
        assert_eq!(vec.as_slice(), &[2, 3, 8]);
        vec.remove_chunk(0, 1);
        assert_eq!(vec.size(), 2);
        assert_eq!(vec.as_slice(), &[3, 8]);
        vec.remove_chunk(1, 1);
        assert_eq!(vec.size(), 1);
        assert_eq!(vec.as_slice(), &[3]);
        vec.remove_chunk(0, 1);
        assert_eq!(vec.size(), 0);
        vec.remove_chunk(0, 0);
        assert_eq!(vec.size(), 0);
    }
    #[test]
    fn vector_remove_chunk_exceptions() {
        let mut vec: Vector<ExceptionThrower> = Vector::with_size(10);
        vec.remove_chunk(1, 3);
        assert_eq!(vec.size(), 7);
        vec[5].throw_during_move = true;
        expect_throw(|| vec.remove_chunk(2, 3));
        assert_eq!(vec.size(), 7);
    }
    struct RecursiveType {
        my_vector: Vector<RecursiveType, 0>,
    }
    impl Default for RecursiveType {
        fn default() -> Self { Self { my_vector: Vector::<RecursiveType, 0>::new() } }
    }
    impl MoveConstruct for RecursiveType {}
    #[test]
    fn vector_recursive_structure() {
        let mut my_recursive_type = RecursiveType::default();
        my_recursive_type.my_vector.append_move(RecursiveType::default());
    }
    #[test]
    fn vector_from_raw() {
        let mut raw = vec![0i32; 30];
        raw[0] = 5;
        let data = VectorData {
            data: raw.as_mut_ptr(), size: 10, capacity: 30,
        };
        std::mem::forget(raw);
        let vec: Vector<i32> = Vector::from_raw(data);
        assert_eq!(vec.size(), 10);
        assert_eq!(vec.capacity(), 30);
        assert_eq!(vec[0], 5);
    }
    #[test]
    fn vector_from_raw_empty() {
        let data: VectorData<i32> = VectorData {
            data: std::ptr::null_mut(), size: 0, capacity: 0,
        };
        let vec: Vector<i32> = Vector::from_raw(data);
        assert!(vec.is_empty());
    }
    #[test]
    fn vector_release_empty_inline() {
        let mut vec: Vector<i32> = Vector::new();
        let data = vec.release();
        assert!(data.data.is_null());
    }
    #[test]
    fn vector_release_empty_allocated() {
        let mut vec: Vector<i32> = Vector::new();
        vec.reserve(100);
        let data_ptr = vec.data();
        assert!(!vec.is_inline());
        let data = vec.release();
        assert!(vec.is_inline());
        assert_eq!(data.data as *const i32, data_ptr);
        assert!(!data.data.is_null());
        assert_eq!(data.size, 0);
        assert_eq!(data.capacity, 100);
        // SAFETY: reclaiming the released allocation.
        drop(unsafe { Vec::from_raw_parts(data.data, data.size, data.capacity) });
    }
    #[test]
    fn vector_release_non_empty_inline() {
        let mut vec = vec_of(&[1, 2]);
        let inline_data_ptr = vec.data();
        // SAFETY: inline storage holds the two elements.
        assert_eq!(unsafe { *inline_data_ptr }, 1);
        assert!(vec.is_inline());
        let data = vec.release();
        assert!(vec.is_inline());
        assert!(vec.is_empty());
        assert_ne!(data.data as *const i32, inline_data_ptr);
        assert_eq!(data.size, 2);
        // SAFETY: reclaiming the released allocation; capacity is the
        // inner Vec capacity recorded at release.
        drop(unsafe { Vec::from_raw_parts(data.data, data.size, data.capacity) });
    }
    #[test]
    fn vector_release_allocated() {
        let mut vec: Vector<i32> = Vector::with_size_value(50, &3);
        let data_ptr = vec.data();
        assert!(!vec.is_inline());
        assert_eq!(vec[0], 3);
        let data = vec.release();
        assert!(vec.is_inline());
        assert!(vec.is_empty());
        assert_eq!(data.data as *const i32, data_ptr);
        assert_eq!(data.size, 50);
        // SAFETY: released allocation holds the elements.
        assert_eq!(unsafe { *data.data }, 3);
        drop(unsafe { Vec::from_raw_parts(data.data, data.size, data.capacity) });
    }
}
