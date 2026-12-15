//! Rust port of upstream Blender file `source/blender/functions/tests/FN_field_test.cc`.
//! Field tests: constants, index input, operations, multiple outputs, ignored output, varray destinations.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/tests/FN_field_test.cc";
pub const ORIGINAL_LINES: u32 = 306;
pub const STATUS: &str = "written-partial: gtest cases recreated as Rust tests over a simplified field tree";

use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Str(String) }
impl Value {
    pub fn as_int(&self) -> i32 {
        match self { Value::Int(v) => *v, _ => panic!("not int") }
    }
}

/// Operation: inputs are fields; the closure writes all output arrays
/// (params = inputs then outputs). Output fields select by index.
pub type OpFn = Rc<dyn Fn(&[i64], &mut [Vec<Value>])>;

#[derive(Clone)]
pub enum Field {
    Constant(Value),
    IndexInput,
    Operation { function: OpFn, inputs: Vec<Field>, output_index: usize, output_count: usize },
}
impl Field {
    pub fn constant_int(value: i32) -> Self { Field::Constant(Value::Int(value)) }
    pub fn index() -> Self { Field::IndexInput }
    pub fn operation(function: OpFn, inputs: Vec<Field>, output_count: usize) -> Vec<Field> {
        (0..output_count).map(|output_index| Field::Operation {
            function: function.clone(), inputs: inputs.clone(), output_index, output_count,
        }).collect()
    }
    fn evaluate(&self, mask: &[i64], array_size: usize, counter: &Cell<usize>) -> Vec<Value> {
        match self {
            Field::Constant(value) => vec![value.clone(); array_size],
            Field::IndexInput => (0..array_size).map(|i| Value::Int(i as i32)).collect(),
            Field::Operation { function, inputs, output_index, output_count } => {
                counter.set(counter.get() + 1);
                let mut params: Vec<Vec<Value>> = inputs.iter()
                    .map(|input| input.evaluate(mask, array_size, counter)).collect();
                for _ in 0..*output_count {
                    params.push(vec![Value::Int(0); array_size]);
                }
                function(mask, &mut params);
                params[inputs.len() + output_index].clone()
            }
        }
    }
}

pub struct FieldEvaluator {
    mask: Vec<i64>,
    fields: Vec<Field>,
    destinations: Vec<Option<Vec<Value>>>,
    evaluated: Vec<Vec<Value>>,
    pub operation_evaluations: Cell<usize>,
}
impl FieldEvaluator {
    pub fn new(mask: Vec<i64>) -> Self {
        Self { mask, fields: Vec::new(), destinations: Vec::new(),
            evaluated: Vec::new(), operation_evaluations: Cell::new(0) }
    }
    pub fn for_size(size: i64) -> Self { Self::new((0..size).collect()) }
    pub fn add(&mut self, field: Field) -> usize {
        self.fields.push(field);
        self.destinations.push(None);
        self.fields.len() - 1
    }
    pub fn add_with_destination(&mut self, field: Field, destination: Vec<Value>) -> usize {
        self.fields.push(field);
        self.destinations.push(Some(destination));
        self.fields.len() - 1
    }
    pub fn evaluate(&mut self) {
        let array_size = self.mask.iter().max()
            .map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
        self.evaluated = self.fields.iter()
            .map(|field| field.evaluate(&self.mask, array_size, &self.operation_evaluations))
            .collect();
        for (index, destination) in self.destinations.iter_mut().enumerate() {
            if let Some(destination) = destination {
                for &i in &self.mask {
                    destination[i as usize] = self.evaluated[index][i as usize].clone();
                }
            }
        }
    }
    pub fn get_evaluated(&self, index: usize) -> &[Value] { &self.evaluated[index] }
    pub fn take_destination(&mut self, index: usize) -> Vec<Value> {
        self.destinations[index].take().expect("destination")
    }
}

fn add_op() -> OpFn {
    Rc::new(|mask, params| {
        for &i in mask {
            let result = params[0][i as usize].as_int() + params[1][i as usize].as_int();
            params[2][i as usize] = Value::Int(result);
        }
    })
}
fn double_op() -> OpFn {
    Rc::new(|mask, params| {
        for &i in mask {
            params[1][i as usize] = Value::Int(params[0][i as usize].as_int() * 2);
        }
    })
}
fn ints(values: &[Value]) -> Vec<i32> { values.iter().map(|v| v.as_int()).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_function() {
        let mut evaluator = FieldEvaluator::for_size(4);
        let index = evaluator.add_with_destination(
            Field::constant_int(10), vec![Value::Int(0); 4]);
        evaluator.evaluate();
        assert_eq!(ints(&evaluator.take_destination(index)), vec![10, 10, 10, 10]);
    }
    #[test]
    fn varray_input() {
        let mut evaluator = FieldEvaluator::for_size(4);
        let index = evaluator.add_with_destination(Field::index(), vec![Value::Int(0); 4]);
        evaluator.evaluate();
        assert_eq!(ints(&evaluator.take_destination(index)), vec![0, 1, 2, 3]);

        let mut evaluator = FieldEvaluator::new(vec![2, 4, 6, 8]);
        let index = evaluator.add_with_destination(Field::index(), vec![Value::Int(0); 10]);
        evaluator.evaluate();
        let result = evaluator.take_destination(index);
        assert_eq!(result[2], Value::Int(2));
        assert_eq!(result[8], Value::Int(8));
    }
    #[test]
    fn varray_input_multiple_outputs() {
        let mut evaluator = FieldEvaluator::new(vec![2, 4, 6, 8]);
        let first = evaluator.add_with_destination(Field::index(), vec![Value::Int(0); 10]);
        let second = evaluator.add_with_destination(Field::index(), vec![Value::Int(0); 10]);
        evaluator.evaluate();
        assert_eq!(evaluator.take_destination(first)[6], Value::Int(6));
        assert_eq!(evaluator.take_destination(second)[8], Value::Int(8));
    }
    #[test]
    fn input_and_function() {
        // index * 2 over even indices: 4, 8, 12, 16.
        let field = Field::operation(double_op(), vec![Field::index()], 1).remove(0);
        let mut evaluator = FieldEvaluator::new(vec![2, 4, 6, 8]);
        let index = evaluator.add_with_destination(field, vec![Value::Int(0); 10]);
        evaluator.evaluate();
        let result = evaluator.take_destination(index);
        assert_eq!([result[2].as_int(), result[4].as_int(), result[6].as_int(), result[8].as_int()],
            [4, 8, 12, 16]);
    }
    #[test]
    fn two_functions() {
        // (index * 2) + 10: 14, 18, 22, 26.
        let doubled = Field::operation(double_op(), vec![Field::index()], 1).remove(0);
        let field = Field::operation(add_op(),
            vec![doubled, Field::constant_int(10)], 1).remove(0);
        let mut evaluator = FieldEvaluator::new(vec![2, 4, 6, 8]);
        let index = evaluator.add_with_destination(field, vec![Value::Int(0); 10]);
        evaluator.evaluate();
        let result = evaluator.take_destination(index);
        assert_eq!([result[2].as_int(), result[4].as_int(), result[6].as_int(), result[8].as_int()],
            [14, 18, 22, 26]);
    }
    #[test]
    fn function_two_outputs() {
        // Outputs: index*2 and index*2+10.
        let outputs = Field::operation(Rc::new(|mask, params| {
            for &i in mask {
                let v = params[0][i as usize].as_int();
                params[1][i as usize] = Value::Int(v * 2);
                params[2][i as usize] = Value::Int(v * 2 + 10);
            }
        }), vec![Field::index()], 2);
        let mut evaluator = FieldEvaluator::new(vec![2, 4, 6, 8]);
        let first = evaluator.add(outputs[0].clone());
        let second = evaluator.add(outputs[1].clone());
        evaluator.evaluate();
        assert_eq!(evaluator.get_evaluated(first)[8], Value::Int(16));
        assert_eq!(evaluator.get_evaluated(second)[8], Value::Int(26));
    }
    #[test]
    fn same_field_twice() {
        let field = Field::constant_int(10);
        let mut evaluator = FieldEvaluator::for_size(2);
        let first = evaluator.add(field.clone());
        let second = evaluator.add(field);
        evaluator.evaluate();
        assert_eq!(evaluator.get_evaluated(first)[0], Value::Int(10));
        assert_eq!(evaluator.get_evaluated(second)[1], Value::Int(10));
    }
    #[test]
    fn ignored_output() {
        // Second output is never requested; first still evaluates to 5.
        let outputs = Field::operation(Rc::new(|mask, params| {
            for &i in mask {
                params[0][i as usize] = Value::Int(5);
                params[1][i as usize] = Value::Str("hello".into());
            }
        }), vec![], 2);
        let mut evaluator = FieldEvaluator::for_size(4);
        let index = evaluator.add(outputs[0].clone());
        evaluator.evaluate();
        assert_eq!(evaluator.get_evaluated(index)[0], Value::Int(5));
        assert_eq!(evaluator.get_evaluated(index)[3], Value::Int(5));
    }
    #[test]
    fn evaluate_with_varray_ptr() {
        let mut evaluator = FieldEvaluator::for_size(2);
        let first = evaluator.add(Field::constant_int(10));
        let second = evaluator.add(Field::constant_int(20));
        evaluator.evaluate();
        assert_eq!(evaluator.get_evaluated(first).len(), 2);
        assert_eq!(evaluator.get_evaluated(first)[1], Value::Int(10));
        assert_eq!(evaluator.get_evaluated(second)[0], Value::Int(20));
    }
}
