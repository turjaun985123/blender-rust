//! BPy_Convert.cpp: wrapper dispatch + vector conversion logic, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Convert.cpp";
pub const ORIGINAL_LINES: u32 = 825;
pub const STATUS: &str = "written-partial: CPython/mathutils object creation and refcounting";
/// Any_* exact-type dispatch tables (concrete type -> wrapper constructor).
pub const ANY_INTERFACE0D: &[&str] = &["CurvePoint","StrokeVertex","SVertex","ViewVertex",
    "NonTVertex","TVertex","Interface0D"];
pub const ANY_INTERFACE1D: &[&str] = &["ViewEdge","Chain","Stroke","FEdgeSharp",
    "FEdgeSmooth","FEdge","Interface1D"];
pub const ANY_FEDGE: &[&str] = &["FEdgeSharp", "FEdgeSmooth", "FEdge"];
pub const ANY_VIEWVERTEX: &[&str] = &["NonTVertex", "TVertex", "ViewVertex"];
pub const TO_PYTHON: &[&str] = &["PyBool_from_bool","PyLong_subtype_new",
    "PyLong_subtype_add_to_dict","Vector_from_Vec2f","Vector_from_Vec3f","Vector_from_Vec3r",
    "BPy_Id_from_Id","BPy_BBox_from_BBox","BPy_Nature_from_Nature","BPy_Stroke_from_Stroke",
    "BPy_StrokeAttribute_from_StrokeAttribute","BPy_MediumType_from_MediumType",
    "BPy_IntegrationType_from_IntegrationType","BPy_CurvePoint_from_CurvePoint",
    "BPy_directedViewEdge_from_directedViewEdge","BPy_SShape_from_SShape",
    "BPy_ViewShape_from_ViewShape","BPy_FrsMaterial_from_FrsMaterial","BPy_Chain_from_Chain"];
pub const ITERATOR_WRAPPERS: &[&str] = &["AdjacencyIterator","Interface0DIterator",
    "CurvePointIterator","StrokeVertexIterator","SVertexIterator","orientedViewEdgeIterator",
    "ViewEdgeIterator","ChainingIterator","ChainPredicateIterator","ChainSilhouetteIterator"];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrapped { pub kind: String, pub borrowed: bool, pub reversed: bool }
pub fn wrap(kind: &str) -> Wrapped {
    Wrapped { kind: kind.into(), borrowed: true, reversed: false } }
pub fn any_dispatch(table: &[&str], exact_type: &str) -> Result<Wrapped, String> {
    if table.contains(&exact_type) { Ok(wrap(exact_type)) }
    else { Err(format!("unexpected type: {exact_type}")) } }
pub fn py_bool_from_bool(b: bool) -> bool { b }
pub fn bool_from_py_bool(is_true: i32) -> bool { is_true != 0 }
pub fn integration_type_from_long(v: i64) -> i64 { v }
pub fn medium_type_from_long(v: i64) -> i64 { v }
pub fn edge_nature_from_long(v: i64) -> i64 { v }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind { Vector, Color, List, Tuple, Other }
/// Vec2f: Vector -> List -> Tuple. Vec3: Vector -> Color -> List -> Tuple.
pub fn vec_from_object(kind: SourceKind, values: &[f64], n: usize) -> Option<Vec<f32>> {
    let ok = match kind {
        SourceKind::Vector | SourceKind::List | SourceKind::Tuple => values.len() == n,
        SourceKind::Color => n == 3 && values.len() == 3,
        SourceKind::Other => false };
    if ok { Some(values.iter().map(|v| *v as f32).collect()) } else { None } }
pub fn vec2f_from_object(kind: SourceKind, v: &[f64]) -> Option<[f32; 2]> {
    vec_from_object(kind, v, 2).map(|a| [a[0], a[1]]) }
pub fn vec3f_from_object(kind: SourceKind, v: &[f64]) -> Option<[f32; 3]> {
    vec_from_object(kind, v, 3).map(|a| [a[0], a[1], a[2]]) }
pub fn vec3r_from_object(kind: SourceKind, v: &[f64]) -> Option<[f64; 3]> {
    vec_from_object(kind, v, 3).map(|_| [v[0], v[1], v[2]]) }
pub fn float_array_from_object(kind: SourceKind, v: &[f64], n: usize) -> Option<Vec<f32>> {
    vec_from_object(kind, v, n) }
/// mathutils parse callbacks: 0 success, -1 failure (exact length required).
pub fn convert_v2(v: &[f64]) -> i32 { if v.len() == 2 { 0 } else { -1 } }
pub fn convert_v3(v: &[f64]) -> i32 { if v.len() == 3 { 0 } else { -1 } }
pub fn convert_v4(v: &[f64]) -> i32 { if v.len() == 4 { 0 } else { -1 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(ANY_INTERFACE0D.len(), 7);
        assert_eq!(any_dispatch(ANY_FEDGE, "FEdgeSharp").unwrap().kind, "FEdgeSharp");
        assert!(any_dispatch(ANY_FEDGE, "Stroke").is_err());
        assert_eq!(vec3f_from_object(SourceKind::Color, &[1.0, 0.5, 0.0]),
                   Some([1.0, 0.5, 0.0]));
        assert_eq!(vec2f_from_object(SourceKind::Color, &[1.0, 0.0]), None);
        assert_eq!(vec2f_from_object(SourceKind::Tuple, &[1.0, 2.0]), Some([1.0, 2.0]));
        assert_eq!(convert_v4(&[0.0; 4]), 0); assert_eq!(convert_v2(&[0.0; 3]), -1);
        assert!(bool_from_py_bool(1)); assert!(!bool_from_py_bool(0)); } }
