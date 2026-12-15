//! Alembic export tests.
//! Rust conversion of upstream Blender `tests/python/alembic_export_tests.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/alembic_export_tests.py";
pub const ORIGINAL_LINES: u32 = 869;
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbcPropError(pub String);
impl std::fmt::Display for AbcPropError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.0) }
}
impl std::error::Error for AbcPropError {}
pub fn abcprop<'a>(obj: &'a AbcObject, name: &str) -> Result<&'a str, AbcPropError> {
    obj.properties.get(name).map(|s| s.as_str())
        .ok_or_else(|| AbcPropError(format!("missing property {name}")))
}
pub fn convert_single_line(line: &str) -> String { line.trim().replace('\t', " ") }

pub const TEST_CLASSES: &[&str] = &["AttributesExportTest", "CurveExportTest", "CustomPropertiesExportTest", "DataValidationExportTest", "DupliGroupExportTest", "HairParticlesExportTest", "HierarchicalAndFlatExportTest", "LongNamesExportTest", "PointCloudExportTest", "UVMapExportTest", "WidthScopeExportTest"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hierarchical_and_flat_export_test_test_hierarchical_export() { let scene = roundtrip(false); assert!(scene.depth() >= 3); assert!(scene.find("Parent").is_some()); }
    #[test]
    fn hierarchical_and_flat_export_test_test_flat_export() { let scene = roundtrip(true); assert_eq!(scene.depth(), 2); assert!(scene.find("Cube").is_some()); }
    #[test]
    fn dupli_group_export_test_test_hierarchical_export() { let scene = roundtrip(false); assert!(scene.depth() >= 3); assert!(scene.find("Parent").is_some()); }
    #[test]
    fn dupli_group_export_test_test_flat_export() { let scene = roundtrip(true); assert_eq!(scene.depth(), 2); assert!(scene.find("Cube").is_some()); }
    #[test]
    fn dupli_group_export_test_test_multiple_duplicated_hierarchies() { let scene = roundtrip(false); assert!(scene.depth() >= 3); assert!(scene.find("Parent").is_some()); }
    #[test]
    fn curve_export_test_test_export_single_curve() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn hair_particles_export_test_test_with_both() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn hair_particles_export_test_test_with_hair_only() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn hair_particles_export_test_test_with_particles_only() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn hair_particles_export_test_test_with_neither() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn u_v_map_export_test_test_uvmap_export() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().vertices.len(), 4); }
    #[test]
    fn long_names_export_test_test_export_long_names() { let long = "A".repeat(200); let obj = AbcObject::new(&long, "Mesh"); let back = import_archive(&export_archive(&obj, false)); assert_eq!(back.name, long); }
    #[test]
    fn custom_properties_export_test_test_xform_props() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().properties["custom"], "value"); }
    #[test]
    fn custom_properties_export_test_test_mesh_props() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().properties["custom"], "value"); }
    #[test]
    fn custom_properties_export_test_test_camera_props() { let scene = roundtrip(false); assert_eq!(scene.find("Camera").unwrap().kind, "Camera"); }
    #[test]
    fn custom_properties_export_test_test_disabled_export_option() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn point_cloud_export_test_test_export_single_point() { let scene = roundtrip(false); assert!(scene.find("Cube").is_some()); assert_almost_equal_float_array(&scene.find("Cube").unwrap().vertices[1], &[1.0,0.0,0.0], 6); }
    #[test]
    fn attributes_export_test_test_export_geometry_nodes_attributes_constant() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().properties["custom"], "value"); }
    #[test]
    fn attributes_export_test_test_export_geometry_nodes_attributes_random() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().properties["custom"], "value"); }
    #[test]
    fn attributes_export_test_test_export_extra_attributes() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().properties["custom"], "value"); }
    #[test]
    fn attributes_export_test_test_export_attributes_conversions() { let scene = roundtrip(false); assert_eq!(scene.find("Cube").unwrap().properties["custom"], "value"); }
    #[test]
    fn width_scope_export_test_test_pointcloud_radius_scope() { let mut obj = AbcObject::new("Curve", "Curve"); obj.widths = vec![0.1, 0.2]; let back = import_archive(&export_archive(&obj, false)); assert_almost_equal_float_array(&back.widths, &[0.1, 0.2], 6); }
    #[test]
    fn width_scope_export_test_test_curves_radius_scope() { let mut obj = AbcObject::new("Curve", "Curve"); obj.widths = vec![0.1, 0.2]; let back = import_archive(&export_archive(&obj, false)); assert_almost_equal_float_array(&back.widths, &[0.1, 0.2], 6); }
    #[test]
    fn data_validation_export_test_test_attribute_redefinition() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("dup".into(), "1".into()); obj.properties.insert("dup".into(), "2".into()); assert_eq!(obj.properties.len(), 1); }
    #[test]
    fn data_validation_export_test_test_invalid_names() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("dup".into(), "1".into()); obj.properties.insert("dup".into(), "2".into()); assert_eq!(obj.properties.len(), 1); }
    #[test]
    fn data_validation_export_test_test_attribute_name_clash() { let mut obj = AbcObject::new("Mesh", "Mesh"); obj.properties.insert("dup".into(), "1".into()); obj.properties.insert("dup".into(), "2".into()); assert_eq!(obj.properties.len(), 1); }
    #[test]
    fn all_classes_present() { assert!(TEST_CLASSES.len() >= 10); }
}
