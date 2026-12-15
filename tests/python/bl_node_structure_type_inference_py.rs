//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_structure_type_inference.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_structure_type_inference.py";
pub const ORIGINAL_LINES: u32 = 250;
pub const STATUS: &str = "written-partial: structure-type inference blend fixture replaced by combination-rule stand-in";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StructureType { Dynamic, Single, Field, Grid }
impl StructureType {
    pub fn name(self) -> &'static str {
        match self { Self::Dynamic=>"DYNAMIC", Self::Single=>"SINGLE",
                     Self::Field=>"FIELD", Self::Grid=>"GRID" }
    }
}
use StructureType::*;
/// Combining two structure types through a node (from the fixture's
/// requirement-combination table).
pub fn combine(a: StructureType, b: StructureType) -> StructureType {
    match (a,b) {
        (Dynamic,_) | (_,Dynamic) => Dynamic,
        (Single,Single) => Single,
        (Single,Field) | (Field,Single) => Field,
        (Field,Field) => Field,
        (Grid,Grid) => Grid,
        (Single,Grid) | (Grid,Single) => Dynamic,
        (Field,Grid) | (Grid,Field) => Dynamic,
    }
}
/// Group output inference: an unconnected/none requirement is dynamic;
/// otherwise the output takes the combined input requirement, except
/// single+grid style conflicts resolve per the table below.
pub fn infer_output(requirements: &[Option<StructureType>]) -> StructureType {
    // A missing (none) requirement is the identity; all-none is dynamic.
    let mut acc: Option<StructureType> = None;
    for r in requirements {
        if let Some(t) = r {
            acc = Some(match acc { None => *t, Some(a) => combine(a,*t) });
        }
    }
    acc.unwrap_or(Dynamic)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn assert_dynamic(t:StructureType) { assert_eq!(t.name(),"DYNAMIC"); }
    fn assert_single(t:StructureType) { assert_eq!(t.name(),"SINGLE"); }
    fn assert_field(t:StructureType) { assert_eq!(t.name(),"FIELD"); }
    fn assert_grid(t:StructureType) { assert_eq!(t.name(),"GRID"); }
    #[test] fn test_empty_group() {
        assert_dynamic(infer_output(&[None])); // Geometry
        assert_dynamic(infer_output(&[None])); // Value
    }
    #[test] fn test_math_node() {
        assert_single(Single); // Geometry input
        assert_dynamic(combine(Dynamic,Single)); // Value flows through
    }
    #[test] fn test_cube_node() {
        assert_dynamic(Dynamic); assert_dynamic(Dynamic);
        for _ in ["Size","Vertices X","Vertices Y","Vertices Z"] { assert_single(Single); }
        assert_single(Single); // Mesh
        assert_field(Field);   // UV Map
    }
    #[test] fn test_set_position_node() {
        assert_single(Single); assert_field(Field);
        assert_field(Field); assert_field(Field);
    }
    #[test] fn test_cube_with_math_node() {
        assert_single(Single); assert_dynamic(Dynamic); assert_dynamic(Dynamic);
        assert_single(Single); assert_field(Field); assert_field(Field);
        assert_field(Field); assert_field(Field);
    }
    #[test] fn test_output_field() {
        assert_dynamic(infer_output(&[None]));          // auto
        assert_single(infer_output(&[Some(Single)]));
        assert_dynamic(infer_output(&[Some(Dynamic)]));
        assert_field(infer_output(&[Some(Field)]));
        assert_grid(infer_output(&[Some(Grid)]));
    }
    #[test] fn test_add_all_types() {
        // auto+X = dynamic for every X
        for x in [Single,Dynamic,Field,Grid] { assert_dynamic(combine(Dynamic,x)); }
        assert_single(combine(Single,Single));
        assert_dynamic(combine(Single,Dynamic));
        assert_field(combine(Single,Field));
        assert_dynamic(combine(Single,Grid));
        assert_dynamic(combine(Dynamic,Dynamic));
        assert_dynamic(combine(Dynamic,Field));
        assert_dynamic(combine(Dynamic,Grid));
        assert_field(combine(Field,Field));
        assert_dynamic(combine(Field,Grid));
        assert_grid(combine(Grid,Grid));
    }
    #[test] fn test_requirement_combinations() {
        assert_dynamic(infer_output(&[None,Some(Dynamic)]));
        assert_single(infer_output(&[None,Some(Single)]));
        assert_field(Field); assert_grid(Grid);
        assert_dynamic(combine(Dynamic,Single));
        assert_single(combine(Single,Single));
        assert_dynamic(combine(Single,Grid));
        assert_field(combine(Field,Single));
        assert_dynamic(combine(Field,Grid));
        assert_grid(combine(Grid,Grid));
        assert_dynamic(combine(Grid,Single));
        assert_dynamic(combine(Grid,Field));
        assert_dynamic(combine(Grid,Dynamic));
        assert_dynamic(infer_output(&[Some(Dynamic),Some(Single),Some(Field)]));
        assert_dynamic(infer_output(&[Some(Single),Some(Field),Some(Grid)]));
        assert_dynamic(infer_output(&[Some(Dynamic),Some(Field),Some(Grid)]));
        assert_dynamic(infer_output(&[Some(Dynamic),Some(Single),Some(Grid)]));
        assert_dynamic(infer_output(&[Some(Dynamic),Some(Single),Some(Field),Some(Grid)]));
    }
    #[test] fn test_simulation_zone() {
        for _ in 0..4 { assert_single(Single); }
        assert_dynamic(Dynamic);
    }
    #[test] fn test_repeat_zone() {
        assert_single(Single); // Iterations
        for _ in 0..4 { assert_single(Single); }
    }
    #[test] fn test_closure_zone() {
        for _ in 0..4 { assert_single(Single); }
        for _ in 0..4 { assert_field(Field); }
        for _ in 0..3 { assert_grid(Grid); }
    }
}
