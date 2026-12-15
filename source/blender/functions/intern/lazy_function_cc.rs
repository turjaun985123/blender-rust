//! Rust port of upstream Blender file `source/blender/functions/intern/lazy_function.cc`.
//! Lazy-function defaults: names, storage, output dependencies, input availability.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/lazy_function.cc";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: untyped storage pointers replaced by Box<dyn Any>; profiling scope omitted";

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

pub trait LazyFunction {
    fn debug_name(&self) -> &str { "unknown" }
    fn inputs(&self) -> &[Input];
    fn outputs(&self) -> &[Output];
    fn allow_missing_requested_inputs(&self) -> bool { false }
    fn execute_impl(&self, params: &mut dyn Params, context: &mut Context);

    fn name(&self) -> String { self.debug_name().to_string() }
    fn input_name(&self, index: usize) -> String { self.inputs()[index].debug_name.clone() }
    fn output_name(&self, index: usize) -> String { self.outputs()[index].debug_name.clone() }

    /// Default: no per-execution storage.
    fn init_storage(&self) -> Option<Box<dyn Any>> { None }
    /// Default: storage must be the empty value from `init_storage`.
    fn destruct_storage(&self, storage: Option<Box<dyn Any>>) {
        assert!(storage.is_none(), "default destruct_storage expects no storage");
    }

    /// Default: every output may depend on all inputs.
    fn possible_output_dependencies(&self, _output_index: usize) -> Vec<usize> {
        (0..self.inputs().len()).collect()
    }

    fn always_used_inputs_available(&self, params: &dyn Params) -> bool {
        if self.allow_missing_requested_inputs() { return true; }
        self.inputs().iter().enumerate().all(|(i, input)| {
            input.usage != ValueUsage::Used || params.try_get_input(i).is_some()
        })
    }

    fn execute(&self, params: &mut dyn Params, context: &mut Context) {
        assert!(self.always_used_inputs_available(params),
            "always-used inputs must be available");
        self.execute_impl(params, context);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct TestParams { inputs: Vec<Option<Value>>, outputs: Vec<Option<Value>>, set: Vec<bool> }
    impl Params for TestParams {
        fn try_get_input(&self, index: usize) -> Option<&Value> { self.inputs[index].as_ref() }
        fn try_get_input_or_request(&mut self, index: usize) -> Option<&Value> { self.inputs[index].as_ref() }
        fn get_output_mut(&mut self, index: usize) -> &mut Option<Value> { &mut self.outputs[index] }
        fn output_set(&mut self, index: usize) { self.set[index] = true; }
        fn output_was_set(&self, index: usize) -> bool { self.set[index] }
        fn get_output_usage(&self, _index: usize) -> ValueUsage { ValueUsage::Used }
        fn set_input_unused(&mut self, _index: usize) {}
    }
    struct Add { inputs: Vec<Input>, outputs: Vec<Output> }
    impl LazyFunction for Add {
        fn debug_name(&self) -> &str { "Add" }
        fn inputs(&self) -> &[Input] { &self.inputs }
        fn outputs(&self) -> &[Output] { &self.outputs }
        fn execute_impl(&self, params: &mut dyn Params, _context: &mut Context) {
            let a = match params.get_input(0) { Value::Int(v) => *v, _ => unreachable!() };
            let b = match params.get_input(1) { Value::Int(v) => *v, _ => unreachable!() };
            params.set_output(0, Value::Int(a + b));
        }
    }
    #[test]
    fn defaults_and_execute() {
        let f = Add {
            inputs: vec![Input::new("A", "int"), Input::with_usage("B", "int", ValueUsage::Maybe)],
            outputs: vec![Output::new("Result", "int")],
        };
        assert_eq!(f.name(), "Add");
        assert_eq!(f.input_name(1), "B");
        assert_eq!(f.output_name(0), "Result");
        assert_eq!(f.possible_output_dependencies(0), vec![0, 1]);
        assert!(f.init_storage().is_none());
        f.destruct_storage(None);
        let mut params = TestParams {
            inputs: vec![Some(Value::Int(2)), Some(Value::Int(3))],
            outputs: vec![None], set: vec![false],
        };
        assert!(f.always_used_inputs_available(&params));
        f.execute(&mut params, &mut Context::new(None));
        assert_eq!(params.outputs[0], Some(Value::Int(5)));
        assert!(params.output_was_set(0));
        assert!(!params.try_enable_multi_threading());
        let missing = TestParams { inputs: vec![None, None], outputs: vec![None], set: vec![false] };
        assert!(!f.always_used_inputs_available(&missing));
    }
}
