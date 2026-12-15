//! Utilities to build multi-functions with less redundant code: element
//! functions are lifted to whole-array multi-functions (`si1_so`,
//! `si2_so`, ... `sm`, multi-output variants), plus ready-made constant,
//! default-output and copy multi-functions.

use std::any::{Any, TypeId};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_builder.hh";
pub const ORIGINAL_LINES: u32 = 523;
pub const STATUS: &str = "written-partial: execution presets accepted but evaluation always materialized; default preset argument becomes separate functions";

type CloneFn = fn(&dyn Any) -> Box<dyn Any>;
type EqFn = fn(&dyn Any, &dyn Any) -> bool;
type HashFn = fn(&dyn Any) -> u64;

/// Stand-in for the runtime type descriptor (`CPPType` upstream), with
/// the value operations generic multi-functions need.
#[derive(Clone, Copy)]
pub struct CppType {
    pub name: &'static str,
    pub size: usize,
    pub alignment: usize,
    pub is_trivial: bool,
    type_id: TypeId,
    default_factory: fn() -> Box<dyn Any>,
    clone_fn: CloneFn,
    eq_fn: Option<EqFn>,
    hash_fn: Option<HashFn>,
}
impl CppType {
    pub fn of<T: Clone + Default + 'static>() -> Self {
        Self { name: std::any::type_name::<T>(), size: std::mem::size_of::<T>(),
               alignment: std::mem::align_of::<T>(),
               is_trivial: !std::mem::needs_drop::<T>(),
               type_id: TypeId::of::<T>(),
               default_factory: || Box::new(T::default()),
               clone_fn: |v| Box::new(v.downcast_ref::<T>()
                   .expect("clone type mismatch").clone()),
               eq_fn: None, hash_fn: None }
    }
    /// Descriptor with equality and hashing for generic constants.
    pub fn of_full<T: Clone + Default + PartialEq + Hash + 'static>() -> Self {
        let mut cpp_type = Self::of::<T>();
        cpp_type.eq_fn = Some(|a, b| {
            match (a.downcast_ref::<T>(), b.downcast_ref::<T>()) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            }
        });
        cpp_type.hash_fn = Some(|v| {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            v.downcast_ref::<T>().expect("hash type mismatch").hash(&mut hasher);
            hasher.finish()
        });
        cpp_type
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
    pub fn default_value(&self) -> Box<dyn Any> { (self.default_factory)() }
    pub fn clone_value(&self, value: &dyn Any) -> Box<dyn Any> {
        (self.clone_fn)(value)
    }
    pub fn values_equal(&self, a: &dyn Any, b: &dyn Any) -> bool {
        self.eq_fn.map(|eq| eq(a, b)).unwrap_or(false)
    }
    pub fn value_hash(&self, value: &dyn Any) -> Option<u64> {
        self.hash_fn.map(|hash| hash(value))
    }
}
impl PartialEq for CppType {
    fn eq(&self, other: &Self) -> bool { self.type_id == other.type_id }
}
impl Eq for CppType {}
impl Hash for CppType {
    fn hash<H: Hasher>(&self, state: &mut H) { self.type_id.hash(state); }
}
impl std::fmt::Debug for CppType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CppType({})", self.name)
    }
}

/// Single element or vector of elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataCategory { Single, Vector }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DataType {
    pub category: DataCategory,
    pub element_type: CppType,
}
impl DataType {
    pub fn for_single(element_type: CppType) -> Self {
        Self { category: DataCategory::Single, element_type }
    }
    pub fn for_vector(element_type: CppType) -> Self {
        Self { category: DataCategory::Vector, element_type }
    }
    pub fn single<T: Clone + Default + 'static>() -> Self {
        Self::for_single(CppType::of::<T>())
    }
    pub fn vector<T: Clone + Default + 'static>() -> Self {
        Self::for_vector(CppType::of::<T>())
    }
    pub fn is_single(&self) -> bool { self.category == DataCategory::Single }
    pub fn is_vector(&self) -> bool { self.category == DataCategory::Vector }
}

/// Parameter direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParamCategory { Input, Output, Mutable }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamType {
    pub category: ParamCategory,
    pub data_type: DataType,
    pub name: String,
}

/// Multi-function signature: name plus ordered parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub name: String,
    pub params: Vec<ParamType>,
}
impl Signature {
    pub fn param_count(&self) -> usize { self.params.len() }
}

/// Builds a [`Signature`] parameter by parameter.
#[derive(Debug, Clone)]
pub struct SignatureBuilder {
    name: String,
    params: Vec<ParamType>,
}
impl SignatureBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), params: Vec::new() }
    }
    fn push(&mut self, category: ParamCategory, data_type: DataType,
            name: &str) -> &mut Self {
        self.params.push(ParamType { category, data_type, name: name.to_string() });
        self
    }
    pub fn single_input<T: Clone + Default + 'static>(&mut self, name: &str)
        -> &mut Self { self.push(ParamCategory::Input, DataType::single::<T>(), name) }
    pub fn single_output<T: Clone + Default + 'static>(&mut self, name: &str)
        -> &mut Self { self.push(ParamCategory::Output, DataType::single::<T>(), name) }
    pub fn single_mutable<T: Clone + Default + 'static>(&mut self, name: &str)
        -> &mut Self { self.push(ParamCategory::Mutable, DataType::single::<T>(), name) }
    pub fn vector_input<T: Clone + Default + 'static>(&mut self, name: &str)
        -> &mut Self { self.push(ParamCategory::Input, DataType::vector::<T>(), name) }
    pub fn vector_output<T: Clone + Default + 'static>(&mut self, name: &str)
        -> &mut Self { self.push(ParamCategory::Output, DataType::vector::<T>(), name) }
    pub fn vector_mutable<T: Clone + Default + 'static>(&mut self, name: &str)
        -> &mut Self { self.push(ParamCategory::Mutable, DataType::vector::<T>(), name) }
    pub fn add_param(&mut self, param: ParamType) -> &mut Self {
        self.params.push(param);
        self
    }
    pub fn build(self) -> Signature {
        Signature { name: self.name, params: self.params }
    }
}

/// Index set a multi-function call operates on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexMask {
    pub indices: Vec<i64>,
    pub domain_size: i64,
}
impl IndexMask {
    pub fn from_size(size: i64) -> Self {
        Self { indices: (0..size).collect(), domain_size: size }
    }
    pub fn foreach_index(&self, mut f: impl FnMut(i64)) {
        for &index in &self.indices { f(index); }
    }
}

/// Call context (user data only, as in the context header).
#[derive(Clone, Default)]
pub struct Context {
    pub user_data: Option<Arc<dyn Any + Send + Sync>>,
}

/// One parameter's values: a slot per domain element (a single slot
/// broadcasts to all elements), or one slot holding a whole vector.
#[derive(Default)]
pub struct ParamArray {
    pub values: Vec<Option<Box<dyn Any>>>,
}
impl ParamArray {
    pub fn new(size: usize) -> Self {
        Self { values: (0..size).map(|_| None).collect() }
    }
    pub fn from_values<T: 'static>(values: Vec<Option<T>>) -> Self {
        Self { values: values.into_iter()
            .map(|v| v.map(|v| Box::new(v) as Box<dyn Any>)).collect() }
    }
    fn slot(&self, index: usize) -> Option<&dyn Any> {
        if self.values.len() == 1 {
            self.values[0].as_deref()
        } else {
            self.values.get(index).and_then(|v| v.as_deref())
        }
    }
    fn set_slot(&mut self, index: usize, value: Box<dyn Any>) {
        if index >= self.values.len() {
            self.values.resize_with(index + 1, || None);
        }
        self.values[index] = Some(value);
    }
}

/// Parameter values for one multi-function call, in signature order.
#[derive(Default)]
pub struct Params {
    pub arrays: Vec<ParamArray>,
}
impl Params {
    pub fn new(arrays: Vec<ParamArray>) -> Self { Self { arrays } }
    pub fn with_param_count(count: usize, domain_size: usize) -> Self {
        Self { arrays: (0..count).map(|_| ParamArray::new(domain_size)).collect() }
    }
    pub fn input_value<T: Clone + 'static>(&self, param: usize, index: usize) -> T {
        self.arrays[param].slot(index)
            .and_then(|v| v.downcast_ref::<T>())
            .expect("input value missing or wrong type").clone()
    }
    pub fn output_value<T: Clone + 'static>(&self, param: usize, index: usize)
        -> Option<T>
    {
        self.arrays[param].slot(index)
            .and_then(|v| v.downcast_ref::<T>()).cloned()
    }
    pub fn set_output_value<T: 'static>(&mut self, param: usize, index: usize,
                                         value: T) {
        self.arrays[param].set_slot(index, Box::new(value));
    }
    pub fn set_input_values<T: 'static>(&mut self, param: usize,
                                         values: Vec<Option<T>>) {
        self.arrays[param] = ParamArray::from_values(values);
    }
    /// Whole-vector parameter value, when stored as one slot.
    pub fn vector_value(&self, param: usize)
        -> Option<&Vec<Arc<dyn Any + Send + Sync>>>
    {
        self.arrays[param].values.first().and_then(|v| v.as_deref())
            .and_then(|v| v.downcast_ref::<Vec<Arc<dyn Any + Send + Sync>>>())
    }
}

/// Stand-in multi-function interface.
pub trait MultiFunction {
    fn signature(&self) -> &Signature;
    fn call(&self, mask: &IndexMask, params: &mut Params, context: &Context);
    fn hash_unique(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.signature().name.hash(&mut hasher);
        hasher.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        self.signature() == other.signature()
    }
    fn as_any(&self) -> &dyn Any;
}

/// Compile-time parameter tags, mirroring the upstream tag types.
pub trait ParamTag {
    fn category() -> ParamCategory;
    fn cpp_type() -> CppType;
}
pub struct InputParamTag<T>(PhantomData<fn() -> T>);
pub struct OutputParamTag<T>(PhantomData<fn() -> T>);
pub struct MutableParamTag<T>(PhantomData<fn() -> T>);
impl<T: Clone + Default + 'static> ParamTag for InputParamTag<T> {
    fn category() -> ParamCategory { ParamCategory::Input }
    fn cpp_type() -> CppType { CppType::of::<T>() }
}
impl<T: Clone + Default + 'static> ParamTag for OutputParamTag<T> {
    fn category() -> ParamCategory { ParamCategory::Output }
    fn cpp_type() -> CppType { CppType::of::<T>() }
}
impl<T: Clone + Default + 'static> ParamTag for MutableParamTag<T> {
    fn category() -> ParamCategory { ParamCategory::Mutable }
    fn cpp_type() -> CppType { CppType::of::<T>() }
}
fn param_type_from_tag<T: ParamTag>() -> ParamType {
    ParamType { category: T::category(),
                data_type: DataType::for_single(T::cpp_type()),
                name: String::new() }
}

/// Execution presets: how element-wise evaluation materializes inputs.
/// Accepted by the builders; this port always evaluates materialized.
pub mod exec_presets {
    pub trait ExecPreset: Copy {}
    /// Materialize all inputs before evaluating.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Materialized;
    impl ExecPreset for Materialized {}
    /// Evaluate over spans where possible, single values otherwise.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct AllSpanOrSingle;
    impl ExecPreset for AllSpanOrSingle {}
}
use exec_presets::ExecPreset;

pub mod detail {
    use super::*;

    /// Multi-function that just invokes a stored call function.
    pub struct CustomMF<F> {
        signature: Signature,
        call_fn: F,
    }
    impl<F> CustomMF<F>
    where F: Fn(&IndexMask, &mut Params) {
        pub fn new(name: &str, params: Vec<ParamType>, call_fn: F) -> Self {
            Self { signature: Signature { name: name.to_string(), params },
                   call_fn }
        }
    }
    impl<F> MultiFunction for CustomMF<F>
    where F: Fn(&IndexMask, &mut Params) + 'static {
        fn signature(&self) -> &Signature { &self.signature }
        fn call(&self, mask: &IndexMask, params: &mut Params, _context: &Context) {
            (self.call_fn)(mask, params);
        }
        fn as_any(&self) -> &dyn Any { self }
    }

    /// Run an element-wise call closure as a multi-function call.
    pub fn execute_element_fn_as_multi_function<F>(
        call_fn: &F, _preset: impl ExecPreset, mask: &IndexMask,
        params: &mut Params)
    where F: Fn(&IndexMask, &mut Params) {
        call_fn(mask, params);
    }
}
use detail::CustomMF;

macro_rules! si_so {
    ($name:ident, $name_preset:ident, $(($input:ident, $index:literal)),+) => {
        /// Build a multi-function from an element function with the
        /// given single inputs and one single output (default preset).
        pub fn $name<$($input,)+ Out, F>(name: &str, element_fn: F)
            -> CustomMF<impl Fn(&IndexMask, &mut Params)>
        where $($input: Clone + Default + 'static,)+
              Out: Clone + Default + 'static,
              F: Fn($(&$input),+) -> Out + 'static,
        {
            $name_preset(name, element_fn, exec_presets::Materialized)
        }
        /// Same, with an explicit execution preset.
        pub fn $name_preset<$($input,)+ Out, F, P>(
            name: &str, element_fn: F, _exec_preset: P)
            -> CustomMF<impl Fn(&IndexMask, &mut Params)>
        where $($input: Clone + Default + 'static,)+
              Out: Clone + Default + 'static,
              F: Fn($(&$input),+) -> Out + 'static,
              P: ExecPreset,
        {
            let mut params: Vec<ParamType> = Vec::new();
            $(params.push(param_type_from_tag::<InputParamTag<$input>>());)+
            params.push(param_type_from_tag::<OutputParamTag<Out>>());
            let output_index = params.len() - 1;
            CustomMF::new(name, params, move |mask, params| {
                for &index in &mask.indices {
                    let index = index as usize;
                    $(let $input = params.input_value::<$input>($index, index);)+
                    let output = element_fn($(&$input),+);
                    params.set_output_value(output_index, index, output);
                }
            })
        }
    };
}

si_so!(si1_so, si1_so_with_preset, (In1, 0));
si_so!(si2_so, si2_so_with_preset, (In1, 0), (In2, 1));
si_so!(si3_so, si3_so_with_preset, (In1, 0), (In2, 1), (In3, 2));
si_so!(si4_so, si4_so_with_preset, (In1, 0), (In2, 1), (In3, 2), (In4, 3));
si_so!(si5_so, si5_so_with_preset,
       (In1, 0), (In2, 1), (In3, 2), (In4, 3), (In5, 4));
si_so!(si6_so, si6_so_with_preset,
       (In1, 0), (In2, 1), (In3, 2), (In4, 3), (In5, 4), (In6, 5));
si_so!(si8_so, si8_so_with_preset,
       (In1, 0), (In2, 1), (In3, 2), (In4, 3),
       (In5, 4), (In6, 5), (In7, 6), (In8, 7));

macro_rules! si_so_multi {
    ($name:ident, $name_preset:ident,
     inputs: $(($input:ident, $index:literal)),+;
     outputs: $(($output:ident, $out_index:literal, $out_var:ident)),+) => {
        /// Build a multi-function whose element function writes several
        /// single outputs through mutable references.
        pub fn $name<$($input,)+ $($output,)+ F>(name: &str, element_fn: F)
            -> CustomMF<impl Fn(&IndexMask, &mut Params)>
        where $($input: Clone + Default + 'static,)+
              $($output: Clone + Default + 'static,)+
              F: Fn($(&$input,)+ $(&mut $output),+) + 'static,
        {
            $name_preset(name, element_fn, exec_presets::Materialized)
        }
        /// Same, with an explicit execution preset.
        pub fn $name_preset<$($input,)+ $($output,)+ F, P>(
            name: &str, element_fn: F, _exec_preset: P)
            -> CustomMF<impl Fn(&IndexMask, &mut Params)>
        where $($input: Clone + Default + 'static,)+
              $($output: Clone + Default + 'static,)+
              F: Fn($(&$input,)+ $(&mut $output),+) + 'static,
              P: ExecPreset,
        {
            let mut params: Vec<ParamType> = Vec::new();
            $(params.push(param_type_from_tag::<InputParamTag<$input>>());)+
            $(params.push(param_type_from_tag::<OutputParamTag<$output>>());)+
            CustomMF::new(name, params, move |mask, params| {
                for &index in &mask.indices {
                    let index = index as usize;
                    $(let $input = params.input_value::<$input>($index, index);)+
                    $(let mut $out_var = $output::default();)+
                    element_fn($(&$input,)+ $(&mut $out_var),+);
                    $(params.set_output_value($out_index, index, $out_var);)+
                }
            })
        }
    };
}

si_so_multi!(si1_so2, si1_so2_with_preset,
             inputs: (In1, 0);
             outputs: (Out1, 1, out1), (Out2, 2, out2));
si_so_multi!(si2_so2, si2_so2_with_preset,
             inputs: (In1, 0), (In2, 1);
             outputs: (Out1, 2, out1), (Out2, 3, out2));
si_so_multi!(si3_so2, si3_so2_with_preset,
             inputs: (In1, 0), (In2, 1), (In3, 2);
             outputs: (Out1, 3, out1), (Out2, 4, out2));
si_so_multi!(si4_so2, si4_so2_with_preset,
             inputs: (In1, 0), (In2, 1), (In3, 2), (In4, 3);
             outputs: (Out1, 4, out1), (Out2, 5, out2));
si_so_multi!(si5_so2, si5_so2_with_preset,
             inputs: (In1, 0), (In2, 1), (In3, 2), (In4, 3), (In5, 4);
             outputs: (Out1, 5, out1), (Out2, 6, out2));
si_so_multi!(si1_so3, si1_so3_with_preset,
             inputs: (In1, 0);
             outputs: (Out1, 1, out1), (Out2, 2, out2), (Out3, 3, out3));
si_so_multi!(si1_so4, si1_so4_with_preset,
             inputs: (In1, 0);
             outputs: (Out1, 1, out1), (Out2, 2, out2),
                      (Out3, 3, out3), (Out4, 4, out4));

/// Build a multi-function with one single-mutable parameter.
pub fn sm<Mut, F>(name: &str, element_fn: F)
    -> CustomMF<impl Fn(&IndexMask, &mut Params)>
where Mut: Clone + Default + 'static,
      F: Fn(&mut Mut) + 'static,
{
    sm_with_preset(name, element_fn, exec_presets::AllSpanOrSingle)
}
/// Same, with an explicit execution preset.
pub fn sm_with_preset<Mut, F, P>(name: &str, element_fn: F, _exec_preset: P)
    -> CustomMF<impl Fn(&IndexMask, &mut Params)>
where Mut: Clone + Default + 'static,
      F: Fn(&mut Mut) + 'static,
      P: ExecPreset,
{
    let params = vec![param_type_from_tag::<MutableParamTag<Mut>>()];
    CustomMF::new(name, params, move |mask, params| {
        for &index in &mask.indices {
            let index = index as usize;
            let mut value = params.input_value::<Mut>(0, index);
            element_fn(&mut value);
            params.set_output_value(0, index, value);
        }
    })
}

/// Type-erased constant multi-function. When `owns_value` is false the
/// caller remains responsible for the value's lifetime upstream; here
/// the value is shared-owned either way.
pub struct CustomMFGenericConstant {
    cpp_type: CppType,
    value: Arc<dyn Any + Send + Sync>,
    signature: Signature,
    owns_value: bool,
}
impl CustomMFGenericConstant {
    /// Hash discriminator shared with the typed constant function.
    pub const HASH_ID: i8 = 0;

    pub fn new<T: Clone + Default + PartialEq + Hash + Send + Sync + 'static>(
        value: T, make_value_copy: bool) -> Self {
        Self::from_shared(CppType::of_full::<T>(), Arc::new(value), make_value_copy)
    }
    pub fn from_shared(cpp_type: CppType,
                       value: Arc<dyn Any + Send + Sync>,
                       owns_value: bool) -> Self {
        let mut builder = SignatureBuilder::new("Constant");
        builder.add_param(ParamType {
            category: ParamCategory::Output,
            data_type: DataType::for_single(cpp_type),
            name: "Value".to_string(),
        });
        Self { cpp_type, value, signature: builder.build(), owns_value }
    }
    pub fn cpp_type(&self) -> &CppType { &self.cpp_type }
    pub fn owns_value(&self) -> bool { self.owns_value }
}
impl MultiFunction for CustomMFGenericConstant {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &IndexMask, params: &mut Params, _context: &Context) {
        for &index in &mask.indices {
            let cloned = self.cpp_type.clone_value(self.value.as_ref());
            params.arrays[0].set_slot(index as usize, cloned);
        }
    }
    fn hash_unique(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        Self::HASH_ID.hash(&mut hasher);
        if let Some(hash) = self.cpp_type.value_hash(self.value.as_ref()) {
            hash.hash(&mut hasher);
        }
        self.cpp_type.hash(&mut hasher);
        hasher.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        if let Some(other) =
            other.as_any().downcast_ref::<CustomMFGenericConstant>()
        {
            return self.cpp_type == other.cpp_type
                && self.cpp_type.values_equal(self.value.as_ref(),
                                              other.value.as_ref());
        }
        false
    }
    fn as_any(&self) -> &dyn Any { self }
}

/// Typed constant multi-function.
pub struct CustomMFConstant<T> {
    value: T,
    signature: Signature,
}
impl<T: Clone + Default + 'static> CustomMFConstant<T> {
    pub fn new(value: T) -> Self {
        let mut builder = SignatureBuilder::new("Constant");
        builder.single_output::<T>("Value");
        Self { value, signature: builder.build() }
    }
    pub fn value(&self) -> &T { &self.value }
}
impl<T: Clone + Default + PartialEq + Hash + 'static> MultiFunction
    for CustomMFConstant<T>
{
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &IndexMask, params: &mut Params, _context: &Context) {
        for &index in &mask.indices {
            params.set_output_value(0, index as usize, self.value.clone());
        }
    }
    fn hash_unique(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        CustomMFGenericConstant::HASH_ID.hash(&mut hasher);
        let mut value_hasher = std::collections::hash_map::DefaultHasher::new();
        self.value.hash(&mut value_hasher);
        value_hasher.finish().hash(&mut hasher);
        CppType::of::<T>().hash(&mut hasher);
        hasher.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        if let Some(other) = other.as_any().downcast_ref::<CustomMFConstant<T>>() {
            return self.value == other.value;
        }
        if let Some(other) =
            other.as_any().downcast_ref::<CustomMFGenericConstant>()
        {
            let cpp_type = CppType::of_full::<T>();
            return cpp_type == *other.cpp_type()
                && cpp_type.values_equal(&self.value, other.value.as_ref());
        }
        false
    }
    fn as_any(&self) -> &dyn Any { self }
}

/// Type-erased array value (stand-in for `GSpan`).
#[derive(Clone)]
pub struct GSpan {
    pub cpp_type: CppType,
    pub values: Vec<Arc<dyn Any + Send + Sync>>,
}

/// Multi-function outputting the same array every time. The array is not
/// owned upstream; here it is shared-owned.
pub struct CustomMFGenericConstantArray {
    array: GSpan,
    signature: Signature,
}
impl CustomMFGenericConstantArray {
    pub fn new(array: GSpan) -> Self {
        let mut builder = SignatureBuilder::new("Constant Array");
        builder.add_param(ParamType {
            category: ParamCategory::Output,
            data_type: DataType::for_vector(array.cpp_type),
            name: "Value".to_string(),
        });
        Self { array, signature: builder.build() }
    }
}
impl MultiFunction for CustomMFGenericConstantArray {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, _mask: &IndexMask, params: &mut Params, _context: &Context) {
        params.arrays[0].values =
            vec![Some(Box::new(self.array.values.clone()))];
    }
    fn as_any(&self) -> &dyn Any { self }
}

/// Multi-function outputting default values for all its outputs,
/// whatever its inputs are.
pub struct CustomMFDefaultOutput {
    output_amount: usize,
    signature: Signature,
}
impl CustomMFDefaultOutput {
    pub fn new(input_types: &[DataType], output_types: &[DataType]) -> Self {
        let mut builder = SignatureBuilder::new("Default Output");
        for data_type in input_types {
            builder.add_param(ParamType { category: ParamCategory::Input,
                                          data_type: *data_type,
                                          name: String::new() });
        }
        for data_type in output_types {
            builder.add_param(ParamType { category: ParamCategory::Output,
                                          data_type: *data_type,
                                          name: String::new() });
        }
        Self { output_amount: output_types.len(), signature: builder.build() }
    }
    pub fn output_amount(&self) -> usize { self.output_amount }
}
impl MultiFunction for CustomMFDefaultOutput {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &IndexMask, params: &mut Params, _context: &Context) {
        let input_amount = self.signature.params.len() - self.output_amount;
        for output_i in 0..self.output_amount {
            let param = &self.signature.params[input_amount + output_i];
            let array = &mut params.arrays[input_amount + output_i];
            match param.data_type.category {
                DataCategory::Single => {
                    for &index in &mask.indices {
                        array.set_slot(index as usize,
                                       param.data_type.element_type
                                           .default_value());
                    }
                }
                DataCategory::Vector => {
                    array.values = vec![Some(Box::new(
                        Vec::<Arc<dyn Any + Send + Sync>>::new()))];
                }
            }
        }
    }
    fn as_any(&self) -> &dyn Any { self }
}

/// Multi-function copying its single input to its single output.
pub struct CustomMFGenericCopy {
    data_type: DataType,
    signature: Signature,
}
impl CustomMFGenericCopy {
    pub fn new(data_type: DataType) -> Self {
        let mut builder = SignatureBuilder::new("Copy");
        builder.add_param(ParamType { category: ParamCategory::Input,
                                      data_type, name: "Input".to_string() });
        builder.add_param(ParamType { category: ParamCategory::Output,
                                      data_type, name: "Output".to_string() });
        Self { data_type, signature: builder.build() }
    }
}
impl MultiFunction for CustomMFGenericCopy {
    fn signature(&self) -> &Signature { &self.signature }
    fn call(&self, mask: &IndexMask, params: &mut Params, _context: &Context) {
        match self.data_type.category {
            DataCategory::Single => {
                for &index in &mask.indices {
                    let index = index as usize;
                    if let Some(value) = params.arrays[0].slot(index) {
                        let cloned =
                            self.data_type.element_type.clone_value(value);
                        params.arrays[1].set_slot(index, cloned);
                    }
                }
            }
            DataCategory::Vector => {
                if let Some(values) = params.vector_value(0).cloned() {
                    params.arrays[1].values = vec![Some(Box::new(values))];
                }
            }
        }
    }
    fn as_any(&self) -> &dyn Any { self }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_function_builders() {
        let add = si2_so::<i32, i32, i32, _>("Add", |a, b| a + b);
        assert_eq!(add.signature().params.len(), 3);
        let mask = IndexMask::from_size(3);
        let mut params = Params::with_param_count(3, 3);
        params.set_input_values(0, vec![Some(1), Some(2), Some(3)]);
        params.set_input_values(1, vec![Some(10), Some(20), Some(30)]);
        add.call(&mask, &mut params, &Context::default());
        assert_eq!(params.output_value::<i32>(2, 1), Some(22));

        let split = si1_so2::<i32, i32, i32, _>("Split", |v, a, b| {
            *a = v / 2;
            *b = v - *a;
        });
        let mut params = Params::with_param_count(3, 2);
        params.set_input_values(0, vec![Some(7), Some(8)]);
        split.call(&IndexMask::from_size(2), &mut params, &Context::default());
        assert_eq!(params.output_value::<i32>(1, 0), Some(3));
        assert_eq!(params.output_value::<i32>(2, 0), Some(4));

        let increment = sm::<i32, _>("Increment", |v| *v += 1);
        let mut params = Params::with_param_count(1, 2);
        params.set_input_values(0, vec![Some(1), Some(2)]);
        increment.call(&IndexMask::from_size(2), &mut params,
                       &Context::default());
        assert_eq!(params.output_value::<i32>(0, 1), Some(3));
    }

    #[test]
    fn constant_and_copy_functions() {
        let mask = IndexMask::from_size(2);
        let constant = CustomMFConstant::new(5i32);
        let generic = CustomMFGenericConstant::new(5i32, true);
        assert!(constant.equals(&generic));
        assert_eq!(constant.hash_unique(), generic.hash_unique());
        let mut params = Params::with_param_count(1, 2);
        constant.call(&mask, &mut params, &Context::default());
        assert_eq!(params.output_value::<i32>(0, 1), Some(5));

        let copy = CustomMFGenericCopy::new(DataType::single::<i32>());
        let mut params = Params::with_param_count(2, 2);
        params.set_input_values(0, vec![Some(9), Some(8)]);
        copy.call(&mask, &mut params, &Context::default());
        assert_eq!(params.output_value::<i32>(1, 0), Some(9));

        let defaults = CustomMFDefaultOutput::new(
            &[DataType::single::<i32>()], &[DataType::single::<f32>()]);
        assert_eq!(defaults.output_amount(), 1);
        let mut params = Params::with_param_count(2, 2);
        defaults.call(&mask, &mut params, &Context::default());
        assert_eq!(params.output_value::<f32>(1, 0), Some(0.0));

        let array = CustomMFGenericConstantArray::new(GSpan {
            cpp_type: CppType::of::<i32>(),
            values: vec![Arc::new(1i32), Arc::new(2i32)],
        });
        let mut params = Params::with_param_count(1, 0);
        array.call(&mask, &mut params, &Context::default());
        assert_eq!(params.vector_value(0).map(|v| v.len()), Some(2));
    }
}
