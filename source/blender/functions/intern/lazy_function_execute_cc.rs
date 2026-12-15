//! Rust port of upstream Blender file `source/blender/functions/intern/lazy_function_execute.cc`.
//! Basic and remapped parameter access, plus eager execution.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/lazy_function_execute.cc";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written-partial: untyped pointers replaced by Option<Value> slots";

use std::any::Any;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Str(String) }

/// How certainly a value will be used. Order verified upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueUsage { Used = 0, Maybe = 1, Unused = 2 }

#[derive(Clone, Debug)]
pub struct Input {
    pub debug_name: String,
    pub type_name: String,
    pub usage: ValueUsage,
}
impl Input {
    pub fn new(debug_name: &str, type_name: &str) -> Self {
        Self { debug_name: debug_name.into(), type_name: type_name.into(), usage: ValueUsage::Used }
    }
    pub fn with_usage(debug_name: &str, type_name: &str, usage: ValueUsage) -> Self {
        Self { debug_name: debug_name.into(), type_name: type_name.into(), usage }
    }
}
#[derive(Clone, Debug)]
pub struct Output {
    pub debug_name: String,
    pub type_name: String,
}
impl Output {
    pub fn new(debug_name: &str, type_name: &str) -> Self {
        Self { debug_name: debug_name.into(), type_name: type_name.into() }
    }
}

pub struct Context {
    pub storage: Option<Box<dyn Any>>,
    pub user_data: Option<Box<dyn Any>>,
    pub local_user_data: Option<Box<dyn Any>>,
}
impl Context {
    pub fn new(storage: Option<Box<dyn Any>>) -> Self {
        Self { storage, user_data: None, local_user_data: None }
    }
}

/// Access to inputs/outputs during execution. Returning `None` from a
/// try-get means the value is not available yet; the or-request variant
/// additionally marks it as needed so the caller computes it and calls
/// the function again.
pub trait Params {
    fn try_get_input(&self, index: usize) -> Option<&Value>;
    fn try_get_input_or_request(&mut self, index: usize) -> Option<&Value>;
    fn get_output_mut(&mut self, index: usize) -> &mut Option<Value>;
    fn output_set(&mut self, index: usize);
    fn output_was_set(&self, index: usize) -> bool;
    fn get_output_usage(&self, index: usize) -> ValueUsage;
    fn set_input_unused(&mut self, index: usize);
    /// Default: multi-threading cannot be enabled.
    fn try_enable_multi_threading(&mut self) -> bool { false }

    fn get_input(&self, index: usize) -> &Value {
        self.try_get_input(index).expect("input not available")
    }
    fn extract_input(&mut self, index: usize) -> Value {
        self.get_input(index).clone()
    }
    fn set_output(&mut self, index: usize, value: Value) {
        *self.get_output_mut(index) = Some(value);
        self.output_set(index);
    }
}

use std::cell::Cell;
use std::rc::Rc;

/// Parameters backed directly by input/output slots. Requesting a
/// missing input records that it is used; marking an input unused
/// records the opposite.
pub struct BasicParams {
    inputs: Vec<Option<Value>>,
    outputs: Vec<Option<Value>>,
    input_usages: Vec<Option<ValueUsage>>,
    output_usages: Vec<ValueUsage>,
    set_outputs: Vec<bool>,
}
impl BasicParams {
    pub fn new(inputs: Vec<Option<Value>>, output_count: usize) -> Self {
        let input_count = inputs.len();
        Self {
            inputs,
            outputs: vec![None; output_count],
            input_usages: vec![None; input_count],
            output_usages: vec![ValueUsage::Used; output_count],
            set_outputs: vec![false; output_count],
        }
    }
    pub fn with_output_usages(mut self, usages: Vec<ValueUsage>) -> Self {
        self.output_usages = usages;
        self
    }
    pub fn input_usages(&self) -> &[Option<ValueUsage>] { &self.input_usages }
    pub fn into_outputs(self) -> Vec<Option<Value>> { self.outputs }
    pub fn set_outputs(&self) -> &[bool] { &self.set_outputs }
}
impl Params for BasicParams {
    fn try_get_input(&self, index: usize) -> Option<&Value> { self.inputs[index].as_ref() }
    fn try_get_input_or_request(&mut self, index: usize) -> Option<&Value> {
        if self.inputs[index].is_none() {
            self.input_usages[index] = Some(ValueUsage::Used);
        }
        self.inputs[index].as_ref()
    }
    fn get_output_mut(&mut self, index: usize) -> &mut Option<Value> { &mut self.outputs[index] }
    fn output_set(&mut self, index: usize) { self.set_outputs[index] = true; }
    fn output_was_set(&self, index: usize) -> bool { self.set_outputs[index] }
    fn get_output_usage(&self, index: usize) -> ValueUsage { self.output_usages[index] }
    fn set_input_unused(&mut self, index: usize) {
        self.input_usages[index] = Some(ValueUsage::Unused);
    }
    fn try_enable_multi_threading(&mut self) -> bool { true }
}

/// Parameters forwarded to a base params object through index maps,
/// used when a function is embedded in a larger graph.
pub struct RemappedParams {
    base: Box<dyn Params>,
    input_map: Vec<usize>,
    output_map: Vec<usize>,
    multi_threading_enabled: Rc<Cell<bool>>,
}
impl RemappedParams {
    pub fn new(base: Box<dyn Params>, input_map: Vec<usize>, output_map: Vec<usize>,
               multi_threading_enabled: Rc<Cell<bool>>) -> Self {
        Self { base, input_map, output_map, multi_threading_enabled }
    }
    pub fn into_base(self) -> Box<dyn Params> { self.base }
}
impl Params for RemappedParams {
    fn try_get_input(&self, index: usize) -> Option<&Value> {
        self.base.try_get_input(self.input_map[index])
    }
    fn try_get_input_or_request(&mut self, index: usize) -> Option<&Value> {
        let mapped = self.input_map[index];
        self.base.try_get_input_or_request(mapped)
    }
    fn get_output_mut(&mut self, index: usize) -> &mut Option<Value> {
        let mapped = self.output_map[index];
        self.base.get_output_mut(mapped)
    }
    fn output_set(&mut self, index: usize) {
        let mapped = self.output_map[index];
        self.base.output_set(mapped);
    }
    fn output_was_set(&self, index: usize) -> bool {
        self.base.output_was_set(self.output_map[index])
    }
    fn get_output_usage(&self, index: usize) -> ValueUsage {
        self.base.get_output_usage(self.output_map[index])
    }
    fn set_input_unused(&mut self, index: usize) {
        let mapped = self.input_map[index];
        self.base.set_input_unused(mapped);
    }
    fn try_enable_multi_threading(&mut self) -> bool {
        if self.multi_threading_enabled.get() { return true; }
        if self.base.try_enable_multi_threading() {
            self.multi_threading_enabled.set(true);
            return true;
        }
        false
    }
}

/// Minimal lazy-function shape needed for eager execution.
pub trait LazyFunction {
    fn inputs(&self) -> &[Input];
    fn outputs(&self) -> &[Output];
    fn init_storage(&self) -> Option<Box<dyn Any>> { None }
    fn destruct_storage(&self, storage: Option<Box<dyn Any>>) {
        assert!(storage.is_none());
    }
    fn execute(&self, params: &mut dyn Params, context: &mut Context);
}

/// Execute with all inputs provided and all outputs required; asserts
/// every output was set, as upstream.
pub fn execute_lazy_function_eagerly<F: LazyFunction>(
    function: &F,
    inputs: Vec<Value>,
    user_data: Option<Box<dyn Any>>,
    local_user_data: Option<Box<dyn Any>>,
) -> Vec<Value> {
    assert_eq!(function.inputs().len(), inputs.len());
    let mut context = Context {
        storage: function.init_storage(),
        user_data,
        local_user_data,
    };
    let mut params = BasicParams::new(
        inputs.into_iter().map(Some).collect(), function.outputs().len());
    function.execute(&mut params, &mut context);
    function.destruct_storage(context.storage.take());
    assert!(params.set_outputs().iter().all(|set| *set),
        "eager execution must set every output");
    params.into_outputs().into_iter().map(|v| v.expect("output set")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Double { inputs: Vec<Input>, outputs: Vec<Output> }
    impl LazyFunction for Double {
        fn inputs(&self) -> &[Input] { &self.inputs }
        fn outputs(&self) -> &[Output] { &self.outputs }
        fn execute(&self, params: &mut dyn Params, _context: &mut Context) {
            let v = match params.get_input(0) { Value::Int(v) => *v, _ => unreachable!() };
            params.set_output(0, Value::Int(v * 2));
        }
    }
    #[test]
    fn basic_remapped_and_eager() {
        let mut basic = BasicParams::new(vec![None, Some(Value::Int(1))], 1);
        assert!(basic.try_get_input_or_request(0).is_none());
        assert_eq!(basic.input_usages()[0], Some(ValueUsage::Used));
        basic.set_input_unused(1);
        assert_eq!(basic.input_usages()[1], Some(ValueUsage::Unused));
        assert!(basic.try_enable_multi_threading());

        let flag = Rc::new(Cell::new(false));
        let base = BasicParams::new(vec![Some(Value::Int(9)), Some(Value::Int(4))], 2);
        let mut remapped = RemappedParams::new(Box::new(base), vec![1], vec![1], flag.clone());
        assert_eq!(remapped.try_get_input(0), Some(&Value::Int(4)));
        remapped.set_output(0, Value::Int(8));
        assert!(remapped.output_was_set(0));
        assert!(remapped.try_enable_multi_threading());
        assert!(flag.get());

        let f = Double { inputs: vec![Input::new("In", "int")], outputs: vec![Output::new("Out", "int")] };
        let outputs = execute_lazy_function_eagerly(&f, vec![Value::Int(21)], None, None);
        assert_eq!(outputs, vec![Value::Int(42)]);
    }
}
