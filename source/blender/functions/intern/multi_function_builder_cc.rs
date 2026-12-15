//! Rust port of upstream Blender file `source/blender/functions/intern/multi_function_builder.cc`.
//! Constant, constant-vector, default-output and copy multi-functions.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/multi_function_builder.cc";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: generic typed storage replaced by a Value enum";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }
impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "int", Value::Float(_) => "float",
            Value::Bool(_) => "bool", Value::Str(_) => "string",
        }
    }
    pub fn default_for(type_name: &str) -> Self {
        match type_name {
            "float" => Value::Float(0.0), "bool" => Value::Bool(false),
            "string" => Value::Str(String::new()), _ => Value::Int(0),
        }
    }
    fn hash_into(&self, h: &mut DefaultHasher) {
        self.type_name().hash(h);
        match self {
            Value::Int(v) => v.hash(h),
            Value::Float(v) => v.to_bits().hash(h),
            Value::Bool(v) => v.hash(h),
            Value::Str(v) => v.hash(h),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataCategory { Single, Vector }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataType { pub category: DataCategory, pub type_name: String }
impl DataType {
    pub fn single(t: &str) -> Self { Self { category: DataCategory::Single, type_name: t.into() } }
    pub fn vector(t: &str) -> Self { Self { category: DataCategory::Vector, type_name: t.into() } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamInfo { pub name: String, pub is_output: bool, pub data_type: DataType }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
}

pub trait MultiFunction {
    fn signature(&self) -> &Signature;
    fn call(&self, mask: &[i64], params: &mut [ParamValue]);
    fn hash_unique(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.signature().function_name.hash(&mut h);
        h.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        self.signature() == other.signature()
    }
}

fn output_signature(name: &str, data_type: DataType) -> Signature {
    Signature { function_name: name.into(), params: vec![
        ParamInfo { name: "Value".into(), is_output: true, data_type }] }
}

/// Fills every masked index with the same constant value.
pub struct GenericConstant {
    signature: Signature,
    value: Value,
    owns_value: bool,
}
impl GenericConstant {
    pub fn new(value: Value, make_value_copy: bool) -> Self {
        let signature = output_signature("Constant", DataType::single(value.type_name()));
        Self { signature, value, owns_value: make_value_copy }
    }
    pub fn owns_value(&self) -> bool { self.owns_value }
    pub fn value(&self) -> &Value { &self.value }
}
impl MultiFunction for GenericConstant {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask { params[0].set(i, self.value.clone()); }
    }
    fn hash_unique(&self) -> u64 {
        let mut h = DefaultHasher::new();
        "GenericConstant".hash(&mut h);
        self.value.hash_into(&mut h);
        h.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        other.signature() == self.signature()
            && other.hash_unique() == self.hash_unique()
    }
}

/// Typed constant, the generic counterpart of [`GenericConstant`].
pub struct Constant<T: Clone> {
    signature: Signature,
    value: T,
}
impl<T: Clone> Constant<T> {
    pub fn new(value: T, type_name: &str) -> Self {
        Self { signature: output_signature("Constant", DataType::single(type_name)), value }
    }
    pub fn call_typed(&self, mask: &[i64], output: &mut [T]) {
        for &i in mask { output[i as usize] = self.value.clone(); }
    }
    pub fn signature(&self) -> &Signature { &self.signature }
}

/// Appends the same constant vector to every masked output vector.
pub struct GenericConstantArray {
    signature: Signature,
    array: Vec<Value>,
}
impl GenericConstantArray {
    pub fn new(array: Vec<Value>) -> Self {
        let type_name = array.first().map(|v| v.type_name()).unwrap_or("int");
        Self { signature: output_signature("Constant Vector", DataType::vector(type_name)), array }
    }
}
impl MultiFunction for GenericConstantArray {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        if let ParamValue::Vectors(vectors) = &mut params[0] {
            for &i in mask {
                vectors[i as usize].extend(self.array.iter().cloned());
            }
        } else { panic!("expected vector output"); }
    }
}

/// Ignores inputs; single outputs get default values, vector outputs
/// are left as-is (empty by construction), matching upstream.
pub struct DefaultOutput {
    signature: Signature,
    output_amount: usize,
}
impl DefaultOutput {
    pub fn new(input_types: &[DataType], output_types: &[DataType]) -> Self {
        let mut params: Vec<ParamInfo> = input_types.iter().map(|t| ParamInfo {
            name: "Input".into(), is_output: false, data_type: t.clone(),
        }).collect();
        params.extend(output_types.iter().map(|t| ParamInfo {
            name: "Output".into(), is_output: true, data_type: t.clone(),
        }));
        Self {
            signature: Signature { function_name: "Default Output".into(), params },
            output_amount: output_types.len(),
        }
    }
    pub fn output_amount(&self) -> usize { self.output_amount }
}
impl MultiFunction for DefaultOutput {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for (index, info) in self.signature.params.iter().enumerate() {
            if !info.is_output || info.data_type.category != DataCategory::Single {
                continue;
            }
            let default = Value::default_for(&info.data_type.type_name);
            for &i in mask { params[index].set(i, default.clone()); }
        }
    }
}

/// Copies input to output, for single and vector data alike.
pub struct GenericCopy {
    signature: Signature,
    data_type: DataType,
}
impl GenericCopy {
    pub fn new(data_type: DataType) -> Self {
        let signature = Signature { function_name: "Copy".into(), params: vec![
            ParamInfo { name: "Input".into(), is_output: false, data_type: data_type.clone() },
            ParamInfo { name: "Output".into(), is_output: true, data_type: data_type.clone() },
        ] };
        Self { signature, data_type }
    }
}
impl MultiFunction for GenericCopy {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        match self.data_type.category {
            DataCategory::Single => {
                for &i in mask {
                    let value = params[0].get(i).clone();
                    params[1].set(i, value);
                }
            }
            DataCategory::Vector => {
                let (input, output) = params.split_at_mut(1);
                if let (ParamValue::Vectors(inputs), ParamValue::Vectors(outputs)) =
                    (&input[0], &mut output[0])
                {
                    for &i in mask {
                        outputs[i as usize].extend(inputs[i as usize].iter().cloned());
                    }
                } else { panic!("expected vector params"); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_and_copy() {
        let constant = GenericConstant::new(Value::Int(10), true);
        assert!(constant.owns_value());
        let mut params = vec![ParamValue::Array(vec![Value::Int(0); 3])];
        constant.call(&[0, 2], &mut params);
        assert_eq!(params[0], ParamValue::Array(vec![Value::Int(10), Value::Int(0), Value::Int(10)]));
        assert!(constant.equals(&GenericConstant::new(Value::Int(10), false)));
        assert!(!constant.equals(&GenericConstant::new(Value::Int(11), false)));

        let copy = GenericCopy::new(DataType::vector("int"));
        let mut params = vec![
            ParamValue::Vectors(vec![vec![Value::Int(1)], vec![Value::Int(2), Value::Int(3)]]),
            ParamValue::Vectors(vec![vec![], vec![]]),
        ];
        copy.call(&[1], &mut params);
        assert_eq!(params[1], ParamValue::Vectors(vec![vec![], vec![Value::Int(2), Value::Int(3)]]));
    }
    #[test]
    fn default_output_and_constant_vector() {
        let default = DefaultOutput::new(
            &[DataType::single("int")],
            &[DataType::single("float"), DataType::vector("int")]);
        assert_eq!(default.output_amount(), 2);
        let mut params = vec![
            ParamValue::Array(vec![Value::Int(5)]),
            ParamValue::Array(vec![Value::Float(9.0)]),
            ParamValue::Vectors(vec![vec![]]),
        ];
        default.call(&[0], &mut params);
        assert_eq!(params[1].get(0), &Value::Float(0.0));

        let constant_array = GenericConstantArray::new(vec![Value::Int(1), Value::Int(2)]);
        let mut params = vec![ParamValue::Vectors(vec![vec![Value::Int(0)], vec![]])];
        constant_array.call(&[0, 1], &mut params);
        assert_eq!(params[0], ParamValue::Vectors(vec![
            vec![Value::Int(0), Value::Int(1), Value::Int(2)],
            vec![Value::Int(1), Value::Int(2)],
        ]));
    }
}
