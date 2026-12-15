//! Utilities for actually executing a lazy function: a basic `Params`
//! backed by plain value slots, a remapping wrapper for nested functions
//! handling a subset of inputs/outputs, and an eager execution helper
//! for callers (mainly tests) that know all inputs up front.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_lazy_function_execute.hh";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str =
    "written-partial: variadic tuple eager API becomes value vectors plus typed helpers";

/// Stand-in for the runtime type descriptor (`CPPType` upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CppType {
    pub name: &'static str,
    pub size: usize,
    pub alignment: usize,
    type_id: TypeId,
}
impl CppType {
    pub fn of<T: 'static>() -> Self {
        Self { name: std::any::type_name::<T>(), size: std::mem::size_of::<T>(),
               alignment: std::mem::align_of::<T>(), type_id: TypeId::of::<T>() }
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ValueUsage { Used, Maybe, Unused }

pub trait UserData: Send + Sync { fn as_any(&self) -> &dyn Any; }
pub trait LocalUserData { fn as_any(&self) -> &dyn Any; }

/// Execution context: per-function storage plus user data.
pub struct Context {
    storage: RefCell<Option<Box<dyn Any>>>,
    pub user_data: Option<Arc<dyn UserData>>,
    pub local_user_data: Option<Box<dyn LocalUserData>>,
}
impl Context {
    pub fn new(storage: Option<Box<dyn Any>>,
               user_data: Option<Arc<dyn UserData>>,
               local_user_data: Option<Box<dyn LocalUserData>>) -> Self {
        Self { storage: RefCell::new(storage), user_data, local_user_data }
    }
    pub fn take_storage(&self) -> Option<Box<dyn Any>> {
        self.storage.borrow_mut().take()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
    pub usage: ValueUsage,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub debug_name: &'static str,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
}
impl Signature {
    pub fn new(debug_name: &'static str, inputs: Vec<Input>, outputs: Vec<Output>) -> Self {
        Self { debug_name, inputs, outputs }
    }
}

/// Calling convention surface used by the params implementations here.
pub trait Params {
    fn signature(&self) -> &Signature;
    fn try_get_input_data_ptr_impl(&self, index: usize) -> Option<&dyn Any>;
    fn try_get_input_data_ptr_or_request_impl(&mut self, index: usize) -> Option<&dyn Any>;
    fn set_output_impl(&mut self, index: usize, value: Box<dyn Any>);
    fn output_was_set_impl(&self, index: usize) -> bool;
    fn get_output_usage_impl(&self, index: usize) -> ValueUsage;
    fn set_input_unused_impl(&mut self, index: usize);
    fn try_enable_multi_threading_impl(&mut self) -> bool { false }

    fn try_get_input_data_ptr(&self, index: usize) -> Option<&dyn Any> {
        assert!(index < self.signature().inputs.len());
        self.try_get_input_data_ptr_impl(index)
    }
    fn try_get_input_data_ptr_or_request(&mut self, index: usize) -> Option<&dyn Any> {
        assert!(index < self.signature().inputs.len());
        self.try_get_input_data_ptr_or_request_impl(index)
    }
    fn output_set(&mut self, index: usize, value: Box<dyn Any>) {
        assert!(index < self.signature().outputs.len());
        self.set_output_impl(index, value);
    }
    fn output_was_set(&self, index: usize) -> bool {
        assert!(index < self.signature().outputs.len());
        self.output_was_set_impl(index)
    }
    fn get_output_usage(&self, index: usize) -> ValueUsage {
        assert!(index < self.signature().outputs.len());
        self.get_output_usage_impl(index)
    }
    fn set_input_unused(&mut self, index: usize) {
        assert!(index < self.signature().inputs.len());
        self.set_input_unused_impl(index);
    }
    fn try_enable_multi_threading(&mut self) -> bool {
        self.try_enable_multi_threading_impl()
    }
}

/// Typed helpers over [`Params`], separate to keep it object-safe.
pub trait ParamsExt: Params {
    fn try_get_input<T: 'static>(&self, index: usize) -> Option<&T> {
        self.try_get_input_data_ptr(index)?.downcast_ref::<T>()
    }
    fn get_input<T: 'static>(&self, index: usize) -> &T {
        self.try_get_input::<T>(index).expect("required input is not available")
    }
    fn extract_input<T: Clone + 'static>(&mut self, index: usize) -> T {
        self.get_input::<T>(index).clone()
    }
    fn set_output<T: 'static>(&mut self, index: usize, value: T) {
        self.output_set(index, Box::new(value));
    }
}
impl<P: Params + ?Sized> ParamsExt for P {}

/// Stand-in lazy function interface.
pub trait LazyFunction {
    fn signature(&self) -> &Signature;
    fn init_storage(&self) -> Option<Box<dyn Any>> { None }
    fn destruct_storage(&self, storage: Option<Box<dyn Any>>) { drop(storage); }
    fn execute(&self, params: &mut dyn Params, context: &Context) {
        self.execute_impl(params, context);
    }
    fn execute_impl(&self, params: &mut dyn Params, context: &Context);
}

/// Most basic `Params`: plain slots for input/output values plus usage
/// bookkeeping. Retrieval policy is entirely the caller's: whatever is
/// in the input slots is what the function sees.
pub struct BasicParams {
    signature: Signature,
    inputs: Vec<Option<Box<dyn Any>>>,
    outputs: Vec<Option<Box<dyn Any>>>,
    input_usages: Vec<Option<ValueUsage>>,
    output_usages: Vec<ValueUsage>,
    set_outputs: Vec<bool>,
    requested_inputs: Vec<bool>,
    multi_threading_enabled: bool,
}

impl BasicParams {
    pub fn new(signature: Signature,
               inputs: Vec<Option<Box<dyn Any>>>,
               outputs: Vec<Option<Box<dyn Any>>>,
               input_usages: Vec<Option<ValueUsage>>,
               output_usages: Vec<ValueUsage>,
               set_outputs: Vec<bool>) -> Self {
        assert_eq!(inputs.len(), signature.inputs.len(), "input slot count mismatch");
        assert_eq!(outputs.len(), signature.outputs.len(), "output slot count mismatch");
        assert_eq!(input_usages.len(), signature.inputs.len());
        assert_eq!(output_usages.len(), signature.outputs.len());
        assert_eq!(set_outputs.len(), signature.outputs.len());
        let requested_inputs = vec![false; signature.inputs.len()];
        Self { signature, inputs, outputs, input_usages, output_usages,
               set_outputs, requested_inputs, multi_threading_enabled: false }
    }

    /// Convenience constructor: all outputs unused-yet and `Used`.
    pub fn with_inputs(signature: Signature,
                       inputs: Vec<Option<Box<dyn Any>>>) -> Self {
        let input_usages = signature.inputs.iter().map(|i| Some(i.usage)).collect();
        let output_usages = vec![ValueUsage::Used; signature.outputs.len()];
        let outputs = (0..signature.outputs.len()).map(|_| None).collect();
        let set_outputs = vec![false; signature.outputs.len()];
        Self::new(signature, inputs, outputs, input_usages, output_usages, set_outputs)
    }

    pub fn input_usages(&self) -> &[Option<ValueUsage>] { &self.input_usages }
    pub fn requested_inputs(&self) -> &[bool] { &self.requested_inputs }
    pub fn set_outputs(&self) -> &[bool] { &self.set_outputs }
    pub fn multi_threading_enabled(&self) -> bool { self.multi_threading_enabled }
    /// Fill in an input slot (e.g. after it was requested).
    pub fn provide_input(&mut self, index: usize, value: Box<dyn Any>) {
        self.inputs[index] = Some(value);
    }
    pub fn take_outputs(self) -> Vec<Option<Box<dyn Any>>> { self.outputs }
    pub fn outputs(&self) -> &[Option<Box<dyn Any>>] { &self.outputs }
}

impl Params for BasicParams {
    fn signature(&self) -> &Signature { &self.signature }
    fn try_get_input_data_ptr_impl(&self, index: usize) -> Option<&dyn Any> {
        self.inputs[index].as_deref()
    }
    fn try_get_input_data_ptr_or_request_impl(&mut self, index: usize) -> Option<&dyn Any> {
        self.requested_inputs[index] = true;
        self.inputs[index].as_deref()
    }
    fn set_output_impl(&mut self, index: usize, value: Box<dyn Any>) {
        self.outputs[index] = Some(value);
        self.set_outputs[index] = true;
    }
    fn output_was_set_impl(&self, index: usize) -> bool { self.set_outputs[index] }
    fn get_output_usage_impl(&self, index: usize) -> ValueUsage {
        self.output_usages[index]
    }
    fn set_input_unused_impl(&mut self, index: usize) {
        assert_ne!(self.input_usages[index], Some(ValueUsage::Used),
                   "a statically used input cannot become unused");
        self.input_usages[index] = Some(ValueUsage::Unused);
    }
    fn try_enable_multi_threading_impl(&mut self) -> bool {
        self.multi_threading_enabled = true;
        true
    }
}

/// Wraps another `Params`, forwarding a subset of its inputs/outputs
/// through index maps. Used when a lazy function internally contains
/// another that handles only some of the sockets.
pub struct RemappedParams<'a> {
    signature: Signature,
    base_params: &'a mut dyn Params,
    input_map: Vec<usize>,
    output_map: Vec<usize>,
    multi_threading_enabled: &'a mut bool,
}

impl<'a> RemappedParams<'a> {
    pub fn new(signature: Signature,
               base_params: &'a mut dyn Params,
               input_map: Vec<usize>,
               output_map: Vec<usize>,
               multi_threading_enabled: &'a mut bool) -> Self {
        assert_eq!(input_map.len(), signature.inputs.len());
        assert_eq!(output_map.len(), signature.outputs.len());
        Self { signature, base_params, input_map, output_map, multi_threading_enabled }
    }
    pub fn input_map(&self) -> &[usize] { &self.input_map }
    pub fn output_map(&self) -> &[usize] { &self.output_map }
}

impl Params for RemappedParams<'_> {
    fn signature(&self) -> &Signature { &self.signature }
    fn try_get_input_data_ptr_impl(&self, index: usize) -> Option<&dyn Any> {
        self.base_params.try_get_input_data_ptr(self.input_map[index])
    }
    fn try_get_input_data_ptr_or_request_impl(&mut self, index: usize) -> Option<&dyn Any> {
        let mapped = self.input_map[index];
        // Request through the base, then read back via the shared path.
        let available = self.base_params
            .try_get_input_data_ptr_or_request(mapped).is_some();
        if available { self.base_params.try_get_input_data_ptr(mapped) } else { None }
    }
    fn set_output_impl(&mut self, index: usize, value: Box<dyn Any>) {
        let mapped = self.output_map[index];
        self.base_params.output_set(mapped, value);
    }
    fn output_was_set_impl(&self, index: usize) -> bool {
        self.base_params.output_was_set(self.output_map[index])
    }
    fn get_output_usage_impl(&self, index: usize) -> ValueUsage {
        self.base_params.get_output_usage(self.output_map[index])
    }
    fn set_input_unused_impl(&mut self, index: usize) {
        let mapped = self.input_map[index];
        self.base_params.set_input_unused(mapped);
    }
    fn try_enable_multi_threading_impl(&mut self) -> bool {
        let success = self.base_params.try_enable_multi_threading();
        if success { *self.multi_threading_enabled = true; }
        success
    }
}

pub mod detail {
    use super::*;

    /// Core of the eager executor: build params from the provided values,
    /// run the function once, verify every output was produced.
    pub fn execute_lazy_function_eagerly_impl(
        function: &dyn LazyFunction,
        user_data: Option<Arc<dyn UserData>>,
        local_user_data: Option<Box<dyn LocalUserData>>,
        inputs: Vec<Box<dyn Any>>,
    ) -> Vec<Box<dyn Any>> {
        let signature = function.signature().clone();
        assert_eq!(inputs.len(), signature.inputs.len(), "input count mismatch");
        let input_slots: Vec<Option<Box<dyn Any>>> =
            inputs.into_iter().map(Some).collect();
        let mut params = BasicParams::with_inputs(signature, input_slots);
        let context = Context::new(function.init_storage(), user_data, local_user_data);
        function.execute(&mut params, &context);
        function.destruct_storage(context.take_storage());
        assert!(params.set_outputs().iter().all(|&set| set),
                "eager execution must produce every output");
        params.take_outputs().into_iter()
            .map(|output| output.expect("output was set")).collect()
    }
}

/// Execute a lazy function with all inputs provided and all outputs
/// demanded, without any laziness. Returns the output values in order.
pub fn execute_lazy_function_eagerly(
    function: &dyn LazyFunction,
    user_data: Option<Arc<dyn UserData>>,
    local_user_data: Option<Box<dyn LocalUserData>>,
    inputs: Vec<Box<dyn Any>>,
) -> Vec<Box<dyn Any>> {
    detail::execute_lazy_function_eagerly_impl(function, user_data, local_user_data, inputs)
}

/// Typed eager execution for one input and one output.
pub fn execute_eagerly_1_1<I: 'static, O: 'static>(
    function: &dyn LazyFunction, input: I) -> O {
    let mut outputs = execute_lazy_function_eagerly(
        function, None, None, vec![Box::new(input)]);
    *outputs.remove(0).downcast::<O>().expect("output type mismatch")
}

/// Typed eager execution for two inputs and one output.
pub fn execute_eagerly_2_1<A: 'static, B: 'static, O: 'static>(
    function: &dyn LazyFunction, a: A, b: B) -> O {
    let mut outputs = execute_lazy_function_eagerly(
        function, None, None, vec![Box::new(a), Box::new(b)]);
    *outputs.remove(0).downcast::<O>().expect("output type mismatch")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Add { signature: Signature }
    impl Add {
        fn new() -> Self {
            Self { signature: Signature::new("Add",
                vec![Input { debug_name: "A", cpp_type: CppType::of::<i32>(),
                             usage: ValueUsage::Used },
                     Input { debug_name: "B", cpp_type: CppType::of::<i32>(),
                             usage: ValueUsage::Used }],
                vec![Output { debug_name: "Value", cpp_type: CppType::of::<i32>() }]) }
        }
    }
    impl LazyFunction for Add {
        fn signature(&self) -> &Signature { &self.signature }
        fn execute_impl(&self, params: &mut dyn Params, _context: &Context) {
            let a = params.extract_input::<i32>(0);
            let b = params.extract_input::<i32>(1);
            params.set_output(0, a + b);
        }
    }

    #[test]
    fn eager_execution() {
        let add = Add::new();
        assert_eq!(execute_eagerly_2_1::<i32, i32, i32>(&add, 20, 22), 42);
    }

    #[test]
    fn basic_params_bookkeeping() {
        let add = Add::new();
        let mut params = BasicParams::with_inputs(add.signature.clone(),
            vec![Some(Box::new(1i32)), None]);
        assert!(params.try_get_input_data_ptr_or_request(1).is_none());
        assert_eq!(params.requested_inputs(), &[false, true]);
        params.provide_input(1, Box::new(2i32));
        assert_eq!(params.get_input::<i32>(1), &2);
        assert!(params.try_enable_multi_threading());
        assert!(params.multi_threading_enabled());
    }

    #[test]
    fn remapped_params_forward_subset() {
        // Outer function has 3 inputs / 2 outputs; inner Add uses inputs
        // 2 and 0 and writes output 1.
        let outer_signature = Signature::new("Outer",
            (0..3).map(|_| Input { debug_name: "In", cpp_type: CppType::of::<i32>(),
                                   usage: ValueUsage::Maybe }).collect(),
            (0..2).map(|_| Output { debug_name: "Out",
                                    cpp_type: CppType::of::<i32>() }).collect());
        let mut base = BasicParams::with_inputs(outer_signature,
            vec![Some(Box::new(10i32)), Some(Box::new(99i32)), Some(Box::new(32i32))]);
        let add = Add::new();
        let mut multi_threading = false;
        {
            let mut remapped = RemappedParams::new(
                add.signature.clone(), &mut base, vec![2, 0], vec![1],
                &mut multi_threading);
            add.execute(&mut remapped, &Context::new(None, None, None));
            assert!(remapped.output_was_set(0));
            assert_eq!(remapped.get_output_usage(0), ValueUsage::Used);
        }
        assert!(base.output_was_set(1));
        assert!(!base.output_was_set(0));
        assert_eq!(base.outputs()[1].as_ref().unwrap().downcast_ref::<i32>(),
                   Some(&42));
    }
}
