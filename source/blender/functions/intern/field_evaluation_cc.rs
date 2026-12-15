//! Rust port of upstream Blender file `source/blender/functions/intern/field_evaluation.cc`.
//! Field evaluation: tree preprocessing, deduplication, varying vs constant fields, evaluator with destinations and selection.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/field_evaluation.cc";
pub const ORIGINAL_LINES: u32 = 643;
pub const STATUS: &str = "written-partial: procedure-based execution replaced by direct tree evaluation with the same dedup/varying/constant split; Value-enum arrays";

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
    cache: HashMap<usize, u64>,
}
impl FieldHashDeep {
    pub fn ensure(&mut self, field: &GField) -> u64 {
        let field = field.deref_field_ref();
        let key = match &field.node {
            FieldNode::Operation(op) => Rc::as_ptr(op) as *const () as usize,
            FieldNode::Input(input) => Rc::as_ptr(input) as *const () as usize,
            _ => 0,
        };
        if key != 0 {
            if let Some(hash) = self.cache.get(&key) {
                // Output index distinguishes multi-output operations.
                let mut h = DefaultHasher::new();
                hash.hash(&mut h);
                field.output_index.hash(&mut h);
                return h.finish();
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
        if key != 0 { self.cache.insert(key, hash); }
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


/// Result of evaluating one field: broadcast single or per-index array.
#[derive(Clone, Debug, PartialEq)]
pub enum Evaluated {
    Single(Value),
    Array(Vec<Value>),
}
impl Evaluated {
    pub fn get(&self, index: i64) -> &Value {
        match self {
            Evaluated::Single(v) => v,
            Evaluated::Array(a) => &a[index as usize],
        }
    }
    pub fn is_single(&self) -> bool { matches!(self, Evaluated::Single(_)) }
    pub fn materialize(&self, mask: &[i64], array_size: usize) -> Vec<Value> {
        let mut out = vec![Value::default_for(self.get(0).type_name()); array_size];
        for &i in mask {
            out[i as usize] = self.get(i).clone();
        }
        out
    }
}

pub struct FieldTreeInfo {
    pub deep_hashes: FieldHashDeep,
    /// input hash -> hashes of fields using it
    pub field_users: HashMap<u64, Vec<u64>>,
    pub deduplicated_input_hashes: Vec<u64>,
    pub deduplicated_inputs: Vec<GField>,
}

/// Walk entry fields, deduplicate inputs by deep hash and record users.
pub fn preprocess_field_tree(entry_fields: &[GField]) -> FieldTreeInfo {
    let mut info = FieldTreeInfo {
        deep_hashes: FieldHashDeep::default(),
        field_users: HashMap::new(),
        deduplicated_input_hashes: Vec::new(),
        deduplicated_inputs: Vec::new(),
    };
    let mut handled: HashSet<u64> = HashSet::new();
    let mut stack: Vec<GField> = Vec::new();
    for field in entry_fields {
        let hash = info.deep_hashes.ensure(field);
        if handled.insert(hash) {
            stack.push(field.clone());
        }
    }
    while let Some(field) = stack.pop() {
        let hash = info.deep_hashes.ensure(&field);
        match &field.deref_field_ref().node {
            FieldNode::Input(_) => {
                if !info.deduplicated_input_hashes.contains(&hash) {
                    info.deduplicated_input_hashes.push(hash);
                    info.deduplicated_inputs.push(field.clone());
                }
            }
            FieldNode::Operation(op) => {
                for input in &op.inputs {
                    let input_hash = info.deep_hashes.ensure(input);
                    info.field_users.entry(input_hash).or_default().push(hash);
                    if handled.insert(input_hash) {
                        stack.push(input.clone());
                    }
                }
            }
            _ => {}
        }
    }
    info
}

fn get_field_context_inputs(info: &FieldTreeInfo, mask: &[i64],
                            context: &FieldContext) -> Vec<FieldInputValues> {
    info.deduplicated_inputs.iter().map(|field| {
        match &field.deref_field_ref().node {
            FieldNode::Input(input) => context.get_values_for_input(&**input, mask),
            _ => unreachable!(),
        }
    }).collect()
}

/// Fields whose value varies across the mask: users of non-single
/// inputs, transitively.
pub fn find_varying_fields(info: &FieldTreeInfo,
                           context_inputs: &[FieldInputValues]) -> HashSet<u64> {
    let mut found: HashSet<u64> = HashSet::new();
    let mut stack: Vec<u64> = Vec::new();
    for (index, values) in context_inputs.iter().enumerate() {
        if values.is_single() { continue; }
        let hash = info.deduplicated_input_hashes[index];
        if let Some(users) = info.field_users.get(&hash) {
            for &user in users {
                if found.insert(user) { stack.push(user); }
            }
        }
    }
    while let Some(field) = stack.pop() {
        if let Some(users) = info.field_users.get(&field) {
            for &user in users {
                if found.insert(user) { stack.push(user); }
            }
        }
    }
    found
}

struct Evaluator<'a> {
    mask: &'a [i64],
    array_size: usize,
    context_inputs: HashMap<u64, FieldInputValues>,
    memo: HashMap<u64, Evaluated>,
    hashes: FieldHashDeep,
}
impl<'a> Evaluator<'a> {
    fn evaluate(&mut self, field: &GField) -> Evaluated {
        let hash = self.hashes.ensure(field);
        if let Some(cached) = self.memo.get(&hash) {
            return cached.clone();
        }
        let result = match &field.deref_field_ref().node {
            FieldNode::Constant(value) => Evaluated::Single(value.clone()),
            FieldNode::Input(_) => match self.context_inputs.get(&hash) {
                Some(FieldInputValues::Single(v)) => Evaluated::Single(v.clone()),
                Some(FieldInputValues::Array(a)) => Evaluated::Array(a.clone()),
                None => Evaluated::Single(Value::default_for(&field.type_name)),
            },
            FieldNode::Operation(op) => {
                let op = op.clone();
                let output_index = field.output_index;
                // Parameter arrays: inputs first, then outputs.
                let mut params: Vec<Vec<Value>> = Vec::new();
                for input in &op.inputs {
                    let evaluated = self.evaluate(input);
                    params.push(evaluated.materialize(self.mask, self.array_size));
                }
                for type_name in &op.output_type_names {
                    params.push(vec![Value::default_for(type_name); self.array_size]);
                }
                (op.function)(self.mask, &mut params);
                let output = params[op.inputs.len() + output_index].clone();
                // A constant result over a single-element mask stays single.
                if self.mask.len() == 1 {
                    Evaluated::Single(output[self.mask[0] as usize].clone())
                } else {
                    Evaluated::Array(output)
                }
            }
            FieldNode::Ref(_) => unreachable!(),
        };
        self.memo.insert(hash, result.clone());
        result
    }
}

/// Evaluate fields over a mask. Deduplicated subtrees are computed
/// once; fields that do not vary are evaluated on a single element
/// and broadcast.
pub fn evaluate_fields(fields: &[GField], mask: &[i64],
                       context: &FieldContext) -> Vec<Evaluated> {
    let array_size = mask.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
    let mut info = preprocess_field_tree(fields);
    let context_inputs = get_field_context_inputs(&info, mask, context);
    let varying = find_varying_fields(&info, &context_inputs);
    let input_map: HashMap<u64, FieldInputValues> = info.deduplicated_input_hashes.iter()
        .copied().zip(context_inputs).collect();
    let mut results: Vec<Option<Evaluated>> = vec![None; fields.len()];
    // Varying fields over the full mask.
    let mut evaluator = Evaluator {
        mask, array_size, context_inputs: input_map.clone(),
        memo: HashMap::new(), hashes: FieldHashDeep::default(),
    };
    for (index, field) in fields.iter().enumerate() {
        let hash = info.deep_hashes.ensure(field);
        if varying.contains(&hash) || matches!(field.deref_field_ref().node, FieldNode::Input(_)) {
            results[index] = Some(evaluator.evaluate(field));
        }
    }
    // Constant fields on a one-element mask, broadcast as singles.
    let single_mask = [0i64];
    let mut constant_evaluator = Evaluator {
        mask: &single_mask, array_size: 1, context_inputs: input_map,
        memo: HashMap::new(), hashes: FieldHashDeep::default(),
    };
    for (index, field) in fields.iter().enumerate() {
        if results[index].is_none() {
            let evaluated = constant_evaluator.evaluate(field);
            results[index] = Some(Evaluated::Single(evaluated.get(0).clone()));
        }
    }
    results.into_iter().map(|r| r.unwrap()).collect()
}

pub fn evaluate_constant_field(field: &GField) -> Value {
    let context = FieldContext::default();
    evaluate_fields(std::slice::from_ref(field), &[0], &context)[0].get(0).clone()
}

/// Fold a field to a constant when it does not depend on any input.
pub fn make_field_constant_if_possible(field: GField) -> GField {
    if field.depends_on_input() {
        return field;
    }
    GField::from_constant(evaluate_constant_field(&field))
}

/// Indices of `full_mask` where the selection field is true.
pub fn index_mask_from_selection(selection: &Evaluated, full_mask: &[i64]) -> Vec<i64> {
    full_mask.iter().copied()
        .filter(|&i| matches!(selection.get(i), Value::Bool(true)))
        .collect()
}

/// Collects fields to evaluate, optionally with destination arrays or
/// a boolean selection field, then evaluates them together.
pub struct FieldEvaluator {
    mask: Vec<i64>,
    context: FieldContext,
    fields: Vec<GField>,
    destinations: Vec<Option<Vec<Value>>>,
    selection: Option<GField>,
    evaluated: Vec<Evaluated>,
    selection_mask: Option<Vec<i64>>,
    is_evaluated: bool,
}
impl FieldEvaluator {
    pub fn new(mask: Vec<i64>, context: FieldContext) -> Self {
        Self { mask, context, fields: Vec::new(), destinations: Vec::new(),
            selection: None, evaluated: Vec::new(), selection_mask: None,
            is_evaluated: false }
    }
    pub fn set_selection(&mut self, selection: GField) {
        assert!(!self.is_evaluated);
        self.selection = Some(selection);
    }
    pub fn add(&mut self, field: GField) -> usize {
        self.fields.push(field);
        self.destinations.push(None);
        self.fields.len() - 1
    }
    pub fn add_with_destination(&mut self, field: GField, destination: Vec<Value>) -> usize {
        self.fields.push(field);
        self.destinations.push(Some(destination));
        self.fields.len() - 1
    }
    pub fn evaluate(&mut self) {
        assert!(!self.is_evaluated);
        self.is_evaluated = true;
        let effective_mask = match &self.selection {
            Some(selection) => {
                let evaluated = evaluate_fields(
                    std::slice::from_ref(selection), &self.mask, &self.context);
                let mask = index_mask_from_selection(&evaluated[0], &self.mask);
                self.selection_mask = Some(mask.clone());
                mask
            }
            None => self.mask.clone(),
        };
        self.evaluated = evaluate_fields(&self.fields, &effective_mask, &self.context);
        // Write into destinations over the effective mask.
        for (index, destination) in self.destinations.iter_mut().enumerate() {
            if let Some(destination) = destination {
                for &i in &effective_mask {
                    if (i as usize) < destination.len() {
                        destination[i as usize] = self.evaluated[index].get(i).clone();
                    }
                }
            }
        }
    }
    pub fn get_evaluated(&self, field_index: usize) -> &Evaluated {
        assert!(self.is_evaluated);
        &self.evaluated[field_index]
    }
    pub fn take_destination(&mut self, field_index: usize) -> Option<Vec<Value>> {
        self.destinations[field_index].take()
    }
    pub fn get_evaluated_selection_as_mask(&self) -> Vec<i64> {
        assert!(self.is_evaluated);
        self.selection_mask.clone().unwrap_or_else(|| self.mask.clone())
    }
    pub fn get_evaluated_as_mask(&self, field_index: usize) -> Vec<i64> {
        assert!(self.is_evaluated);
        index_mask_from_selection(&self.evaluated[field_index], &self.mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn add_field(a: GField, b: GField) -> GField {
        let op = FieldOperation::from("add",
            Rc::new(|mask, params| {
                for &i in mask {
                    let x = match &params[0][i as usize] { Value::Int(v) => *v, _ => unreachable!() };
                    let y = match &params[1][i as usize] { Value::Int(v) => *v, _ => unreachable!() };
                    params[2][i as usize] = Value::Int(x + y);
                }
            }),
            vec![a, b], vec!["int".into()]);
        GField::from_operation(op, 0)
    }
    #[test]
    fn evaluate_varying_and_constant() {
        let index = IndexFieldInput::get_field().into_gfield();
        let field = add_field(index, GField::from_constant(Value::Int(10)));
        let constant = add_field(GField::from_constant(Value::Int(1)),
                                 GField::from_constant(Value::Int(2)));
        let results = evaluate_fields(&[field, constant.clone()], &[0, 1, 2, 3],
                                      &FieldContext::default());
        assert_eq!(results[0].get(3), &Value::Int(13));
        assert!(results[1].is_single());
        assert_eq!(results[1].get(0), &Value::Int(3));
        assert_eq!(evaluate_constant_field(&constant), Value::Int(3));
        let folded = make_field_constant_if_possible(constant);
        assert_eq!(folded.get_if_constant(), Some(&Value::Int(3)));
    }
    #[test]
    fn evaluator_with_selection_and_destination() {
        let index = IndexFieldInput::get_field().into_gfield();
        let mut evaluator = FieldEvaluator::new(vec![0, 1, 2, 3], FieldContext::default());
        // Selection: index > 1, built as a constant-folded comparison op.
        let selection_op = FieldOperation::from("gt",
            Rc::new(|mask, params| {
                for &i in mask {
                    let x = match &params[0][i as usize] { Value::Int(v) => *v, _ => unreachable!() };
                    params[1][i as usize] = Value::Bool(x > 1);
                }
            }),
            vec![index.clone()], vec!["bool".into()]);
        evaluator.set_selection(GField::from_operation(selection_op, 0));
        let field_index = evaluator.add_with_destination(
            add_field(index, GField::from_constant(Value::Int(100))),
            vec![Value::Int(0); 4]);
        evaluator.evaluate();
        assert_eq!(evaluator.get_evaluated_selection_as_mask(), vec![2, 3]);
        assert_eq!(evaluator.get_evaluated(field_index).get(3), &Value::Int(103));
        let destination = evaluator.take_destination(field_index).unwrap();
        assert_eq!(destination[0], Value::Int(0));
        assert_eq!(destination[2], Value::Int(102));
    }
}
