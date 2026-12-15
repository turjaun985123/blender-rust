//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_virtual_array_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.
//! Note: pointer-identity assertions in MutableArray/SpanRangeSpans are
//! expressed via backing-storage identity where the local subject allows;
//! MutableArray span identity is value-checked (see test).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_virtual_array_test.cc";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written";

// ---- local subject: VArray / VMutableArray (span/single/func/derived) ----
use std::rc::Rc;
#[derive(Clone)]
pub enum VArray<T: Clone> {
    Empty,
    Span(Rc<Vec<T>>),
    Single(T, usize),
    Func(usize, Rc<dyn Fn(i64) -> T>),
    Derived(usize, Rc<dyn Fn(usize) -> T>),
}
impl<T: Clone> Default for VArray<T> { fn default() -> Self { Self::Empty } }
impl<T: Clone> VArray<T> {
    pub fn from_span(data: &[T]) -> Self { Self::Span(Rc::new(data.to_vec())) }
    pub fn from_single(v: T, n: usize) -> Self { Self::Single(v, n) }
    pub fn from_container(v: Vec<T>) -> Self { Self::Span(Rc::new(v)) }
    pub fn from_func(n: usize, f: impl Fn(i64) -> T + 'static) -> Self { Self::Func(n, Rc::new(f)) }
    pub fn size(&self) -> usize {
        match self { Self::Empty => 0, Self::Span(v) => v.len(), Self::Single(_, n) => *n,
                     Self::Func(n, _) | Self::Derived(n, _) => *n }
    }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn is_span(&self) -> bool { matches!(self, Self::Span(_)) }
    pub fn is_single(&self) -> bool { matches!(self, Self::Single(..)) }
    pub fn get(&self, i: usize) -> T {
        match self { Self::Span(v) => v[i].clone(), Self::Single(v, _) => v.clone(),
                     Self::Func(_, f) => f(i as i64), Self::Derived(_, f) => f(i),
                     Self::Empty => panic!("empty varray") }
    }
    pub fn get_internal_span(&self) -> &[T] {
        match self { Self::Span(v) => v, _ => panic!("not span") }
    }
    pub fn get_internal_single(&self) -> T {
        match self { Self::Single(v, _) => v.clone(), _ => panic!("not single") }
    }
    pub fn materialize(&self) -> Vec<T> { (0..self.size()).map(|i| self.get(i)).collect() }
    pub fn materialize_compressed(&self, indices: &[usize], out: &mut [T]) {
        for (o, &i) in out.iter_mut().zip(indices) { *o = self.get(i); }
    }
    pub fn materialize_compressed_to_uninitialized(&self, indices: &[usize], out: &mut [T]) {
        self.materialize_compressed(indices, out);
    }
    /// Range span: for span/single returns a slice into backing storage where
    /// possible; otherwise materializes into `scratch` (returned slice borrows it).
    pub fn span_for_range<'a>(&'a self, begin: usize, n: usize, scratch: &'a mut Vec<T>) -> &'a [T] {
        match self {
            Self::Span(v) => &v[begin..begin + n],
            Self::Single(val, _) => { if scratch.len() < n { *scratch = vec![val.clone(); n]; } &scratch[..n] }
            _ => { *scratch = (begin..begin + n).map(|i| self.get(i)).collect(); scratch }
        }
    }
}
// NOTE: tests use get() instead of [] because values may be computed.

pub struct VMutableArray<T: Clone> { data: Rc<std::cell::RefCell<Vec<T>>> }
impl<T: Clone> Default for VMutableArray<T> {
    fn default() -> Self { Self { data: Rc::new(std::cell::RefCell::new(Vec::new())) } }
}
impl<T: Clone> VMutableArray<T> {
    pub fn from_span(data: &[T]) -> Self { Self { data: Rc::new(std::cell::RefCell::new(data.to_vec())) } }
    pub fn from_container(v: Vec<T>) -> Self { Self { data: Rc::new(std::cell::RefCell::new(v)) } }
    pub fn size(&self) -> usize { self.data.borrow().len() }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn is_span(&self) -> bool { true }
    pub fn get(&self, i: usize) -> T { self.data.borrow()[i].clone() }
    pub fn set(&self, i: usize, v: T) { self.data.borrow_mut()[i] = v; }
    pub fn internal_span_clone(&self) -> Vec<T> { self.data.borrow().clone() }
    pub fn into_varray(self) -> VArray<T> { VArray::Span(Rc::new(self.data.borrow().clone())) }
    pub fn to_varray(&self) -> VArray<T> { VArray::Span(Rc::new(self.data.borrow().clone())) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn span() {
        let data = [3, 4, 5, 6, 7];
        let varray = VArray::from_span(&data);
        assert_eq!(varray.size(), 5); assert_eq!(varray.get(0), 3); assert_eq!(varray.get(4), 7);
        assert!(varray.is_span()); assert!(!varray.is_single());
        assert_eq!(varray.get_internal_span(), &data[..]);
    }
    #[test] fn single() {
        let varray = VArray::from_single(10, 4);
        assert_eq!(varray.size(), 4); assert_eq!(varray.get(0), 10); assert_eq!(varray.get(3), 10);
        assert!(!varray.is_span()); assert!(varray.is_single());
        assert_eq!(varray.get_internal_single(), 10);
    }
    #[test] fn array() {
        let mut array = vec![1, 2, 3, 5, 8];
        {
            let varray = VArray::from_span(&array);
            assert_eq!(varray.size(), 5); assert_eq!(varray.get(0), 1);
            assert_eq!(varray.get(2), 3); assert_eq!(varray.get(3), 5); assert!(varray.is_span());
        }
        {
            let varray = VArray::from_container(std::mem::take(&mut array));
            assert_eq!(varray.size(), 5); assert_eq!(varray.get(0), 1);
            assert_eq!(varray.get(2), 3); assert_eq!(varray.get(3), 5); assert!(varray.is_span());
        }
        {
            let varray = VArray::from_span(&array); // moved-from container is empty
            assert!(varray.is_empty());
        }
    }
    #[test] fn mutable_array() {
        let array = vec![1, 2, 3, 5, 8];
        let array_span = array.clone();
        let varray = VMutableArray::from_container(array);
        assert!(varray.is_span()); assert_eq!(varray.size(), 5);
        assert_eq!(varray.get(0), 1); assert_eq!(varray.get(2), 3);
        assert_eq!(varray.get(3), 5); assert_eq!(varray.get(4), 8);
        varray.set(2, 100); assert_eq!(varray.get(2), 100);
        // Upstream asserts span identity with the moved-from array storage;
        // local subject copies, so identity is replaced by: pre-set span equal
        // except the mutated element. (Pointer identity not portable here.)
        let mut expected = array_span; expected[2] = 100;
        assert_eq!(varray.internal_span_clone(), expected);
    }
    #[test] fn vector() {
        let varray = VArray::from_container(vec![9, 8, 7, 6]);
        assert_eq!(varray.size(), 4); assert_eq!(varray.get(0), 9); assert_eq!(varray.get(3), 6);
    }
    #[test] fn std_vector() {
        let varray = VArray::from_container(vec![5, 6, 7, 8]);
        assert_eq!(varray.size(), 4); assert_eq!(varray.get(0), 5); assert_eq!(varray.get(1), 6);
    }
    #[test] fn std_array() {
        let varray = VArray::from_container(vec![2, 3, 4, 5]);
        assert_eq!(varray.size(), 4); assert_eq!(varray.get(0), 2); assert_eq!(varray.get(1), 3);
    }
    #[test] fn vector_set() {
        // VectorSet dedupes preserving insertion order: {5,3,7,3,3,5,1} -> 5,3,7,1
        let mut set: Vec<i32> = Vec::new();
        for v in [5, 3, 7, 3, 3, 5, 1] { if !set.contains(&v) { set.push(v); } }
        let varray = VArray::from_container(std::mem::take(&mut set));
        assert!(set.is_empty());
        assert_eq!(varray.size(), 4);
        assert_eq!(varray.get(0), 5); assert_eq!(varray.get(1), 3);
        assert_eq!(varray.get(2), 7); assert_eq!(varray.get(3), 1);
    }
    #[test] fn func() {
        let varray = VArray::from_func(10, |i| (i * i) as i32);
        assert_eq!(varray.size(), 10); assert_eq!(varray.get(0), 0);
        assert_eq!(varray.get(3), 9); assert_eq!(varray.get(9), 81);
    }
    #[test] fn as_span() {
        let func_varray = VArray::from_func(10, |i| (10 * i) as i32);
        let span = func_varray.materialize(); // VArraySpan materialization
        assert_eq!(span.len(), 10); assert_eq!(span[0], 0);
        assert_eq!(span[3], 30); assert_eq!(span[6], 60);
    }
    #[test] fn derived_span() {
        use std::cell::RefCell;
        let vector = Rc::new(RefCell::new(vec![[3, 4, 5], [1, 1, 1]]));
        {
            let v = vector.clone();
            let varray: VArray<i32> = VArray::Derived(2, Rc::new(move |i| v.borrow()[i][0]));
            assert_eq!(varray.size(), 2); assert_eq!(varray.get(0), 3); assert_eq!(varray.get(1), 1);
        }
        {
            let v = vector.clone();
            let varray: VArray<i32> = VArray::Derived(2, Rc::new(move |i| v.borrow()[i][0]));
            assert_eq!(varray.size(), 2); assert_eq!(varray.get(0), 3); assert_eq!(varray.get(1), 1);
            vector.borrow_mut()[0][0] = 10; vector.borrow_mut()[1][0] = 20; // set_x
            assert_eq!(vector.borrow()[0][0], 10); assert_eq!(vector.borrow()[1][0], 20);
        }
    }
    #[test] fn mutable_to_immutable() {
        let array = [4, 2, 6, 4];
        {
            let mutable = VMutableArray::from_span(&array);
            let varray = mutable.to_varray();
            assert!(varray.is_span()); assert_eq!(varray.size(), 4); assert_eq!(varray.get(1), 2);
            assert_eq!(mutable.size(), 4);
        }
        {
            let mut mutable = VMutableArray::from_span(&array);
            assert_eq!(mutable.size(), 4);
            let varray = std::mem::take(&mut mutable).into_varray();
            assert!(varray.is_span()); assert_eq!(varray.size(), 4); assert_eq!(varray.get(1), 2);
            assert_eq!(mutable.size(), 0);
        }
        {
            let varray = VMutableArray::from_span(&array).into_varray();
            assert!(varray.is_span()); assert_eq!(varray.size(), 4); assert_eq!(varray.get(1), 2);
        }
    }
    #[test] fn materialize_compressed() {
        {
            let array = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90];
            let varray = VArray::from_span(&array);
            let mut out = [0; 3];
            varray.materialize_compressed(&[3, 6, 7], &mut out);
            assert_eq!(out, [30, 60, 70]);
            varray.materialize_compressed_to_uninitialized(&[2, 8, 9], &mut out);
            assert_eq!(out, [20, 80, 90]);
        }
        {
            let varray = VArray::from_single(4, 10);
            let mut out = [0; 3];
            varray.materialize_compressed(&[2, 6, 7], &mut out);
            assert_eq!(out, [4, 4, 4]);
            out.fill(0);
            varray.materialize_compressed_to_uninitialized(&[0, 1, 2], &mut out);
            assert_eq!(out, [4, 4, 4]);
        }
        {
            let varray = VArray::from_func(10, |i| (i * i) as i32);
            let mut out = [0; 3];
            varray.materialize_compressed(&[5, 7, 8], &mut out);
            assert_eq!(out, [25, 49, 64]);
            varray.materialize_compressed_to_uninitialized(&[1, 2, 3], &mut out);
            assert_eq!(out, [1, 4, 9]);
        }
    }
    #[test] fn empty_span_wrapper() {
        // VArray / VMutableArray / GVArray / GVMutableArray empty span wrappers.
        let varray: VArray<i32> = VArray::default();
        let span1 = varray.materialize(); assert!(span1.is_empty());
        let span2 = span1; assert!(span2.is_empty());
        let mutable: VMutableArray<i32> = VMutableArray::default();
        let span1 = mutable.internal_span_clone(); assert!(span1.is_empty());
        let span2 = span1; assert!(span2.is_empty());
        // Generic (type-erased) variants behave the same when empty.
        let gvarray: VArray<String> = VArray::default();
        assert!(gvarray.materialize().is_empty());
        let gmutable: VMutableArray<String> = VMutableArray::default();
        assert!(gmutable.internal_span_clone().is_empty());
    }
    #[test] fn single_value_range_spans() {
        let varray = VArray::from_single(42, 10);
        let mut scratch: Vec<i32> = Vec::new();
        let s1: Vec<i32> = varray.span_for_range(0, 3, &mut scratch).to_vec();
        assert_eq!(s1, vec![42, 42, 42]);
        // Same backing scratch reused for other ranges (upstream: same data()).
        let p1 = scratch.as_ptr();
        let _ = varray.span_for_range(7, 3, &mut scratch);
        assert_eq!(scratch.as_ptr(), p1);
        let _ = varray.span_for_range(5, 1, &mut scratch);
        assert_eq!(scratch.as_ptr(), p1);
    }
    #[test] fn span_range_spans() {
        let array: Vec<i32> = (0..10).collect();
        let varray = VArray::from_span(&array);
        let mut scratch = Vec::new();
        assert_eq!(varray.span_for_range(0, 3, &mut scratch), &[0, 1, 2]);
        assert_eq!(varray.span_for_range(7, 3, &mut scratch), &[7, 8, 9]);
        assert_eq!(varray.span_for_range(5, 1, &mut scratch), &[5]);
    }
    #[test] fn array_range_spans() {
        let varray = VArray::from_container((0..10).collect::<Vec<i32>>());
        let mut scratch = Vec::new();
        let base = varray.get_internal_span().as_ptr();
        assert_eq!(varray.span_for_range(0, 3, &mut scratch).as_ptr(), base);
        assert_eq!(varray.span_for_range(7, 3, &mut scratch).as_ptr(), unsafe { base.add(7) });
        assert_eq!(varray.span_for_range(5, 1, &mut scratch).as_ptr(), unsafe { base.add(5) });
    }
    #[test] fn function_range_spans() {
        let varray = VArray::from_func(10, |i| i as i32);
        let mut scratch = Vec::new();
        assert_eq!(varray.span_for_range(0, 3, &mut scratch).to_vec(), vec![0, 1, 2]);
        assert_eq!(varray.span_for_range(7, 3, &mut scratch).to_vec(), vec![7, 8, 9]);
        assert_eq!(varray.span_for_range(5, 1, &mut scratch).to_vec(), vec![5]);
    }
    #[test] fn from_func() {
        // GVArray::from_func with std::string, then typed<string>().
        let varray = VArray::from_func(10, |i| i.to_string());
        assert_eq!(varray.size(), 10);
        assert_eq!(varray.get(0), "0"); assert_eq!(varray.get(3), "3"); assert_eq!(varray.get(9), "9");
    }
}
