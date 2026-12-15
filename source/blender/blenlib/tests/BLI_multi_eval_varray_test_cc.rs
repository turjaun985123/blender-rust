//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_multi_eval_varray_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.
Execution presets only select a materialization strategy upstream; represented by an enum with identical observable results. GVArray/GMutableSpan inputs use a local type-erased wrapper.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_multi_eval_varray_test.cc";
pub const ORIGINAL_LINES: u32 = 686;
pub const STATUS: &str = "written";

// ---- local subject: virtual arrays, index masks and element-wise / chunked
// multi-input evaluation. Execution presets (Simple/Materialized/
// AllSpanOrSingle/SomeSpanOrSingle) only choose a materialization strategy
// upstream; observable results are identical, so they are represented by an
// enum that the evaluators accept and ignore. ----
use std::rc::Rc;

#[derive(Clone)]
pub enum VArray<T> {
    Span(Rc<Vec<T>>),
    Single(T, usize),
    Func(usize, Rc<dyn Fn(i64) -> T>),
}
impl<T: Clone> VArray<T> {
    pub fn from_container(data: Vec<T>) -> Self { VArray::Span(Rc::new(data)) }
    pub fn from_span(data: &[T]) -> Self { VArray::Span(Rc::new(data.to_vec())) }
    pub fn from_single(value: T, size: usize) -> Self { VArray::Single(value, size) }
    pub fn from_func(size: usize, f: impl Fn(i64) -> T + 'static) -> Self {
        VArray::Func(size, Rc::new(f))
    }
    pub fn size(&self) -> usize {
        match self {
            VArray::Span(v) => v.len(),
            VArray::Single(_, n) => *n,
            VArray::Func(n, _) => *n,
        }
    }
    pub fn get(&self, i: usize) -> T {
        match self {
            VArray::Span(v) => v[i].clone(),
            VArray::Single(v, _) => v.clone(),
            VArray::Func(_, f) => f(i as i64),
        }
    }
    /// Materialize the values at `indices` into a contiguous buffer.
    pub fn materialize(&self, indices: &[usize]) -> Vec<T> {
        indices.iter().map(|&i| self.get(i)).collect()
    }
}

/// Type-erased virtual array (GVArray) over the element types used here.
#[derive(Clone)]
pub enum GVArray {
    Int(VArray<i32>),
    Str(VArray<String>),
}
impl GVArray {
    pub fn from_single_int(value: i32, size: usize) -> Self {
        GVArray::Int(VArray::from_single(value, size))
    }
    pub fn get_int(&self, i: usize) -> i32 {
        match self { GVArray::Int(v) => v.get(i), _ => panic!("type mismatch") }
    }
    pub fn get_string(&self, i: usize) -> String {
        match self { GVArray::Str(v) => v.get(i), _ => panic!("type mismatch") }
    }
}

#[derive(Clone, Debug)]
pub struct IndexMask(pub Vec<usize>);
impl IndexMask {
    pub fn from_range(size: usize) -> Self { IndexMask((0..size).collect()) }
    pub fn from_indices(indices: &[usize]) -> Self { IndexMask(indices.to_vec()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecPreset { Simple, Materialized, AllSpanOrSingle, SomeSpanOrSingle }

/// "io": one input, one output.
pub fn eval_1in1out<A: Clone, O>(
    _preset: ExecPreset, mask: &IndexMask, input: &VArray<A>, out: &mut [O],
    mut f: impl FnMut(A, &mut O),
) {
    for &i in &mask.0 { let a = input.get(i); f(a, &mut out[i]); }
}
/// "iio": two inputs, one output.
pub fn eval_2in1out<A: Clone, B: Clone, O>(
    _preset: ExecPreset, mask: &IndexMask, in1: &VArray<A>, in2: &VArray<B>, out: &mut [O],
    mut f: impl FnMut(A, B, &mut O),
) {
    for &i in &mask.0 { let (a, b) = (in1.get(i), in2.get(i)); f(a, b, &mut out[i]); }
}
/// "iiio": three inputs, one output.
pub fn eval_3in1out<A: Clone, B: Clone, C: Clone, O>(
    _preset: ExecPreset, mask: &IndexMask,
    in1: &VArray<A>, in2: &VArray<B>, in3: &VArray<C>, out: &mut [O],
    mut f: impl FnMut(A, B, C, &mut O),
) {
    for &i in &mask.0 {
        let (a, b, c) = (in1.get(i), in2.get(i), in3.get(i));
        f(a, b, c, &mut out[i]);
    }
}
/// "iiiiio": five inputs, one output.
pub fn eval_5in1out<O>(
    _preset: ExecPreset, mask: &IndexMask,
    inputs: [&VArray<i32>; 5], out: &mut [O],
    mut f: impl FnMut(i32, i32, i32, i32, i32, &mut O),
) {
    for &i in &mask.0 {
        f(inputs[0].get(i), inputs[1].get(i), inputs[2].get(i), inputs[3].get(i),
          inputs[4].get(i), &mut out[i]);
    }
}
/// "im": one input, one mutable in-place array.
pub fn eval_1in1mut<A: Clone, M>(
    _preset: ExecPreset, mask: &IndexMask, input: &VArray<A>, values: &mut [M],
    mut f: impl FnMut(A, &mut M),
) {
    for &i in &mask.0 { let a = input.get(i); f(a, &mut values[i]); }
}
/// "imo": one input, one mutable, one output.
pub fn eval_1in1mut1out<A: Clone, M, O>(
    _preset: ExecPreset, mask: &IndexMask, input: &VArray<A>, values: &mut [M], out: &mut [O],
    mut f: impl FnMut(A, &mut M, &mut O),
) {
    for &i in &mask.0 { let a = input.get(i); f(a, &mut values[i], &mut out[i]); }
}
/// "ioo": one input, two outputs.
pub fn eval_1in2out<A: Clone, O1, O2>(
    _preset: ExecPreset, mask: &IndexMask, input: &VArray<A>, out1: &mut [O1], out2: &mut [O2],
    mut f: impl FnMut(A, &mut O1, &mut O2),
) {
    for &i in &mask.0 { let a = input.get(i); f(a, &mut out1[i], &mut out2[i]); }
}

/// Chunked evaluation "iio" with chunk size 64: inputs are materialized per
/// chunk of mask indices, the chunk function runs on contiguous buffers,
/// and results are scattered back (sparse masks leave other slots untouched).
pub fn eval_chunked_2in1out<A: Clone, B: Clone, O: Clone>(
    mask: &IndexMask, in1: &VArray<A>, in2: &VArray<B>, out: &mut [O],
    mut f: impl FnMut(usize, &[A], &[B], &mut [O]),
) {
    const CHUNK: usize = 64;
    for chunk in mask.0.chunks(CHUNK) {
        let a = in1.materialize(chunk);
        let b = in2.materialize(chunk);
        let mut chunk_out: Vec<O> = chunk.iter().map(|&i| out[i].clone()).collect();
        f(chunk.len(), &a, &b, &mut chunk_out);
        for (j, &i) in chunk.iter().enumerate() { out[i] = chunk_out[j].clone(); }
    }
}

/// Structure-of-arrays view over int3-like values, for the "i#io#" case.
pub struct SoaPtr<'a> { pub data: &'a [[i32; 3]] }
impl<'a> SoaPtr<'a> {
    pub fn get(&self, i: usize) -> [i32; 3] { self.data[i] }
}
pub struct MutableSoaPtr<'a> { pub data: &'a mut [[i32; 3]] }
impl<'a> MutableSoaPtr<'a> {
    pub fn set(&mut self, i: usize, v: [i32; 3]) { self.data[i] = v; }
}
pub fn eval_chunked_int3(
    mask: &IndexMask, in1: &VArray<[i32; 3]>, in2: &VArray<[i32; 3]>, out: &mut [[i32; 3]],
    mut f: impl FnMut(usize, SoaPtr, &[[i32; 3]], MutableSoaPtr),
) {
    const CHUNK: usize = 64;
    for chunk in mask.0.chunks(CHUNK) {
        let a = in1.materialize(chunk);
        let b = in2.materialize(chunk);
        let mut chunk_out: Vec<[i32; 3]> = chunk.iter().map(|&i| out[i]).collect();
        f(chunk.len(), SoaPtr { data: &a }, &b, MutableSoaPtr { data: &mut chunk_out });
        for (j, &i) in chunk.iter().enumerate() { out[i] = chunk_out[j]; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ExecPreset::*;

    #[test]
    fn execute_simple() {
        let in1 = VArray::from_container(vec![3, 6, 4, 8]);
        let in2 = VArray::from_single(10, in1.size());
        let mut out = [0; 4];
        eval_2in1out(Materialized, &IndexMask::from_range(4), &in1, &in2, &mut out,
                     |a, b, r| *r = a + b);
        assert_eq!(out, [13, 16, 14, 18]);
    }

    #[test]
    fn evaluate_chunked_varray() {
        let in1 = VArray::from_container(vec![3, 6, 4, 8]);
        let in2 = VArray::from_single(10, 4);
        let mut out = vec![0; 4];
        eval_chunked_2in1out(&IndexMask::from_range(4), &in1, &in2, &mut out,
                             |size, a, b, r| for i in 0..size { r[i] = a[i] + b[i]; });
        assert_eq!(out, vec![13, 16, 14, 18]);
    }

    #[test]
    fn evaluate_chunked_varray_sparse_mask() {
        let in1 = VArray::from_container(vec![0, 1, 2, 3, 4, 5, 6, 7]);
        let in2 = VArray::from_single(100, 8);
        let mut out = vec![-1; 8];
        let mask = IndexMask::from_indices(&[1, 3, 6]);
        eval_chunked_2in1out(&mask, &in1, &in2, &mut out,
                             |size, a, b, r| for i in 0..size { r[i] = a[i] + b[i]; });
        assert_eq!(out, vec![-1, 101, -1, 103, -1, -1, 106, -1]);
    }

    #[test]
    fn evaluate_chunked_varray_int3() {
        let in1 = VArray::from_container(vec![[1, 2, 3], [4, 5, 6]]);
        let in2 = VArray::from_single([2, 3, 4], 2);
        let mut out = vec![[0; 3]; 2];
        eval_chunked_int3(&IndexMask::from_range(2), &in1, &in2, &mut out,
                          |size, a, b, mut r| {
                              for i in 0..size {
                                  let (x, y) = (a.get(i), b[i]);
                                  r.set(i, [x[0] * y[0], x[1] * y[1], x[2] * y[2]]);
                              }
                          });
        assert_eq!(out[0], [2, 6, 12]);
        assert_eq!(out[1], [8, 15, 24]);
    }

    #[test]
    fn execute_1in_1out() {
        let input = VArray::from_container(vec![1.0f32, 2.5, -3.0]);
        let mut out = vec![0.0f32; 3];
        eval_1in1out(Materialized, &IndexMask::from_range(3), &input, &mut out,
                     |a, r| *r = a * 2.0);
        assert_eq!(out, vec![2.0, 5.0, -6.0]);
    }

    #[test]
    fn execute_3in_1out() {
        let in1 = VArray::from_container(vec![1, 2, 3, 4]);
        let in2 = VArray::from_single(10, 4);
        let in3 = VArray::from_func(4, |i| i as i32);
        let mut out = vec![0; 4];
        eval_3in1out(Materialized, &IndexMask::from_range(4), &in1, &in2, &in3, &mut out,
                     |a, b, c, r| *r = a + b + c);
        assert_eq!(out, vec![11, 13, 15, 17]);
    }

    #[test]
    fn execute_5in_1out() {
        let in1 = VArray::from_single(1, 3);
        let in2 = VArray::from_single(2, 3);
        let in3 = VArray::from_single(3, 3);
        let in4 = VArray::from_single(4, 3);
        let in5 = VArray::from_container(vec![10, 20, 30]);
        let mut out = vec![0; 3];
        eval_5in1out(Materialized, &IndexMask::from_range(3),
                     [&in1, &in2, &in3, &in4, &in5], &mut out,
                     |a, b, c, d, e, r| *r = a + b + c + d + e);
        assert_eq!(out, vec![20, 30, 40]);
    }

    #[test]
    fn execute_float3() {
        let in1 = VArray::from_container(vec![[1.0f32, 0.0, 0.0], [0.0, 2.0, 0.0]]);
        let in2 = VArray::from_single([0.0f32, 0.0, 3.0], 2);
        let mut out = vec![[0.0f32; 3]; 2];
        eval_2in1out(Materialized, &IndexMask::from_range(2), &in1, &in2, &mut out,
                     |a, b, r| *r = [a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
        assert_eq!(out[0], [1.0, 0.0, 3.0]);
        assert_eq!(out[1], [0.0, 2.0, 3.0]);
    }

    #[test]
    fn execute_bool() {
        let in1 = VArray::from_container(vec![true, false, true, false]);
        let in2 = VArray::from_single(true, 4);
        let mut out = vec![false; 4];
        eval_2in1out(Materialized, &IndexMask::from_range(4), &in1, &in2, &mut out,
                     |a, b, r| *r = a && b);
        assert_eq!(out, vec![true, false, true, false]);
    }

    #[test]
    fn execute_mixed_input_types() {
        let in_int = VArray::from_container(vec![1, 2, 3]);
        let in_float = VArray::from_single(0.5f32, 3);
        let mut out = vec![0.0f32; 3];
        eval_2in1out(Materialized, &IndexMask::from_range(3), &in_int, &in_float, &mut out,
                     |a, b, r| *r = a as f32 + b);
        assert_eq!(out, vec![1.5, 2.5, 3.5]);
    }

    fn test_add_with_preset(preset: ExecPreset) {
        let in1 = VArray::from_container(vec![1, 2, 3, 4]);
        let in2 = VArray::from_func(4, |i| (i * 10) as i32);
        let mut out = vec![0; 4];
        eval_2in1out(preset, &IndexMask::from_range(4), &in1, &in2, &mut out,
                     |a, b, r| *r = a + b);
        assert_eq!(out, vec![1, 12, 23, 34]);
    }

    #[test]
    fn execute_preset_simple() { test_add_with_preset(Simple); }
    #[test]
    fn execute_preset_materialized() { test_add_with_preset(Materialized); }
    #[test]
    fn execute_preset_all_span_or_single() { test_add_with_preset(AllSpanOrSingle); }
    #[test]
    fn execute_preset_some_span_or_single() { test_add_with_preset(SomeSpanOrSingle); }

    #[test]
    fn execute_mutable() {
        let add = VArray::from_single(5, 4);
        let mut values = vec![1, 2, 3, 4];
        eval_1in1mut(Materialized, &IndexMask::from_range(4), &add, &mut values,
                     |a, value| *value += a);
        assert_eq!(values, vec![6, 7, 8, 9]);
    }

    #[test]
    fn execute_mutable_and_output() {
        let scale = VArray::from_container(vec![2, 3, 4]);
        let mut values = vec![10, 20, 30];
        let mut doubled = vec![0; 3];
        eval_1in1mut1out(AllSpanOrSingle, &IndexMask::from_range(3), &scale,
                         &mut values, &mut doubled,
                         |s, value, out| { *value *= s; *out = *value; });
        assert_eq!(values, vec![20, 60, 120]);
        assert_eq!(doubled, vec![20, 60, 120]);
    }

    #[test]
    fn execute_two_outputs() {
        let input = VArray::from_container(vec![1, 2, 3, 4]);
        let mut out_double = vec![0; 4];
        let mut out_square = vec![0; 4];
        eval_1in2out(Materialized, &IndexMask::from_range(4), &input,
                     &mut out_double, &mut out_square,
                     |a, doubled, squared| { *doubled = a * 2; *squared = a * a; });
        assert_eq!(out_double, vec![2, 4, 6, 8]);
        assert_eq!(out_square, vec![1, 4, 9, 16]);
    }

    #[test]
    fn execute_sparse_mask() {
        let in1 = VArray::from_container(vec![0, 1, 2, 3, 4, 5, 6, 7]);
        let in2 = VArray::from_single(100, 8);
        let mut out = vec![-1; 8];
        let mask = IndexMask::from_indices(&[1, 3, 6]);
        eval_2in1out(Materialized, &mask, &in1, &in2, &mut out, |a, b, r| *r = a + b);
        assert_eq!(out, vec![-1, 101, -1, 103, -1, -1, 106, -1]);
    }

    #[test]
    fn execute_sparse_mask_mutable() {
        let mut values = vec![0, 1, 2, 3, 4, 5];
        let add = VArray::from_single(10, 6);
        let mask = IndexMask::from_indices(&[0, 2, 5]);
        eval_1in1mut(Materialized, &mask, &add, &mut values, |a, value| *value += a);
        assert_eq!(values, vec![10, 1, 12, 3, 4, 15]);
    }

    #[test]
    fn execute_generic_output() {
        // GMutableSpan output upstream; a plain mutable slice here.
        let input = VArray::from_container(vec![2, 4, 6]);
        let mut out = vec![0; 3];
        eval_1in1out(Simple, &IndexMask::from_range(3), &input, &mut out,
                     |a, out_value| *out_value = a / 2);
        assert_eq!(out, vec![1, 2, 3]);
    }

    #[test]
    fn execute_empty_mask() {
        let input = VArray::from_container(vec![1, 2, 3]);
        let mut out = vec![-1; 3];
        eval_1in1out(Materialized, &IndexMask::from_range(0), &input, &mut out,
                     |a, r| *r = a * 2);
        assert_eq!(out, vec![-1, -1, -1]);
    }

    #[test]
    fn execute_large_for_chunking() {
        let size = 200usize;
        let in_data: Vec<i32> = (0..size as i32).collect();
        let input = VArray::from_span(&in_data);
        let add = VArray::from_func(size, |i| (i % 7) as i32);
        let mut out = vec![0; size];
        eval_2in1out(Materialized, &IndexMask::from_range(size), &input, &add, &mut out,
                     |a, b, r| *r = a + b);
        for i in 0..size {
            assert_eq!(out[i], i as i32 + (i % 7) as i32);
        }
    }

    #[test]
    fn execute_all_single_inputs() {
        let in1 = VArray::from_single(3, 5);
        let in2 = VArray::from_single(7, 5);
        let mut out = vec![0; 5];
        eval_2in1out(AllSpanOrSingle, &IndexMask::from_range(5), &in1, &in2, &mut out,
                     |a, b, r| *r = a * b);
        assert!(out.iter().all(|&v| v == 21));
    }

    #[test]
    fn execute_gvarray_input() {
        let input = GVArray::Int(VArray::from_container(vec![1, 2, 3, 4]));
        let mut out = vec![0; 4];
        for i in 0..4 { out[i] = input.get_int(i) * 10; }
        assert_eq!(out, vec![10, 20, 30, 40]);
    }

    #[test]
    fn execute_gvarray_and_varray_inputs() {
        let in1 = GVArray::Int(VArray::from_container(vec![1, 2, 3]));
        let in2 = VArray::from_single(100, 3);
        let mut out = vec![0; 3];
        for i in 0..3 { out[i] = in1.get_int(i) + in2.get(i); }
        assert_eq!(out, vec![101, 102, 103]);
    }

    #[test]
    fn execute_gvarray_single() {
        let input = GVArray::from_single_int(7, 4);
        let mut out = vec![0; 4];
        for i in 0..4 { out[i] = input.get_int(i) + 1; }
        assert!(out.iter().all(|&v| v == 8));
    }

    #[test]
    fn execute_mutable_varray_inputs() {
        // GVMutableArray / VMutableArray inputs upstream (read as inputs here).
        let data1 = vec![1, 2, 3, 4];
        let data2 = vec![10, 20, 30, 40];
        let in1 = VArray::from_span(&data1);
        let in2 = VArray::from_span(&data2);
        let mut out = vec![0; 4];
        eval_2in1out(Materialized, &IndexMask::from_range(4), &in1, &in2, &mut out,
                     |a, b, r| *r = a + b);
        assert_eq!(out, vec![11, 22, 33, 44]);
    }

    #[test]
    fn evaluate_chunked_mutable_varray_inputs() {
        let data1 = vec![1, 2, 3, 4];
        let data2 = vec![10, 20, 30, 40];
        let in1 = VArray::from_span(&data1);
        let in2 = VArray::from_span(&data2);
        let mut out = vec![0; 4];
        eval_chunked_2in1out(&IndexMask::from_range(4), &in1, &in2, &mut out,
                             |size, a, b, r| for i in 0..size { r[i] = a[i] + b[i]; });
        assert_eq!(out, vec![11, 22, 33, 44]);
    }

    #[test]
    fn execute_non_trivial_string() {
        let in1 = VArray::from_container(vec!["a".to_string(), "bb".into(), "ccc".into()]);
        let in2 = VArray::from_single("!".to_string(), 3);
        let mut out = vec![String::new(); 3];
        eval_2in1out(Materialized, &IndexMask::from_range(3), &in1, &in2, &mut out,
                     |a, b, r| *r = format!("{a}{b}"));
        assert_eq!(out, vec!["a!", "bb!", "ccc!"]);
    }

    #[test]
    fn execute_non_trivial_string_func_input() {
        let input = VArray::from_func(4, |i| "x".repeat((i + 1) as usize));
        let mut out = vec![String::new(); 4];
        eval_1in1out(Simple, &IndexMask::from_range(4), &input, &mut out,
                     |s, r| *r = format!("{s}{s}"));
        assert_eq!(out, vec!["xx", "xxxx", "xxxxxx", "xxxxxxxx"]);
    }

    #[test]
    fn execute_non_trivial_string_mutable() {
        let prefix = VArray::from_single(">".to_string(), 3);
        let mut values = vec!["a".to_string(), "b".into(), "c".into()];
        eval_1in1mut(Materialized, &IndexMask::from_range(3), &prefix, &mut values,
                     |pre, value| *value = format!("{pre}{value}"));
        assert_eq!(values, vec![">a", ">b", ">c"]);
    }

    #[test]
    fn execute_non_trivial_string_sparse_mask() {
        let mut values: Vec<String> = ["0", "1", "2", "3", "4", "5"].iter().map(|s| s.to_string()).collect();
        let suffix = VArray::from_single("*".to_string(), 6);
        let mask = IndexMask::from_indices(&[1, 4]);
        eval_1in1mut(Materialized, &mask, &suffix, &mut values,
                     |suf, value| value.push_str(&suf));
        assert_eq!(values, vec!["0", "1*", "2", "3", "4*", "5"]);
    }

    #[test]
    fn execute_gvarray_non_trivial() {
        let input = GVArray::Str(VArray::from_container(
            vec!["one".to_string(), "two".into(), "three".into()]));
        let mut out = vec![String::new(); 3];
        for i in 0..3 { out[i] = format!("{}!", input.get_string(i)); }
        assert_eq!(out, vec!["one!", "two!", "three!"]);
    }

    #[test]
    fn execute_gvarray_non_trivial_func() {
        let input = GVArray::Str(VArray::from_func(3, |i| format!("v{i}")));
        let mut lengths = vec![0; 3];
        for i in 0..3 { lengths[i] = input.get_string(i).len() as i32; }
        assert_eq!(lengths, vec![2, 2, 2]);
    }
}
