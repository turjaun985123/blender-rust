//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function.hh`.
//! Throughput-oriented function over many elements at once, with signature, hints and identity.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function.hh";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written-partial: call_auto slices sequentially instead of multi-threading; typed arrays replaced by a Value enum";

use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i32), Float(f32), Bool(bool), Vec3([f32; 3]), Str(String),
}
impl Value {
    pub fn as_float(&self) -> f32 {
        match self { Value::Float(v) => *v, Value::Int(v) => *v as f32, _ => panic!("not numeric") }
    }
    pub fn as_int(&self) -> i32 {
        match self { Value::Int(v) => *v, Value::Float(v) => *v as i32, _ => panic!("not numeric") }
    }
    pub fn as_bool(&self) -> bool {
        match self { Value::Bool(v) => *v, _ => panic!("not bool") }
    }
}

/// Which indices of the parameter arrays a call must touch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexMask(pub Vec<i64>);
impl IndexMask {
    pub fn from_range(size: i64) -> Self { Self((0..size).collect()) }
    pub fn size(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    /// Smallest array length that can be indexed by this mask.
    pub fn min_array_size(&self) -> usize {
        self.0.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0)
    }
    pub fn slice(&self, range: std::ops::Range<usize>) -> Self { Self(self.0[range].to_vec()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParamCategory { SingleInput, VectorInput, SingleOutput, VectorOutput, SingleMutable, VectorMutable }
impl ParamCategory {
    pub fn is_vector(self) -> bool {
        matches!(self, Self::VectorInput | Self::VectorOutput | Self::VectorMutable)
    }
    pub fn is_output_or_mutable(self) -> bool {
        !matches!(self, Self::SingleInput | Self::VectorInput)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamInfo { pub name: String, pub category: ParamCategory, pub supports_unused_output: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signature { pub function_name: String, pub params: Vec<ParamInfo> }

/// One actual argument: a broadcast single value, a per-index array, a
/// per-index vector array, or an ignored (dummy) output.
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
            _ => panic!("not a single-valued parameter"),
        }
    }
    pub fn set(&mut self, index: i64, value: Value) {
        match self {
            ParamValue::Array(a) => a[index as usize] = value,
            ParamValue::Ignored => {}
            _ => panic!("not a writable single-valued parameter"),
        }
    }
    pub fn is_ignored(&self) -> bool { matches!(self, ParamValue::Ignored) }
}

#[derive(Clone, Debug, Default)]
pub struct Params { pub values: Vec<ParamValue> }
impl Params {
    pub fn input(&self, index: usize) -> &ParamValue { &self.values[index] }
    pub fn output_mut(&mut self, index: usize) -> &mut ParamValue { &mut self.values[index] }
    pub fn single_output_is_required(&self, index: usize) -> bool { !self.values[index].is_ignored() }
}

#[derive(Default)]
pub struct Context { pub user_data: Option<Box<dyn Any>> }

/// Caller guidance for efficient execution; defaults verified upstream.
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
    fn call(&self, mask: &IndexMask, params: &mut Params, context: &mut Context);

    fn name(&self) -> &str { &self.signature().function_name }
    fn debug_name(&self) -> String { self.name().to_string() }
    fn param_amount(&self) -> usize { self.signature().params.len() }
    fn param_indices(&self) -> std::ops::Range<usize> { 0..self.param_amount() }
    fn param_category(&self, index: usize) -> ParamCategory { self.signature().params[index].category }
    fn param_name(&self, index: usize) -> &str { &self.signature().params[index].name }
    fn execution_hints(&self) -> ExecutionHints { ExecutionHints::default() }
    /// Hook for lazy construction before first execution.
    fn prepare_for_execution(&self) {}

    /// Identity hash: by default the function name (upstream hashes the
    /// type identity; here the registered name plays that role).
    fn hash_unique(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.name().hash(&mut h);
        h.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        self.name() == other.name() && self.signature() == other.signature()
    }

    /// Like `call`, but splits large masks into grain-sized slices.
    /// Upstream may run slices on multiple threads and offset masks to
    /// shrink temporaries; this port slices sequentially (see STATUS).
    fn call_auto(&self, mask: &IndexMask, params: &mut Params, context: &mut Context) {
        let grain = self.execution_hints().min_grain_size.max(1) as usize;
        if mask.size() <= grain {
            self.call(mask, params, context);
            return;
        }
        let mut start = 0;
        while start < mask.size() {
            let end = (start + grain).min(mask.size());
            self.call(&mask.slice(start..end), params, context);
            start = end;
        }
    }
}

/// Whether slicing parameters for parallel execution is supported:
/// vector outputs/mutables cannot be sliced.
pub fn supports_threading_by_slicing_params(sig: &Signature) -> bool {
    !sig.params.iter().any(|p| p.category.is_vector() && p.category.is_output_or_mutable())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct AddOne { sig: Signature }
    impl AddOne {
        fn new() -> Self {
            Self { sig: Signature { function_name: "Add One".into(), params: vec![
                ParamInfo { name: "In".into(), category: ParamCategory::SingleInput, supports_unused_output: false },
                ParamInfo { name: "Out".into(), category: ParamCategory::SingleOutput, supports_unused_output: true },
            ] } }
        }
    }
    impl MultiFunction for AddOne {
        fn signature(&self) -> &Signature { &self.sig }
        fn call(&self, mask: &IndexMask, params: &mut Params, _ctx: &mut Context) {
            for &i in &mask.0 {
                let v = params.input(0).get(i).as_int();
                params.output_mut(1).set(i, Value::Int(v + 1));
            }
        }
    }
    #[test]
    fn call_and_hints() {
        let f = AddOne::new();
        assert_eq!(f.param_amount(), 2);
        assert_eq!(f.execution_hints().min_grain_size, 10000);
        assert!(supports_threading_by_slicing_params(f.signature()));
        let mut params = Params { values: vec![
            ParamValue::Array(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            ParamValue::Array(vec![Value::Int(0); 3]),
        ] };
        f.call_auto(&IndexMask(vec![0, 2]), &mut params, &mut Context::default());
        assert_eq!(params.values[1], ParamValue::Array(vec![Value::Int(2), Value::Int(0), Value::Int(4)]));
        assert_eq!(IndexMask(vec![2, 5]).min_array_size(), 6);
        assert!(f.equals(&AddOne::new()));
    }
}
