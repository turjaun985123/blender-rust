// RNA property comparison and library-override engine, modelled over a
// generic property-value tree: overridable/comparable checks, equality
// with unset modes, copy, diff -> override operations (replace/add/
// subtract/multiply, collection insert/remove), store of second operands,
// apply (incl. differential ops and ID-pointer skipping), struct matching
// with create/restore, collection sub-item lookup by name/index/ID, and
// override status reporting. Real Main/ID graph walking, embedded-ID
// owner resolution and resync tagging need the full runtime (omissions).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_access_compare_override.cc";
pub const ORIGINAL_LINES: usize = 2002;
pub const STATUS: &str = "written-partial: real Main/ID traversal, embedded-ID (shape-key/node-tree) owner resolution, custom per-property override callbacks and resync tagging need RNA/liboverride runtime";

pub const RNA_PATH_BUFFSIZE: usize = 8192;

// RNA_types.hh PropertyOverrideFlag.
pub const PROPOVERRIDE_OVERRIDABLE_LIBRARY: i32 = 1 << 0;
pub const PROPOVERRIDE_NO_COMPARISON: i32 = 1 << 1;
pub const PROPOVERRIDE_IGNORE: i32 = 1 << 2;
pub const PROPOVERRIDE_LIBRARY_INSERTION: i32 = 1 << 10;
pub const PROPOVERRIDE_NO_PROP_NAME: i32 = 1 << 11;
// IDProperty flags.
pub const IDP_FLAG_OVERRIDABLE_LIBRARY: i32 = 1 << 0;
pub const IDP_FLAG_STATIC_TYPE: i32 = 1 << 4;

// RNA_access.hh enums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareMode { Strict, UnsetMatchAny, UnsetMatchNone, Compare }
pub const RNA_OVERRIDE_COMPARE_IGNORE_NON_OVERRIDABLE: i32 = 1 << 0;
pub const RNA_OVERRIDE_COMPARE_IGNORE_OVERRIDDEN: i32 = 1 << 1;
pub const RNA_OVERRIDE_COMPARE_CREATE: i32 = 1 << 16;
pub const RNA_OVERRIDE_COMPARE_RESTORE: i32 = 1 << 17;
pub const RNA_OVERRIDE_COMPARE_TAG_FOR_RESTORE: i32 = 1 << 18;
pub const RNA_OVERRIDE_MATCH_RESULT_CREATED: i32 = 1 << 0;
pub const RNA_OVERRIDE_MATCH_RESULT_RESTORE_TAGGED: i32 = 1 << 1;
pub const RNA_OVERRIDE_MATCH_RESULT_RESTORED: i32 = 1 << 2;
pub const RNA_OVERRIDE_APPLY_FLAG_IGNORE_ID_POINTERS: i32 = 1 << 0;
pub const RNA_OVERRIDE_APPLY_FLAG_SKIP_RESYNC_CHECK: i32 = 1 << 1;
pub const RNA_OVERRIDE_APPLY_FLAG_RESTORE_ONLY: i32 = 1 << 2;
pub const STATUS_LIB_OVERRIDABLE: i32 = 1 << 0;
pub const STATUS_LIB_OVERRIDDEN: i32 = 1 << 1;
pub const STATUS_LIB_OVERRIDE_MANDATORY: i32 = 1 << 2;
pub const STATUS_LIB_OVERRIDE_LOCKED: i32 = 1 << 3;
pub const STATUS_DYN_OVERRIDABLE: i32 = 1 << 8;
pub const STATUS_DYN_OVERRIDDEN: i32 = 1 << 9;

// DNA_ID.h override operation kinds (subset used here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideOp {
    Noop, Replace, InsertAfter, InsertBefore, Remove,
    Add, Subtract, Multiply, Custom,
}
pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID: i32 = 1 << 0;
pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE: i32 = 1 << 1;
pub const LIBOVERRIDE_OP_FLAG_MANDATORY: i32 = 1 << 2;
pub const LIBOVERRIDE_OP_FLAG_LOCKED: i32 = 1 << 3;
pub const LIBOVERRIDE_PROP_TAG_NEEDS_RESTORE: i32 = 1 << 0;
pub const LIBOVERRIDE_PROP_OP_TAG_UNUSED: i32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropType { Boolean, Int, Float, Enum, String, Pointer, Collection }

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Unset,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    /// ID pointer by name (None = null).
    IdPointer(Option<String>),
    /// Nested struct: ordered (identifier, value) properties.
    Struct(Vec<(String, Value)>),
    /// Collection items, each optionally named / ID-identified.
    Collection(Vec<CollectionItem>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct CollectionItem {
    pub name: Option<String>,
    pub id_name: Option<String>,
    pub value: Value,
}
impl CollectionItem {
    pub fn named(name: &str, value: Value) -> Self {
        Self { name: Some(name.into()), id_name: None, value }
    }
    pub fn plain(value: Value) -> Self { Self { name: None, id_name: None, value } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyDef {
    pub identifier: String,
    pub prop_type: PropType,
    pub flag_override: i32,
    pub editable: bool,
    /// True for pure custom properties (IDProperty), false for RNA props.
    pub is_id_property: bool,
    pub idprop_flag: i32,
    /// Name of a custom override-apply callback, if any.
    pub override_apply: Option<String>,
}
impl PropertyDef {
    pub fn rna(identifier: &str, prop_type: PropType, flag_override: i32) -> Self {
        Self { identifier: identifier.into(), prop_type, flag_override, editable: true,
               is_id_property: false, idprop_flag: 0, override_apply: None }
    }
}

pub fn rna_property_override_flag(prop: &PropertyDef) -> i32 { prop.flag_override }

/// Which apply callback a property uses: IDProps and props without a
/// custom callback use the default.
pub fn property_override_apply_get(prop: &PropertyDef) -> &str {
    if prop.is_id_property { return "default"; }
    prop.override_apply.as_deref().unwrap_or("default")
}

/// Local-insertion owners (constraint/modifier/NLA track/camera background/
/// bone collection flagged override-library-local) make their properties
/// overridable regardless of the property flag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnerContext {
    pub constraint_local: bool,
    pub modifier_local: bool,
    pub nla_track_local: bool,
    pub camera_bg_local: bool,
    pub bone_collection_local: bool,
}
impl OwnerContext {
    fn any_local(&self) -> bool {
        self.constraint_local || self.modifier_local || self.nla_track_local
            || self.camera_bg_local || self.bone_collection_local
    }
}

pub fn rna_property_overridable_get(owner: &OwnerContext, prop: &PropertyDef) -> bool {
    if !prop.is_id_property {
        if owner.any_local() { return true; }
        return prop.flag_override & PROPOVERRIDE_NO_COMPARISON == 0
            && prop.flag_override & PROPOVERRIDE_OVERRIDABLE_LIBRARY != 0;
    }
    prop.idprop_flag & IDP_FLAG_OVERRIDABLE_LIBRARY != 0
}

/// Only pure custom properties can have their overridable flag toggled.
pub fn rna_property_overridable_library_set(prop: &mut PropertyDef, is_overridable: bool) -> bool {
    if prop.is_id_property {
        let flags = IDP_FLAG_OVERRIDABLE_LIBRARY | IDP_FLAG_STATIC_TYPE;
        if is_overridable { prop.idprop_flag |= flags; } else { prop.idprop_flag &= !flags; }
        return true;
    }
    false
}

pub fn rna_property_dynamic_overridable_get(prop: &PropertyDef) -> bool {
    matches!(prop.prop_type, PropType::Boolean | PropType::Int | PropType::Float | PropType::Enum)
}

pub fn rna_property_comparable(prop: &PropertyDef) -> bool {
    prop.flag_override & PROPOVERRIDE_NO_COMPARISON == 0
}

// ---- override storage model ----
#[derive(Clone, Debug, PartialEq)]
pub struct OverrideOperation {
    pub operation: OverrideOp,
    pub flag: i32,
    pub subitem_local_name: Option<String>,
    pub subitem_reference_name: Option<String>,
    pub subitem_local_index: i32,
    pub subitem_reference_index: i32,
    pub subitem_local_id: Option<String>,
    pub subitem_reference_id: Option<String>,
    pub tag: i32,
}
impl OverrideOperation {
    pub fn replace() -> Self {
        Self { operation: OverrideOp::Replace, flag: 0, subitem_local_name: None,
               subitem_reference_name: None, subitem_local_index: -1,
               subitem_reference_index: -1, subitem_local_id: None,
               subitem_reference_id: None, tag: 0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OverrideProperty {
    pub rna_path: String,
    pub operations: Vec<OverrideOperation>,
    pub tag: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LibOverride {
    pub properties: Vec<OverrideProperty>,
}
impl LibOverride {
    pub fn property_find(&self, rna_path: &str) -> Option<&OverrideProperty> {
        self.properties.iter().find(|p| p.rna_path == rna_path)
    }
    pub fn property_find_mut(&mut self, rna_path: &str) -> Option<&mut OverrideProperty> {
        self.properties.iter_mut().find(|p| p.rna_path == rna_path)
    }
    pub fn operation_find(&self, rna_path: &str, op: OverrideOp) -> Option<&OverrideOperation> {
        self.property_find(rna_path)?.operations.iter().find(|o| o.operation == op)
    }
}

pub fn rna_property_overridden(is_override_library: bool, liboverride: Option<&LibOverride>,
                               rna_path: Option<&str>) -> bool {
    match (is_override_library, liboverride, rna_path) {
        (true, Some(lo), Some(path)) => lo.property_find(path).is_some(),
        _ => false,
    }
}

// ---- comparison ----
/// Three-way diff: 0 equal, -1 lesser, 1 greater/undetermined.
pub fn value_diff(a: &Value, b: &Value, mode: CompareMode) -> i32 {
    match (a, b) {
        (Value::Unset, Value::Unset) => 0,
        (Value::Unset, _) | (_, Value::Unset) => match mode {
            CompareMode::UnsetMatchAny => 0,
            _ => 1,
        },
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y) as i32,
        (Value::Int(x), Value::Int(y)) => x.cmp(y) as i32,
        (Value::Float(x), Value::Float(y)) => {
            if x == y { 0 } else if x < y { -1 } else { 1 }
        }
        (Value::Str(x), Value::Str(y)) => x.cmp(y) as i32,
        (Value::IdPointer(x), Value::IdPointer(y)) => x.cmp(y) as i32,
        (Value::Struct(x), Value::Struct(y)) => {
            for ((ka, va), (kb, vb)) in x.iter().zip(y.iter()) {
                if ka != kb { return 1; }
                let d = value_diff(va, vb, mode);
                if d != 0 { return d; }
            }
            x.len().cmp(&y.len()) as i32
        }
        (Value::Collection(x), Value::Collection(y)) => {
            for (ia, ib) in x.iter().zip(y.iter()) {
                let d = value_diff(&ia.value, &ib.value, mode);
                if d != 0 { return d; }
            }
            x.len().cmp(&y.len()) as i32
        }
        _ => 1,
    }
}

pub fn rna_property_equals(a: &Value, b: &Value, mode: CompareMode) -> bool {
    value_diff(a, b, mode) == 0
}

/// Struct equality over named properties; different type names never match,
/// two absent structs match.
pub fn rna_struct_equals(a: Option<(&str, &[(String, Value)])>,
                         b: Option<(&str, &[(String, Value)])>,
                         mode: CompareMode) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some((ta, pa)), Some((tb, pb))) => {
            ta == tb && pa.len() == pb.len()
                && pa.iter().zip(pb.iter()).all(|((ka, va), (kb, vb))| {
                    ka == kb && rna_property_equals(va, vb, mode)
                })
        }
        _ => false,
    }
}

pub fn rna_struct_override_type_matches(type_a: &str, type_b: &str) -> bool { type_a == type_b }

pub fn rna_property_override_definition_matches(a: &PropertyDef, b: &PropertyDef) -> bool {
    a.identifier == b.identifier && a.prop_type == b.prop_type
        && property_override_apply_get(a) == property_override_apply_get(b)
}

// ---- copy / apply ----
fn apply_numeric(op: OverrideOp, dst: &Value, src: &Value, storage: Option<&Value>) -> Option<Value> {
    // Differential ops: result = src + (local - reference) etc., where the
    // storage operand holds the reference value.
    match (dst, src) {
        (Value::Int(d), Value::Int(s)) => {
            let r = match storage { Some(Value::Int(r)) => *r, _ => 0 };
            Some(Value::Int(match op {
                OverrideOp::Add => s + (d - r),
                OverrideOp::Subtract => s - (d - r),
                OverrideOp::Multiply => if r != 0 { s * d / r } else { *s },
                _ => *s,
            }))
        }
        (Value::Float(d), Value::Float(s)) => {
            let r = match storage { Some(Value::Float(r)) => *r, _ => 0.0 };
            Some(Value::Float(match op {
                OverrideOp::Add => s + (d - r),
                OverrideOp::Subtract => s - (d - r),
                OverrideOp::Multiply => if r != 0.0 { s * d / r } else { *s },
                _ => *s,
            }))
        }
        _ => None,
    }
}

/// Apply one override operation: `src` is the override (local) value,
/// `dst` receives the result, `storage` holds the reference operand for
/// differential operations. Returns false when skipped (ID-pointer
/// ignoring, restore-only filtering, no-op).
pub fn rna_property_override_operation_apply(
    dst: &mut Value, src: &Value, storage: Option<&Value>,
    op: &OverrideOperation, apply_flags: i32, prop_is_id_pointer: bool,
) -> bool {
    if op.operation == OverrideOp::Noop { return false; }
    if apply_flags & RNA_OVERRIDE_APPLY_FLAG_IGNORE_ID_POINTERS != 0
        && prop_is_id_pointer
        && op.flag & LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE == 0
        && !matches!(dst, Value::IdPointer(None))
    {
        return false;
    }
    match op.operation {
        OverrideOp::Add | OverrideOp::Subtract | OverrideOp::Multiply => {
            match apply_numeric(op.operation, src, dst, storage) {
                Some(v) => { *dst = v; true }
                None => false,
            }
        }
        OverrideOp::Replace | OverrideOp::Custom => { *dst = src.clone(); true }
        _ => false,
    }
}

/// Copy a property value, honouring editable state unless ignored or the
/// removed operation is custom; mismatched type/callback pairs refuse.
pub fn rna_property_copy(
    dst: &mut Value, src: &Value,
    to_prop: &PropertyDef, from_prop: &PropertyDef,
    ignore_non_editable: bool,
    removed_op: Option<&OverrideOperation>,
) -> bool {
    let ignore_editable = ignore_non_editable
        || removed_op.map(|o| o.operation == OverrideOp::Custom).unwrap_or(false);
    if !ignore_editable && !to_prop.editable { return false; }
    if to_prop.identifier != from_prop.identifier || to_prop.is_id_property != from_prop.is_id_property {
        if property_override_apply_get(to_prop) != property_override_apply_get(from_prop) {
            return false;
        }
        if to_prop.prop_type != from_prop.prop_type { return false; }
    }
    let mut op = OverrideOperation::replace();
    if let Some(removed) = removed_op {
        // Removing an override copies reference back: swap local/reference.
        op.subitem_local_name = removed.subitem_reference_name.clone();
        op.subitem_reference_name = removed.subitem_local_name.clone();
        op.subitem_local_index = removed.subitem_reference_index;
        op.subitem_reference_index = removed.subitem_local_index;
        op.subitem_local_id = removed.subitem_reference_id.clone();
        op.subitem_reference_id = removed.subitem_local_id.clone();
    }
    rna_property_override_operation_apply(dst, src, None, &op, 0,
                                          to_prop.prop_type == PropType::Pointer)
}

// ---- collection sub-item lookup ----
/// Match a sub-item by ID name when the operation uses IDs, else by name.
pub fn subitem_name_id_match(item: &CollectionItem, op: &OverrideOperation, local: bool) -> bool {
    if op.flag & LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID != 0 {
        let wanted = if local { &op.subitem_local_id } else { &op.subitem_reference_id };
        return wanted.is_some() && item.id_name.as_ref() == wanted.as_ref();
    }
    let wanted = if local { &op.subitem_local_name } else { &op.subitem_reference_name };
    wanted.is_some() && item.name.as_ref() == wanted.as_ref()
}

pub fn subitem_lookup(items: &[CollectionItem], op: &OverrideOperation, local: bool)
    -> Option<usize>
{
    if let Some(i) = items.iter().position(|it| subitem_name_id_match(it, op, local)) {
        return Some(i);
    }
    let index = if local { op.subitem_local_index } else { op.subitem_reference_index };
    if index >= 0 && (index as usize) < items.len() { Some(index as usize) } else { None }
}

// ---- diff -> operations, store, matches ----
/// Diff local vs reference for one property; when they differ and creation
/// is allowed, record a REPLACE operation (differential numeric ops keep
/// their existing operation kind). Returns the diff sign.
pub fn rna_property_override_diff(
    local: &Value, reference: &Value, rna_path: &str,
    prop: &PropertyDef, match_flags: i32,
    liboverride: Option<&mut LibOverride>, report_flags: &mut i32,
) -> i32 {
    if !rna_property_comparable(prop) { return 0; }
    let diff = value_diff(local, reference, CompareMode::Strict);
    if diff == 0 { return 0; }
    let overridable = rna_property_overridable_get(&OwnerContext::default(), prop);
    if match_flags & RNA_OVERRIDE_COMPARE_IGNORE_NON_OVERRIDABLE != 0 && !overridable {
        return 0;
    }
    if let Some(lo) = liboverride {
        if match_flags & RNA_OVERRIDE_COMPARE_IGNORE_OVERRIDDEN != 0
            && lo.property_find(rna_path).is_some()
        {
            return diff;
        }
        if match_flags & RNA_OVERRIDE_COMPARE_CREATE != 0 && overridable {
            if lo.property_find(rna_path).is_none() {
                lo.properties.push(OverrideProperty {
                    rna_path: rna_path.to_string(),
                    operations: vec![OverrideOperation::replace()],
                    tag: 0,
                });
                *report_flags |= RNA_OVERRIDE_MATCH_RESULT_CREATED;
            }
        } else if match_flags & RNA_OVERRIDE_COMPARE_TAG_FOR_RESTORE != 0 && !overridable {
            if let Some(p) = lo.property_find_mut(rna_path) {
                p.tag |= LIBOVERRIDE_PROP_TAG_NEEDS_RESTORE;
            } else {
                lo.properties.push(OverrideProperty {
                    rna_path: rna_path.to_string(), operations: vec![],
                    tag: LIBOVERRIDE_PROP_TAG_NEEDS_RESTORE,
                });
            }
            *report_flags |= RNA_OVERRIDE_MATCH_RESULT_RESTORE_TAGGED;
        }
    }
    diff
}

/// Store second operands: for differential operations the reference value
/// is copied into storage so apply can reconstruct the local delta.
pub fn rna_property_override_operation_store(
    storage: &mut Value, reference: &Value, op: &OverrideOperation,
) -> bool {
    match op.operation {
        OverrideOp::Add | OverrideOp::Subtract | OverrideOp::Multiply => {
            *storage = reference.clone();
            true
        }
        _ => false,
    }
}

/// Whole-struct match: diff every property, optionally creating overrides
/// or restoring reference values into local. Returns true when local ends
/// up matching reference (or every difference is covered by an override).
pub fn rna_struct_override_matches(
    local: &mut [(String, Value)], reference: &[(String, Value)],
    defs: &[PropertyDef], root_path: &str, match_flags: i32,
    liboverride: &mut LibOverride, report_flags: &mut i32,
) -> bool {
    let mut matches = true;
    for (identifier, local_value) in local.iter_mut() {
        let Some((_, reference_value)) = reference.iter().find(|(k, _)| k == identifier) else {
            matches = false;
            continue;
        };
        let Some(def) = defs.iter().find(|d| &d.identifier == identifier) else { continue };
        let path = if root_path.is_empty() { identifier.clone() }
                   else { format!("{root_path}.{identifier}") };
        let diff = rna_property_override_diff(
            local_value, reference_value, &path, def, match_flags,
            Some(liboverride), report_flags);
        if diff != 0 {
            if match_flags & RNA_OVERRIDE_COMPARE_RESTORE != 0
                && !rna_property_overridable_get(&OwnerContext::default(), def)
            {
                *local_value = reference_value.clone();
                *report_flags |= RNA_OVERRIDE_MATCH_RESULT_RESTORED;
            } else if liboverride.property_find(&path).is_none() {
                matches = false;
            }
        }
    }
    matches
}

/// Apply all recorded operations for a struct's properties.
pub fn rna_struct_override_apply(
    dst: &mut [(String, Value)], src: &[(String, Value)],
    storage: Option<&[(String, Value)]>,
    liboverride: &LibOverride, root_path: &str, apply_flags: i32,
) -> usize {
    let mut applied = 0;
    for property in &liboverride.properties {
        let Some(identifier) = property.rna_path.strip_prefix(root_path)
            .map(|rest| rest.trim_start_matches('.')) else { continue };
        if identifier.contains('.') { continue; }
        let Some((_, dst_value)) = dst.iter_mut().find(|(k, _)| k == identifier) else { continue };
        let Some((_, src_value)) = src.iter().find(|(k, _)| k == identifier) else { continue };
        let storage_value = storage.and_then(|s| s.iter().find(|(k, _)| k == identifier))
            .map(|(_, v)| v);
        for op in &property.operations {
            if apply_flags & RNA_OVERRIDE_APPLY_FLAG_RESTORE_ONLY != 0
                && property.tag & LIBOVERRIDE_PROP_TAG_NEEDS_RESTORE == 0
            {
                continue;
            }
            let is_id_pointer = matches!(src_value, Value::IdPointer(_));
            if rna_property_override_operation_apply(
                dst_value, src_value, storage_value, op, apply_flags, is_id_pointer)
            {
                applied += 1;
            }
        }
    }
    applied
}

/// Override status bits for one property.
pub fn rna_property_override_status(
    prop: &PropertyDef, owner: &OwnerContext,
    liboverride: Option<&LibOverride>, rna_path: &str,
    dynamically_overridden: bool,
) -> i32 {
    let mut status = 0;
    if rna_property_overridable_get(owner, prop) { status |= STATUS_LIB_OVERRIDABLE; }
    if let Some(lo) = liboverride {
        if let Some(p) = lo.property_find(rna_path) {
            status |= STATUS_LIB_OVERRIDDEN;
            if p.operations.iter().any(|o| o.flag & LIBOVERRIDE_OP_FLAG_MANDATORY != 0) {
                status |= STATUS_LIB_OVERRIDE_MANDATORY;
            }
            if p.operations.iter().any(|o| o.flag & LIBOVERRIDE_OP_FLAG_LOCKED != 0) {
                status |= STATUS_LIB_OVERRIDE_LOCKED;
            }
        }
    }
    if rna_property_dynamic_overridable_get(prop) {
        status |= STATUS_DYN_OVERRIDABLE;
        if dynamically_overridden { status |= STATUS_DYN_OVERRIDDEN; }
    }
    status
}

/// Whether a property should be skipped during apply because its override
/// operation is tagged unused.
pub fn override_apply_property_check_skip(property: &OverrideProperty) -> bool {
    !property.operations.is_empty()
        && property.operations.iter().all(|o| o.tag & LIBOVERRIDE_PROP_OP_TAG_UNUSED != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn def(id: &str, ty: PropType, flags: i32) -> PropertyDef { PropertyDef::rna(id, ty, flags) }
    #[test]
    fn overridable_rules() {
        let p = def("location", PropType::Float, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
        assert!(rna_property_overridable_get(&OwnerContext::default(), &p));
        let no_comp = def("x", PropType::Float,
                          PROPOVERRIDE_OVERRIDABLE_LIBRARY | PROPOVERRIDE_NO_COMPARISON);
        assert!(!rna_property_overridable_get(&OwnerContext::default(), &no_comp));
        assert!(!rna_property_comparable(&no_comp));
        let plain = def("y", PropType::Float, 0);
        assert!(!rna_property_overridable_get(&OwnerContext::default(), &plain));
        let local = OwnerContext { modifier_local: true, ..Default::default() };
        assert!(rna_property_overridable_get(&local, &plain));
        let mut idp = def("custom", PropType::Int, 0);
        idp.is_id_property = true;
        assert!(rna_property_overridable_library_set(&mut idp, true));
        assert!(rna_property_overridable_get(&OwnerContext::default(), &idp));
        let mut rna_prop = plain.clone();
        assert!(!rna_property_overridable_library_set(&mut rna_prop, true));
        assert!(rna_property_dynamic_overridable_get(&plain));
        assert!(!rna_property_dynamic_overridable_get(&def("s", PropType::String, 0)));
    }
    #[test]
    fn equality_modes() {
        assert!(rna_property_equals(&Value::Unset, &Value::Int(1), CompareMode::UnsetMatchAny));
        assert!(!rna_property_equals(&Value::Unset, &Value::Int(1), CompareMode::UnsetMatchNone));
        assert_eq!(value_diff(&Value::Int(1), &Value::Int(2), CompareMode::Strict), -1);
        assert_eq!(value_diff(&Value::Str("b".into()), &Value::Str("a".into()), CompareMode::Strict), 1);
        let a = vec![("x".to_string(), Value::Int(1))];
        assert!(rna_struct_equals(Some(("Object", &a)), Some(("Object", &a)), CompareMode::Strict));
        assert!(!rna_struct_equals(Some(("Object", &a)), Some(("Mesh", &a)), CompareMode::Strict));
        assert!(rna_struct_equals(None, None, CompareMode::Strict));
    }
    #[test]
    fn copy_and_differential_apply() {
        let p = def("x", PropType::Float, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
        let mut dst = Value::Float(0.0);
        assert!(rna_property_copy(&mut dst, &Value::Float(3.0), &p, &p, false, None));
        assert_eq!(dst, Value::Float(3.0));
        let mut locked = p.clone();
        locked.editable = false;
        assert!(!rna_property_copy(&mut dst, &Value::Float(4.0), &locked, &p, false, None));
        assert!(rna_property_copy(&mut dst, &Value::Float(4.0), &locked, &p, true, None));
        // Differential ADD: local 5 over reference 2 applied onto new ref 10 -> 13.
        let mut op = OverrideOperation::replace();
        op.operation = OverrideOp::Add;
        let mut storage = Value::Unset;
        assert!(rna_property_override_operation_store(&mut storage, &Value::Float(2.0), &op));
        let mut target = Value::Float(10.0);
        assert!(rna_property_override_operation_apply(
            &mut target, &Value::Float(5.0), Some(&storage), &op, 0, false));
        assert_eq!(target, Value::Float(13.0));
        // ID pointer skipping.
        let mut id_dst = Value::IdPointer(Some("Old".into()));
        let replace = OverrideOperation::replace();
        assert!(!rna_property_override_operation_apply(
            &mut id_dst, &Value::IdPointer(Some("New".into())), None, &replace,
            RNA_OVERRIDE_APPLY_FLAG_IGNORE_ID_POINTERS, true));
        assert_eq!(id_dst, Value::IdPointer(Some("Old".into())));
    }
    #[test]
    fn matches_create_restore_apply_status() {
        let defs = vec![
            def("location", PropType::Float, PROPOVERRIDE_OVERRIDABLE_LIBRARY),
            def("name", PropType::String, 0),
        ];
        let reference = vec![
            ("location".to_string(), Value::Float(1.0)),
            ("name".to_string(), Value::Str("Ref".into())),
        ];
        let mut local = vec![
            ("location".to_string(), Value::Float(2.0)),
            ("name".to_string(), Value::Str("Local".into())),
        ];
        let mut lo = LibOverride::default();
        let mut report = 0;
        let ok = rna_struct_override_matches(
            &mut local, &reference, &defs, "",
            RNA_OVERRIDE_COMPARE_CREATE | RNA_OVERRIDE_COMPARE_RESTORE,
            &mut lo, &mut report);
        assert!(ok);
        assert!(report & RNA_OVERRIDE_MATCH_RESULT_CREATED != 0);
        assert!(report & RNA_OVERRIDE_MATCH_RESULT_RESTORED != 0);
        assert_eq!(local[1].1, Value::Str("Ref".into()));
        assert!(rna_property_overridden(true, Some(&lo), Some("location")));
        // Apply the created override onto a fresh reference copy.
        let mut dst = reference.clone();
        let applied = rna_struct_override_apply(&mut dst, &local, None, &lo, "", 0);
        assert_eq!(applied, 1);
        assert_eq!(dst[0].1, Value::Float(2.0));
        let status = rna_property_override_status(&defs[0], &OwnerContext::default(),
                                                  Some(&lo), "location", true);
        assert!(status & STATUS_LIB_OVERRIDABLE != 0);
        assert!(status & STATUS_LIB_OVERRIDDEN != 0);
        assert!(status & STATUS_DYN_OVERRIDDEN != 0);
    }
    #[test]
    fn subitem_lookup() {
        let items = vec![
            CollectionItem::named("A", Value::Int(1)),
            CollectionItem::named("B", Value::Int(2)),
        ];
        let mut op = OverrideOperation::replace();
        op.subitem_local_name = Some("B".into());
        assert_eq!(super::subitem_lookup(&items, &op, true), Some(1));
        op.subitem_local_name = Some("Missing".into());
        op.subitem_local_index = 0;
        assert_eq!(super::subitem_lookup(&items, &op, true), Some(0));
        op.subitem_local_index = 9;
        assert_eq!(super::subitem_lookup(&items, &op, true), None);
    }
}
