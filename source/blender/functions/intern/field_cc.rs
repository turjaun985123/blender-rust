// Rust port of upstream Blender file `source/blender/functions/intern/field.cc`.
// Field tree nodes, constants, inputs, operations, deep hashing and equality.
// Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/field.cc";
pub const ORIGINAL_LINES: u32 = 570;
pub const STATUS: &str = "written-partial: implicit-sharing/owned-constant storage replaced by Rc and Value enum; XXH3-128 replaced by std hasher";

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Int(i32), Float(f32), Bool(bool), Vec3([f32; 3]), Str(String) }
impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "int", Value::Float(_) => "float", Value::Bool(_) => "bool",
            Value::Vec3(_) => "float3", Value::Str(_) => "string",
        }
    }
    pub fn default_for(type_name: &str) -> Self {
        match type_name {
            "float" => Value::Float(0.0), "bool" => Value::Bool(false),
            "float3" => Value::Vec3([0.0; 3]), "string" => Value::Str(String::new()),
            _ => Value::Int(0),
        }
    }
    fn hash_into(&self, h: &mut DefaultHasher) {
        self.type_name().hash(h);
        match self {
            Value::Int(v) => v.hash(h),
            Value::Float(v) => v.to_bits().hash(h),
            Value::Bool(v) => v.hash(h),
            Value::Vec3(v) => for c in v { c.to_bits().hash(h); },
            Value::Str(v) => v.hash(h),
        }
    }
}

/// Values an input provides for a mask: either one broadcast value or
/// a per-index array.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldInputValues {
    Single(Value),
    Array(Vec<Value>),
}
impl FieldInputValues {
    pub fn get(&self, index: i64) -> &Value {
        match self {
            FieldInputValues::Single(v) => v,
            FieldInputValues::Array(a) => &a[index as usize],
        }
    }
    pub fn is_single(&self) -> bool { matches!(self, FieldInputValues::Single(_)) }
}

/// Context that supplies values for field inputs by debug name.
#[derive(Clone, Debug, Default)]
pub struct FieldContext {
    pub values: HashMap<String, FieldInputValues>,
}
impl FieldContext {
    pub fn set(&mut self, name: &str, values: FieldInputValues) {
        self.values.insert(name.into(), values);
    }
    pub fn get_values_for_input(&self, input: &dyn FieldInput, mask: &[i64]) -> FieldInputValues {
        input.get_values_for_context(self, mask)
    }
}

pub trait FieldInput {
    fn debug_name(&self) -> &str;
    fn type_name(&self) -> &str;
    fn socket_inspection_name(&self) -> String { self.debug_name().to_string() }
    fn get_values_for_context(&self, context: &FieldContext, mask: &[i64]) -> FieldInputValues {
        let _ = mask;
        context.values.get(self.debug_name()).cloned()
            .unwrap_or_else(|| FieldInputValues::Single(Value::default_for(self.type_name())))
    }
    /// Identity contribution to the deep hash; default is the name/type.
    fn hash_unique(&self, hasher: &mut DefaultHasher) {
        self.debug_name().hash(hasher);
        self.type_name().hash(hasher);
    }
    fn foreach_recursive_field(&self, _visit: &mut dyn FnMut(&GField)) {}
}

/// A named input leaf.
pub struct NamedFieldInput {
    debug_name: String,
    type_name: String,
}
impl NamedFieldInput {
    pub fn new(type_name: &str, debug_name: &str) -> Rc<Self> {
        Rc::new(Self { debug_name: debug_name.into(), type_name: type_name.into() })
    }
}
impl FieldInput for NamedFieldInput {
    fn debug_name(&self) -> &str { &self.debug_name }
    fn type_name(&self) -> &str { &self.type_name }
}

/// Multi-function call node: inputs are fields, outputs are selected
/// by index. Parameter categories are recorded in signature order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamCategory { SingleInput, VectorInput, SingleOutput, VectorOutput, SingleMutable, VectorMutable }

pub type CallFn = Rc<dyn Fn(&[i64], &mut [Vec<Value>])>;

pub struct FieldOperation {
    pub fn_name: String,
    pub function: CallFn,
    pub inputs: Vec<GField>,
    pub param_categories: Vec<ParamCategory>,
    pub output_type_names: Vec<String>,
}
impl FieldOperation {
    pub fn from(fn_name: &str, function: CallFn, inputs: Vec<GField>,
                output_type_names: Vec<String>) -> Rc<Self> {
        let mut param_categories = vec![ParamCategory::SingleInput; inputs.len()];
        param_categories.extend(vec![ParamCategory::SingleOutput; output_type_names.len()]);
        Rc::new(Self { fn_name: fn_name.into(), function, inputs, param_categories, output_type_names })
    }
    pub fn output_type_name(&self, output_index: usize) -> &str {
        &self.output_type_names[output_index]
    }
    /// All field inputs reachable from this operation, deduplicated.
    pub fn field_input_names(&self) -> HashSet<String> {
        let mut names = HashSet::new();
        for input in &self.inputs {
            names.extend(input.field_input_names());
        }
        names
    }
}

#[derive(Clone)]
pub enum FieldNode {
    Constant(Value),
    Input(Rc<dyn FieldInput>),
    Operation(Rc<FieldOperation>),
    /// Non-owning reference in upstream; an Rc alias here.
    Ref(Rc<GField>),
}

/// Type-erased field.
#[derive(Clone)]
pub struct GField {
    pub node: FieldNode,
    pub output_index: usize,
    pub type_name: String,
}
impl core::fmt::Debug for GField {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("GField")
            .field("output_index", &self.output_index)
            .field("type_name", &self.type_name)
            .finish_non_exhaustive()
    }
}
impl GField {
    pub fn from_constant(value: Value) -> Self {
        let type_name = value.type_name().to_string();
        Self { node: FieldNode::Constant(value), output_index: 0, type_name }
    }
    pub fn from_input(input: Rc<dyn FieldInput>) -> Self {
        let type_name = input.type_name().to_string();
        Self { node: FieldNode::Input(input), output_index: 0, type_name }
    }
    pub fn from_operation(operation: Rc<FieldOperation>, output_index: usize) -> Self {
        let type_name = operation.output_type_name(output_index).to_string();
        Self { node: FieldNode::Operation(operation), output_index, type_name }
    }
    pub fn from_non_owning_ref(field: &GField) -> Self {
        Self { node: FieldNode::Ref(Rc::new(field.clone())),
               output_index: field.output_index, type_name: field.type_name.clone() }
    }
    pub fn deref_field_ref(&self) -> &GField {
        match &self.node {
            FieldNode::Ref(inner) => inner.deref_field_ref(),
            _ => self,
        }
    }
    pub fn depends_on_input(&self) -> bool {
        match &self.deref_field_ref().node {
            FieldNode::Constant(_) => false,
            FieldNode::Input(_) => true,
            FieldNode::Operation(op) => op.inputs.iter().any(|i| i.depends_on_input()),
            FieldNode::Ref(_) => unreachable!(),
        }
    }
    pub fn get_if_constant(&self) -> Option<&Value> {
        match &self.deref_field_ref().node {
            FieldNode::Constant(v) => Some(v),
            _ => None,
        }
    }
    pub fn field_input_names(&self) -> HashSet<String> {
        match &self.deref_field_ref().node {
            FieldNode::Constant(_) => HashSet::new(),
            FieldNode::Input(input) => HashSet::from([input.debug_name().to_string()]),
            FieldNode::Operation(op) => op.field_input_names(),
            FieldNode::Ref(_) => unreachable!(),
        }
    }
    pub fn try_extract_operation(&self) -> Option<Rc<FieldOperation>> {
        match &self.deref_field_ref().node {
            FieldNode::Operation(op) => Some(op.clone()),
            _ => None,
        }
    }
    /// Deep structural hash, memoized per node identity in the cache.
    pub fn hash_deep(&self, cache: &mut FieldHashDeep) -> u64 {
        cache.ensure(self)
    }
    pub fn hash(&self) -> u64 {
        let mut cache = FieldHashDeep::default();
        self.hash_deep(&mut cache)
    }
    pub fn foreach_recursive_field(&self, visit: &mut dyn FnMut(&GField)) {
        visit(self);
        if let FieldNode::Operation(op) = &self.deref_field_ref().node {
            for input in &op.inputs {
                input.foreach_recursive_field(visit);
            }
        }
    }
}
impl PartialEq for GField {
    fn eq(&self, other: &Self) -> bool {
        let a = self.deref_field_ref();
        let b = other.deref_field_ref();
        if a.output_index != b.output_index || a.type_name != b.type_name {
            return false;
        }
        match (&a.node, &b.node) {
            (FieldNode::Constant(x), FieldNode::Constant(y)) => x == y,
            (FieldNode::Input(x), FieldNode::Input(y)) => {
                x.debug_name() == y.debug_name() && x.type_name() == y.type_name()
            }
            (FieldNode::Operation(x), FieldNode::Operation(y)) => {
                x.fn_name == y.fn_name && x.inputs == y.inputs
                    && x.output_type_names == y.output_type_names
            }
            _ => false,
        }
    }
}

/// Memoized deep hashing of field trees (upstream: XXH3-128 over the
/// hashed structure; here the standard hasher over the same structure).
#[derive(Default)]
pub struct FieldHashDeep {
    // Keyed by node identity plus output index, matching upstream's
    // GFieldRef cache key (which includes output_i for operations).
    cache: HashMap<(usize, usize), u64>,
}
impl FieldHashDeep {
    pub fn ensure(&mut self, field: &GField) -> u64 {
        let field = field.deref_field_ref();
        let node_ptr = match &field.node {
            FieldNode::Operation(op) => Rc::as_ptr(op) as *const () as usize,
            FieldNode::Input(input) => Rc::as_ptr(input) as *const () as usize,
            _ => 0,
        };
        let key = (node_ptr, field.output_index);
        if node_ptr != 0 {
            if let Some(hash) = self.cache.get(&key) {
                // Upstream returns the cached hash as-is; output_index is
                // already folded into it when first computed below, so
                // re-hashing it here made repeat lookups differ.
                return *hash;
            }
        }
        let mut h = DefaultHasher::new();
        field.type_name.hash(&mut h);
        field.output_index.hash(&mut h);
        match &field.node {
            FieldNode::Constant(value) => value.hash_into(&mut h),
            FieldNode::Input(input) => input.hash_unique(&mut h),
            FieldNode::Operation(op) => {
                op.fn_name.hash(&mut h);
                for input in &op.inputs {
                    self.ensure(input).hash(&mut h);
                }
            }
            FieldNode::Ref(_) => unreachable!(),
        }
        let hash = h.finish();
        if node_ptr != 0 { self.cache.insert(key, hash); }
        hash
    }
    pub fn lookup(&mut self, field: &GField) -> u64 { self.ensure(field) }
}

/// Typed field wrapper.
#[derive(Clone)]
pub struct Field<T> {
    field: GField,
    marker: PhantomData<T>,
}
impl<T> Field<T> {
    pub fn from_gfield(field: GField) -> Self { Self { field, marker: PhantomData } }
    pub fn as_gfield(&self) -> &GField { &self.field }
    pub fn into_gfield(self) -> GField { self.field }
    pub fn depends_on_input(&self) -> bool { self.field.depends_on_input() }
    pub fn hash(&self) -> u64 { self.field.hash() }
    pub fn from_non_owning_ref(field: &Field<T>) -> Self {
        Self::from_gfield(GField::from_non_owning_ref(&field.field))
    }
}
impl Field<i32> {
    pub fn constant(value: i32) -> Self { Self::from_gfield(GField::from_constant(Value::Int(value))) }
    pub fn get_if_constant(&self) -> Option<i32> {
        match self.field.get_if_constant() { Some(Value::Int(v)) => Some(*v), _ => None }
    }
    pub fn is_constant(&self, value: i32) -> bool { self.get_if_constant() == Some(value) }
}
impl Field<bool> {
    pub fn constant(value: bool) -> Self { Self::from_gfield(GField::from_constant(Value::Bool(value))) }
    pub fn get_if_constant(&self) -> Option<bool> {
        match self.field.get_if_constant() { Some(Value::Bool(v)) => Some(*v), _ => None }
    }
    pub fn is_constant(&self, value: bool) -> bool { self.get_if_constant() == Some(value) }
}
impl<T> PartialEq for Field<T> {
    fn eq(&self, other: &Self) -> bool { self.field == other.field }
}

/// The index input: value equals the element index.
pub struct IndexFieldInput;
impl FieldInput for IndexFieldInput {
    fn debug_name(&self) -> &str { "Index" }
    fn type_name(&self) -> &str { "int" }
    fn get_values_for_context(&self, _context: &FieldContext, mask: &[i64]) -> FieldInputValues {
        let size = mask.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
        FieldInputValues::Array((0..size).map(|i| Value::Int(i as i32)).collect())
    }
    fn hash_unique(&self, hasher: &mut DefaultHasher) {
        // Fixed identity byte, as upstream.
        0i8.hash(hasher);
    }
}
impl IndexFieldInput {
    pub fn get_field() -> Field<i32> {
        thread_local! {
            static FIELD: std::cell::RefCell<Option<Field<i32>>> =
                const { std::cell::RefCell::new(None) };
        }
        FIELD.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                *slot = Some(Field::from_gfield(GField::from_input(Rc::new(IndexFieldInput))));
            }
            slot.as_ref().unwrap().clone()
        })
    }
}

/// Boolean negation through the registered "!bool" operation shape.
pub fn invert_boolean_field(field: &Field<bool>) -> Field<bool> {
    let operation = FieldOperation::from("!bool",
        Rc::new(|mask, params| {
            for &i in mask {
                let value = match &params[0][i as usize] { Value::Bool(b) => *b, _ => unreachable!() };
                params[1][i as usize] = Value::Bool(!value);
            }
        }),
        vec![field.as_gfield().clone()],
        vec!["bool".into()]);
    Field::from_gfield(GField::from_operation(operation, 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants_inputs_operations() {
        let constant = Field::<i32>::constant(10);
        assert!(constant.is_constant(10));
        assert!(!constant.depends_on_input());
        let input = GField::from_input(NamedFieldInput::new("int", "Value"));
        assert!(input.depends_on_input());
        assert_eq!(input.field_input_names(), HashSet::from(["Value".to_string()]));
        let op = FieldOperation::from("inc",
            Rc::new(|_, _| {}), vec![input.clone()], vec!["int".into()]);
        let field = GField::from_operation(op, 0);
        assert!(field.depends_on_input());
        assert!(field.try_extract_operation().is_some());
        assert_eq!(field, field.clone());
        assert_ne!(field.hash(), constant.hash());
        // Deep hash is stable and shared subtrees hash equally.
        let mut cache = FieldHashDeep::default();
        assert_eq!(field.hash_deep(&mut cache), field.hash_deep(&mut cache));
        let referenced = GField::from_non_owning_ref(&field);
        assert_eq!(referenced, field);
    }
    #[test]
    fn index_input_and_invert() {
        let index = IndexFieldInput::get_field();
        assert!(index.depends_on_input());
        let context = FieldContext::default();
        let values = context.get_values_for_input(&IndexFieldInput, &[0, 1, 2, 3]);
        assert_eq!(values.get(3), &Value::Int(3));
        let inverted = invert_boolean_field(&Field::<bool>::constant(true));
        assert!(inverted.as_gfield().try_extract_operation().is_some());
        assert_eq!(inverted.as_gfield().type_name, "bool");
    }
}
