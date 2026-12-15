//! Rust port of `source/blender/blenlib/BLI_multi_eval_varray.hh`
//! (commit 7d892b4e). `blender::multi_eval`: evaluate an element function
//! over several virtual-array inputs (each span-backed, single-value, or
//! computed) writing to output spans, with execution presets controlling
//! devirtualisation/materialisation strategy upstream.
//! This port keeps the preset types and the observable evaluation semantics
//! (element-wise and chunked, full range or index mask); inputs are the
//! `VArrayInput` enum (span / single / computed closure).
//! Omitted: compile-time devirtualisation (`AllSpanOrSingle` codegen),
//! SoA temporary storage, compiler flatten/unroll attributes, generic
//! parameter-pack machinery beyond 3 inputs + 1 output.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_multi_eval_varray.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 687;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// `multi_eval::FallbackMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackMode {
    Simple,
    Materialized,
}

/// Execution preset (`multi_eval::exec_presets::*`).
pub trait ExecPreset {
    const USE_DEVIRTUALIZATION: bool;
    const FALLBACK_MODE: FallbackMode;
    const FLATTEN: bool = false;
    const UNROLL: i32 = 0;
}

/// `exec_presets::Simple`.
pub struct Simple;
impl ExecPreset for Simple {
    const USE_DEVIRTUALIZATION: bool = false;
    const FALLBACK_MODE: FallbackMode = FallbackMode::Simple;
}
/// `exec_presets::MaterializedT<Flatten, UnrollAmount>` and aliases.
pub struct MaterializedT<const FLATTEN: bool = false, const UNROLL: i32 = 0>;
impl<const F: bool, const U: i32> ExecPreset for MaterializedT<F, U> {
    const USE_DEVIRTUALIZATION: bool = false;
    const FALLBACK_MODE: FallbackMode = FallbackMode::Materialized;
    const FLATTEN: bool = F;
    const UNROLL: i32 = U;
}
pub type Materialized = MaterializedT<false, 0>;
pub type MaterializedUnroll<const U: i32> = MaterializedT<false, U>;
pub type MaterializeFlatten = MaterializedT<true, 0>;
pub type MaterializeFlattenUnroll<const U: i32> = MaterializedT<true, U>;
/// `exec_presets::AllSpanOrSingle`.
pub struct AllSpanOrSingle;
impl ExecPreset for AllSpanOrSingle {
    const USE_DEVIRTUALIZATION: bool = true;
    const FALLBACK_MODE: FallbackMode = FallbackMode::Materialized;
}
/// `exec_presets::SomeSpanOrSingle<Indices...>` (indices recorded only).
pub struct SomeSpanOrSingle<const N: usize>;
impl<const N: usize> ExecPreset for SomeSpanOrSingle<N> {
    const USE_DEVIRTUALIZATION: bool = true;
    const FALLBACK_MODE: FallbackMode = FallbackMode::Materialized;
}

/// One virtual-array input: span, single repeated value, or computed.
pub enum VArrayInput<'a, T> {
    Span(&'a [T]),
    Single(T),
    Computed { size: usize, get: Box<dyn Fn(usize) -> T + 'a> },
}
impl<T: Clone> VArrayInput<'_, T> {
    pub fn size(&self) -> usize {
        match self {
            VArrayInput::Span(s) => s.len(),
            VArrayInput::Single(_) => usize::MAX, // broadcasts to any size
            VArrayInput::Computed { size, .. } => *size,
        }
    }
    pub fn get(&self, index: usize) -> T {
        match self {
            VArrayInput::Span(s) => s[index].clone(),
            VArrayInput::Single(v) => v.clone(),
            VArrayInput::Computed { get, .. } => get(index),
        }
    }
    pub fn is_span(&self) -> bool { matches!(self, VArrayInput::Span(_)) }
    pub fn is_single(&self) -> bool { matches!(self, VArrayInput::Single(_)) }
    /// Materialise to a span (upstream materialised fallback).
    pub fn materialize(&self, size: usize) -> Vec<T> {
        (0..size).map(|i| self.get(i)).collect()
    }
}

fn eval_size(sizes: &[usize], out_len: usize) -> usize {
    let n = sizes.iter().copied().filter(|s| *s != usize::MAX)
        .min().unwrap_or(out_len);
    assert!(n <= out_len);
    n
}

/// `multi_eval::evaluate_element_wise_varray` (1 input).
pub fn evaluate_element_wise_1<A: Clone, O>(
    mut element_fn: impl FnMut(A) -> O,
    input: &VArrayInput<'_, A>,
    output: &mut [O],
) {
    let n = eval_size(&[input.size()], output.len());
    // Fast paths mirror devirtualisation: span/single avoid per-element dispatch.
    match input {
        VArrayInput::Span(s) => {
            for i in 0..n { output[i] = element_fn(s[i].clone()); }
        }
        VArrayInput::Single(v) => {
            for i in 0..n { output[i] = element_fn(v.clone()); }
        }
        VArrayInput::Computed { .. } => {
            for i in 0..n { output[i] = element_fn(input.get(i)); }
        }
    }
}
/// `evaluate_element_wise_varray` (2 inputs).
pub fn evaluate_element_wise_2<A: Clone, B: Clone, O>(
    mut element_fn: impl FnMut(A, B) -> O,
    a: &VArrayInput<'_, A>,
    b: &VArrayInput<'_, B>,
    output: &mut [O],
) {
    let n = eval_size(&[a.size(), b.size()], output.len());
    for i in 0..n { output[i] = element_fn(a.get(i), b.get(i)); }
}
/// `evaluate_element_wise_varray` (3 inputs).
pub fn evaluate_element_wise_3<A: Clone, B: Clone, C: Clone, O>(
    mut element_fn: impl FnMut(A, B, C) -> O,
    a: &VArrayInput<'_, A>,
    b: &VArrayInput<'_, B>,
    c: &VArrayInput<'_, C>,
    output: &mut [O],
) {
    let n = eval_size(&[a.size(), b.size(), c.size()], output.len());
    for i in 0..n { output[i] = element_fn(a.get(i), b.get(i), c.get(i)); }
}
/// Masked element-wise evaluation (upstream `IndexMask` overload): only
/// masked indices are computed/written.
pub fn evaluate_element_wise_masked_2<A: Clone, B: Clone, O>(
    mut element_fn: impl FnMut(A, B) -> O,
    a: &VArrayInput<'_, A>,
    b: &VArrayInput<'_, B>,
    mask: &[i32],
    output: &mut [O],
) {
    for &i in mask {
        let i = i as usize;
        output[i] = element_fn(a.get(i), b.get(i));
    }
}

/// Chunk view handed to chunk functions (`evaluate_chunked_varray`):
/// materialised input chunks plus the output chunk and its start index.
pub struct Chunk<'a, A, O> {
    pub start: usize,
    pub input: &'a [A],
    pub output: &'a mut [O],
}
/// `multi_eval::evaluate_chunked_varray` (1 input): process in chunks of at
/// most `max_chunk_size`, materialising non-span inputs per chunk.
pub fn evaluate_chunked_1<A: Clone, O>(
    max_chunk_size: usize,
    mut chunk_fn: impl FnMut(Chunk<'_, A, O>),
    input: &VArrayInput<'_, A>,
    output: &mut [O],
) {
    assert!(max_chunk_size > 0);
    let n = eval_size(&[input.size()], output.len());
    let mut start = 0;
    while start < n {
        let end = (start + max_chunk_size).min(n);
        match input {
            VArrayInput::Span(s) => {
                chunk_fn(Chunk { start, input: &s[start..end],
                                 output: &mut output[start..end] });
            }
            _ => {
                let materialized: Vec<A> =
                    (start..end).map(|i| input.get(i)).collect();
                chunk_fn(Chunk { start, input: &materialized,
                                 output: &mut output[start..end] });
            }
        }
        start = end;
    }
}
/// Chunked evaluation over a mask (compressed): chunks of masked indices.
pub fn evaluate_chunked_masked_1<A: Clone, O>(
    max_chunk_size: usize,
    mut chunk_fn: impl FnMut(&[i32], &[A], &mut [O]),
    input: &VArrayInput<'_, A>,
    mask: &[i32],
    output: &mut [O],
) {
    assert!(max_chunk_size > 0);
    for chunk in mask.chunks(max_chunk_size) {
        let values: Vec<A> = chunk.iter().map(|&i| input.get(i as usize)).collect();
        let mut out: Vec<O> = Vec::with_capacity(chunk.len());
        // Write through a temporary then scatter back, since output is
        // indexed by mask positions.
        chunk_fn(chunk, &values, &mut out);
        for (&i, v) in chunk.iter().zip(out) {
            output[i as usize] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn element_wise_broadcast() {
        let a = VArrayInput::Span(&[1, 2, 3]);
        let b = VArrayInput::Single(10);
        let mut out = [0; 3];
        evaluate_element_wise_2(|x, y| x + y, &a, &b, &mut out);
        assert_eq!(out, [11, 12, 13]);
        let c = VArrayInput::Computed { size: 3, get: Box::new(|i| i as i32) };
        evaluate_element_wise_masked_2(|x, y| x * y, &a, &c, &[2], &mut out);
        assert_eq!(out[2], 6);
    }
    #[test]
    fn chunked() {
        let a = VArrayInput::Single(2);
        let mut out = [0; 5];
        evaluate_chunked_1(2, |chunk| {
            for (i, o) in chunk.output.iter_mut().enumerate() {
                *o = chunk.input[i] + chunk.start as i32;
            }
        }, &a, &mut out);
        assert_eq!(out, [2, 2, 4, 4, 6]);
        assert_eq!(<AllSpanOrSingle as ExecPreset>::FALLBACK_MODE,
                   FallbackMode::Materialized);
    }
}
