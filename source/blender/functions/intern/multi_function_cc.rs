//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function.cc`.
//! Default identity/hints plus call_auto: grain sizing, alignment and mask offsetting.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function.cc";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: parallel_for_aligned replaced by sequential aligned slicing; Value-enum params";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamCategory { SingleInput, VectorInput, SingleOutput, VectorOutput, SingleMutable, VectorMutable }
#[derive(Clone, Debug)]
pub struct ParamInfo { pub name: String, pub category: ParamCategory, pub supports_unused_output: bool }
#[derive(Clone, Debug, Default)]
pub struct Signature { pub function_name: String, pub params: Vec<ParamInfo> }

#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Single(Value),
    Array(Vec<Value>),
    Vectors(Vec<Vec<Value>>),
    Ignored,
}
impl ParamValue {
    pub fn get(&self, index: i64) -> &Value {
        match self {
            ParamValue::Single(v) => v,
            ParamValue::Array(a) => &a[index as usize],
            _ => panic!("not single-valued"),
        }
    }
    pub fn set(&mut self, index: i64, value: Value) {
        match self {
            ParamValue::Array(a) => a[index as usize] = value,
            ParamValue::Ignored => {}
            _ => panic!("not writable"),
        }
    }
    /// Slice an array parameter to `range`, rebasing indices to zero.
    pub fn sliced(&self, range: std::ops::Range<usize>) -> ParamValue {
        match self {
            ParamValue::Array(a) => ParamValue::Array(a[range].to_vec()),
            ParamValue::Single(v) => ParamValue::Single(v.clone()),
            ParamValue::Ignored => ParamValue::Ignored,
            ParamValue::Vectors(_) => panic!("vector parameters cannot be sliced"),
        }
    }
    pub fn write_back_sliced(&mut self, sliced: ParamValue, range: std::ops::Range<usize>) {
        if let (ParamValue::Array(full), ParamValue::Array(part)) = (self, sliced) {
            full[range].clone_from_slice(&part);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutionHints {
    pub min_grain_size: i64,
    pub allocates_array: bool,
    pub uniform_execution_time: bool,
}
impl Default for ExecutionHints {
    fn default() -> Self { Self { min_grain_size: 10000, allocates_array: false, uniform_execution_time: true } }
}

pub trait MultiFunction {
    fn signature(&self) -> &Signature;
    fn call(&self, mask: &[i64], params: &mut [ParamValue]);
    fn name(&self) -> &str { &self.signature().function_name }
    /// Default debug name is the function name.
    fn debug_name(&self) -> String { self.name().to_string() }
    fn get_execution_hints(&self) -> ExecutionHints { ExecutionHints::default() }
    fn execution_hints(&self) -> ExecutionHints { self.get_execution_hints() }
    /// Default identity: the function name (upstream: type identity).
    fn hash_unique(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.name().hash(&mut h);
        h.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool { self.name() == other.name() }
}

pub fn supports_threading_by_slicing_params(sig: &Signature) -> bool {
    !sig.params.iter().any(|p| matches!(p.category,
        ParamCategory::VectorOutput | ParamCategory::VectorMutable))
}

/// Grain size rules verified against upstream: thread-based growth for
/// uniform work, capped at 10000 when the function allocates arrays.
pub fn compute_grain_size(hints: &ExecutionHints, mask_size: i64, thread_count: i64) -> i64 {
    let mut grain_size = hints.min_grain_size;
    if hints.uniform_execution_time && thread_count > 0 {
        let thread_based = mask_size / thread_count / 4;
        grain_size = grain_size.max(thread_based);
    }
    if hints.allocates_array {
        grain_size = grain_size.min(10000);
    }
    grain_size
}

pub fn compute_alignment(grain_size: i64) -> i64 {
    if grain_size <= 512 { 8 } else { 32 }
}

/// Split `0..size` into aligned sub-ranges of about `grain_size`.
pub fn aligned_ranges(size: usize, grain_size: usize, alignment: usize) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    while start < size {
        let mut end = (start + grain_size).min(size);
        if end < size && alignment > 1 {
            end = end.div_ceil(alignment) * alignment;
            end = end.min(size);
        }
        ranges.push(start..end);
        start = end;
    }
    ranges
}

/// `call` with automatic slicing. Upstream runs slices in parallel and,
/// when the function allocates arrays and indices are large, offsets
/// the mask and slices parameters so temporaries stay small; the same
/// slicing/offsetting is done here sequentially.
pub fn call_auto<F: MultiFunction>(function: &F, mask: &[i64], params: &mut [ParamValue], thread_count: i64) {
    if mask.is_empty() { return; }
    let hints = function.execution_hints();
    let grain_size = compute_grain_size(&hints, mask.len() as i64, thread_count);
    if mask.len() as i64 <= grain_size || !supports_threading_by_slicing_params(function.signature()) {
        function.call(mask, params);
        return;
    }
    let alignment = compute_alignment(grain_size) as usize;
    for sub_range in aligned_ranges(mask.len(), grain_size as usize, alignment) {
        let sliced_mask = &mask[sub_range.clone()];
        if !hints.allocates_array || sliced_mask[0] < grain_size {
            function.call(sliced_mask, params);
            continue;
        }
        // Offset indices to start at zero and slice the parameters.
        let slice_start = sliced_mask[0];
        let slice_end = sliced_mask[sliced_mask.len() - 1] + 1;
        let range = slice_start as usize..slice_end as usize;
        let shifted_mask: Vec<i64> = sliced_mask.iter().map(|i| i - slice_start).collect();
        let mut sliced_params: Vec<ParamValue> = params.iter().map(|p| p.sliced(range.clone())).collect();
        function.call(&shifted_mask, &mut sliced_params);
        for (full, part) in params.iter_mut().zip(sliced_params) {
            full.write_back_sliced(part, range.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Double { sig: Signature, hints: ExecutionHints }
    impl MultiFunction for Double {
        fn signature(&self) -> &Signature { &self.sig }
        fn get_execution_hints(&self) -> ExecutionHints { self.hints }
        fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
            for &i in mask {
                let v = match params[0].get(i) { Value::Int(v) => *v, _ => unreachable!() };
                params[1].set(i, Value::Int(v * 2));
            }
        }
    }
    fn make(hints: ExecutionHints) -> Double {
        Double { hints, sig: Signature { function_name: "Double".into(), params: vec![
            ParamInfo { name: "In".into(), category: ParamCategory::SingleInput, supports_unused_output: false },
            ParamInfo { name: "Out".into(), category: ParamCategory::SingleOutput, supports_unused_output: false },
        ] } }
    }
    #[test]
    fn grain_and_alignment_rules() {
        let hints = ExecutionHints { min_grain_size: 100, allocates_array: false, uniform_execution_time: true };
        assert_eq!(compute_grain_size(&hints, 100_000, 4), 6250);
        let allocating = ExecutionHints { allocates_array: true, ..hints };
        assert_eq!(compute_grain_size(&allocating, 10_000_000, 4), 10000);
        let non_uniform = ExecutionHints { uniform_execution_time: false, ..hints };
        assert_eq!(compute_grain_size(&non_uniform, 100_000, 4), 100);
        assert_eq!(compute_alignment(512), 8);
        assert_eq!(compute_alignment(513), 32);
    }
    #[test]
    fn call_auto_slices_and_offsets() {
        let f = make(ExecutionHints { min_grain_size: 4, allocates_array: true, uniform_execution_time: false });
        let mask: Vec<i64> = (10..26).collect();
        let mut params = vec![
            ParamValue::Array((0..26).map(Value::Int).collect()),
            ParamValue::Array(vec![Value::Int(0); 26]),
        ];
        call_auto(&f, &mask, &mut params, 4);
        for i in 10..26 {
            assert_eq!(params[1].get(i), &Value::Int(i as i32 * 2));
        }
        assert_eq!(params[1].get(0), &Value::Int(0));
        assert_eq!(f.debug_name(), "Double");
    }
}
