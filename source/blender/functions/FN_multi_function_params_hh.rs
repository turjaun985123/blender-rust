//! Rust port of upstream Blender file `source/blender/functions/FN_multi_function_params.hh`.
//! Builder and accessor for the actual arguments of a multi-function call.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_params.hh";
pub const ORIGINAL_LINES: u32 = 456;
pub const STATUS: &str = "written-partial: generic typed varrays/spans replaced by a Value enum; resource-scope lifetimes become owned storage";

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Vec3([f32; 3]), Str(String) }
impl Value {
    pub fn default_for(type_name: &str) -> Self {
        match type_name {
            "float" | "f32" => Value::Float(0.0),
            "bool" => Value::Bool(false),
            "float3" => Value::Vec3([0.0; 3]),
            "string" | "String" => Value::Str(String::new()),
            _ => Value::Int(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamCategory { SingleInput, VectorInput, SingleOutput, VectorOutput, SingleMutable, VectorMutable }

#[derive(Clone, Debug)]
pub struct ParamInfo {
    pub name: String,
    pub category: ParamCategory,
    pub type_name: String,
    pub supports_unused_output: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Signature { pub function_name: String, pub params: Vec<ParamInfo> }

#[derive(Clone, Debug, PartialEq)]
pub enum ActualParam {
    /// Broadcast single value or per-index array (readonly input).
    Input { single: Option<Value>, array: Vec<Value> },
    /// Writable per-index array; empty means ignored output.
    MutableArray(Vec<Value>),
    VectorInput(Vec<Vec<Value>>),
    VectorMutable(Vec<Vec<Value>>),
}
impl ActualParam {
    pub fn input_get(&self, index: i64) -> &Value {
        match self {
            ActualParam::Input { single: Some(v), .. } => v,
            ActualParam::Input { array, .. } => &array[index as usize],
            _ => panic!("not a single input"),
        }
    }
}

pub struct ParamsBuilder {
    signature: Signature,
    min_array_size: usize,
    actual_params: Vec<ActualParam>,
}
impl ParamsBuilder {
    pub fn new(signature: Signature, mask: &[i64]) -> Self {
        let min_array_size = mask.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
        Self { signature, min_array_size, actual_params: Vec::new() }
    }
    pub fn next_param_index(&self) -> usize { self.actual_params.len() }
    pub fn signature(&self) -> &Signature { &self.signature }
    pub fn min_array_size(&self) -> usize { self.min_array_size }

    fn assert_current(&self, category: ParamCategory, expected_name: &str) {
        let info = &self.signature.params[self.next_param_index()];
        if !expected_name.is_empty() { assert_eq!(info.name, expected_name, "parameter name mismatch"); }
        assert_eq!(info.category, category, "parameter category mismatch for {}", info.name);
    }
    fn assert_name(&self, expected_name: &str) {
        if !expected_name.is_empty() {
            assert_eq!(self.signature.params[self.next_param_index()].name, expected_name);
        }
    }

    pub fn add_readonly_single_input_value(&mut self, value: Value, expected_name: &str) {
        self.assert_current(ParamCategory::SingleInput, expected_name);
        self.actual_params.push(ActualParam::Input { single: Some(value), array: Vec::new() });
    }
    pub fn add_readonly_single_input_array(&mut self, array: Vec<Value>, expected_name: &str) {
        self.assert_current(ParamCategory::SingleInput, expected_name);
        assert!(array.len() >= self.min_array_size);
        self.actual_params.push(ActualParam::Input { single: None, array });
    }
    pub fn add_readonly_vector_input(&mut self, vectors: Vec<Vec<Value>>, expected_name: &str) {
        self.assert_current(ParamCategory::VectorInput, expected_name);
        assert!(vectors.len() >= self.min_array_size);
        self.actual_params.push(ActualParam::VectorInput(vectors));
    }
    /// A single vector broadcast to every index.
    pub fn add_readonly_vector_input_single(&mut self, vector: Vec<Value>, expected_name: &str) {
        let vectors = vec![vector; self.min_array_size];
        self.add_readonly_vector_input(vectors, expected_name);
    }
    pub fn add_uninitialized_single_output(&mut self, array: Vec<Value>, expected_name: &str) {
        self.assert_current(ParamCategory::SingleOutput, expected_name);
        assert!(array.len() >= self.min_array_size);
        self.actual_params.push(ActualParam::MutableArray(array));
    }
    pub fn add_ignored_single_output(&mut self, expected_name: &str) {
        self.assert_name(expected_name);
        let info = self.signature.params[self.next_param_index()].clone();
        assert_eq!(info.category, ParamCategory::SingleOutput);
        if info.supports_unused_output {
            // Dummy empty span: the function must check requirement first.
            self.actual_params.push(ActualParam::MutableArray(Vec::new()));
        } else {
            self.add_unused_output_for_unsupporting_function(&info.type_name);
        }
    }
    /// Allocate scratch storage so a function that does not support
    /// unused outputs can still write somewhere harmless.
    pub fn add_unused_output_for_unsupporting_function(&mut self, type_name: &str) {
        let buffer = vec![Value::default_for(type_name); self.min_array_size];
        self.actual_params.push(ActualParam::MutableArray(buffer));
    }
    pub fn add_vector_output(&mut self, vectors: Vec<Vec<Value>>, expected_name: &str) {
        self.assert_current(ParamCategory::VectorOutput, expected_name);
        assert!(vectors.len() >= self.min_array_size);
        self.actual_params.push(ActualParam::VectorMutable(vectors));
    }
    pub fn add_single_mutable(&mut self, array: Vec<Value>, expected_name: &str) {
        self.assert_current(ParamCategory::SingleMutable, expected_name);
        assert!(array.len() >= self.min_array_size);
        self.actual_params.push(ActualParam::MutableArray(array));
    }
    pub fn add_vector_mutable(&mut self, vectors: Vec<Vec<Value>>, expected_name: &str) {
        self.assert_current(ParamCategory::VectorMutable, expected_name);
        assert!(vectors.len() >= self.min_array_size);
        self.actual_params.push(ActualParam::VectorMutable(vectors));
    }

    pub fn computed_array(&self, param_index: usize) -> &[Value] {
        assert!(matches!(self.signature.params[param_index].category,
            ParamCategory::SingleOutput | ParamCategory::SingleMutable));
        match &self.actual_params[param_index] {
            ActualParam::MutableArray(a) => a,
            _ => panic!("not a computed array"),
        }
    }
    pub fn computed_vector_array(&self, param_index: usize) -> &[Vec<Value>] {
        assert!(matches!(self.signature.params[param_index].category,
            ParamCategory::VectorOutput | ParamCategory::VectorMutable));
        match &self.actual_params[param_index] {
            ActualParam::VectorMutable(v) => v,
            _ => panic!("not a computed vector array"),
        }
    }
    pub fn into_params(self) -> Params { Params { builder: self } }
}

/// Accessor handed to the function body.
pub struct Params { builder: ParamsBuilder }
impl Params {
    fn assert_correct(&self, index: usize, name: &str, category: ParamCategory) {
        let info = &self.builder.signature.params[index];
        if !name.is_empty() { assert_eq!(info.name, name); }
        assert_eq!(info.category, category);
    }
    pub fn readonly_single_input(&self, index: usize, name: &str) -> &ActualParam {
        self.assert_correct(index, name, ParamCategory::SingleInput);
        &self.builder.actual_params[index]
    }
    pub fn single_output_is_required(&self, index: usize, name: &str) -> bool {
        self.assert_correct(index, name, ParamCategory::SingleOutput);
        match &self.builder.actual_params[index] {
            ActualParam::MutableArray(a) => !a.is_empty(),
            _ => panic!("not a single output"),
        }
    }
    pub fn uninitialized_single_output(&mut self, index: usize, name: &str) -> &mut [Value] {
        self.assert_correct(index, name, ParamCategory::SingleOutput);
        assert!(!self.builder.signature.params[index].supports_unused_output,
            "use the if-required variant for optional outputs");
        match &mut self.builder.actual_params[index] {
            ActualParam::MutableArray(a) => {
                assert!(a.len() >= self.builder.min_array_size);
                a
            }
            _ => panic!("not a single output"),
        }
    }
    pub fn uninitialized_single_output_if_required(&mut self, index: usize, name: &str) -> &mut [Value] {
        self.assert_correct(index, name, ParamCategory::SingleOutput);
        assert!(self.builder.signature.params[index].supports_unused_output);
        match &mut self.builder.actual_params[index] {
            ActualParam::MutableArray(a) => a,
            _ => panic!("not a single output"),
        }
    }
    pub fn readonly_vector_input(&self, index: usize, name: &str) -> &[Vec<Value>] {
        self.assert_correct(index, name, ParamCategory::VectorInput);
        match &self.builder.actual_params[index] {
            ActualParam::VectorInput(v) => v,
            _ => panic!("not a vector input"),
        }
    }
    pub fn vector_output(&mut self, index: usize, name: &str) -> &mut Vec<Vec<Value>> {
        self.assert_correct(index, name, ParamCategory::VectorOutput);
        match &mut self.builder.actual_params[index] {
            ActualParam::VectorMutable(v) => v,
            _ => panic!("not a vector output"),
        }
    }
    pub fn single_mutable(&mut self, index: usize, name: &str) -> &mut [Value] {
        self.assert_correct(index, name, ParamCategory::SingleMutable);
        match &mut self.builder.actual_params[index] {
            ActualParam::MutableArray(a) => a,
            _ => panic!("not a single mutable"),
        }
    }
    pub fn vector_mutable(&mut self, index: usize, name: &str) -> &mut Vec<Vec<Value>> {
        self.assert_correct(index, name, ParamCategory::VectorMutable);
        match &mut self.builder.actual_params[index] {
            ActualParam::VectorMutable(v) => v,
            _ => panic!("not a vector mutable"),
        }
    }
    pub fn into_builder(self) -> ParamsBuilder { self.builder }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sig() -> Signature {
        Signature { function_name: "F".into(), params: vec![
            ParamInfo { name: "In".into(), category: ParamCategory::SingleInput, type_name: "int".into(), supports_unused_output: false },
            ParamInfo { name: "Out".into(), category: ParamCategory::SingleOutput, type_name: "int".into(), supports_unused_output: true },
            ParamInfo { name: "Vec".into(), category: ParamCategory::VectorMutable, type_name: "int".into(), supports_unused_output: false },
        ] }
    }
    #[test]
    fn builder_and_accessors() {
        let mut b = ParamsBuilder::new(sig(), &[0, 1, 2]);
        b.add_readonly_single_input_value(Value::Int(7), "In");
        b.add_ignored_single_output("Out");
        b.add_vector_mutable(vec![vec![], vec![Value::Int(1)], vec![]], "Vec");
        assert_eq!(b.next_param_index(), 3);
        let mut params = b.into_params();
        assert_eq!(params.readonly_single_input(0, "In").input_get(2), &Value::Int(7));
        assert!(!params.single_output_is_required(1, "Out"));
        assert!(params.uninitialized_single_output_if_required(1, "Out").is_empty());
        params.vector_mutable(2, "Vec")[0].push(Value::Int(9));
        let builder = params.into_builder();
        assert_eq!(builder.computed_vector_array(2)[0], vec![Value::Int(9)]);
    }
    #[test]
    fn ignored_output_allocates_for_unsupporting() {
        let mut s = sig();
        s.params[1].supports_unused_output = false;
        let mut b = ParamsBuilder::new(s, &[0, 1]);
        b.add_readonly_single_input_array(vec![Value::Int(1), Value::Int(2)], "");
        b.add_ignored_single_output("");
        assert_eq!(b.computed_array(1).len(), 2);
    }
}
