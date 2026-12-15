//! Header declarations for BPy_Convert.h as descriptor tables over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Convert.h";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written";

/// C++ -> Python wrapper constructors declared here (name only; no CPython FFI).
pub const TO_PYTHON: &[&str] = &["PyLong_subtype_new", "PyBool_from_bool", "Vector_from_Vec2f",
    "Vector_from_Vec3f", "Vector_from_Vec3r", "Any_BPy_Interface0D_from_Interface0D",
    "Any_BPy_Interface1D_from_Interface1D", "Any_BPy_FEdge_from_FEdge",
    "Any_BPy_ViewVertex_from_ViewVertex", "BPy_BBox_from_BBox", "BPy_CurvePoint_from_CurvePoint",
    "BPy_directedViewEdge_from_directedViewEdge", "BPy_FEdge_from_FEdge", "BPy_FEdgeSharp_from_FEdgeSharp",
    "BPy_FEdgeSmooth_from_FEdgeSmooth", "BPy_Id_from_Id", "BPy_Interface0D_from_Interface0D",
    "BPy_Interface1D_from_Interface1D", "BPy_IntegrationType_from_IntegrationType",
    "BPy_FrsMaterial_from_FrsMaterial", "BPy_Nature_from_Nature", "BPy_MediumType_from_MediumType",
    "BPy_SShape_from_SShape", "BPy_Stroke_from_Stroke", "BPy_StrokeAttribute_from_StrokeAttribute",
    "BPy_StrokeVertex_from_StrokeVertex", "BPy_SVertex_from_SVertex", "BPy_ViewVertex_from_ViewVertex",
    "BPy_NonTVertex_from_NonTVertex", "BPy_TVertex_from_TVertex", "BPy_ViewEdge_from_ViewEdge",
    "BPy_Chain_from_Chain", "BPy_ViewShape_from_ViewShape",
    "BPy_AdjacencyIterator_from_AdjacencyIterator", "BPy_Interface0DIterator_from_Interface0DIterator",
    "BPy_CurvePointIterator_from_CurvePointIterator", "BPy_StrokeVertexIterator_from_StrokeVertexIterator",
    "BPy_SVertexIterator_from_SVertexIterator", "BPy_orientedViewEdgeIterator_from_orientedViewEdgeIterator",
    "BPy_ViewEdgeIterator_from_ViewEdgeIterator", "BPy_ChainingIterator_from_ChainingIterator",
    "BPy_ChainPredicateIterator_from_ChainPredicateIterator",
    "BPy_ChainSilhouetteIterator_from_ChainSilhouetteIterator"];
/// Python -> C++ converters declared here.
pub const FROM_PYTHON: &[&str] = &["bool_from_PyBool", "IntegrationType_from_BPy_IntegrationType",
    "MediumType_from_BPy_MediumType", "EdgeNature_from_BPy_Nature", "Vec2f_ptr_from_PyObject",
    "Vec3f_ptr_from_PyObject", "Vec3r_ptr_from_PyObject", "Vec2f_ptr_from_Vector",
    "Vec3f_ptr_from_Vector", "Vec3r_ptr_from_Vector", "Vec3f_ptr_from_Color", "Vec3r_ptr_from_Color",
    "Vec2f_ptr_from_PyList", "Vec3f_ptr_from_PyList", "Vec3r_ptr_from_PyList",
    "Vec2f_ptr_from_PyTuple", "Vec3f_ptr_from_PyTuple", "Vec3r_ptr_from_PyTuple",
    "float_array_from_PyObject", "convert_v4", "convert_v3", "convert_v2"];
/// A wrapped object stand-in: wrapper kind plus optional reversed-iterator flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrapped { pub kind: String, pub reversed: bool }
pub fn wrap(kind: &str) -> Wrapped { Wrapped { kind: kind.to_string(), reversed: false } }
pub fn wrap_iterator(kind: &str, reversed: bool) -> Wrapped {
    Wrapped { kind: kind.to_string(), reversed } }
/// `Any_BPy_*` dispatch: pick the concrete wrapper kind for a base element.
pub fn any_wrapper(base: &str, concrete: &str) -> Result<Wrapped, String> {
    match base { "Interface0D" | "Interface1D" | "FEdge" | "ViewVertex" => Ok(wrap(concrete)),
        _ => Err(format!("no Any wrapper for {base}")) } }
pub fn bool_from_py_bool(v: bool) -> bool { v }
pub fn integration_type_from_value(v: i64) -> Option<i64> { (0..=4).contains(&v).then_some(v) }
pub fn medium_type_from_value(v: i64) -> Option<i64> { (0..=2).contains(&v).then_some(v) }
pub fn edge_nature_from_value(v: i64) -> Option<u16> { u16::try_from(v).ok() }
/// Vector/list/tuple/color sources all reduce to a float slice of exact length.
pub fn vec2_from_slice(v: &[f64]) -> Option<[f32; 2]> {
    (v.len() == 2).then(|| [v[0] as f32, v[1] as f32]) }
pub fn vec3_from_slice(v: &[f64]) -> Option<[f32; 3]> {
    (v.len() == 3).then(|| [v[0] as f32, v[1] as f32, v[2] as f32]) }
pub fn vec3r_from_slice(v: &[f64]) -> Option<[f64; 3]> {
    (v.len() == 3).then(|| [v[0], v[1], v[2]]) }
pub fn float_array_from_slice(v: &[f64], n: usize) -> Option<Vec<f32>> {
    (v.len() == n).then(|| v.iter().map(|x| *x as f32).collect()) }
/// mathutils convert callbacks: 0 on success, -1 on wrong length upstream.
pub fn convert_v2(v: &[f64]) -> i32 { if v.len() == 2 { 0 } else { -1 } }
pub fn convert_v3(v: &[f64]) -> i32 { if v.len() == 3 { 0 } else { -1 } }
pub fn convert_v4(v: &[f64]) -> i32 { if v.len() == 4 { 0 } else { -1 } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn convert_logic() {
        assert_eq!(TO_PYTHON.len(), 41); assert_eq!(FROM_PYTHON.len(), 22);
        assert_eq!(vec3_from_slice(&[1.0, 2.0, 3.0]), Some([1.0, 2.0, 3.0]));
        assert_eq!(vec2_from_slice(&[1.0]), None);
        assert_eq!(convert_v4(&[0.0; 4]), 0); assert_eq!(convert_v4(&[0.0; 3]), -1);
        assert_eq!(any_wrapper("FEdge", "FEdgeSharp").unwrap().kind, "FEdgeSharp");
        assert!(any_wrapper("Stroke", "Stroke").is_err());
        assert_eq!(integration_type_from_value(4), Some(4));
        assert_eq!(medium_type_from_value(3), None);
    }
}
