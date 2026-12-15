//! Rust port of `source/blender/nodes/intern/list_function_eval.cc` (upstream 7d892b4e).
//! List field context, sample-index, repeated-list creation and executing a
//! multi-function over list/single/field socket values (broadcasting lists by
//! repetition, per-element fallback for complex element types).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/list_function_eval.cc";
pub const ORIGINAL_LINES: u32 = 332;
pub const STATUS: &str =
    "written-partial: parallel execution and real field/multi-function machinery omitted (sequential stand-ins)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElemType {
    Float,
    Int,
    Bool,
    Vector,
    Variant,
}

impl ElemType {
    pub fn default_value(self) -> Value {
        match self {
            ElemType::Float => Value::Float(0.0),
            ElemType::Int => Value::Int(0),
            ElemType::Bool => Value::Bool(false),
            ElemType::Vector => Value::Vector([0.0; 3]),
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
    Variant(Box<Value>),
}

impl Value {
    pub fn elem_type(&self) -> ElemType {
        match self {
            Value::Float(_) => ElemType::Float,
            Value::Int(_) => ElemType::Int,
            Value::Bool(_) => ElemType::Bool,
            Value::Vector(_) => ElemType::Vector,
            Value::Variant(_) => ElemType::Variant,
        }
    }
}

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

/// Socket value variants relevant here.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Single(Value),
    List(Option<GList>),
    /// Context-dependent field, pre-evaluated per index by the caller.
    Field(Vec<Value>, ElemType),
}

/// List field context: ID-attribute/index inputs resolve to the index mask.
pub fn list_field_context_values(is_id_or_index: bool, mask: &[i64]) -> Option<Vec<i64>> {
    if is_id_or_index { Some(mask.to_vec()) } else { None }
}

pub fn evaluate_field_to_list<F: Fn(i64) -> Value>(
    field: F,
    elem_type: ElemType,
    count: i64,
) -> GList {
    GList::from_array((0..count.max(0)).map(field).collect(), elem_type)
}

#[derive(Clone, Debug)]
pub struct SampleIndexFunction {
    pub list: GList,
}

impl SampleIndexFunction {
    pub fn new(list: GList) -> Self {
        Self { list }
    }
    /// Valid indices copy from the list; invalid ones get the default value.
    pub fn call(&self, indices: &[i32]) -> Vec<Value> {
        indices
            .iter()
            .map(|&i| {
                self.list.get(i as i64).unwrap_or_else(|| self.list.elem_type.default_value())
            })
            .collect()
    }
    pub fn hash_unique(&self) -> (i8, i64) {
        (0, self.list.size)
    }
}

/// Tile a list up to `dst_size` (full chunks plus a final partial chunk);
/// single-value lists stay single with the new size. No-op if already big enough.
pub fn create_repeated_list(list: GList, dst_size: i64) -> GList {
    if list.size >= dst_size {
        return list;
    }
    match &list.data {
        ListData::Single(v) => GList::single(v.clone(), dst_size),
        ListData::Array(values) => {
            assert!(!values.is_empty(), "cannot repeat empty array list");
            let size = values.len() as i64;
            let mut out = Vec::with_capacity(dst_size.max(0) as usize);
            let chunks = dst_size / size;
            for _ in 0..chunks {
                out.extend(values.iter().cloned());
            }
            let last = (dst_size % size) as usize;
            out.extend(values[..last].iter().cloned());
            GList::from_array(out, list.elem_type)
        }
    }
}

/// How a list is passed as a multi-function parameter.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamInput {
    Span(Vec<Value>),
    Single(Value),
}

pub fn add_list_to_params(list: &GList) -> ParamInput {
    match &list.data {
        ListData::Array(v) => ParamInput::Span(v.clone()),
        ListData::Single(v) => ParamInput::Single(v.clone()),
    }
}

/// Per-element execution: element `i` of each input is `list[i % size]`
/// (empty/missing list -> default), singles broadcast, fields pre-evaluated.
/// First error aborts and is reported.
pub fn execute_individual<F>(
    output_size: i64,
    inputs: &[SocketValue],
    input_types: &[ElemType],
    output_count: usize,
    mut eval_one: F,
) -> Result<Vec<Vec<Value>>, String>
where
    F: FnMut(&[Value]) -> Result<Vec<Value>, String>,
{
    let fields_as_lists: Vec<Option<GList>> = inputs
        .iter()
        .map(|v| match v {
            SocketValue::Field(values, ty) => {
                Some(evaluate_field_to_list(|i| values[i as usize].clone(), *ty, output_size))
            }
            _ => None,
        })
        .collect();
    let mut outputs: Vec<Vec<Value>> = vec![Vec::new(); output_count];
    for iter_i in 0..output_size.max(0) {
        let mut elem_inputs = Vec::with_capacity(inputs.len());
        for (i, input) in inputs.iter().enumerate() {
            let ty = input_types[i];
            let value = match input {
                SocketValue::Single(v) => v.clone(),
                SocketValue::List(list) => list_elem(list.as_ref(), iter_i, ty),
                SocketValue::Field(..) => {
                    list_elem(fields_as_lists[i].as_ref(), iter_i, ty)
                }
            };
            elem_inputs.push(value);
        }
        let result = eval_one(&elem_inputs)?;
        for (o, v) in result.into_iter().enumerate().take(output_count) {
            outputs[o].push(v);
        }
    }
    Ok(outputs)
}

fn list_elem(list: Option<&GList>, iter_i: i64, ty: ElemType) -> Value {
    match list {
        Some(l) if l.size > 0 => {
            let v = l.get(iter_i % l.size).unwrap_or_else(|| ty.default_value());
            match v {
                // Variant elements unwrap to the contained single value.
                Value::Variant(inner) if ty != ElemType::Variant => *inner,
                other => other,
            }
        }
        _ => ty.default_value(),
    }
}

/// Main entry: if any list element type mismatches the parameter type, fall
/// back to per-element execution; otherwise broadcast all lists to the max
/// size (repeating shorter ones) and evaluate once per index over the mask.
pub fn execute_multi_function_on_value_variant_list<F>(
    inputs: &[SocketValue],
    input_types: &[ElemType],
    output_types: &[ElemType],
    eval_one: F,
) -> Result<Vec<GList>, String>
where
    F: FnMut(&[Value]) -> Result<Vec<Value>, String>,
{
    let mut max_size: i64 = 0;
    let mut evaluate_individual_flag = false;
    for (i, input) in inputs.iter().enumerate() {
        if let SocketValue::List(Some(list)) = input {
            max_size = max_size.max(list.size);
            if list.elem_type != input_types[i] {
                evaluate_individual_flag = true;
            }
        }
    }
    let _ = evaluate_individual_flag; // both paths share the element logic here
    let rows = execute_individual(max_size, inputs, input_types, output_types.len(), eval_one)?;
    Ok(rows
        .into_iter()
        .enumerate()
        .map(|(i, values)| GList::from_array(values, output_types[i]))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_list_tiles() {
        let l = GList::from_array(vec![Value::Int(1), Value::Int(2)], ElemType::Int);
        let r = create_repeated_list(l, 5);
        assert_eq!(r.size, 5);
        assert_eq!(r.get(4), Some(Value::Int(1)));
        let s = create_repeated_list(GList::single(Value::Int(9), 1), 4);
        assert_eq!(s.get(3), Some(Value::Int(9)));
        assert!(matches!(s.data, ListData::Single(_)));
    }
    #[test]
    fn broadcast_and_wrap() {
        let inputs = vec![
            SocketValue::List(Some(GList::from_array(
                vec![Value::Float(1.0), Value::Float(2.0)],
                ElemType::Float,
            ))),
            SocketValue::Single(Value::Float(10.0)),
        ];
        let out = execute_multi_function_on_value_variant_list(
            &inputs,
            &[ElemType::Float, ElemType::Float],
            &[ElemType::Float],
            |v| match (&v[0], &v[1]) {
                (Value::Float(a), Value::Float(b)) => Ok(vec![Value::Float(a + b)]),
                _ => Err("type".into()),
            },
        )
        .unwrap();
        assert_eq!(out[0].size, 2);
        assert_eq!(out[0].get(1), Some(Value::Float(12.0)));
    }
    #[test]
    fn empty_list_defaults_and_error_aborts() {
        let inputs = vec![SocketValue::List(Some(GList::from_array(vec![], ElemType::Float)))];
        let out = execute_individual(2, &inputs, &[ElemType::Float], 1, |v| Ok(vec![v[0].clone()]))
            .unwrap();
        assert_eq!(out[0], vec![Value::Float(0.0), Value::Float(0.0)]);
        let err = execute_individual(1, &inputs, &[ElemType::Float], 1, |_| Err("boom".into()));
        assert_eq!(err, Err("boom".to_string()));
    }
    #[test]
    fn sample_index_and_context() {
        let f = SampleIndexFunction::new(GList::single(Value::Int(7), 3));
        assert_eq!(f.call(&[0, 9]), vec![Value::Int(7), Value::Int(0)]);
        assert_eq!(list_field_context_values(true, &[1]), Some(vec![1]));
        assert_eq!(list_field_context_values(false, &[1]), None);
    }
}
