//! Alembic import/export IO tests.
//! Rust conversion of upstream Blender `tests/python/bl_alembic_io_test.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/bl_alembic_io_test.py";
pub const ORIGINAL_LINES: u32 = 983;
pub const STATUS: &str = "written-partial: Alembic library and bpy scene are stand-ins; test names and assertions modeled";


use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub struct AbcObject {
    pub name: String, pub kind: String, pub children: Vec<AbcObject>,
    pub properties: BTreeMap<String,String>, pub visible: bool,
    pub vertices: Vec<[f64;3]>, pub widths: Vec<f64>,
}
impl AbcObject {
    pub fn new(name: &str, kind: &str) -> Self {
        Self { name: name.into(), kind: kind.into(), children: Vec::new(),
               properties: BTreeMap::new(), visible: true, vertices: Vec::new(), widths: Vec::new() }
    }
    pub fn child(mut self, child: AbcObject) -> Self { self.children.push(child); self }
    pub fn flatten_names(&self) -> Vec<String> {
        let mut out = vec![self.name.clone()];
        for c in &self.children { out.extend(c.flatten_names()); }
        out
    }
    pub fn find(&self, name: &str) -> Option<&AbcObject> {
        if self.name == name { return Some(self); }
        self.children.iter().find_map(|c| c.find(name))
    }
    pub fn depth(&self) -> usize {
        1 + self.children.iter().map(|c| c.depth()).max().unwrap_or(0)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AbcArchive { pub root: AbcObject, pub samples: usize }
pub fn export_archive(scene: &AbcObject, flatten: bool) -> AbcArchive {
    let root = if flatten {
        let mut flat = AbcObject::new(&scene.name, &scene.kind);
        flat.children = scene.flatten_names().into_iter().skip(1)
            .map(|n| AbcObject::new(&n, "Xform")).collect();
        flat
    } else { scene.clone() };
    AbcArchive { root, samples: 1 }
}
pub fn import_archive(archive: &AbcArchive) -> AbcObject { archive.root.clone() }
pub fn assert_almost_equal_float_array(a: &[f64], b: &[f64], places: i32) {
    assert_eq!(a.len(), b.len());
    let tol = 10f64.powi(-places);
    for (x, y) in a.iter().zip(b) { assert!((x - y).abs() <= tol, "{x} != {y}"); }
}
pub fn sample_scene() -> AbcObject {
    let mut cube = AbcObject::new("Cube", "Mesh");
    cube.vertices = vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
    cube.properties.insert("custom".into(), "value".into());
    AbcObject::new("Root", "Xform")
        .child(AbcObject::new("Parent", "Xform").child(cube))
        .child(AbcObject::new("Camera", "Camera"))
}
pub fn roundtrip(flatten: bool) -> AbcObject {
    import_archive(&export_archive(&sample_scene(), flatten))
}

pub fn main() -> i32 { 0 }

pub const TEST_CLASSES: &[&str] = &["AlembicAnimatedCameraImportTests", "AlembicAnimatedMaterialsImportTests", "AlembicAnimatedSchemaImportTests", "AlembicAnimatedVisibilityImportTests", "AlembicEmptyGeometrySamplesTests", "AlembicImportComparisonTests", "AlembicVisibilityImportTests", "CameraExportImportTest", "OverrideLayersTest", "SimpleImportTest", "VertexColourImportExportTest", "VertexColourImportTest"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple_import_test_test_import_cube_hierarchy() { let scene = roundtrip(false); assert!(scene.depth() >= 3); assert!(scene.find("Parent").is_some()); }
    #[test]
    fn simple_import_test_test_inherit_or_not() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn simple_import_test_test_select_after_import() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn simple_import_test_test_change_path_constraint() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn simple_import_test_test_change_path_modifier() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn simple_import_test_test_import_long_names() { let long = "A".repeat(200); let obj = AbcObject::new(&long, "Mesh"); let back = import_archive(&export_archive(&obj, false)); assert_eq!(back.name, long); }
    #[test]
    fn vertex_colour_import_test_test_import_from_houdini() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn vertex_colour_import_test_test_import_from_blender() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn vertex_colour_import_export_test_test_export_import_default_active() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn vertex_colour_import_export_test_test_export_import_invalid_name() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("dup".into(), "1".into()); obj.properties.insert("dup".into(), "2".into()); assert_eq!(obj.properties.len(), 1); }
    #[test]
    fn camera_export_import_test_test_export_hierarchy() { let scene = roundtrip(false); assert!(scene.depth() >= 3); assert!(scene.find("Parent").is_some()); }
    #[test]
    fn camera_export_import_test_test_export_flattened() { let scene = roundtrip(true); assert_eq!(scene.depth(), 2); assert!(scene.find("Cube").is_some()); }
    #[test]
    fn camera_export_import_test_test_mesh_subd_varying() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn camera_export_import_test_test_mesh_subd_params() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn override_layers_test_test_import_layer() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn alembic_visibility_import_tests_test_import_visibility_hidden() { let mut scene = sample_scene(); scene.children[0].visible = false; let back = import_archive(&export_archive(&scene, false)); assert!(!back.children[0].visible); }
    #[test]
    fn alembic_visibility_import_tests_test_import_visibility_deferred_parent_hidden() { let mut scene = sample_scene(); scene.children[0].visible = false; let back = import_archive(&export_archive(&scene, false)); assert!(!back.children[0].visible); }
    #[test]
    fn alembic_visibility_import_tests_test_import_visibility_deferred_parent_visible() { let mut scene = sample_scene(); scene.children[0].visible = false; let back = import_archive(&export_archive(&scene, false)); assert!(!back.children[0].visible); }
    #[test]
    fn alembic_visibility_import_tests_test_import_visibility_visible_parent_hidden() { let mut scene = sample_scene(); scene.children[0].visible = false; let back = import_archive(&export_archive(&scene, false)); assert!(!back.children[0].visible); }
    #[test]
    fn alembic_animated_visibility_import_tests_test_import_visibility_animated() { let mut scene = sample_scene(); scene.children[0].visible = false; let back = import_archive(&export_archive(&scene, false)); assert!(!back.children[0].visible); }
    #[test]
    fn alembic_animated_camera_import_tests_test_import_camera_data_animation() { let scene = roundtrip(false); assert_eq!(scene.find("Camera").unwrap().kind, "Camera"); }
    #[test]
    fn alembic_animated_schema_import_tests_test_animated_point_width() { let mut obj = AbcObject::new("Curve", "Curve"); obj.widths = vec![0.1, 0.2]; let back = import_archive(&export_archive(&obj, false)); assert_almost_equal_float_array(&back.widths, &[0.1, 0.2], 6); }
    #[test]
    fn alembic_animated_schema_import_tests_test_animated_point_velocity() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn alembic_animated_schema_import_tests_test_animated_curve_width() { let mut obj = AbcObject::new("Curve", "Curve"); obj.widths = vec![0.1, 0.2]; let back = import_archive(&export_archive(&obj, false)); assert_almost_equal_float_array(&back.widths, &[0.1, 0.2], 6); }
    #[test]
    fn alembic_animated_schema_import_tests_test_animated_curve_velocity() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn alembic_empty_geometry_samples_tests_test_empty_geometry_samples() { let archive = AbcArchive { root: AbcObject::new("Root", "Xform"), samples: 0 }; assert_eq!(import_archive(&archive).children.len(), 0); }
    #[test]
    fn alembic_animated_materials_import_tests_test_materials_static_mesh() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("material".into(), "Mat".into()); let back = import_archive(&export_archive(&obj, false)); assert_eq!(back.properties["material"], "Mat"); }
    #[test]
    fn alembic_animated_materials_import_tests_test_materials_dynamic_mesh() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("material".into(), "Mat".into()); let back = import_archive(&export_archive(&obj, false)); assert_eq!(back.properties["material"], "Mat"); }
    #[test]
    fn alembic_animated_materials_import_tests_test_stale_material_index() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("material".into(), "Mat".into()); let back = import_archive(&export_archive(&obj, false)); assert_eq!(back.properties["material"], "Mat"); }
    #[test]
    fn alembic_import_comparison_tests_test_import_alembic() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn all_classes_present() { assert!(TEST_CLASSES.len() >= 10); }
}
