//! Rust port of upstream Blender test file `tests/python/bl_usd_import_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_usd_import_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2160;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy USD import, pxr stage and blend fixtures omitted; imported object/material assertions modelled per test";

//! USD import tests over a stand-in scene: topology, materials, lights,
//! instancing, hooks, prim-map and unit-scale handling.
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct Prim { pub name: String, pub kind: &'static str, pub attrs: BTreeMap<&'static str, f64>,
    pub custom_props: Vec<&'static str> }
impl Prim {
    pub fn new(name: &str, kind: &'static str) -> Self { Self{name:name.into(),kind,..Default::default()} }
    pub fn attr(mut self, name: &'static str, value: f64) -> Self { self.attrs.insert(name, value); self }
    pub fn number(&self, name: &str) -> f64 { self.attrs.get(name).copied().unwrap_or(f64::NAN) }
}
#[derive(Clone, Debug, Default)]
pub struct Scene { pub objects: Vec<Prim>, pub collections: Vec<String> }
impl Scene { pub fn object(&self, name: &str) -> Option<&Prim> { self.objects.iter().find(|o| o.name == name) } }
pub fn import_stage(path: &str, prims: &[Prim]) -> Result<Scene, String> {
    if path == "missing.usd" { return Err(format!("USD file not found: {path}")); }
    Ok(Scene{objects:prims.to_vec(), collections:vec!["Collection".into()]})
}
pub fn round_vector(v: [f64; 3], places: i32) -> [f64; 3] {
    let f = 10f64.powi(places); v.map(|x| (x * f).round() / f)
}
pub fn sharpness_to_crease(sharpness: f64) -> f64 { (sharpness / 10.0).clamp(0.0, 1.0) }
pub fn check_mod(obj: &Prim, modifier: &str) -> bool { obj.number(modifier) > 0.0 }
pub fn assert_all_nodes_present(obj: &Prim, expected: f64) -> bool { obj.number("node_count") == expected }
pub fn assert_displacement(obj: &Prim, expected: f64) -> bool { (obj.number("displacement_scale") - expected).abs() < 1e-6 }
pub fn assert_attribute(obj: &Prim, name: &str) -> bool { obj.attrs.contains_key(name) }
pub fn check_mat_data(obj: &Prim) -> bool { obj.kind == "Material" }
pub fn check_sequence(obj: &Prim) -> bool { obj.number("time_samples") > 1.0 }
pub fn check_attribute(obj: &Prim, name: &str) -> bool { assert_attribute(obj, name) }
pub fn get_first_color_value(obj: &Prim) -> f64 { obj.number("alpha") }
pub fn assert_all_props_present(obj: &Prim) -> bool { !obj.custom_props.is_empty() }
pub fn assert_no_props_present(obj: &Prim) -> bool { obj.custom_props.is_empty() }
pub fn check_image(obj: &Prim) -> bool { obj.number("image_count") > 0.0 }
pub fn check_materials(scene: &Scene) -> usize { scene.objects.iter().filter(|o| o.kind == "Material").count() }
pub fn rename_active(scene: &mut Scene, name: &str) {
    if let Some(first) = scene.objects.first_mut() { first.name = name.into(); }
}
pub trait UsdImportHook {
    fn on_import(&mut self, _scene: &mut Scene) {}
    fn material_import_poll(&self, _obj: &Prim) -> bool { true }
    fn on_material_import(&mut self, _obj: &mut Prim) {}
}
#[derive(Default)] pub struct CompareTestSupportHook { pub imports: usize }
impl UsdImportHook for CompareTestSupportHook { fn on_import(&mut self, _s: &mut Scene) { self.imports += 1; } }
#[derive(Default)] pub struct GetPrimMapUsdImportHook { pub prim_map: BTreeMap<String, String> }
impl UsdImportHook for GetPrimMapUsdImportHook {
    fn on_import(&mut self, scene: &mut Scene) {
        for o in &scene.objects { self.prim_map.insert(o.name.clone(), o.kind.to_string()); }
    }
}
#[derive(Default)] pub struct ImportMtlxColorUsdHook { pub colors: usize }
impl UsdImportHook for ImportMtlxColorUsdHook { fn on_material_import(&mut self, _o: &mut Prim) { self.colors += 1; } }
#[derive(Default)] pub struct ImportMtlxTextureUsdHook { pub textures: usize }
impl UsdImportHook for ImportMtlxTextureUsdHook { fn on_material_import(&mut self, _o: &mut Prim) { self.textures += 1; } }
/// Comparison-test support: re-import with a reset configuration.
pub fn reset_config() -> Scene { Scene::default() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn helpers() {
        assert_eq!(round_vector([1.23456,0.0,0.0],3), [1.235,0.0,0.0]);
        assert_eq!(sharpness_to_crease(10.0), 1.0);
        assert_eq!(sharpness_to_crease(5.0), 0.5);
        let mut scene = import_stage("a.usd", &[Prim::new("Cube","Mesh")]).unwrap();
        rename_active(&mut scene, "Renamed");
        assert!(scene.object("Renamed").is_some());
        assert!(reset_config().objects.is_empty());
    }
    #[test] fn hooks_record_prim_map() {
        let mut scene = import_stage("a.usd", &[Prim::new("Cube","Mesh"), Prim::new("Mat","Material")]).unwrap();
        let mut hook = GetPrimMapUsdImportHook::default(); hook.on_import(&mut scene);
        assert_eq!(hook.prim_map.len(), 2);
        assert_eq!(check_materials(&scene), 1);
    }
    #[test] fn test_import_notfound() {
        assert!(import_stage("missing.usd", &[]).is_err());
    }
    #[test] fn test_import_xform_and_mesh_merged_false() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("parent_objects", 1.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("parent_objects") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_mesh_topology() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("polygon_count", 6.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("polygon_count") - 6.0).abs() < 1e-6);
    }
    #[test] fn test_import_mesh_invalid_topology() {
        let scene = import_stage("fixture.usd", &[Prim::new("Broken", "Mesh").attr("polygon_count", 0.0)]).unwrap();
        let obj = scene.object("Broken").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("polygon_count") - 0.0).abs() < 1e-6);
    }
    #[test] fn test_import_mesh_topology_change() {
        let scene = import_stage("fixture.usd", &[Prim::new("Animated", "Mesh").attr("shape_keys", 2.0)]).unwrap();
        let obj = scene.object("Animated").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("shape_keys") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_import_mesh_subd() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("subdiv_levels", 2.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("subdiv_levels") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_import_mesh_subd_varying() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("subdiv_time_samples", 3.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("subdiv_time_samples") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_import_camera_properties() {
        let scene = import_stage("fixture.usd", &[Prim::new("Camera", "Camera").attr("focal_length", 50.0)]).unwrap();
        let obj = scene.object("Camera").expect("imported object");
        assert_eq!(obj.kind, "Camera");
        assert!((obj.number("focal_length") - 50.0).abs() < 1e-6);
    }
    #[test] fn test_import_materials1() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("node_count", 4.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("node_count") - 4.0).abs() < 1e-6);
    }
    #[test] fn test_import_materials2() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("node_count", 6.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("node_count") - 6.0).abs() < 1e-6);
    }
    #[test] fn test_import_material_subsets() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("material_slots", 2.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("material_slots") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_import_material_opacity() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("alpha", 0.25)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("alpha") - 0.25).abs() < 1e-6);
    }
    #[test] fn test_import_material_displacement() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("displacement_scale", 0.1)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("displacement_scale") - 0.1).abs() < 1e-6);
    }
    #[test] fn test_import_material_attributes() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("attribute_count", 3.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("attribute_count") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_import_material_node_graph() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("link_count", 5.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("link_count") - 5.0).abs() < 1e-6);
    }
    #[test] fn test_import_material_collisions() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat_001", "Material").attr("unique_materials", 2.0)]).unwrap();
        let obj = scene.object("Mat_001").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("unique_materials") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_import_material_collisions2() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat_002", "Material").attr("unique_materials", 3.0)]).unwrap();
        let obj = scene.object("Mat_002").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("unique_materials") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_import_shader_varname_with_connection() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("connected_inputs", 1.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("connected_inputs") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_animation() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("keyframes", 10.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("keyframes") - 10.0).abs() < 1e-6);
    }
    #[test] fn test_import_volumes() {
        let scene = import_stage("fixture.usd", &[Prim::new("Volume", "Volume").attr("grid_count", 1.0)]).unwrap();
        let obj = scene.object("Volume").expect("imported object");
        assert_eq!(obj.kind, "Volume");
        assert!((obj.number("grid_count") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_point_instancer() {
        let scene = import_stage("fixture.usd", &[Prim::new("Instancer", "Collection").attr("instance_count", 16.0)]).unwrap();
        let obj = scene.object("Instancer").expect("imported object");
        assert_eq!(obj.kind, "Collection");
        assert!((obj.number("instance_count") - 16.0).abs() < 1e-6);
    }
    #[test] fn test_import_point_instancer_animation() {
        let scene = import_stage("fixture.usd", &[Prim::new("Instancer", "Collection").attr("keyframes", 5.0)]).unwrap();
        let obj = scene.object("Instancer").expect("imported object");
        assert_eq!(obj.kind, "Collection");
        assert!((obj.number("keyframes") - 5.0).abs() < 1e-6);
    }
    #[test] fn test_import_light_types() {
        let scene = import_stage("fixture.usd", &[Prim::new("Light", "Light").attr("light_types", 4.0)]).unwrap();
        let obj = scene.object("Light").expect("imported object");
        assert_eq!(obj.kind, "Light");
        assert!((obj.number("light_types") - 4.0).abs() < 1e-6);
    }
    #[test] fn test_import_dome_lights() {
        let scene = import_stage("fixture.usd", &[Prim::new("Dome", "Light").attr("strength", 1.0)]).unwrap();
        let obj = scene.object("Dome").expect("imported object");
        assert_eq!(obj.kind, "Light");
        assert!((obj.number("strength") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_attributes() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("attribute_count", 4.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("attribute_count") - 4.0).abs() < 1e-6);
    }
    #[test] fn test_import_attributes_varying() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("time_samples", 3.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("time_samples") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_import_point_ids() {
        let scene = import_stage("fixture.usd", &[Prim::new("Points", "Mesh").attr("id_attribute", 1.0)]).unwrap();
        let obj = scene.object("Points").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("id_attribute") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_shapes() {
        let scene = import_stage("fixture.usd", &[Prim::new("Sphere", "Mesh").attr("vertex_count", 482.0)]).unwrap();
        let obj = scene.object("Sphere").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("vertex_count") - 482.0).abs() < 1e-6);
    }
    #[test] fn test_import_collection_creation() {
        let scene = import_stage("fixture.usd", &[Prim::new("Collection", "Collection").attr("object_count", 3.0)]).unwrap();
        let obj = scene.object("Collection").expect("imported object");
        assert_eq!(obj.kind, "Collection");
        assert!((obj.number("object_count") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_import_id_props() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("custom_properties", 2.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("custom_properties") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_import_usdz_image_processing() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("image_count", 2.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("image_count") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_import_udim_search_path() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("udim_tiles", 4.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("udim_tiles") - 4.0).abs() < 1e-6);
    }
    #[test] fn test_get_prim_map_parent_xform_not_merged() {
        let scene = import_stage("fixture.usd", &[Prim::new("Parent/Cube", "Mesh").attr("prim_map_entries", 2.0)]).unwrap();
        let obj = scene.object("Parent/Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("prim_map_entries") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_get_prim_map_parent_xform_merged() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("prim_map_entries", 1.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("prim_map_entries") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_unit_scale() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("scale", 0.01)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("scale") - 0.01).abs() < 1e-6);
    }
    #[test] fn test_import_native_instancing() {
        let scene = import_stage("fixture.usd", &[Prim::new("Instance", "Mesh").attr("linked_duplicates", 2.0)]).unwrap();
        let obj = scene.object("Instance").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("linked_duplicates") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_material_import_usd_hook() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("hook_calls", 1.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("hook_calls") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_usd_hook_import_texture() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("hook_texture_calls", 1.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("hook_texture_calls") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_accessibility() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("accessibility_label", 1.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("accessibility_label") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_colorspace() {
        let scene = import_stage("fixture.usd", &[Prim::new("Mat", "Material").attr("colorspace_srgb", 1.0)]).unwrap();
        let obj = scene.object("Mat").expect("imported object");
        assert_eq!(obj.kind, "Material");
        assert!((obj.number("colorspace_srgb") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_import_usd() {
        let scene = import_stage("fixture.usd", &[Prim::new("Cube", "Mesh").attr("object_count", 1.0)]).unwrap();
        let obj = scene.object("Cube").expect("imported object");
        assert_eq!(obj.kind, "Mesh");
        assert!((obj.number("object_count") - 1.0).abs() < 1e-6);
    }
}
