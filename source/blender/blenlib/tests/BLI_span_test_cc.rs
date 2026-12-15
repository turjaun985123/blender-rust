// Port of upstream Blender file `source/blender/blenlib/tests/BLI_span_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.
// Omissions: negative is_convertible static_asserts in ImplicitConversions
// have no Rust equivalent (positive conversions are tested).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_span_test.cc";
pub const ORIGINAL_LINES: u32 = 455;
pub const STATUS: &str = "written-partial";

// ---- local subject: Span / MutableSpan wrappers over Rust slices ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span<'a, T> { data: &'a [T] }
impl<'a, T> Span<'a, T> {
    pub fn new(data: &'a [T]) -> Self { Self { data } }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn drop_back(&self, n: usize) -> Self { Self::new(&self.data[..self.size() - n.min(self.size())]) }
    pub fn drop_front(&self, n: usize) -> Self { Self::new(&self.data[n.min(self.size())..]) }
    pub fn take_front(&self, n: usize) -> Self { Self::new(&self.data[..n.min(self.size())]) }
    pub fn take_back(&self, n: usize) -> Self { Self::new(&self.data[self.size() - n.min(self.size())..]) }
    pub fn slice(&self, start: usize, n: usize) -> Self { Self::new(&self.data[start..start + n]) }
    pub fn slice_range(&self, start: usize, n: usize) -> Self { self.slice(start, n) }
    pub fn slice_safe(&self, start: usize, n: usize) -> Self {
        let start = start.min(self.size());
        Self::new(&self.data[start..(start + n).min(self.size())])
    }
    pub fn first(&self) -> &T { &self.data[0] }
    pub fn last(&self) -> &T { &self.data[self.size() - 1] }
    pub fn last_n(&self, n: usize) -> &T { &self.data[self.size() - 1 - n] }
    pub fn size_in_bytes(&self) -> usize { self.size() * std::mem::size_of::<T>() }
    pub fn contains_ptr(&self, ptr: *const T) -> bool {
        let base = self.data.as_ptr() as usize;
        let p = ptr as usize;
        p >= base && p < base + self.size_in_bytes()
    }
    pub fn as_slice(&self) -> &'a [T] { self.data }
}
impl<'a, T: PartialEq> Span<'a, T> {
    pub fn contains(&self, v: &T) -> bool { self.data.contains(v) }
    pub fn count(&self, v: &T) -> usize { self.data.iter().filter(|x| *x == v).count() }
    pub fn first_index(&self, v: &T) -> usize { self.data.iter().position(|x| x == v).unwrap() }
    pub fn has_duplicates_linear_search(&self) -> bool {
        self.data.iter().enumerate().any(|(i, v)| self.data[..i].contains(v))
    }
}
impl<'a, T> std::ops::Index<usize> for Span<'a, T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
pub struct MutableSpan<'a, T> { data: &'a mut [T] }
impl<'a, T> MutableSpan<'a, T> {
    pub fn new(data: &'a mut [T]) -> Self { Self { data } }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn drop_front(&mut self, n: usize) -> MutableSpan<'_, T> {
        let n = n.min(self.size());
        MutableSpan::new(&mut self.data[n..])
    }
    pub fn take_front(&mut self, n: usize) -> MutableSpan<'_, T> {
        let n = n.min(self.size());
        MutableSpan::new(&mut self.data[..n])
    }
    pub fn take_back(&mut self, n: usize) -> MutableSpan<'_, T> {
        let start = self.size() - n.min(self.size());
        MutableSpan::new(&mut self.data[start..])
    }
    pub fn slice_safe(&mut self, start: usize, n: usize) -> MutableSpan<'_, T> {
        let start = start.min(self.size());
        let end = (start + n).min(self.size());
        MutableSpan::new(&mut self.data[start..end])
    }
    pub fn fill(&mut self, v: T) where T: Clone { self.data.fill(v); }
    pub fn fill_indices(&mut self, indices: &[usize], v: T) where T: Clone {
        for &i in indices { self.data[i] = v.clone(); }
    }
    pub fn copy_from(&mut self, src: &[T]) where T: Clone { self.data.clone_from_slice(src); }
    pub fn reverse(&mut self) { self.data.reverse(); }
    pub fn as_slice(&self) -> &[T] { self.data }
    pub fn as_mut_slice(&mut self) -> &mut [T] { self.data }
    pub fn to_span(&self) -> Span<'_, T> { Span::new(self.data) }
}
impl<'a, T: PartialEq> MutableSpan<'a, T> {
    pub fn contains(&self, v: &T) -> bool { self.data.contains(v) }
}
impl<'a, T> std::ops::Index<usize> for MutableSpan<'a, T> {
    type Output = T;
    fn index(&self, i: usize) -> &T { &self.data[i] }
}
/// Element count after reinterpreting a span of `T` as a span of `U`.
pub fn cast_len<T, U>(len: usize) -> usize {
    len * std::mem::size_of::<T>() / std::mem::size_of::<U>()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn from_small_vector() {
        let a = vec![1, 2, 3]; let s = Span::new(&a);
        assert_eq!(s.size(), 3); assert_eq!(s[0], 1); assert_eq!(s[1], 2); assert_eq!(s[2], 3);
    }
    #[test] fn add_const_to_pointer() {
        let a = 0;
        let vec: Vec<*const i32> = vec![&a];
        let span = Span::new(&vec);
        let const_span: Span<*const i32> = span; // Span<int*> -> Span<const int*>
        assert_eq!(const_span.size(), 1);
    }
    #[test] fn is_referencing() {
        let mut array = [3, 5, 8];
        {
            let span = MutableSpan::new(&mut array);
            assert_eq!(span.size(), 3); assert_eq!(span[1], 5);
        }
        array[1] = 10;
        // Span references the array storage (re-created after mutation;
        // Rust borrow rules forbid holding it across the write).
        let span = MutableSpan::new(&mut array);
        assert_eq!(span[1], 10);
    }
    #[test] fn drop_back() {
        let a = vec![4, 5, 6, 7]; let slice = Span::new(&a).drop_back(2);
        assert_eq!(slice.size(), 2); assert_eq!(slice[0], 4); assert_eq!(slice[1], 5);
    }
    #[test] fn drop_back_all() {
        let a = vec![4, 5, 6, 7];
        assert_eq!(Span::new(&a).drop_back(a.len()).size(), 0);
    }
    #[test] fn drop_front() {
        let a = vec![4, 5, 6, 7]; let slice = Span::new(&a).drop_front(1);
        assert_eq!(slice.size(), 3); assert_eq!(slice[0], 5);
        assert_eq!(slice[1], 6); assert_eq!(slice[2], 7);
    }
    #[test] fn drop_front_large_n() {
        let mut a = vec![1, 2, 3, 4, 5];
        assert!(Span::new(&a).drop_front(100).is_empty());
        assert!(MutableSpan::new(&mut a).drop_front(100).is_empty());
    }
    #[test] fn drop_front_all() {
        let a = vec![4, 5, 6, 7];
        assert_eq!(Span::new(&a).drop_front(a.len()).size(), 0);
    }
    #[test] fn take_front() {
        let a = vec![4, 5, 6, 7]; let slice = Span::new(&a).take_front(2);
        assert_eq!(slice.size(), 2); assert_eq!(slice[0], 4); assert_eq!(slice[1], 5);
    }
    #[test] fn take_front_large_n() {
        let mut a = vec![4, 5, 6, 7];
        assert_eq!(Span::new(&a).take_front(100).size(), 4);
        assert_eq!(MutableSpan::new(&mut a).take_front(100).size(), 4);
    }
    #[test] fn take_back() {
        let a = vec![5, 6, 7, 8]; let slice = Span::new(&a).take_back(2);
        assert_eq!(slice.size(), 2); assert_eq!(slice[0], 7); assert_eq!(slice[1], 8);
    }
    #[test] fn take_back_large_n() {
        let mut a = vec![3, 4, 5, 6];
        assert_eq!(Span::new(&a).take_back(100).size(), 4);
        assert_eq!(MutableSpan::new(&mut a).take_back(100).size(), 4);
    }
    #[test] fn slice() {
        let a = vec![4, 5, 6, 7]; let slice = Span::new(&a).slice(1, 2);
        assert_eq!(slice.size(), 2); assert_eq!(slice[0], 5); assert_eq!(slice[1], 6);
    }
    #[test] fn slice_empty() {
        let a = vec![4, 5, 6, 7];
        assert_eq!(Span::new(&a).slice(2, 0).size(), 0);
    }
    #[test] fn slice_range() {
        let a = vec![1, 2, 3, 4, 5]; let slice = Span::new(&a).slice_range(2, 2);
        assert_eq!(slice.size(), 2); assert_eq!(slice[0], 3); assert_eq!(slice[1], 4);
    }
    #[test] fn slice_large_n() {
        let mut a = vec![1, 2, 3, 4, 5];
        let slice1 = Span::new(&a).slice_safe(3, 100);
        assert_eq!(slice1.size(), 2); assert_eq!(slice1[0], 4); assert_eq!(slice1[1], 5);
        let mut span = MutableSpan::new(&mut a);
        let slice2 = span.slice_safe(3, 100);
        assert_eq!(slice2.size(), 2); assert_eq!(slice2[0], 4); assert_eq!(slice2[1], 5);
    }
    #[test] fn contains() {
        let a = vec![4, 5, 6, 7]; let s = Span::new(&a);
        for v in [4, 5, 6, 7] { assert!(s.contains(&v)); }
        assert!(!s.contains(&3)); assert!(!s.contains(&8));
    }
    #[test] fn mutable_span_contains() {
        let mut a = vec![4, 5, 6, 7]; let s = MutableSpan::new(&mut a);
        for v in [4, 5, 6, 7] { assert!(s.contains(&v)); }
        assert!(!s.contains(&3)); assert!(!s.contains(&8));
    }
    #[test] fn count() {
        let a = vec![2, 3, 4, 3, 3, 2, 2, 2, 2]; let s = Span::new(&a);
        assert_eq!(s.count(&1), 0); assert_eq!(s.count(&2), 5);
        assert_eq!(s.count(&3), 3); assert_eq!(s.count(&4), 1); assert_eq!(s.count(&5), 0);
    }
    fn test_ref_from_initializer_list(span: Span<i32>) {
        assert_eq!(span.size(), 4);
        assert_eq!(span[0], 3); assert_eq!(span[1], 6);
        assert_eq!(span[2], 8); assert_eq!(span[3], 9);
    }
    #[test] fn from_initializer_list() { test_ref_from_initializer_list(Span::new(&[3, 6, 8, 9])); }
    #[test] fn from_vector() {
        let a = vec![1, 2, 3, 4]; let s = Span::new(&a);
        assert_eq!(s.size(), 4);
        assert_eq!(s[0], 1); assert_eq!(s[1], 2); assert_eq!(s[2], 3); assert_eq!(s[3], 4);
    }
    #[test] fn from_array() {
        let a = [5, 6]; let s = Span::new(&a);
        assert_eq!(s.size(), 2); assert_eq!(s[0], 5); assert_eq!(s[1], 6);
    }
    #[test] fn fill() {
        let mut a = [4, 5, 6, 7, 8];
        MutableSpan::new(&mut a).fill(1);
        assert_eq!(a, [1, 1, 1, 1, 1]);
    }
    #[test] fn fill_indices() {
        let mut a = [0; 5];
        MutableSpan::new(&mut a).fill_indices(&[0, 2, 3], 1);
        assert_eq!(a, [1, 0, 1, 1, 0]);
    }
    #[test] fn size_in_bytes() {
        let a = [0i32; 10]; let s = Span::new(&a);
        assert_eq!(s.size_in_bytes(), std::mem::size_of_val(&a));
        assert_eq!(s.size_in_bytes(), 40);
    }
    #[test] fn first_last() {
        let a = [6, 7, 8, 9]; let s = Span::new(&a);
        assert_eq!(*s.first(), 6); assert_eq!(*s.last(), 9);
        assert_eq!(*s.last_n(1), 8); assert_eq!(*s.last_n(2), 7);
    }
    #[test] fn first_last_one_element() {
        let a = [3]; let s = Span::new(&a);
        assert_eq!(*s.first(), 3); assert_eq!(*s.last(), 3); assert_eq!(*s.last_n(0), 3);
    }
    #[test] fn contains_ptr() {
        let a = [5, 6, 7]; let other = 10;
        let s = Span::new(&a);
        assert!(s.contains_ptr(a.as_ptr()));
        assert!(s.contains_ptr(unsafe { a.as_ptr().add(1) }));
        assert!(s.contains_ptr(unsafe { a.as_ptr().add(2) }));
        assert!(!s.contains_ptr(unsafe { a.as_ptr().add(3) }));
        let ptr_before = (a.as_ptr() as usize - 1) as *const i32;
        assert!(!s.contains_ptr(ptr_before));
        assert!(!s.contains_ptr(&other));
    }
    #[test] fn first_index() {
        let a = [4, 5, 4, 2, 5]; let s = Span::new(&a);
        assert_eq!(s.first_index(&4), 0);
        assert_eq!(s.first_index(&5), 1);
        assert_eq!(s.first_index(&2), 3);
    }
    #[test] fn cast_same_size() {
        let value = 0;
        let a: [*const i32; 4] = [&value, std::ptr::null(), std::ptr::null(), std::ptr::null()];
        let s = Span::new(&a);
        assert_eq!(s.size(), 4);
        assert_eq!(cast_len::<*const i32, *const f32>(s.size()), 4);
        assert_eq!(s[0], &value as *const i32);
        assert_eq!(s[0] as *const f32, &value as *const i32 as *const f32);
    }
    #[test] fn cast_smaller_size() {
        let a: [u32; 4] = [3, 4, 5, 6]; let s = Span::new(&a);
        assert_eq!(s.size(), 4);
        assert_eq!(cast_len::<u32, u16>(s.size()), 8);
    }
    #[test] fn cast_larger_size() {
        let a: [u16; 4] = [4, 5, 6, 7]; let s = Span::new(&a);
        assert_eq!(s.size(), 4);
        assert_eq!(cast_len::<u16, u32>(s.size()), 2);
    }
    #[test] fn void_pointer_span() {
        let (a, b, c) = (0i32, 0f32, 0f64);
        let func1 = |span: Span<*const std::ffi::c_void>| assert_eq!(span.size(), 3);
        func1(Span::new(&[
            &a as *const i32 as *const std::ffi::c_void,
            &b as *const f32 as *const std::ffi::c_void,
            &c as *const f64 as *const std::ffi::c_void,
        ]));
    }
    #[test] fn copy_from() {
        let src = [5, 6, 7, 8];
        let mut dst = [1, 2, 3, 4];
        assert_eq!(dst[2], 3);
        MutableSpan::new(&mut dst).copy_from(&src);
        assert_eq!(dst, [5, 6, 7, 8]);
    }
    #[test] fn reverse_iterator() {
        let src = [4, 5, 6, 7]; let span = Span::new(&src);
        let reversed: Vec<i32> = span.as_slice().iter().rev().copied().collect();
        assert_eq!(reversed.len(), 4);
        assert_eq!(reversed, vec![7, 6, 5, 4]);
    }
    #[test] fn reverse_mutable_span() {
        let mut src0: [i32; 0] = [];
        MutableSpan::new(&mut src0).reverse();
        assert_eq!(src0, [] as [i32; 0]);
        let mut src1 = [4];
        MutableSpan::new(&mut src1).reverse();
        assert_eq!(src1, [4]);
        let mut src2 = [4, 5];
        MutableSpan::new(&mut src2).reverse();
        assert_eq!(src2, [5, 4]);
        let mut src5 = [4, 5, 6, 7, 8];
        MutableSpan::new(&mut src5).reverse();
        assert_eq!(src5, [8, 7, 6, 5, 4]);
    }
    #[test] fn mutable_reverse_iterator() {
        let mut src = [4, 5, 6, 7];
        let mut reversed = Vec::new();
        for it in MutableSpan::new(&mut src).as_mut_slice().iter_mut().rev() {
            reversed.push(*it);
            *it += 10;
        }
        assert_eq!(reversed.len(), 4);
        assert_eq!(reversed, vec![7, 6, 5, 4]);
        assert_eq!(src, [14, 15, 16, 17]);
    }
    #[test] fn constexpr_() {
        const SRC: [i32; 3] = [3, 2, 1];
        const SPAN: &[i32] = &SRC;
        const _: () = assert!(SPAN[2] == 1);
        const _: () = assert!(SPAN.len() == 3);
        const _: () = assert!(SPAN.split_at(1).1.len() == 2);
        assert!(!Span::new(&SRC).has_duplicates_linear_search());
        const _: () = assert!(SPAN[2] == 1); // first_index(1) == 2
        assert_eq!(Span::new(&SRC).slice(1, 2).size(), 2);
        assert_eq!(Span::new(&SRC).first_index(&1), 2);
    }
    #[test] fn implicit_conversions() {
        // Positive conversions (upstream static_asserts); the negative
        // is_convertible checks have no Rust equivalent and are omitted.
        let mut a = [1, 2, 3];
        let mutable = MutableSpan::new(&mut a);
        let span: Span<i32> = mutable.to_span(); // MutableSpan -> Span
        assert_eq!(span.size(), 3);
        let x = 0;
        let ptrs: Vec<*mut i32> = vec![&x as *const i32 as *mut i32];
        let span_mut_ptr = Span::new(&ptrs);
        let const_ptrs: Vec<*const i32> = span_mut_ptr.as_slice().iter().map(|p| *p as *const i32).collect();
        assert_eq!(Span::new(&const_ptrs).size(), 1); // Span<int*> -> Span<const int*>
    }
    #[test] fn comparison() {
        let a = [3, 4, 5];
        let b = [3, 4, 5, 6];
        assert_ne!(Span::new(&a).as_slice(), Span::new(&b).as_slice());
        assert_ne!(Span::new(&b).as_slice(), Span::new(&a).as_slice());
        assert_eq!(Span::new(&a).as_slice(), Span::new(&b).take_front(3).as_slice());
        assert_eq!(Span::new(&a).as_slice(), Span::new(&a).as_slice());
        assert_eq!(Span::new(&b).as_slice(), Span::new(&b).as_slice());
    }
}
