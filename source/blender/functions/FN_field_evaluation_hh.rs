// Evaluating fields: [`FieldEvaluator`] collects fields (optionally
// with a selection field and destinations) and evaluates them together
// so shared sub-fields are computed once. [`evaluate_fields`] is the
// underlying batch operation; constant helpers cover input-free fields.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_field_evaluation.hh";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: destinations and output pointers are owned values/callbacks instead of borrowed spans/pointers";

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

/// Index set fields are evaluated on, with its domain size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexMask {
    pub indices: Vec<i64>,
    pub domain_size: i64,
}
impl IndexMask {
    pub fn from_size(size: i64) -> Self {
        Self { indices: (0..size).collect(), domain_size: size }
    }
    pub fn from_indices(indices: Vec<i64>, domain_size: i64) -> Self {
        Self { indices, domain_size }
    }
    pub fn len(&self) -> usize { self.indices.len() }
    pub fn is_empty(&self) -> bool { self.indices.is_empty() }
    pub fn contains(&self, index: i64) -> bool { self.indices.contains(&index) }
    /// Indices present in both masks (order of `self` preserved).
    pub fn intersection(&self, other: &IndexMask) -> IndexMask {
        IndexMask {
            indices: self.indices.iter().copied()
                .filter(|i| other.contains(*i)).collect(),
            domain_size: self.domain_size,
        }
    }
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

/// Type-erased virtual array: either one value for all elements or a
/// slot per domain element.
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
    pub fn from_slots(cpp_type: CppType,
                      slots: Vec<Option<Arc<dyn Any + Send + Sync>>>) -> Self {
        let size = slots.len();
        Self { cpp_type, storage: GVArrayStorage::Array(slots), size }
    }
    pub fn cpp_type(&self) -> &CppType { &self.cpp_type }
    pub fn size(&self) -> usize { self.size }
    pub fn is_single(&self) -> bool {
        matches!(self.storage, GVArrayStorage::Single(_))
    }
    pub fn get(&self, index: usize) -> Option<&(dyn Any + Send + Sync)> {
        match &self.storage {
            GVArrayStorage::Single(v) => Some(v.as_ref()),
            GVArrayStorage::Array(slots) => {
                slots.get(index).and_then(|v| v.as_deref())
            }
        }
    }
    pub fn get_arc(&self, index: usize) -> Option<Arc<dyn Any + Send + Sync>> {
        match &self.storage {
            GVArrayStorage::Single(v) => Some(v.clone()),
            GVArrayStorage::Array(slots) => {
                slots.get(index).and_then(|v| v.clone())
            }
        }
    }
    pub fn get_typed<T: 'static>(&self, index: usize) -> Option<&T> {
        self.get(index)?.downcast_ref::<T>()
    }
    /// Materialize typed values at the mask indices.
    pub fn typed_values<T: Clone + 'static>(&self, mask: &IndexMask) -> Vec<Option<T>> {
        mask.indices.iter()
            .map(|&i| self.get_typed::<T>(i as usize).cloned()).collect()
    }
}

/// Typed virtual array view handed to typed output callbacks.
#[derive(Debug, Clone, PartialEq)]
pub struct VArray<T> {
    pub values: Vec<Option<T>>,
    pub is_single: bool,
}
impl<T: Clone> VArray<T> {
    pub fn get(&self, index: usize) -> Option<&T> {
        if self.is_single {
            self.values.first().and_then(|v| v.as_ref())
        } else {
            self.values.get(index).and_then(|v| v.as_ref())
        }
    }
}

/// Mutable destination array for evaluated results.
#[derive(Clone)]
pub struct GVMutableArray {
    pub cpp_type: CppType,
    pub slots: Vec<Option<Arc<dyn Any + Send + Sync>>>,
}
impl GVMutableArray {
    pub fn new(cpp_type: CppType, size: usize) -> Self {
        Self { cpp_type, slots: (0..size).map(|_| None).collect() }
    }
    pub fn from_slots(cpp_type: CppType,
                      slots: Vec<Option<Arc<dyn Any + Send + Sync>>>) -> Self {
        Self { cpp_type, slots }
    }
    pub fn get_typed<T: 'static>(&self, index: usize) -> Option<&T> {
        self.slots.get(index)?.as_deref()?.downcast_ref::<T>()
    }
    fn write_from(&mut self, source: &GVArray, mask: &IndexMask) {
        assert_eq!(self.cpp_type, *source.cpp_type(), "destination type mismatch");
        for &index in &mask.indices {
            if index >= 0 && (index as usize) < self.slots.len() {
                self.slots[index as usize] = source.get_arc(index as usize);
            }
        }
    }
    pub fn into_varray(self) -> GVArray {
        GVArray::from_slots(self.cpp_type, self.slots)
    }
}
/// Owned mutable span destination (borrowed upstream).
pub type GMutableSpan = GVMutableArray;

/// Stand-in multi-function: computes output arrays from input arrays on
/// a mask.
pub trait MultiFunction: Send + Sync {
    fn name(&self) -> &str;
    fn input_types(&self) -> &[CppType];
    fn output_types(&self) -> &[CppType];
    fn call(&self, mask: &IndexMask, inputs: &[GVArray]) -> Vec<GVArray>;
}

/// Leaf field input providing values in a context.
pub trait FieldInput: Send + Sync {
    fn cpp_type(&self) -> &CppType;
    fn debug_name(&self) -> &str;
    fn get_values(&self, context: &dyn FieldContext, mask: &IndexMask,
                  scope: &mut ResourceScope) -> GVArray;
}

/// Supplies input values during evaluation.
pub trait FieldContext {
    /// Upstream default delegates straight to the input; Rust cannot
    /// coerce `&Self` to `&dyn FieldContext` for unsized `Self`, so the
    /// method is required and concrete contexts forward explicitly
    /// (see `DefaultFieldContext`), keeping it callable via `dyn`.
    fn get_values_for_input(&self, input: &dyn FieldInput, mask: &IndexMask,
                            scope: &mut ResourceScope) -> GVArray;
}
/// Context that delegates straight to each input.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultFieldContext;
impl FieldContext for DefaultFieldContext {
    fn get_values_for_input(&self, input: &dyn FieldInput, mask: &IndexMask,
                            scope: &mut ResourceScope) -> GVArray {
        input.get_values(self, mask, scope)
    }
}

/// Operation node: multi-function plus one field per input.
pub struct FieldOperation {
    pub function: Arc<dyn MultiFunction>,
    pub inputs: Vec<GField>,
}

enum FieldKind {
    Constant(Arc<dyn Any + Send + Sync>),
    Input(Arc<dyn FieldInput>),
    Operation { node: Arc<FieldOperation>, output_i: usize },
}

static NEXT_FIELD_ID: AtomicU64 = AtomicU64::new(1);

/// Type-erased field (minimal evaluable form of the field header type).
#[derive(Clone)]
pub struct GField {
    cpp_type: CppType,
    kind: Arc<FieldKind>,
    id: u64,
}
impl GField {
    fn new(cpp_type: CppType, kind: FieldKind) -> Self {
        Self { cpp_type, kind: Arc::new(kind),
               id: NEXT_FIELD_ID.fetch_add(1, Ordering::Relaxed) }
    }
    pub fn from_constant(cpp_type: CppType,
                         value: Arc<dyn Any + Send + Sync>) -> Self {
        Self::new(cpp_type, FieldKind::Constant(value))
    }
    pub fn from_input(input: Arc<dyn FieldInput>) -> Self {
        let cpp_type = *input.cpp_type();
        Self::new(cpp_type, FieldKind::Input(input))
    }
    pub fn from_operation(node: Arc<FieldOperation>, output_i: usize) -> Self {
        let cpp_type = node.function.output_types()[output_i];
        Self::new(cpp_type, FieldKind::Operation { node, output_i })
    }
    pub fn cpp_type(&self) -> &CppType { &self.cpp_type }
    pub fn depends_on_input(&self) -> bool {
        match self.kind.as_ref() {
            FieldKind::Constant(_) => false,
            FieldKind::Input(_) => true,
            FieldKind::Operation { node, .. } => {
                node.inputs.iter().any(|f| f.depends_on_input())
            }
        }
    }
    pub fn get_if_constant(&self) -> Option<&(dyn Any + Send + Sync)> {
        match self.kind.as_ref() {
            FieldKind::Constant(v) => Some(v.as_ref()),
            _ => None,
        }
    }
}

/// Typed field wrapper.
pub struct Field<T> {
    field: GField,
    marker: PhantomData<fn() -> T>,
}
impl<T> Clone for Field<T> {
    fn clone(&self) -> Self {
        Self { field: self.field.clone(), marker: PhantomData }
    }
}
impl<T: Send + Sync + 'static> Field<T> {
    pub fn from_value(value: T) -> Self {
        Self { field: GField::from_constant(CppType::of::<T>(), Arc::new(value)),
               marker: PhantomData }
    }
    pub fn from_input(input: Arc<dyn FieldInput>) -> Self {
        Self { field: GField::from_input(input), marker: PhantomData }
    }
    pub fn from_operation(node: Arc<FieldOperation>, output_i: usize) -> Self {
        Self { field: GField::from_operation(node, output_i), marker: PhantomData }
    }
    pub fn as_gfield(&self) -> &GField { &self.field }
    pub fn into_gfield(self) -> GField { self.field }
}
impl<T> From<Field<T>> for GField {
    fn from(field: Field<T>) -> Self { field.field }
}

/// Reference to a field for batch evaluation (owned clone in this port).
pub type GFieldRef = GField;

fn evaluate_field(field: &GField, mask: &IndexMask, context: &dyn FieldContext,
                  scope: &mut ResourceScope,
                  memo: &mut HashMap<u64, GVArray>) -> GVArray {
    if let Some(cached) = memo.get(&field.id) {
        return cached.clone();
    }
    let result = match field.kind.as_ref() {
        FieldKind::Constant(value) => GVArray::from_single(
            field.cpp_type, value.clone(), mask.domain_size.max(0) as usize),
        FieldKind::Input(input) => {
            context.get_values_for_input(input.as_ref(), mask, scope)
        }
        FieldKind::Operation { node, output_i } => {
            let inputs: Vec<GVArray> = node.inputs.iter()
                .map(|f| evaluate_field(f, mask, context, scope, memo)).collect();
            let outputs = node.function.call(mask, &inputs);
            outputs.into_iter().nth(*output_i)
                .expect("multi-function produced too few outputs")
        }
    };
    memo.insert(field.id, result.clone());
    result
}

/// Evaluate fields together in a context, sharing common sub-fields.
/// When destinations are given, results are also written into them at
/// the mask indices.
pub fn evaluate_fields(scope: &mut ResourceScope,
                       fields_to_evaluate: &[GFieldRef],
                       mask: &IndexMask,
                       context: &dyn FieldContext,
                       dst_varrays: Option<&mut [GVMutableArray]>)
    -> Vec<GVArray>
{
    let mut memo = HashMap::new();
    let results: Vec<GVArray> = fields_to_evaluate.iter()
        .map(|f| evaluate_field(f, mask, context, scope, &mut memo)).collect();
    if let Some(destinations) = dst_varrays {
        assert_eq!(destinations.len(), results.len(),
                   "one destination per field");
        for (dst, result) in destinations.iter_mut().zip(&results) {
            dst.write_from(result, mask);
        }
    }
    results
}

/// Where an evaluated result should additionally be delivered.
struct OutputPointerInfo {
    setter: Option<Box<dyn FnMut(&GVArray)>>,
}

/// Collects fields and evaluates them in one batch. Evaluation happens
/// exactly once; dropping an unevaluated evaluator is a bug (asserted in
/// debug builds, as upstream).
pub struct FieldEvaluator<'c> {
    scope: ResourceScope,
    context: &'c dyn FieldContext,
    mask: IndexMask,
    fields_to_evaluate: Vec<GField>,
    dst_varrays: Vec<Option<GVMutableArray>>,
    evaluated_varrays: Vec<GVArray>,
    output_pointer_infos: Vec<OutputPointerInfo>,
    is_evaluated: bool,
    selection_field: Option<Field<bool>>,
    selection_mask: IndexMask,
}

impl<'c> FieldEvaluator<'c> {
    /// The mask must outlive the evaluator upstream; here it is owned.
    pub fn new(context: &'c dyn FieldContext, mask: IndexMask) -> Self {
        let selection_mask = mask.clone();
        Self { scope: ResourceScope::new(), context, mask,
               fields_to_evaluate: Vec::new(), dst_varrays: Vec::new(),
               evaluated_varrays: Vec::new(), output_pointer_infos: Vec::new(),
               is_evaluated: false, selection_field: None, selection_mask }
    }
    /// Evaluator over all indices below `size`.
    pub fn from_size(context: &'c dyn FieldContext, size: i64) -> Self {
        Self::new(context, IndexMask::from_size(size))
    }

    /// Selection field evaluated first; only indices selected by both it
    /// and the constructor mask are computed for other fields. Calling
    /// again replaces the previous selection.
    pub fn set_selection(&mut self, selection: Field<bool>) {
        self.selection_field = Some(selection);
    }

    fn push_field(&mut self, field: GField,
                  dst: Option<GVMutableArray>,
                  setter: Option<Box<dyn FnMut(&GVArray)>>) -> usize {
        let index = self.fields_to_evaluate.len();
        self.fields_to_evaluate.push(field);
        self.dst_varrays.push(dst);
        self.output_pointer_infos.push(OutputPointerInfo { setter });
        index
    }

    /// Add a field whose result is written into `dst`.
    pub fn add_with_destination(&mut self, field: GField,
                                dst: GVMutableArray) -> usize {
        self.push_field(field, Some(dst), None)
    }
    pub fn add_with_destination_typed<T: Send + Sync + 'static>(
        &mut self, field: Field<T>, dst: GVMutableArray) -> usize {
        self.add_with_destination(field.into_gfield(), dst)
    }
    /// Add a field whose result is written into a span destination.
    pub fn add_with_destination_span(&mut self, field: GField,
                                     dst: GMutableSpan) -> usize {
        self.add_with_destination(field, dst)
    }

    /// Add a field; the callback receives its virtual array on evaluate
    /// (the output-pointer form upstream).
    pub fn add_with_callback(&mut self, field: GField,
                             setter: impl FnMut(&GVArray) + 'static) -> usize {
        self.push_field(field, None, Some(Box::new(setter)))
    }
    /// Typed callback form receiving a [`VArray<T>`].
    pub fn add_typed<T: Clone + Send + Sync + 'static>(
        &mut self, field: Field<T>,
        mut setter: impl FnMut(VArray<T>) + 'static) -> usize {
        let mask = self.mask.clone();
        self.add_with_callback(field.into_gfield(), move |varray| {
            let is_single = varray.is_single();
            let values = if is_single {
                vec![varray.get_typed::<T>(0).cloned()]
            } else {
                (0..mask.domain_size.max(0) as usize)
                    .map(|i| varray.get_typed::<T>(i).cloned()).collect()
            };
            setter(VArray { values, is_single });
        })
    }

    /// Add a field and retrieve its result later via `get_evaluated`.
    pub fn add(&mut self, field: GField) -> usize {
        self.push_field(field, None, None)
    }

    /// Evaluate all added fields. May only be called once.
    pub fn evaluate(&mut self) {
        assert!(!self.is_evaluated, "FieldEvaluator::evaluate called twice");
        self.is_evaluated = true;
        if let Some(selection) = &self.selection_field {
            let results = evaluate_fields(
                &mut self.scope, std::slice::from_ref(selection.as_gfield()),
                &self.mask, self.context, None);
            let selected: Vec<i64> = self.mask.indices.iter().copied()
                .filter(|&i| results[0].get_typed::<bool>(i as usize) == Some(&true))
                .collect();
            self.selection_mask = IndexMask::from_indices(
                selected, self.mask.domain_size);
        } else {
            self.selection_mask = self.mask.clone();
        }
        let selection_mask = self.selection_mask.clone();
        self.evaluated_varrays = evaluate_fields(
            &mut self.scope, &self.fields_to_evaluate, &selection_mask,
            self.context, None);
        for (dst, result) in self.dst_varrays.iter_mut()
            .zip(self.evaluated_varrays.iter())
        {
            if let Some(dst) = dst {
                dst.write_from(result, &selection_mask);
            }
        }
        for (info, result) in self.output_pointer_infos.iter_mut()
            .zip(self.evaluated_varrays.iter())
        {
            if let Some(setter) = &mut info.setter {
                setter(result);
            }
        }
    }

    pub fn is_evaluated(&self) -> bool { self.is_evaluated }

    pub fn get_evaluated(&self, field_index: usize) -> &GVArray {
        assert!(self.is_evaluated, "get_evaluated before evaluate");
        &self.evaluated_varrays[field_index]
    }
    pub fn get_evaluated_typed<T: Clone + 'static>(&self, field_index: usize)
        -> VArray<T>
    {
        let varray = self.get_evaluated(field_index);
        let is_single = varray.is_single();
        let values = if is_single {
            vec![varray.get_typed::<T>(0).cloned()]
        } else {
            (0..varray.size()).map(|i| varray.get_typed::<T>(i).cloned()).collect()
        };
        VArray { values, is_single }
    }

    /// Take back a destination array after evaluation.
    pub fn take_destination(&mut self, field_index: usize)
        -> Option<GVMutableArray>
    {
        assert!(self.is_evaluated, "take_destination before evaluate");
        self.dst_varrays[field_index].take()
    }

    pub fn get_evaluated_selection_as_mask(&self) -> IndexMask {
        assert!(self.is_evaluated, "selection mask before evaluate");
        self.selection_mask.clone()
    }

    /// Convert an evaluated boolean field into a mask.
    pub fn get_evaluated_as_mask(&mut self, field_index: usize) -> IndexMask {
        let varray = self.get_evaluated(field_index).clone();
        let indices: Vec<i64> = self.mask.indices.iter().copied()
            .filter(|&i| varray.get_typed::<bool>(i as usize) == Some(&true))
            .collect();
        IndexMask::from_indices(indices, self.mask.domain_size)
    }

    pub fn evaluation_mask(&self) -> &IndexMask { &self.mask }
}

impl Drop for FieldEvaluator<'_> {
    fn drop(&mut self) {
        debug_assert!(self.is_evaluated,
                      "FieldEvaluator dropped without evaluate()");
    }
}

/// Evaluate a field that does not depend on any input.
pub fn evaluate_constant_field(field: &GField) -> Arc<dyn Any + Send + Sync> {
    assert!(!field.depends_on_input(),
            "evaluate_constant_field on an input-dependent field");
    let mut scope = ResourceScope::new();
    let mask = IndexMask::from_size(1);
    let results = evaluate_fields(&mut scope, std::slice::from_ref(field),
                                  &mask, &DefaultFieldContext, None);
    results[0].get_arc(0).expect("constant field produced no value")
}

pub fn evaluate_constant_field_typed<T: Clone + Send + Sync + 'static>(
    field: &Field<T>) -> T {
    evaluate_constant_field(field.as_gfield())
        .downcast_ref::<T>().expect("constant field type mismatch").clone()
}

/// If the field depends on an input it is returned unchanged; otherwise
/// it is folded into a single constant node, which evaluates faster and
/// frees the input fields.
pub fn make_field_constant_if_possible(field: GField) -> GField {
    if field.depends_on_input() {
        field
    } else {
        let value = evaluate_constant_field(&field);
        GField::from_constant(*field.cpp_type(), value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct IndexInput { cpp_type: CppType }
    impl FieldInput for IndexInput {
        fn cpp_type(&self) -> &CppType { &self.cpp_type }
        fn debug_name(&self) -> &str { "Index" }
        fn get_values(&self, _context: &dyn FieldContext, mask: &IndexMask,
                      _scope: &mut ResourceScope) -> GVArray {
            let slots = (0..mask.domain_size.max(0))
                .map(|i| if mask.contains(i) {
                    Some(Arc::new(i as i32) as Arc<dyn Any + Send + Sync>)
                } else { None }).collect();
            GVArray::from_slots(self.cpp_type, slots)
        }
    }

    struct AddFunction { inputs: [CppType; 2], outputs: [CppType; 1] }
    impl MultiFunction for AddFunction {
        fn name(&self) -> &str { "Add" }
        fn input_types(&self) -> &[CppType] { &self.inputs }
        fn output_types(&self) -> &[CppType] { &self.outputs }
        fn call(&self, mask: &IndexMask, inputs: &[GVArray]) -> Vec<GVArray> {
            let slots = (0..mask.domain_size.max(0) as usize).map(|i| {
                match (inputs[0].get_typed::<i32>(i), inputs[1].get_typed::<i32>(i)) {
                    (Some(a), Some(b)) => {
                        Some(Arc::new(a + b) as Arc<dyn Any + Send + Sync>)
                    }
                    _ => None,
                }
            }).collect();
            vec![GVArray::from_slots(self.outputs[0], slots)]
        }
    }

    fn index_plus_ten() -> Field<i32> {
        let operation = Arc::new(FieldOperation {
            function: Arc::new(AddFunction {
                inputs: [CppType::of::<i32>(); 2],
                outputs: [CppType::of::<i32>()],
            }),
            inputs: vec![
                GField::from_input(Arc::new(IndexInput {
                    cpp_type: CppType::of::<i32>() })),
                Field::from_value(10i32).into_gfield(),
            ],
        });
        Field::from_operation(operation, 0)
    }

    #[test]
    fn evaluator_with_selection_and_destination() {
        let context = DefaultFieldContext;
        let mut evaluator = FieldEvaluator::from_size(&context, 5);
        // Select even indices via a constant-true field intersected by
        // mask would need an input; use selection of all-true here and
        // verify mask plumbing, plus a destination write.
        evaluator.set_selection(Field::from_value(true));
        let dst = GVMutableArray::new(CppType::of::<i32>(), 5);
        let index = evaluator.add_with_destination_typed(index_plus_ten(), dst);
        let captured = Arc::new(Mutex::new(Vec::new()));
        let captured_clone = captured.clone();
        evaluator.add_typed::<i32>(index_plus_ten(), move |varray| {
            *captured_clone.lock().unwrap() = varray.values.clone();
        });
        evaluator.evaluate();
        assert_eq!(evaluator.get_evaluated(index).get_typed::<i32>(3), Some(&13));
        let destination = evaluator.take_destination(index).unwrap();
        assert_eq!(destination.get_typed::<i32>(4), Some(&14));
        assert_eq!(captured.lock().unwrap()[2], Some(12));
        assert_eq!(evaluator.get_evaluated_selection_as_mask().len(), 5);
        assert_eq!(evaluator.evaluation_mask().domain_size, 5);
    }

    #[test]
    fn constant_folding() {
        let field = Field::from_value(3i32);
        assert_eq!(evaluate_constant_field_typed(&field), 3);
        let folded = make_field_constant_if_possible(index_plus_ten().into_gfield());
        assert!(folded.depends_on_input());
        let folded_constant =
            make_field_constant_if_possible(Field::from_value(9i32).into_gfield());
        assert_eq!(folded_constant.get_if_constant()
                       .and_then(|v| v.downcast_ref::<i32>()), Some(&9));
    }
}
