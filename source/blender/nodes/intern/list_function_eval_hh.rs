//! Rust port of `source/blender/nodes/intern/list_function_eval.hh` (upstream 7d892b4e).
//! Declarations: list field context, sample-index function, list multi-function
//! execution and field-to-list evaluation. Bodies are in `list_function_eval_cc`.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/list_function_eval.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElemType {
    Float,
    Int,
    Bool,
    Vector,
    Color,
    String,
    Variant,
}

impl ElemType {
    pub fn default_value(self) -> Value {
        match self {
            ElemType::Float => Value::Float(0.0),
            ElemType::Int => Value::Int(0),
            ElemType::Bool => Value::Bool(false),
            ElemType::Vector => Value::Vector([0.0; 3]),
            ElemType::Color => Value::Color([0.0; 4]),
            ElemType::String => Value::Str(String::new()),
            ElemType::Variant => Value::Variant(Box::new(Value::Float(0.0))),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vector([f32; 3]),
    Color([f32; 4]),
    Str(String),
    Variant(Box<Value>),
}

impl Value {
    pub fn elem_type(&self) -> ElemType {
        match self {
            Value::Float(_) => ElemType::Float,
            Value::Int(_) => ElemType::Int,
            Value::Bool(_) => ElemType::Bool,
            Value::Vector(_) => ElemType::Vector,
            Value::Color(_) => ElemType::Color,
            Value::Str(_) => ElemType::String,
            Value::Variant(_) => ElemType::Variant,
        }
    }
}

/// `GList` stand-in: materialized array or one repeated value.
#[derive(Clone, Debug, PartialEq)]
pub enum ListData {
    Array(Vec<Value>),
    Single(Value),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GList {
    pub elem_type: ElemType,
    pub size: i64,
    pub data: ListData,
}

impl GList {
    pub fn from_array(values: Vec<Value>, elem_type: ElemType) -> Self {
        let size = values.len() as i64;
        Self { elem_type, size, data: ListData::Array(values) }
    }
    pub fn single(value: Value, size: i64) -> Self {
        let elem_type = value.elem_type();
        Self { elem_type, size, data: ListData::Single(value) }
    }
    pub fn get(&self, index: i64) -> Option<Value> {
        if index < 0 || index >= self.size {
            return None;
        }
        match &self.data {
            ListData::Array(v) => v.get(index as usize).cloned(),
            ListData::Single(v) => Some(v.clone()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldInputKind {
    IdAttribute,
    Index,
    Other,
}

/// Only ID-attribute and index inputs resolve, both to the index mask.
#[derive(Clone, Copy, Debug, Default)]
pub struct ListFieldContext;

impl ListFieldContext {
    pub fn get_values_for_input(&self, kind: FieldInputKind, mask: &[i64]) -> Option<Vec<i64>> {
        match kind {
            FieldInputKind::IdAttribute | FieldInputKind::Index => Some(mask.to_vec()),
            FieldInputKind::Other => None,
        }
    }
}

/// Signature: single input "Index" (int), single output "Value" (list type).
#[derive(Clone, Debug)]
pub struct SampleIndexFunction {
    pub list: GList,
}

impl SampleIndexFunction {
    pub const NAME: &'static str = "Sample Index";
    pub fn new(list: GList) -> Self {
        Self { list }
    }
    pub fn signature(&self) -> [(&'static str, ElemType); 2] {
        [("Index", ElemType::Int), ("Value", self.list.elem_type)]
    }
    /// Out-of-range indices yield the element type's default value.
    pub fn call(&self, indices: &[i32]) -> Vec<Value> {
        indices
            .iter()
            .map(|&i| {
                self.list.get(i as i64).unwrap_or_else(|| self.list.elem_type.default_value())
            })
            .collect()
    }
    pub fn hash_unique(&self) -> (i8, i64, ElemType) {
        (0, self.list.size, self.list.elem_type)
    }
}

pub trait ListMultiFunctionExec {
    fn execute_on_list(
        &self,
        inputs: &[Option<GList>],
        output_count: usize,
    ) -> Result<Vec<Option<GList>>, String>;
}

pub fn evaluate_field_to_list<F: Fn(i64) -> Value>(
    field: F,
    elem_type: ElemType,
    count: i64,
) -> GList {
    let values: Vec<Value> = (0..count.max(0)).map(field).collect();
    GList::from_array(values, elem_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_index_defaults_out_of_range() {
        let f = SampleIndexFunction::new(GList::from_array(
            vec![Value::Float(1.5), Value::Float(2.5)],
            ElemType::Float,
        ));
        assert_eq!(
            f.call(&[1, 5, -1]),
            vec![Value::Float(2.5), Value::Float(0.0), Value::Float(0.0)]
        );
        assert_eq!(f.signature()[0].0, "Index");
    }
    #[test]
    fn context_only_index_like() {
        let c = ListFieldContext;
        assert_eq!(c.get_values_for_input(FieldInputKind::Index, &[2, 3]), Some(vec![2, 3]));
        assert_eq!(c.get_values_for_input(FieldInputKind::Other, &[2]), None);
    }
    #[test]
    fn field_to_list_count() {
        let l = evaluate_field_to_list(|i| Value::Int(i as i32 * 2), ElemType::Int, 3);
        assert_eq!(l.size, 3);
        assert_eq!(l.get(2), Some(Value::Int(4)));
    }
}
