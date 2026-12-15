//! Rust port of upstream Blender file `source/blender/functions/tests/FN_multi_function_test.cc`.
//! Multi-function tests: add, prefix, range, append, constants, ignored outputs, move-only builder.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/tests/FN_multi_function_test.cc";
pub const ORIGINAL_LINES: u32 = 284;
pub const STATUS: &str = "written-partial: gtest cases recreated as Rust tests over a Value-enum params model";

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Str(String) }
impl Value {
    pub fn as_int(&self) -> i32 {
        match self { Value::Int(v) => *v, _ => panic!("not int") }
    }
    pub fn as_str(&self) -> &str {
        match self { Value::Str(v) => v, _ => panic!("not string") }
    }
}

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
    pub fn vectors_mut(&mut self) -> &mut Vec<Vec<Value>> {
        match self {
            ParamValue::Vectors(v) => v,
            _ => panic!("not vectors"),
        }
    }
    pub fn vectors(&self) -> &[Vec<Value>] {
        match self {
            ParamValue::Vectors(v) => v,
            _ => panic!("not vectors"),
        }
    }
    pub fn is_required(&self) -> bool { !matches!(self, ParamValue::Ignored) }
}

#[derive(Clone, Debug)]
pub struct Signature {
    pub function_name: String,
    pub params: Vec<(String, String)>, // (name, category)
}
fn signature(name: &str, params: Vec<(&str, &str)>) -> Signature {
    Signature { function_name: name.into(),
        params: params.into_iter().map(|(n, c)| (n.into(), c.into())).collect() }
}

pub trait MultiFunction {
    fn signature(&self) -> &Signature;
    fn call(&self, mask: &[i64], params: &mut [ParamValue]);
}

/// Prefix (single string input) + Strings (single mutable string).
pub struct AddPrefixFunction { signature: Signature }
impl Default for AddPrefixFunction {
    fn default() -> Self {
        Self { signature: signature("Add Prefix",
            vec![("Prefix", "SingleInput"), ("Strings", "SingleMutable")]) }
    }
}
impl MultiFunction for AddPrefixFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let prefix = params[0].get(i).as_str().to_string();
            let current = params[1].get(i).as_str().to_string();
            params[1].set(i, Value::Str(format!("{prefix}{current}")));
        }
    }
}

/// Size (single int input) -> Range (vector int output 0..size).
pub struct CreateRangeFunction { signature: Signature }
impl Default for CreateRangeFunction {
    fn default() -> Self {
        Self { signature: signature("Create Range",
            vec![("Size", "SingleInput"), ("Range", "VectorOutput")]) }
    }
}
impl MultiFunction for CreateRangeFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let size = params[0].get(i).as_int();
            for j in 0..size {
                params[1].vectors_mut()[i as usize].push(Value::Int(j));
            }
        }
    }
}

/// Vector (vector mutable) + Value (single input): append value.
pub struct GenericAppendFunction { signature: Signature }
impl GenericAppendFunction {
    pub fn new(type_name: &str) -> Self {
        let _ = type_name;
        Self { signature: signature("Append",
            vec![("Vector", "VectorMutable"), ("Value", "SingleInput")]) }
    }
}
impl MultiFunction for GenericAppendFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let value = params[1].get(i).clone();
            params[0].vectors_mut()[i as usize].push(value);
        }
    }
}

/// A (vector mutable int) extended by B (vector input int).
pub struct ConcatVectorsFunction { signature: Signature }
impl Default for ConcatVectorsFunction {
    fn default() -> Self {
        Self { signature: signature("Concat Vectors",
            vec![("A", "VectorMutable"), ("B", "VectorInput")]) }
    }
}
impl MultiFunction for ConcatVectorsFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let extra = params[1].vectors()[i as usize].clone();
            params[0].vectors_mut()[i as usize].extend(extra);
        }
    }
}

/// Typed append: Vector (vector mutable int) + Value (single int).
pub struct AppendFunction { signature: Signature }
impl Default for AppendFunction {
    fn default() -> Self {
        Self { signature: signature("Append",
            vec![("Vector", "VectorMutable"), ("Value", "SingleInput")]) }
    }
}
impl MultiFunction for AppendFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let value = params[1].get(i).as_int();
            params[0].vectors_mut()[i as usize].push(Value::Int(value));
        }
    }
}

/// Vector (vector input int) -> Sum (single int output).
pub struct SumVectorFunction { signature: Signature }
impl Default for SumVectorFunction {
    fn default() -> Self {
        Self { signature: signature("Sum Vectors",
            vec![("Vector", "VectorInput"), ("Sum", "SingleOutput")]) }
    }
}
impl MultiFunction for SumVectorFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let sum: i32 = params[0].vectors()[i as usize].iter().map(|v| v.as_int()).sum();
            params[1].set(i, Value::Int(sum));
        }
    }
}

/// Two optional outputs: Out 1 (int, 5 when required) and
/// Out 2 (a long string).
pub struct OptionalOutputsFunction { signature: Signature }
impl Default for OptionalOutputsFunction {
    fn default() -> Self {
        Self { signature: signature("Optional Outputs",
            vec![("Out 1", "SingleOutput"), ("Out 2", "SingleOutput")]) }
    }
}
impl MultiFunction for OptionalOutputsFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        if params[0].is_required() {
            for &i in mask { params[0].set(i, Value::Int(5)); }
        }
        for &i in mask {
            params[1].set(i, Value::Str("hello, this is a long string".into()));
        }
    }
}

/// Add: A + B -> Result (all single int).
pub struct AddFunction { signature: Signature }
impl Default for AddFunction {
    fn default() -> Self {
        Self { signature: signature("Add", vec![
            ("A", "SingleInput"), ("B", "SingleInput"), ("Result", "SingleOutput")]) }
    }
}
impl MultiFunction for AddFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let result = params[0].get(i).as_int() + params[1].get(i).as_int();
            params[2].set(i, Value::Int(result));
        }
    }
}

pub struct ConstantFunction { signature: Signature, value: Value }
impl ConstantFunction {
    pub fn new(value: Value) -> Self {
        Self { signature: signature("Constant", vec![("Value", "SingleOutput")]), value }
    }
}
impl MultiFunction for ConstantFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask { params[0].set(i, self.value.clone()); }
    }
}

pub struct ConstantArrayFunction { signature: Signature, values: Vec<Value> }
impl ConstantArrayFunction {
    pub fn new(values: Vec<Value>) -> Self {
        Self { signature: signature("Constant Vector", vec![("Value", "VectorOutput")]), values }
    }
}
impl MultiFunction for ConstantArrayFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            params[0].vectors_mut()[i as usize].extend(self.values.iter().cloned());
        }
    }
}

/// Builder-style function capturing a move-only value.
pub struct MoveOnlyFunction {
    signature: Signature,
    captured: Box<i32>,
}
impl MoveOnlyFunction {
    pub fn new(captured: Box<i32>) -> Self {
        Self { signature: signature("Move Only", vec![
            ("In", "SingleInput"), ("Out", "SingleOutput")]), captured }
    }
}
impl MultiFunction for MoveOnlyFunction {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &[i64], params: &mut [ParamValue]) {
        for &i in mask {
            let result = params[0].get(i).as_int() + *self.captured;
            params[1].set(i, Value::Int(result));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ints(values: &[i32]) -> ParamValue {
        ParamValue::Array(values.iter().map(|v| Value::Int(*v)).collect())
    }
    #[test]
    fn add_function() {
        let function = AddFunction::default();
        let mut params = vec![ints(&[10, 0, 20]), ints(&[4, 0, 16]), ints(&[0, -1, 0])];
        function.call(&[0, 2], &mut params);
        assert_eq!(params[2].get(0), &Value::Int(14));
        assert_eq!(params[2].get(1), &Value::Int(-1));
        assert_eq!(params[2].get(2), &Value::Int(36));
    }
    #[test]
    fn add_prefix_function() {
        let function = AddPrefixFunction::default();
        let mut params = vec![
            ParamValue::Single(Value::Str("AB".into())),
            ParamValue::Array(vec![
                Value::Str("Hello".into()), Value::Str("World".into()),
                Value::Str("This is a test".into()),
                Value::Str("Another much longer string to trigger an allocation".into()),
            ]),
        ];
        function.call(&[0, 2, 3], &mut params);
        assert_eq!(params[1].get(0).as_str(), "ABHello");
        assert_eq!(params[1].get(1).as_str(), "World");
        assert_eq!(params[1].get(2).as_str(), "ABThis is a test");
        assert_eq!(params[1].get(3).as_str(),
            "ABAnother much longer string to trigger an allocation");
    }
    #[test]
    fn create_range_function() {
        let function = CreateRangeFunction::default();
        let mut params = vec![ints(&[3, 0, 6, 1, 0]),
            ParamValue::Vectors(vec![Vec::new(); 5])];
        function.call(&[0, 1, 2, 3], &mut params);
        let sizes: Vec<usize> = params[1].vectors().iter().map(|v| v.len()).collect();
        assert_eq!(sizes, vec![3, 0, 6, 1, 0]);
        assert_eq!(params[1].vectors()[0],
            vec![Value::Int(0), Value::Int(1), Value::Int(2)]);
    }
    #[test]
    fn generic_append_function() {
        let function = GenericAppendFunction::new("int");
        let mut params = vec![
            ParamValue::Vectors(vec![
                vec![Value::Int(1), Value::Int(2)], vec![],
                vec![Value::Int(6)], vec![],
            ]),
            ints(&[5, 7, 3, 1]),
        ];
        function.call(&[0, 1, 2, 3], &mut params);
        let sizes: Vec<usize> = params[0].vectors().iter().map(|v| v.len()).collect();
        assert_eq!(sizes, vec![3, 1, 2, 1]);
        assert_eq!(params[0].vectors()[0][2], Value::Int(5));
        assert_eq!(params[0].vectors()[3][0], Value::Int(1));
    }
    #[test]
    fn custom_constant() {
        let function = ConstantFunction::new(Value::Int(42));
        let mut params = vec![ints(&[0, 0, 0, 0])];
        function.call(&[0, 2, 3], &mut params);
        assert_eq!(params[0].get(0), &Value::Int(42));
        assert_eq!(params[0].get(1), &Value::Int(0));
        assert_eq!(params[0].get(3), &Value::Int(42));
        let mut params = vec![ints(&[0, 0, 0, 0])];
        function.call(&[0, 1, 2], &mut params);
        assert_eq!(params[0].get(3), &Value::Int(0));
    }
    #[test]
    fn custom_constant_array() {
        let function = ConstantArrayFunction::new(
            vec![3, 4, 5, 6].into_iter().map(Value::Int).collect());
        let mut params = vec![ParamValue::Vectors(vec![Vec::new(); 3])];
        function.call(&[0, 2], &mut params);
        assert_eq!(params[0].vectors()[0].len(), 4);
        assert!(params[0].vectors()[1].is_empty());
        assert_eq!(params[0].vectors()[2][3], Value::Int(6));
    }
    #[test]
    fn ignored_outputs() {
        let function = OptionalOutputsFunction::default();
        let mut params = vec![ParamValue::Ignored,
            ParamValue::Array(vec![Value::Str(String::new()); 2])];
        function.call(&[0, 1], &mut params);
        assert_eq!(params[1].get(1).as_str(), "hello, this is a long string");
        let mut params = vec![ints(&[0, 0]),
            ParamValue::Array(vec![Value::Str(String::new()); 2])];
        function.call(&[0, 1], &mut params);
        assert_eq!(params[0].get(0), &Value::Int(5));
    }
    #[test]
    fn build_move_only() {
        let function = MoveOnlyFunction::new(Box::new(100));
        let mut params = vec![ints(&[1, 2]), ints(&[0, 0])];
        function.call(&[0, 1], &mut params);
        assert_eq!(params[1].get(1), &Value::Int(102));
    }
}
