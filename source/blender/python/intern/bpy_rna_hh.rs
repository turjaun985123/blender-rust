//! Rust port of `source/blender/python/intern/bpy_rna.hh`.
//!
//! The shared RNA<->Python bridge header: build-option switches, the six
//! Python wrapper types (struct, property, property-array, collection,
//! function, idprop meta-class), their stand-in record layouts, validity
//! checks, and the public function contracts used across `bpy`.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna.hh";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial";
// Omitted: CPython type objects and PyObject layouts (C-API runtime);
// switches, record shapes and contracts ported over stand-in RNA records.

// ---- Build options (WITH_PYTHON_SAFETY block) ----
// With Python safety: USE_WEAKREFS, USE_PYRNA_INVALIDATE_WEAKREF and
// USE_PYRNA_STRUCT_REFERENCE are defined; USE_PYRNA_INVALIDATE_GC is not
// (the two invalidate methods are mutually exclusive, enforced upstream
// by a compile error). Without it, none are defined. USE_PYRNA_ITER is
// always defined (real collection iterators, so enums can be iterated).
pub const WITH_PYTHON_SAFETY_DEFAULT: bool = false;
pub const USE_PYRNA_ITER: bool = true;
pub const USE_PYRNA_INVALIDATE_GC: bool = false;
/// The invalidate method selected when safety is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidateMethod { None, Weakref, Gc }
pub fn invalidate_method(with_python_safety: bool) -> InvalidateMethod {
    if with_python_safety { InvalidateMethod::Weakref } else { InvalidateMethod::None }
}
/// Sanity rule: weakref invalidation implies weakrefs; GC + weakref
/// invalidation together is a hard error upstream.
pub fn validate_build_options(weakrefs: bool, invalidate_weakref: bool,
                              invalidate_gc: bool) -> Result<bool, &'static str> {
    if invalidate_gc && invalidate_weakref {
        return Err("Only 1 reference check method at a time!");
    }
    Ok(weakrefs || invalidate_weakref) // effective USE_WEAKREFS
}

// ---- Wrapper types ----
/// tp_names of the exported Python types, in header order.
pub const PYRNA_TYPE_NAMES: [&str; 6] = [
    "bpy_struct_meta_idprop", "bpy_struct", "bpy_prop",
    "bpy_prop_array", "bpy_prop_collection", "bpy_func",
];
/// Internal collection-iterator type (not exported in the header).
pub const PYRNA_COLLECTION_ITER_TYPE_NAME: &str = "bpy_prop_collection_iter";
pub const PYRNA_COLLECTION_IDPROP_TYPE_NAME: &str = "bpy_prop_collection_idprop";

/// Stand-in PointerRNA: owner ID handle, struct type name, data handle.
/// `valid == false` models an invalidated pointer (type cleared), which
/// is what the PYRNA_*_IS_VALID macros test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointerRna {
    pub owner_id: u64,
    pub type_name: &'static str,
    pub data: u64,
    pub valid: bool,
}
impl PointerRna {
    pub fn new(owner_id: u64, type_name: &'static str, data: u64) -> Self {
        Self { owner_id, type_name, data, valid: true }
    }
    pub fn has_type(&self) -> bool { self.valid }
    pub fn invalidate(&mut self) { self.valid = false; self.data = 0; }
}

/// BPy_DummyPointerRNA: common head for invalidation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DummyPointerRna { pub ptr: Option<PointerRna> }
/// BPy_StructRNA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructRnaObj {
    pub ptr: Option<PointerRna>,
    /// Held reference (USE_PYRNA_STRUCT_REFERENCE), e.g. a collection
    /// iterator keeping its data alive; a handle here.
    pub reference: Option<u64>,
}
/// BPy_PropertyRNA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyRnaObj { pub ptr: Option<PointerRna>, pub prop: &'static str }
/// BPy_PropertyArrayRNA: head must match BPy_PropertyRNA, plus the
/// sub-item addressing hack (face.uv[n][m]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyArrayRnaObj {
    pub ptr: Option<PointerRna>,
    pub prop: &'static str,
    pub arraydim: i32,    // 0 for face.uv, 2 for face.uv[n][m]
    pub arrayoffset: i32, // e.g. 2n for face.uv[n] of a [4][2] array
}
/// BPy_PropertyCollectionIterRNA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionIterRnaObj { pub index: usize, pub length: usize }
/// BPy_FunctionRNA (vectorcall slot is always the generic caller).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionRnaObj { pub ptr: Option<PointerRna>, pub func: &'static str }

/// Type-check macros: subtype check vs exact check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PyRnaKind { Struct, StructSubclass, Property, PropertyArray, Collection, Function, Other }
pub fn struct_check(kind: PyRnaKind) -> bool {
    matches!(kind, PyRnaKind::Struct | PyRnaKind::StructSubclass)
}
pub fn struct_check_exact(kind: PyRnaKind) -> bool { kind == PyRnaKind::Struct }
pub fn property_check(kind: PyRnaKind) -> bool {
    matches!(kind, PyRnaKind::Property | PyRnaKind::PropertyArray | PyRnaKind::Collection)
}
pub fn property_check_exact(kind: PyRnaKind) -> bool { kind == PyRnaKind::Property }

// ---- Validity (PYRNA_STRUCT/PROP_CHECK_* macros) ----
/// 0 when valid, -1 when removed (exception set by the caller variant).
pub fn pyrna_struct_validity_check_only(obj: &StructRnaObj) -> i32 {
    if obj.ptr.is_some_and(|p| p.has_type()) { 0 } else { -1 }
}
pub fn pyrna_struct_validity_exception_only(type_name: &str) -> String {
    format!("StructRNA of type {type_name} has been removed")
}
pub fn pyrna_struct_validity_check(obj: &StructRnaObj, type_name: &str) -> Result<(), String> {
    if pyrna_struct_validity_check_only(obj) == 0 { Ok(()) }
    else { Err(pyrna_struct_validity_exception_only(type_name)) }
}
pub fn pyrna_prop_validity_check(obj: &PropertyRnaObj, type_name: &str) -> Result<(), String> {
    if obj.ptr.is_some_and(|p| p.has_type()) { Ok(()) }
    else { Err(format!("PropertyRNA of type {type_name}.{} has been removed", obj.prop)) }
}
/// pyrna_invalidate: clear the pointer so later access raises.
pub fn pyrna_invalidate(obj: &mut DummyPointerRna) {
    if let Some(ptr) = &mut obj.ptr { ptr.invalidate(); }
}

// ---- Public contracts ----
/// BPy_StructRNA_Parse: expected type + result, for O& converters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructRnaParse {
    pub type_name: &'static str,
    pub ptr: Option<PointerRna>,
}
/// pyrna_struct_as_ptr_parse: type must match (subclass allowed upstream).
pub fn pyrna_struct_as_ptr_parse(obj: Option<&StructRnaObj>, expected: &str,
                                 is_subtype: bool) -> Result<PointerRna, String> {
    let ptr = obj.and_then(|o| o.ptr)
        .ok_or_else(|| format!("expected {expected} type, not NoneType"))?;
    if ptr.type_name != expected && !is_subtype {
        return Err(format!("expected {expected} type, not {}", ptr.type_name));
    }
    Ok(ptr)
}
/// pyrna_struct_as_ptr_or_null_parse: None maps to a null pointer.
pub fn pyrna_struct_as_ptr_or_null_parse(obj: Option<&StructRnaObj>, expected: &str,
                                         is_subtype: bool)
    -> Result<Option<PointerRna>, String> {
    match obj {
        None => Ok(None),
        some => pyrna_struct_as_ptr_parse(some, expected, is_subtype).map(Some),
    }
}

/// Write-protection flag (pyrna_write_check / pyrna_write_set): RNA
/// writes from Python are blocked while e.g. drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WriteGuard { pub allowed: bool }
impl WriteGuard {
    pub fn pyrna_write_check(&self) -> bool { self.allowed }
    pub fn pyrna_write_set(&mut self, val: bool) { self.allowed = val; }
}

/// Exported method definitions (register/unregister class, owner id).
pub const EXPORTED_METHOD_DEFS: [&str; 4] =
    ["register_class", "unregister_class", "_bl_owner_id_get", "_bl_owner_id_set"];
/// Fast-access context module object name.
pub const BPY_CONTEXT_MODULE: &str = "bpy.context";

/// Lifecycle / module contracts implemented in bpy_rna.cc.
pub const LIFECYCLE_FUNCTIONS: [&str; 7] = [
    "BPY_rna_init", "BPY_rna_exit", "BPY_rna_module", "BPY_update_rna_module",
    "BPY_rna_types", "BPY_rna_types_dict_set", "BPY_rna_types_finalize_external_types",
];
pub const CONVERSION_FUNCTIONS: [&str; 10] = [
    "pyrna_struct_CreatePyObject_with_primitive_support", "pyrna_struct_CreatePyObject",
    "pyrna_prop_CreatePyObject", "pyrna_id_CreatePyObject", "pyrna_id_FromPyObject",
    "pyrna_id_CheckPyObject", "pyrna_struct_CheckPyObject", "pyrna_pydict_to_props",
    "pyrna_prop_to_py", "pyrna_deferred_register_class",
];
pub const ARRAY_FUNCTIONS: [&str; 6] = [
    "pyrna_py_to_array", "pyrna_py_to_array_index", "pyrna_array_index",
    "pyrna_py_from_array", "pyrna_py_from_array_index", "pyrna_math_object_from_array",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options_validity_and_parse() {
        assert_eq!(invalidate_method(true), InvalidateMethod::Weakref);
        assert!(validate_build_options(false, true, true).is_err());
        assert!(validate_build_options(false, true, false).unwrap());
        let mut obj = StructRnaObj { ptr: Some(PointerRna::new(1, "Object", 9)), reference: None };
        assert_eq!(pyrna_struct_validity_check_only(&obj), 0);
        assert!(pyrna_struct_as_ptr_parse(Some(&obj), "Object", false).is_ok());
        assert!(pyrna_struct_as_ptr_or_null_parse(None, "Object", false).unwrap().is_none());
        obj.ptr.as_mut().unwrap().invalidate();
        assert_eq!(pyrna_struct_validity_check_only(&obj), -1);
        assert!(struct_check(PyRnaKind::StructSubclass) && !struct_check_exact(PyRnaKind::StructSubclass));
        assert_eq!(PYRNA_TYPE_NAMES[1], "bpy_struct");
    }
}
