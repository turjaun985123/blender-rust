//! Rust port of upstream Blender file `source/blender/functions/tests/FN_multi_function_test_common.hh`.
//! Shared test multi-functions: prefix, range, append, concat, sum, optional outputs.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/tests/FN_multi_function_test_common.hh";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: typed/generic params replaced by a Value enum";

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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_functions_behave() {
        let prefix = AddPrefixFunction::default();
        let mut params = vec![
            ParamValue::Single(Value::Str("AB".into())),
            ParamValue::Array(vec![Value::Str("Hello".into()), Value::Str("World".into())]),
        ];
        prefix.call(&[0], &mut params);
        assert_eq!(params[1].get(0), &Value::Str("ABHello".into()));
        assert_eq!(params[1].get(1), &Value::Str("World".into()));

        let sum = SumVectorFunction::default();
        let mut params = vec![
            ParamValue::Vectors(vec![vec![Value::Int(1), Value::Int(2)], vec![]]),
            ParamValue::Array(vec![Value::Int(0), Value::Int(0)]),
        ];
        sum.call(&[0, 1], &mut params);
        assert_eq!(params[1].get(0), &Value::Int(3));
        assert_eq!(params[1].get(1), &Value::Int(0));

        let optional = OptionalOutputsFunction::default();
        let mut params = vec![ParamValue::Ignored,
            ParamValue::Array(vec![Value::Str(String::new())])];
        optional.call(&[0], &mut params);
        assert_eq!(params[1].get(0).as_str(), "hello, this is a long string");
    }
}
