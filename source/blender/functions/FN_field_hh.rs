// Fields: functions producing a value per element from arbitrary inputs
// supplied by a field context at evaluation time (e.g. displacing every
// vertex based on its position). Fields form a directed tree: inputs at
// the leaves, multi-function operations in between, constants anywhere.
// [`GField`] is the type-erased form, [`Field<T>`] the typed wrapper,
// and [`GFieldRef`] a non-owning view used during evaluation.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_field.hh";
pub const ORIGINAL_LINES: u32 = 745;
pub const STATUS: &str = "written-partial: inline constant storage and non-owning references are shared-owned; is_field trait omitted";

/// Stand-in for the runtime type descriptor (`CPPType` upstream), with a
/// factory for the type's default value.
#[derive(Clone, Copy)]
pub struct CppType {
    pub name: &'static str,
    pub size: usize,
    pub alignment: usize,
    pub is_trivial: bool,
    type_id: TypeId,
    default_factory: fn() -> Arc<dyn Any + Send + Sync>,
}
impl CppType {
    pub fn of<T: Default + Send + Sync + 'static>() -> Self {
        Self { name: std::any::type_name::<T>(), size: std::mem::size_of::<T>(),
               alignment: std::mem::align_of::<T>(),
               is_trivial: !std::mem::needs_drop::<T>(),
               type_id: TypeId::of::<T>(),
               default_factory: || Arc::new(T::default()) }
    }
    pub fn named<T: Default + Send + Sync + 'static>(name: &'static str) -> Self {
        Self { name, ..Self::of::<T>() }
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
    pub fn default_value(&self) -> Arc<dyn Any + Send + Sync> {
        (self.default_factory)()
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

/// Index set a field is evaluated on (stand-in for `IndexMask`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexMask {
    pub indices: Vec<i64>,
    pub domain_size: i64,
}
impl IndexMask {
    pub fn from_size(size: i64) -> Self {
        Self { indices: (0..size).collect(), domain_size: size }
    }
    pub fn is_empty(&self) -> bool { self.indices.is_empty() }
    pub fn len(&self) -> usize { self.indices.len() }
}

/// Owns auxiliary data created during evaluation (stand-in).
#[derive(Default)]
pub struct ResourceScope {
    owned: Vec<Arc<dyn Any + Send + Sync>>,
}
impl ResourceScope {
    pub fn new() -> Self { Self::default() }
    pub fn construct<T: Send + Sync + 'static>(&mut self, value: T) -> Arc<T> {
        let arc = Arc::new(value);
        self.owned.push(arc.clone());
        arc
    }
}

/// Type-erased virtual array of field values (stand-in for `GVArray`).
#[derive(Clone)]
pub struct GVArray {
    cpp_type: CppType,
    storage: GVArrayStorage,
    size: usize,
}
#[derive(Clone)]
enum GVArrayStorage {
    Single(Arc<dyn Any + Send + Sync>),
    Array(Vec<Option<Arc<dyn Any + Send + Sync>>>),
}
impl GVArray {
    pub fn from_single(cpp_type: CppType, value: Arc<dyn Any + Send + Sync>,
                       size: usize) -> Self {
        Self { cpp_type, storage: GVArrayStorage::Single(value), size }
    }
    pub fn from_vec<T: Send + Sync + 'static>(values: Vec<T>) -> Self
    where T: Default {
        let size = values.len();
        Self { cpp_type: CppType::of::<T>(), size,
               storage: GVArrayStorage::Array(
                   values.into_iter().map(|v| Some(Arc::new(v) as _)).collect()) }
    }
    pub fn cpp_type(&self) -> &CppType { &self.cpp_type }
    pub fn size(&self) -> usize { self.size }
    pub fn is_single(&self) -> bool {
        matches!(self.storage, GVArrayStorage::Single(_))
    }
    pub fn get(&self, index: usize) -> Option<&(dyn Any + Send + Sync)> {
        match &self.storage {
            GVArrayStorage::Single(v) => Some(v.as_ref()),
            GVArrayStorage::Array(values) => {
                values.get(index).and_then(|v| v.as_deref())
            }
        }
    }
    pub fn get_typed<T: 'static>(&self, index: usize) -> Option<&T> {
        self.get(index)?.downcast_ref::<T>()
    }
}

/// Values a field input provides in a context.
pub type FieldInputValues = GVArray;

/// Stand-in multi-function: signature types plus identity for hashing
/// and equality of field operations.
pub trait MultiFunction: Send + Sync {
    fn name(&self) -> &str;
    fn input_types(&self) -> &[CppType];
    fn output_types(&self) -> &[CppType];
    fn hash_unique(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.name().hash(&mut hasher);
        self.input_types().hash(&mut hasher);
        self.output_types().hash(&mut hasher);
        hasher.finish()
    }
    fn equals(&self, other: &dyn MultiFunction) -> bool {
        self.name() == other.name()
            && self.input_types() == other.input_types()
            && self.output_types() == other.output_types()
    }
    fn as_any(&self) -> &dyn Any;
}

/// Deduplicated set of root field inputs a field depends on. Shared
/// because many fields share the same input set.
#[derive(Default)]
pub struct FieldInputs {
    pub inputs: Vec<Arc<dyn FieldInput>>,
}
pub type FieldInputsPtr = Arc<FieldInputs>;

impl FieldInputs {
    pub fn is_empty(&self) -> bool { self.inputs.is_empty() }
    fn from_inputs(inputs: Vec<Arc<dyn FieldInput>>) -> FieldInputsPtr {
        let mut deduped: Vec<Arc<dyn FieldInput>> = Vec::new();
        for input in inputs {
            if !deduped.iter().any(|existing| Arc::ptr_eq(existing, &input)) {
                deduped.push(input);
            }
        }
        Arc::new(Self { inputs: deduped })
    }
}

/// Parameters handed to a field input when its values are requested.
pub struct GetValuesParams<'a> {
    pub context: &'a dyn FieldContext,
    pub mask: &'a IndexMask,
    pub scope: &'a mut ResourceScope,
}

/// A field is always evaluated in a context, which supplies the values
/// of its inputs.
pub trait FieldContext {
    /// Upstream default builds `GetValuesParams { context: this, .. }`
    /// and forwards to the input; Rust cannot coerce `&Self` to
    /// `&dyn FieldContext` for unsized `Self`, so the method is
    /// required and concrete contexts forward explicitly, keeping it
    /// callable through `GetValuesParams::context` (`&dyn FieldContext`).
    fn get_values_for_input(&self, field_input: &dyn FieldInput,
                            mask: &IndexMask,
                            scope: &mut ResourceScope) -> FieldInputValues;
}

/// Leaf node of a field tree. Concrete inputs derive from this; some
/// inputs wrap other fields and report them via
/// `foreach_recursive_field`.
pub trait FieldInput: Send + Sync {
    fn cpp_type(&self) -> &CppType;
    fn debug_name(&self) -> &str;
    fn socket_inspection_name(&self) -> String { self.debug_name().to_string() }
    fn get_values_for_context(&self, params: &mut GetValuesParams<'_>)
        -> FieldInputValues;
    fn foreach_recursive_field(&self, _f: &mut dyn FnMut(&GField)) {}
    /// Identity hash for deep field hashing; override to include state.
    fn hash_unique(&self, _deep: &mut FieldHashDeep) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.debug_name().hash(&mut hasher);
        self.cpp_type().hash(&mut hasher);
        hasher.finish()
    }
    fn as_any(&self) -> &dyn Any;
    /// Shallow identity hash (address-based upstream).
    fn hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (self as *const Self as *const () as usize).hash(&mut hasher);
        hasher.finish()
    }
}

/// Intermediate field-tree node executing a multi-function per element,
/// with one input field per multi-function input.
pub struct FieldOperation {
    inputs: Vec<GField>,
    function: Arc<dyn MultiFunction>,
    owned_function: bool,
    field_inputs: FieldInputsPtr,
}
pub type FieldOperationPtr = Arc<FieldOperation>;
pub type FieldInputPtr = Arc<dyn FieldInput>;

impl FieldOperation {
    pub fn from_owned(function: Arc<dyn MultiFunction>, inputs: Vec<GField>) -> Self {
        Self::build(function, inputs, true)
    }
    pub fn from_ref(function: Arc<dyn MultiFunction>, inputs: Vec<GField>) -> Self {
        Self::build(function, inputs, false)
    }
    fn build(function: Arc<dyn MultiFunction>, inputs: Vec<GField>,
             owned_function: bool) -> Self {
        assert_eq!(inputs.len(), function.input_types().len(),
                   "one input field per multi-function input");
        for (field, expected) in inputs.iter().zip(function.input_types()) {
            assert_eq!(field.cpp_type(), *expected, "input field type mismatch");
        }
        let mut all_inputs = Vec::new();
        for field in &inputs {
            if let Some(inputs) = field.field_inputs() {
                all_inputs.extend(inputs.inputs.iter().cloned());
            }
        }
        Self { inputs, function, owned_function,
               field_inputs: FieldInputs::from_inputs(all_inputs) }
    }
    pub fn output_cpp_type(&self, output_i: usize) -> CppType {
        self.function.output_types()[output_i]
    }
    pub fn multi_function(&self) -> &dyn MultiFunction { self.function.as_ref() }
    pub fn owns_function(&self) -> bool { self.owned_function }
    pub fn field_inputs(&self) -> &FieldInputsPtr { &self.field_inputs }
    pub fn inputs(&self) -> &[GField] { &self.inputs }
}

/// Storage variants of a [`GField`].
#[derive(Clone)]
pub enum GFieldVariant {
    Input { node: FieldInputPtr },
    MultiFn { node: FieldOperationPtr, output_i: i32 },
    /// Reference to another field, avoiding ref-count churn for highly
    /// reused fields such as position.
    FieldRef { field: Arc<GField> },
    /// Constant not owned by the field (typically static lifetime).
    ConstantRef { cpp_type: CppType, value: Arc<dyn Any + Send + Sync> },
    /// Small trivial constant stored without extra allocation upstream.
    TrivialInlineConstant {
        cpp_type: CppType,
        value: Arc<dyn Any + Send + Sync>,
    },
    /// Constant too large or non-trivial to inline.
    OwnedConstant { cpp_type: CppType, value: Arc<dyn Any + Send + Sync> },
}

impl GFieldVariant {
    pub fn is_constant(&self) -> bool {
        matches!(self, Self::ConstantRef { .. }
                      | Self::TrivialInlineConstant { .. }
                      | Self::OwnedConstant { .. })
    }
}

/// Constants that fit in the inline storage of a field.
pub struct TrivialInlineConstant;
impl TrivialInlineConstant {
    pub const INLINE_SIZE: i64 = 16;
    pub const INLINE_ALIGNMENT: i64 = 8;
    pub const fn type_supported<T>() -> bool {
        !std::mem::needs_drop::<T>()
            && std::mem::size_of::<T>() as i64 <= Self::INLINE_SIZE
            && std::mem::align_of::<T>() as i64 <= Self::INLINE_ALIGNMENT
    }
    pub fn cpp_type_supported(cpp_type: &CppType) -> bool {
        cpp_type.is_trivial
            && cpp_type.size as i64 <= Self::INLINE_SIZE
            && cpp_type.alignment as i64 <= Self::INLINE_ALIGNMENT
    }
}

static NEXT_FIELD_ID: AtomicU64 = AtomicU64::new(1);

/// Type-erased field. Always has a valid type, so there is no default
/// construction; use [`GField::from_type`] for a default-value field.
#[derive(Clone)]
pub struct GField {
    variant: GFieldVariant,
    id: u64,
}

impl GField {
    fn from_variant(variant: GFieldVariant) -> Self {
        Self { variant, id: NEXT_FIELD_ID.fetch_add(1, Ordering::Relaxed) }
    }
    /// Field outputting the default value of `cpp_type`.
    pub fn from_type(cpp_type: CppType) -> Self {
        let value = cpp_type.default_value();
        Self::from_variant(GFieldVariant::ConstantRef { cpp_type, value })
    }
    pub fn from_input_node(node: FieldInputPtr) -> Self {
        Self::from_variant(GFieldVariant::Input { node })
    }
    pub fn from_operation(node: FieldOperationPtr, output_i: i32) -> Self {
        Self::from_variant(GFieldVariant::MultiFn { node, output_i })
    }
    pub fn from_variant_public(variant: GFieldVariant) -> Self {
        Self::from_variant(variant)
    }
    /// Wrap a field by reference (shared ownership in this port).
    pub fn from_non_owning_ref(field: &GField) -> Self {
        Self::from_variant(GFieldVariant::FieldRef { field: Arc::new(field.clone()) })
    }
    /// Field outputting a constant value, choosing inline storage when
    /// the type supports it.
    pub fn from_constant(cpp_type: CppType,
                         value: Arc<dyn Any + Send + Sync>) -> Self {
        if TrivialInlineConstant::cpp_type_supported(&cpp_type) {
            Self::from_variant(GFieldVariant::TrivialInlineConstant { cpp_type, value })
        } else {
            Self::from_variant(GFieldVariant::OwnedConstant { cpp_type, value })
        }
    }
    pub fn from_non_owning_constant(cpp_type: CppType,
                                    value: Arc<dyn Any + Send + Sync>) -> Self {
        Self::from_variant(GFieldVariant::ConstantRef { cpp_type, value })
    }
    /// Build a field from a concrete input value.
    pub fn from_input<I: FieldInput + 'static>(input: I) -> Self {
        Self::from_input_node(Arc::new(input))
    }

    pub fn variant(&self) -> &GFieldVariant { &self.variant }
    pub fn id(&self) -> u64 { self.id }

    pub fn cpp_type(&self) -> CppType {
        match &self.variant {
            GFieldVariant::Input { node } => *node.cpp_type(),
            GFieldVariant::MultiFn { node, output_i } => {
                node.output_cpp_type(*output_i as usize)
            }
            GFieldVariant::FieldRef { field } => field.cpp_type(),
            GFieldVariant::ConstantRef { cpp_type, .. }
            | GFieldVariant::TrivialInlineConstant { cpp_type, .. }
            | GFieldVariant::OwnedConstant { cpp_type, .. } => *cpp_type,
        }
    }

    /// Root inputs this field depends on, or `None` for constants.
    pub fn field_inputs(&self) -> Option<FieldInputsPtr> {
        match &self.variant {
            GFieldVariant::Input { node } => {
                let mut inputs = Vec::new();
                let mut has_recursive = false;
                node.foreach_recursive_field(&mut |field| {
                    has_recursive = true;
                    if let Some(sub) = field.field_inputs() {
                        inputs.extend(sub.inputs.iter().cloned());
                    }
                });
                if has_recursive {
                    Some(FieldInputs::from_inputs(inputs))
                } else {
                    Some(FieldInputs::from_inputs(vec![node.clone()]))
                }
            }
            GFieldVariant::MultiFn { node, .. } => Some(node.field_inputs().clone()),
            GFieldVariant::FieldRef { field } => field.field_inputs(),
            _ => None,
        }
    }

    pub fn depends_on_input(&self) -> bool {
        self.field_inputs().map(|inputs| !inputs.is_empty()).unwrap_or(false)
    }

    /// Follow field references to the underlying field.
    pub fn deref_field_ref(&self) -> &GField {
        match &self.variant {
            GFieldVariant::FieldRef { field } => field.deref_field_ref(),
            _ => self,
        }
    }

    pub fn get_input_if<T: FieldInput + 'static>(&self) -> Option<&T> {
        match &self.deref_field_ref().variant {
            GFieldVariant::Input { node } => node.as_any().downcast_ref::<T>(),
            _ => None,
        }
    }

    pub fn get_if_constant(&self) -> Option<&(dyn Any + Send + Sync)> {
        match &self.variant {
            GFieldVariant::Input { .. } | GFieldVariant::MultiFn { .. } => None,
            GFieldVariant::FieldRef { field } => field.get_if_constant(),
            GFieldVariant::ConstantRef { value, .. }
            | GFieldVariant::TrivialInlineConstant { value, .. }
            | GFieldVariant::OwnedConstant { value, .. } => Some(value.as_ref()),
        }
    }

    /// Shallow hash: identity of the stored node/value, not semantics.
    pub fn hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        match &self.variant {
            GFieldVariant::Input { node } => {
                0u8.hash(&mut hasher);
                (Arc::as_ptr(node) as *const () as usize).hash(&mut hasher);
            }
            GFieldVariant::MultiFn { node, output_i } => {
                1u8.hash(&mut hasher);
                (Arc::as_ptr(node) as usize).hash(&mut hasher);
                output_i.hash(&mut hasher);
            }
            GFieldVariant::FieldRef { field } => {
                2u8.hash(&mut hasher);
                field.hash().hash(&mut hasher);
            }
            GFieldVariant::ConstantRef { cpp_type, value }
            | GFieldVariant::TrivialInlineConstant { cpp_type, value }
            | GFieldVariant::OwnedConstant { cpp_type, value } => {
                3u8.hash(&mut hasher);
                cpp_type.hash(&mut hasher);
                (Arc::as_ptr(value) as *const () as usize).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Typed view of this field (a clone here; upstream it is a cast).
    pub fn typed<T: Default + Send + Sync + 'static>(&self) -> Field<T> {
        assert!(self.cpp_type().is::<T>(), "field type does not match T");
        Field { field: self.clone(), marker: PhantomData }
    }

    /// Take the operation out of this field, leaving a default constant.
    /// Avoids deep recursion when destructing large field trees.
    pub fn try_extract_operation(&mut self) -> Option<FieldOperationPtr> {
        if matches!(self.variant, GFieldVariant::MultiFn { .. }) {
            let cpp_type = self.cpp_type();
            let old = std::mem::replace(
                &mut self.variant,
                GFieldVariant::ConstantRef {
                    cpp_type, value: cpp_type.default_value(),
                });
            if let GFieldVariant::MultiFn { node, .. } = old {
                return Some(node);
            }
        }
        None
    }
}

/// Shallow equality: same node/value identity, not semantic equality.
impl PartialEq for GField {
    fn eq(&self, other: &Self) -> bool {
        use GFieldVariant::*;
        match (&self.variant, &other.variant) {
            (Input { node: a }, Input { node: b }) => Arc::ptr_eq(a, b),
            (MultiFn { node: a, output_i: x }, MultiFn { node: b, output_i: y }) => {
                Arc::ptr_eq(a, b) && x == y
            }
            (FieldRef { field: a }, FieldRef { field: b }) => a == b,
            (ConstantRef { cpp_type: t1, value: v1 },
             ConstantRef { cpp_type: t2, value: v2 })
            | (TrivialInlineConstant { cpp_type: t1, value: v1 },
               TrivialInlineConstant { cpp_type: t2, value: v2 })
            | (OwnedConstant { cpp_type: t1, value: v1 },
               OwnedConstant { cpp_type: t2, value: v2 }) => {
                t1 == t2 && Arc::ptr_eq(v1, v2)
            }
            _ => false,
        }
    }
}

/// Typed field; wraps a [`GField`] known to output `T`.
pub struct Field<T> {
    field: GField,
    marker: PhantomData<fn() -> T>,
}
impl<T> Clone for Field<T> {
    fn clone(&self) -> Self {
        Self { field: self.field.clone(), marker: PhantomData }
    }
}

impl<T: Default + Send + Sync + 'static> Default for Field<T> {
    fn default() -> Self { Self::new() }
}

impl<T: Default + Send + Sync + 'static> Field<T> {
    /// Field outputting the default value of `T`.
    pub fn new() -> Self {
        Self { field: GField::from_type(CppType::of::<T>()), marker: PhantomData }
    }
    pub fn from_input_node(node: FieldInputPtr) -> Self {
        Self { field: GField::from_input_node(node), marker: PhantomData }
    }
    pub fn from_operation(node: FieldOperationPtr, output_i: i32) -> Self {
        Self { field: GField::from_operation(node, output_i), marker: PhantomData }
    }
    /// Field outputting a constant value.
    pub fn from_value(value: T) -> Self {
        Self { field: GField::from_constant(CppType::of::<T>(), Arc::new(value)),
               marker: PhantomData }
    }
    pub fn from_input<I: FieldInput + 'static>(input: I) -> Self {
        Self { field: GField::from_input(input), marker: PhantomData }
    }
    pub fn from_non_owning_ref(field: &Field<T>) -> Self {
        Self { field: GField::from_non_owning_ref(&field.field), marker: PhantomData }
    }
    pub fn into_gfield(self) -> GField { self.field }
    pub fn depends_on_input(&self) -> bool { self.field.depends_on_input() }
    pub fn hash(&self) -> u64 { self.field.hash() }
    pub fn get_input_if<I: FieldInput + 'static>(&self) -> Option<&I> {
        self.field.get_input_if::<I>()
    }
    pub fn get_if_constant(&self) -> Option<&T> {
        self.field.get_if_constant()?.downcast_ref::<T>()
    }
}

impl<T: Default + Send + Sync + PartialEq + 'static> Field<T> {
    pub fn is_constant(&self, value: &T) -> bool {
        self.get_if_constant().map(|c| c == value).unwrap_or(false)
    }
}

impl<T> Field<T> {
    pub fn as_gfield(&self) -> &GField { &self.field }
}

impl<T> PartialEq for Field<T> {
    fn eq(&self, other: &Self) -> bool { self.field == other.field }
}
impl<T> From<Field<T>> for GField {
    fn from(field: Field<T>) -> Self { field.field }
}

/// Non-owning reference to field data, mainly for evaluation.
pub enum GFieldRef<'a> {
    Value { cpp_type: CppType, value: &'a (dyn Any + Send + Sync) },
    Input { node: &'a dyn FieldInput },
    MultiFn { node: &'a FieldOperation, output_i: i32 },
}

impl<'a> GFieldRef<'a> {
    pub fn from_field(field: &'a GField) -> Self {
        match &field.deref_field_ref().variant {
            GFieldVariant::Input { node } => Self::Input { node: node.as_ref() },
            GFieldVariant::MultiFn { node, output_i } => {
                Self::MultiFn { node: node.as_ref(), output_i: *output_i }
            }
            GFieldVariant::FieldRef { .. } => unreachable!("deref removes refs"),
            GFieldVariant::ConstantRef { cpp_type, value }
            | GFieldVariant::TrivialInlineConstant { cpp_type, value }
            | GFieldVariant::OwnedConstant { cpp_type, value } => {
                Self::Value { cpp_type: *cpp_type, value: value.as_ref() }
            }
        }
    }
    pub fn from_typed<T>(field: &'a Field<T>) -> Self {
        Self::from_field(field.as_gfield())
    }
    pub fn from_input(node: &'a dyn FieldInput) -> Self { Self::Input { node } }
    pub fn from_operation(node: &'a FieldOperation, output_i: i32) -> Self {
        Self::MultiFn { node, output_i }
    }
    pub fn from_constant(cpp_type: CppType,
                         value: &'a (dyn Any + Send + Sync)) -> Self {
        Self::Value { cpp_type, value }
    }

    pub fn cpp_type(&self) -> CppType {
        match self {
            Self::Value { cpp_type, .. } => *cpp_type,
            Self::Input { node } => *node.cpp_type(),
            Self::MultiFn { node, output_i } => {
                node.output_cpp_type(*output_i as usize)
            }
        }
    }
    pub fn field_inputs(&self) -> Option<FieldInputsPtr> {
        match self {
            Self::Value { .. } => None,
            Self::Input { node } => {
                let mut inputs = Vec::new();
                let mut has_recursive = false;
                node.foreach_recursive_field(&mut |field| {
                    has_recursive = true;
                    if let Some(sub) = field.field_inputs() {
                        inputs.extend(sub.inputs.iter().cloned());
                    }
                });
                if has_recursive {
                    Some(FieldInputs::from_inputs(inputs))
                } else {
                    // No owning handle available through a reference; the
                    // caller compares by identity hash instead.
                    Some(FieldInputs::from_inputs(Vec::new()))
                }
            }
            Self::MultiFn { node, .. } => Some(node.field_inputs().clone()),
        }
    }
    pub fn hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        match self {
            Self::Value { cpp_type, value } => {
                0u8.hash(&mut hasher);
                cpp_type.hash(&mut hasher);
                (*value as *const (dyn Any + Send + Sync) as *const () as usize)
                    .hash(&mut hasher);
            }
            Self::Input { node } => {
                1u8.hash(&mut hasher);
                node.hash().hash(&mut hasher);
            }
            Self::MultiFn { node, output_i } => {
                2u8.hash(&mut hasher);
                (*node as *const FieldOperation as usize).hash(&mut hasher);
                output_i.hash(&mut hasher);
            }
        }
        hasher.finish()
    }
}

impl PartialEq for GFieldRef<'_> {
    fn eq(&self, other: &Self) -> bool { self.hash() == other.hash() }
}

/// Deep field hashing that considers operation and inputs semantically,
/// caching intermediate hashes because shared sub-fields would otherwise
/// make it exponential.
#[derive(Default)]
pub struct FieldHashDeep {
    pub cache: HashMap<u64, u64>,
}
impl FieldHashDeep {
    pub fn new() -> Self { Self::default() }
    pub fn ensure(&mut self, field: &GFieldRef<'_>) -> u64 {
        let key = field.hash();
        if let Some(hash) = self.cache.get(&key) {
            return *hash;
        }
        let hash = match field {
            GFieldRef::Value { cpp_type, .. } => {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                0u8.hash(&mut hasher);
                cpp_type.hash(&mut hasher);
                hasher.finish()
            }
            GFieldRef::Input { node } => node.hash_unique(self),
            GFieldRef::MultiFn { node, output_i } => {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                2u8.hash(&mut hasher);
                node.multi_function().hash_unique().hash(&mut hasher);
                output_i.hash(&mut hasher);
                for input in node.inputs() {
                    self.ensure(&GFieldRef::from_field(input)).hash(&mut hasher);
                }
                hasher.finish()
            }
        };
        self.cache.insert(key, hash);
        hash
    }
    pub fn lookup(&self, field: &GFieldRef<'_>) -> Option<u64> {
        self.cache.get(&field.hash()).copied()
    }
    pub fn contains(&self, field: &GFieldRef<'_>) -> bool {
        self.cache.contains_key(&field.hash())
    }
}

/// Boolean negation multi-function used by [`invert_boolean_field`].
struct NotFunction {
    inputs: [CppType; 1],
    outputs: [CppType; 1],
}
impl MultiFunction for NotFunction {
    fn name(&self) -> &str { "Not" }
    fn input_types(&self) -> &[CppType] { &self.inputs }
    fn output_types(&self) -> &[CppType] { &self.outputs }
    fn as_any(&self) -> &dyn Any { self }
}

/// Field that outputs the negation of a boolean field; constants are
/// folded immediately.
pub fn invert_boolean_field(field: &Field<bool>) -> Field<bool> {
    if let Some(constant) = field.get_if_constant() {
        return Field::from_value(!constant);
    }
    let function = Arc::new(NotFunction {
        inputs: [CppType::of::<bool>()], outputs: [CppType::of::<bool>()],
    });
    let operation = Arc::new(FieldOperation::from_owned(
        function, vec![field.as_gfield().clone()]));
    Field::from_operation(operation, 0)
}

/// Field input producing the element index.
pub struct IndexFieldInput {
    cpp_type: CppType,
}
impl Default for IndexFieldInput {
    fn default() -> Self { Self::new() }
}
impl IndexFieldInput {
    pub fn new() -> Self { Self { cpp_type: CppType::named::<i32>("int") } }
    pub fn get_index_varray(mask: &IndexMask) -> GVArray {
        let values: Vec<i32> = mask.indices.iter().map(|&i| i as i32).collect();
        // Values are stored at their domain positions.
        let mut slots: Vec<Option<Arc<dyn Any + Send + Sync>>> =
            (0..mask.domain_size.max(0)).map(|_| None).collect();
        for (index, value) in mask.indices.iter().zip(values) {
            if *index >= 0 && (*index as usize) < slots.len() {
                slots[*index as usize] = Some(Arc::new(value));
            }
        }
        GVArray { cpp_type: CppType::named::<i32>("int"),
                  size: mask.domain_size.max(0) as usize,
                  storage: GVArrayStorage::Array(slots) }
    }
    /// Cached index field, avoiding allocation per use.
    pub fn get_field() -> &'static Field<i32> {
        static FIELD: std::sync::OnceLock<Field<i32>> = std::sync::OnceLock::new();
        FIELD.get_or_init(|| Field::from_input(IndexFieldInput::new()))
    }
}
impl FieldInput for IndexFieldInput {
    fn cpp_type(&self) -> &CppType { &self.cpp_type }
    fn debug_name(&self) -> &str { "Index" }
    fn get_values_for_context(&self, params: &mut GetValuesParams<'_>)
        -> FieldInputValues
    {
        Self::get_index_varray(params.mask)
    }
    fn hash_unique(&self, _deep: &mut FieldHashDeep) -> u64 {
        // Distinct constant identifying the index input semantically.
        0x696e_6465_785f_6669
    }
    fn as_any(&self) -> &dyn Any { self }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct PositionInput { cpp_type: CppType }
    impl FieldInput for PositionInput {
        fn cpp_type(&self) -> &CppType { &self.cpp_type }
        fn debug_name(&self) -> &str { "Position" }
        fn get_values_for_context(&self, params: &mut GetValuesParams<'_>)
            -> FieldInputValues
        {
            GVArray::from_single(self.cpp_type, Arc::new(1.5f32),
                                 params.mask.domain_size as usize)
        }
        fn as_any(&self) -> &dyn Any { self }
    }

    #[test]
    fn constant_fields() {
        let field = Field::<i32>::from_value(7);
        assert!(!field.depends_on_input());
        assert!(field.is_constant(&7));
        assert_eq!(field.get_if_constant(), Some(&7));
        assert!(Field::<i32>::default().is_constant(&0));
        assert!(TrivialInlineConstant::type_supported::<[f32; 3]>());
        assert!(!TrivialInlineConstant::type_supported::<String>());
        assert!(TrivialInlineConstant::cpp_type_supported(&CppType::of::<f32>()));
    }

    #[test]
    fn input_and_operation_fields() {
        let position = Field::<f32>::from_input(PositionInput {
            cpp_type: CppType::of::<f32>(),
        });
        assert!(position.depends_on_input());
        assert!(position.get_input_if::<PositionInput>().is_some());
        let referenced = Field::from_non_owning_ref(&position);
        assert!(referenced.depends_on_input());

        let inverted = invert_boolean_field(&Field::from_value(true));
        assert!(inverted.is_constant(&false));

        let index_field = IndexFieldInput::get_field();
        assert!(index_field.depends_on_input());
        assert!(index_field.get_input_if::<IndexFieldInput>().is_some());
        let mask = IndexMask::from_size(4);
        let varray = IndexFieldInput::get_index_varray(&mask);
        assert_eq!(varray.get_typed::<i32>(2), Some(&2));

        let mut deep = FieldHashDeep::new();
        let hash = deep.ensure(&GFieldRef::from_typed(index_field));
        assert_eq!(deep.lookup(&GFieldRef::from_typed(index_field)), Some(hash));
        assert!(deep.contains(&GFieldRef::from_typed(index_field)));
    }
}
