//! Lazy functions: computations with inputs, outputs and possible side
//! effects where only used outputs must be computed and inputs may be
//! requested on demand. A lazy function can be executed repeatedly, each
//! time advancing until its required outputs are ready (the switch node
//! is the canonical example: request the condition, then one branch).
//! Composition into graphs is handled by the graph headers.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_lazy_function.hh";
pub const ORIGINAL_LINES: u32 = 479;
pub const STATUS: &str =
    "written-partial: raw data pointers become type-erased values; profiling hooks omitted";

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
    pub fn named<T: 'static>(name: &'static str) -> Self {
        Self { name, ..Self::of::<T>() }
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
}

/// Whether a value will be used by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ValueUsage {
    /// Definitely used; must be computed.
    Used,
    /// Unknown; computing it is allowed but may be discarded.
    Maybe,
    /// Definitely not used; any result is discarded.
    Unused,
}

/// Stand-in for shared user data passed through execution.
pub trait UserData: Send + Sync {
    fn as_any(&self) -> &dyn Any;
}
/// Stand-in for thread-local user data.
pub trait LocalUserData {
    fn as_any(&self) -> &dyn Any;
}

/// Passed to a lazy function when it executes. `storage` holds state
/// between repeated executions, created by `init_storage`.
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
    pub fn empty() -> Self { Self::new(None, None, None) }
    /// Run `f` with mutable access to the storage, if present.
    pub fn with_storage<R>(&self, f: impl FnOnce(Option<&mut dyn Any>) -> R) -> R {
        let mut guard = self.storage.borrow_mut();
        match guard.as_mut() {
            Some(storage) => f(Some(storage.as_mut())),
            None => f(None),
        }
    }
    pub fn take_storage(&self) -> Option<Box<dyn Any>> {
        self.storage.borrow_mut().take()
    }
    pub fn has_storage(&self) -> bool { self.storage.borrow().is_some() }
}

/// Debug-build guard ensuring `Params` is only touched from its owning
/// thread unless multi-threading was explicitly enabled.
#[derive(Debug)]
pub struct ThreadGuard {
    main_thread_id: std::thread::ThreadId,
    allow_multi_threading: AtomicBool,
}
impl ThreadGuard {
    pub fn new(allow_multi_threading_initially: bool) -> Self {
        Self { main_thread_id: std::thread::current().id(),
               allow_multi_threading: AtomicBool::new(allow_multi_threading_initially) }
    }
    pub fn assert_valid_thread(&self) {
        if cfg!(debug_assertions) && !self.allow_multi_threading.load(Ordering::Relaxed) {
            assert_eq!(self.main_thread_id, std::thread::current().id(),
                       "Params used from a thread other than its owner");
        }
    }
    pub fn enable_multi_threading(&self) {
        self.allow_multi_threading.store(true, Ordering::Relaxed);
    }
    pub fn multi_threading_allowed(&self) -> bool {
        self.allow_multi_threading.load(Ordering::Relaxed)
    }
}

/// Description of one lazy-function input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
    /// Static usage hint: `Used` promises the value is present at the
    /// first execution, saving a round-trip.
    pub usage: ValueUsage,
}
impl Input {
    pub fn new(debug_name: &'static str, cpp_type: CppType) -> Self {
        Self { debug_name, cpp_type, usage: ValueUsage::Used }
    }
    pub fn with_usage(mut self, usage: ValueUsage) -> Self {
        self.usage = usage;
        self
    }
}

/// Description of one lazy-function output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    pub debug_name: &'static str,
    pub cpp_type: CppType,
}
impl Output {
    pub fn new(debug_name: &'static str, cpp_type: CppType) -> Self {
        Self { debug_name, cpp_type }
    }
}

/// Name plus input/output descriptions of a lazy function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub debug_name: &'static str,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
    /// Allow execution while previously requested inputs are missing.
    pub allow_missing_requested_inputs: bool,
}
impl Signature {
    pub fn new(debug_name: &'static str, inputs: Vec<Input>, outputs: Vec<Output>) -> Self {
        Self { debug_name, inputs, outputs, allow_missing_requested_inputs: false }
    }
}

/// Calling convention for a lazy function: inputs are pulled and outputs
/// pushed through this interface. Implementors provide the `*_impl`
/// methods; the provided wrappers bounds-check and validate the thread,
/// mirroring the upstream split.
pub trait Params {
    fn signature(&self) -> &Signature;
    fn thread_guard(&self) -> Option<&ThreadGuard> { None }

    fn try_get_input_data_ptr_impl(&self, index: usize) -> Option<&dyn Any>;
    fn try_get_input_data_ptr_or_request_impl(&mut self, index: usize) -> Option<&dyn Any>;
    fn set_output_impl(&mut self, index: usize, value: Box<dyn Any>);
    fn output_was_set_impl(&self, index: usize) -> bool;
    fn get_output_usage_impl(&self, index: usize) -> ValueUsage;
    fn set_input_unused_impl(&mut self, index: usize);
    fn try_enable_multi_threading_impl(&mut self) -> bool { false }

    fn assert_valid_thread(&self) {
        if let Some(guard) = self.thread_guard() { guard.assert_valid_thread(); }
    }
    fn check_input_index(&self, index: usize) {
        assert!(index < self.signature().inputs.len(), "input index out of range");
    }
    fn check_output_index(&self, index: usize) {
        assert!(index < self.signature().outputs.len(), "output index out of range");
    }

    /// Input value if already available, else `None`. The value must be
    /// left initialized, though it may be moved out of by typed helpers.
    fn try_get_input_data_ptr(&self, index: usize) -> Option<&dyn Any> {
        self.check_input_index(index);
        self.try_get_input_data_ptr_impl(index)
    }
    /// Like `try_get_input_data_ptr`, but requests the value so it will
    /// be available on a later execution when it is missing now.
    fn try_get_input_data_ptr_or_request(&mut self, index: usize) -> Option<&dyn Any> {
        self.check_input_index(index);
        self.assert_valid_thread();
        self.try_get_input_data_ptr_or_request_impl(index)
    }
    /// Store an output value and mark it set; it must not be touched
    /// afterwards.
    fn output_set(&mut self, index: usize, value: Box<dyn Any>) {
        self.check_output_index(index);
        self.assert_valid_thread();
        self.set_output_impl(index, value);
    }
    fn output_was_set(&self, index: usize) -> bool {
        self.check_output_index(index);
        self.output_was_set_impl(index)
    }
    fn get_output_usage(&self, index: usize) -> ValueUsage {
        self.check_output_index(index);
        self.get_output_usage_impl(index)
    }
    /// Tell the caller an input will definitely not be used. Only inputs
    /// not promised `Used` may become unused.
    fn set_input_unused(&mut self, index: usize) {
        self.check_input_index(index);
        self.assert_valid_thread();
        self.set_input_unused_impl(index);
    }
    /// Ask permission to touch these params from multiple threads.
    fn try_enable_multi_threading(&mut self) -> bool {
        self.assert_valid_thread();
        let success = self.try_enable_multi_threading_impl();
        if success {
            if let Some(guard) = self.thread_guard() { guard.enable_multi_threading(); }
        }
        success
    }
}

/// Typed convenience wrappers over [`Params`] (kept separate so `Params`
/// itself stays object-safe).
pub trait ParamsExt: Params {
    fn try_get_input<T: 'static>(&self, index: usize) -> Option<&T> {
        self.assert_valid_thread();
        self.try_get_input_data_ptr(index)?.downcast_ref::<T>()
    }
    fn try_get_input_or_request<T: 'static>(&mut self, index: usize) -> Option<&T> {
        // Request first (mutable), then read back through the shared path.
        let available = self.try_get_input_data_ptr_or_request(index).is_some();
        if available { self.try_get_input::<T>(index) } else { None }
    }
    fn get_input<T: 'static>(&self, index: usize) -> &T {
        self.try_get_input::<T>(index).expect("required input is not available")
    }
    /// Clone the input value out (upstream moves it; cloning is the safe
    /// equivalent for shared type-erased storage).
    fn extract_input<T: Clone + 'static>(&mut self, index: usize) -> T {
        self.assert_valid_thread();
        self.get_input::<T>(index).clone()
    }
    fn set_output<T: 'static>(&mut self, index: usize, value: T) {
        self.output_set(index, Box::new(value));
    }
}
impl<P: Params + ?Sized> ParamsExt for P {}

/// A function that computes outputs and requests inputs lazily.
pub trait LazyFunction {
    fn signature(&self) -> &Signature;

    fn name(&self) -> String { self.signature().debug_name.to_string() }
    fn input_name(&self, index: usize) -> String {
        self.signature().inputs[index].debug_name.to_string()
    }
    fn output_name(&self, index: usize) -> String {
        self.signature().outputs[index].debug_name.to_string()
    }

    /// Create per-execution state handed to every `execute` call.
    fn init_storage(&self) -> Option<Box<dyn Any>> { None }
    /// Destroy state created by `init_storage`.
    fn destruct_storage(&self, storage: Option<Box<dyn Any>>) { drop(storage); }

    /// Report which inputs `output_index` may depend on. By default an
    /// output may depend on every input.
    fn possible_output_dependencies(&self, _output_index: usize,
                                    f: &mut dyn FnMut(&[usize])) {
        let all: Vec<usize> = (0..self.signature().inputs.len()).collect();
        f(&all);
    }

    fn inputs(&self) -> &[Input] { &self.signature().inputs }
    fn outputs(&self) -> &[Output] { &self.signature().outputs }
    fn allow_missing_requested_inputs(&self) -> bool {
        self.signature().allow_missing_requested_inputs
    }

    /// Whether every statically-`Used` input is actually available.
    fn always_used_inputs_available(&self, params: &dyn Params) -> bool {
        self.inputs().iter().enumerate().all(|(i, input)| {
            input.usage != ValueUsage::Used
                || params.try_get_input_data_ptr(i).is_some()
        })
    }

    /// Execute once: afterwards either all required outputs are set or
    /// the function waits for requested inputs.
    fn execute(&self, params: &mut dyn Params, context: &Context) {
        debug_assert!(self.always_used_inputs_available(params),
                      "statically used input missing at first execution");
        self.execute_impl(params, context);
    }
    fn execute_impl(&self, params: &mut dyn Params, context: &Context);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestParams {
        signature: Signature,
        inputs: Vec<Option<Box<dyn Any>>>,
        outputs: Vec<Option<Box<dyn Any>>>,
        requested: Vec<bool>,
        unused: Vec<bool>,
    }
    impl Params for TestParams {
        fn signature(&self) -> &Signature { &self.signature }
        fn try_get_input_data_ptr_impl(&self, index: usize) -> Option<&dyn Any> {
            self.inputs[index].as_deref()
        }
        fn try_get_input_data_ptr_or_request_impl(&mut self, index: usize)
            -> Option<&dyn Any>
        {
            self.requested[index] = true;
            self.inputs[index].as_deref()
        }
        fn set_output_impl(&mut self, index: usize, value: Box<dyn Any>) {
            self.outputs[index] = Some(value);
        }
        fn output_was_set_impl(&self, index: usize) -> bool {
            self.outputs[index].is_some()
        }
        fn get_output_usage_impl(&self, _index: usize) -> ValueUsage {
            ValueUsage::Used
        }
        fn set_input_unused_impl(&mut self, index: usize) { self.unused[index] = true; }
    }

    struct Add { signature: Signature }
    impl LazyFunction for Add {
        fn signature(&self) -> &Signature { &self.signature }
        fn execute_impl(&self, params: &mut dyn Params, _context: &Context) {
            if params.output_was_set(0) { return; }
            let a = params.extract_input::<i32>(0);
            let b = params.extract_input::<i32>(1);
            params.set_output(0, a + b);
        }
    }

    #[test]
    fn execute_adds_inputs() {
        let signature = Signature::new("Add",
            vec![Input::new("A", CppType::of::<i32>()),
                 Input::new("B", CppType::of::<i32>())],
            vec![Output::new("Value", CppType::of::<i32>())]);
        let add = Add { signature: signature.clone() };
        let mut params = TestParams {
            signature,
            inputs: vec![Some(Box::new(2)), Some(Box::new(40))],
            outputs: vec![None], requested: vec![false; 2], unused: vec![false; 2],
        };
        add.execute(&mut params, &Context::empty());
        assert!(params.output_was_set(0));
        assert_eq!(params.outputs[0].as_ref().unwrap().downcast_ref::<i32>(), Some(&42));
        assert_eq!(add.input_name(1), "B");
        let mut deps = Vec::new();
        add.possible_output_dependencies(0, &mut |d| deps = d.to_vec());
        assert_eq!(deps, vec![0, 1]);
    }

    #[test]
    fn usage_and_thread_guard() {
        assert_eq!(ValueUsage::Used as u8, 0);
        let guard = ThreadGuard::new(false);
        guard.assert_valid_thread();
        guard.enable_multi_threading();
        assert!(guard.multi_threading_allowed());
    }
}
