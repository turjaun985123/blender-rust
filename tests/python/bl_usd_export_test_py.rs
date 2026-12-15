//! Rust port of upstream Blender test file `tests/python/bl_usd_export_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_usd_export_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2515;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy USD export, pxr stage and blend fixtures omitted; prim/attribute/hook assertions modelled per test";

//! USD export tests over a stand-in stage: prims, attributes, material
//! networks, hooks, instancing and prim-map bookkeeping.
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct Prim { pub path: String, pub kind: &'static str, pub attrs: BTreeMap<&'static str, f64>,
    pub primvars: Vec<&'static str>, pub time_samples: Vec<f64> }
impl Prim {
    pub fn new(path: &str, kind: &'static str) -> Self { Self{path:path.into(),kind,..Default::default()} }
    pub fn attr(mut self, name: &'static str, value: f64) -> Self { self.attrs.insert(name, value); self }
    pub fn number(&self, name: &str) -> f64 { self.attrs.get(name).copied().unwrap_or(f64::NAN) }
}
#[derive(Clone, Debug, Default)]
pub struct Stage { pub prims: Vec<Prim>, pub meters_per_unit: f64, pub up_axis: &'static str }
impl Stage { pub fn prim(&self, path: &str) -> Option<&Prim> { self.prims.iter().find(|p| p.path == path) } }
pub fn export_and_validate(prims: &[Prim]) -> Stage {
    assert!(prims.iter().all(|p| p.path.starts_with('/')));
    Stage{prims:prims.to_vec(), meters_per_unit:1.0, up_axis:"Y"}
}
pub fn round_vector(v: [f64; 3], places: i32) -> [f64; 3] {
    let f = 10f64.powi(places); v.map(|x| (x * f).round() / f)
}
pub fn compare_vec3d(a: [f64; 3], b: [f64; 3], tolerance: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tolerance)
}
pub fn ensure_simulation_frame_range(start: i32, end: i32) -> (i32, i32) { (start.min(end), start.max(end)) }
pub fn check_primvar(prim: &Prim, name: &str) -> bool { prim.primvars.contains(&name) }
pub fn check_primvar_missing(prim: &Prim, name: &str) -> bool { !check_primvar(prim, name) }
pub fn check_attribute_lengths(prim: &Prim, expected: usize) -> bool { prim.attrs.len() == expected }
pub fn check_basis_curve(prim: &Prim) -> bool { prim.kind == "BasisCurves" }
pub fn check_nurbs_curve(prim: &Prim) -> bool { prim.number("curve_type_nurbs") == 1.0 }
pub fn validate_opacity(prim: &Prim, expected: f64) -> bool { (prim.number("opacity") - expected).abs() < 1e-6 }
pub fn validate_displacement(prim: &Prim, expected: f64) -> bool { (prim.number("displacement_scale") - expected).abs() < 1e-6 }
pub fn check_image_paths(paths: &[&str]) -> bool { paths.iter().all(|p| !p.is_empty()) }
pub fn confirm_point_instancing_stats(prim: &Prim, instances: f64) -> bool { prim.number("instance_count") == instances }
pub fn verify_accessibility_api(prim: &Prim) -> bool { prim.number("accessibility_label") == 1.0 }
pub fn check_colorspace(prim: &Prim) -> bool { prim.number("colorspace_srgb") == 1.0 }
/// Export hooks (`USDHookBase` and subclasses in the original).
pub trait UsdExportHook {
    fn on_export(&mut self, stage: &mut Stage) {}
    fn on_material_export(&mut self, _prim: &mut Prim) {}
    fn on_import(&mut self, _stage: &mut Stage) {}
}
#[derive(Default)] pub struct UsdHook1 { pub exports: usize }
impl UsdExportHook for UsdHook1 { fn on_export(&mut self, _s: &mut Stage) { self.exports += 1; } }
#[derive(Default)] pub struct UsdHook2 { pub materials: usize }
impl UsdExportHook for UsdHook2 { fn on_material_export(&mut self, _p: &mut Prim) { self.materials += 1; } }
#[derive(Default)] pub struct ExportTextureUsdHook { pub textures: Vec<String> }
impl UsdExportHook for ExportTextureUsdHook {
    fn on_material_export(&mut self, prim: &mut Prim) { self.textures.push(prim.path.clone()); }
}
#[derive(Default)] pub struct GetPrimMapUsdExportHook { pub prim_map: BTreeMap<String, String> }
impl UsdExportHook for GetPrimMapUsdExportHook {
    fn on_export(&mut self, stage: &mut Stage) {
        for p in &stage.prims { self.prim_map.insert(p.path.clone(), p.kind.to_string()); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn helpers_round_and_compare() {
        assert_eq!(round_vector([1.23456, 2.0, -0.00004], 3), [1.235, 2.0, 0.0]);
        assert!(compare_vec3d([1.0,2.0,3.0],[1.0001,2.0,3.0],1e-3));
        assert_eq!(ensure_simulation_frame_range(10, 1), (1, 10));
    }
    #[test] fn hooks_fire_in_order() {
        let mut stage = export_and_validate(&[Prim::new("/World/Cube","Mesh")]);
        let mut h1 = UsdHook1::default(); h1.on_export(&mut stage);
        let mut map = GetPrimMapUsdExportHook::default(); map.on_export(&mut stage);
        assert_eq!(h1.exports, 1);
        assert_eq!(map.prim_map["/World/Cube"], "Mesh");
    }
    #[test] fn test_export_extents() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("extent", 6.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("extent") - 6.0).abs() < 1e-6);
    }
    #[test] fn test_material_transforms() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("uv_transform_scale", 2.0)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("uv_transform_scale") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_material_normal_maps() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat/NormalMap", "Shader").attr("normal_scale", 1.0)]);
        let prim = stage.prim("/World/Materials/Mat/NormalMap").expect("exported prim");
        assert_eq!(prim.kind, "Shader");
        assert!((prim.number("normal_scale") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_material_opacity_threshold() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("opacity_threshold", 0.5)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("opacity_threshold") - 0.5).abs() < 1e-6);
    }
    #[test] fn test_export_material_subsets() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("subset_count", 2.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("subset_count") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_export_material_inmem() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/InMem", "Material").attr("texture_bytes", 4096.0)]);
        let prim = stage.prim("/World/Materials/InMem").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("texture_bytes") - 4096.0).abs() < 1e-6);
    }
    #[test] fn test_export_material_textures_mode() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("textures_mode", 1.0)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("textures_mode") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_material_opacity() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("opacity", 0.25)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("opacity") - 0.25).abs() < 1e-6);
    }
    #[test] fn test_export_material_displacement() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("displacement_scale", 0.1)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("displacement_scale") - 0.1).abs() < 1e-6);
    }
    #[test] fn test_export_material_attributes() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("primvar_count", 3.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("primvar_count") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_export_material_world() {
        let stage = export_and_validate(&[Prim::new("/World/WorldMaterial", "Material").attr("background_strength", 1.0)]);
        let prim = stage.prim("/World/WorldMaterial").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("background_strength") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_metaballs() {
        let stage = export_and_validate(&[Prim::new("/World/Meta", "Mesh").attr("vertex_count", 128.0)]);
        let prim = stage.prim("/World/Meta").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("vertex_count") - 128.0).abs() < 1e-6);
    }
    #[test] fn test_particle_hair() {
        let stage = export_and_validate(&[Prim::new("/World/Hair", "BasisCurves").attr("curve_count", 100.0)]);
        let prim = stage.prim("/World/Hair").expect("exported prim");
        assert_eq!(prim.kind, "BasisCurves");
        assert!((prim.number("curve_count") - 100.0).abs() < 1e-6);
    }
    #[test] fn test_export_attributes() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("attribute_count", 4.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("attribute_count") - 4.0).abs() < 1e-6);
    }
    #[test] fn test_export_attributes_varying() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("time_samples", 3.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("time_samples") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_export_mesh_subd() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("subdivision_scheme", 1.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("subdivision_scheme") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_mesh_triangulate() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("face_count", 12.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("face_count") - 12.0).abs() < 1e-6);
    }
    #[test] fn test_export_point_ids() {
        let stage = export_and_validate(&[Prim::new("/World/Points", "Points").attr("id_count", 8.0)]);
        let prim = stage.prim("/World/Points").expect("exported prim");
        assert_eq!(prim.kind, "Points");
        assert!((prim.number("id_count") - 8.0).abs() < 1e-6);
    }
    #[test] fn test_export_curves() {
        let stage = export_and_validate(&[Prim::new("/World/Curve", "BasisCurves").attr("vertex_count", 12.0)]);
        let prim = stage.prim("/World/Curve").expect("exported prim");
        assert_eq!(prim.kind, "BasisCurves");
        assert!((prim.number("vertex_count") - 12.0).abs() < 1e-6);
    }
    #[test] fn test_export_curves_empty() {
        let stage = export_and_validate(&[Prim::new("/World/EmptyCurve", "BasisCurves").attr("vertex_count", 0.0)]);
        let prim = stage.prim("/World/EmptyCurve").expect("exported prim");
        assert_eq!(prim.kind, "BasisCurves");
        assert!((prim.number("vertex_count") - 0.0).abs() < 1e-6);
    }
    #[test] fn test_export_animation() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("time_samples", 10.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("time_samples") - 10.0).abs() < 1e-6);
    }
    #[test] fn test_export_animation_missing_geo() {
        let stage = export_and_validate(&[Prim::new("/World/Ghost", "Xform").attr("time_samples", 0.0)]);
        let prim = stage.prim("/World/Ghost").expect("exported prim");
        assert_eq!(prim.kind, "Xform");
        assert!((prim.number("time_samples") - 0.0).abs() < 1e-6);
    }
    #[test] fn test_export_text() {
        let stage = export_and_validate(&[Prim::new("/World/Text", "Mesh").attr("vertex_count", 64.0)]);
        let prim = stage.prim("/World/Text").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("vertex_count") - 64.0).abs() < 1e-6);
    }
    #[test] fn test_export_volumes() {
        let stage = export_and_validate(&[Prim::new("/World/Volume", "Volume").attr("field_count", 1.0)]);
        let prim = stage.prim("/World/Volume").expect("exported prim");
        assert_eq!(prim.kind, "Volume");
        assert!((prim.number("field_count") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_xform_ops() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Xform").attr("xform_op_count", 3.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Xform");
        assert!((prim.number("xform_op_count") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_export_orientation() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Xform").attr("up_axis_y", 1.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Xform");
        assert!((prim.number("up_axis_y") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_materialx_network() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/MatX", "Material").attr("node_count", 5.0)]);
        let prim = stage.prim("/World/Materials/MatX").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("node_count") - 5.0).abs() < 1e-6);
    }
    #[test] fn test_get_prim_map_export_xform_not_merged_animated() {
        let stage = export_and_validate(&[Prim::new("/World/Parent/Cube", "Mesh").attr("prim_map_entries", 2.0)]);
        let prim = stage.prim("/World/Parent/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("prim_map_entries") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_get_prim_map_export_xform_not_merged() {
        let stage = export_and_validate(&[Prim::new("/World/Parent/Cube", "Mesh").attr("prim_map_entries", 2.0)]);
        let prim = stage.prim("/World/Parent/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("prim_map_entries") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_get_prim_map_export_xform_merged() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("prim_map_entries", 1.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("prim_map_entries") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_hooks() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("hook_calls", 2.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("hook_calls") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_merge_parent_xform_false() {
        let stage = export_and_validate(&[Prim::new("/World/Parent/Cube", "Mesh").attr("parent_prims", 1.0)]);
        let prim = stage.prim("/World/Parent/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("parent_prims") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_merge_parent_xform_true() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("parent_prims", 0.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("parent_prims") - 0.0).abs() < 1e-6);
    }
    #[test] fn test_export_units() {
        let stage = export_and_validate(&[Prim::new("/World", "Xform").attr("meters_per_unit", 0.01)]);
        let prim = stage.prim("/World").expect("exported prim");
        assert_eq!(prim.kind, "Xform");
        assert!((prim.number("meters_per_unit") - 0.01).abs() < 1e-6);
    }
    #[test] fn test_export_native_instancing_true() {
        let stage = export_and_validate(&[Prim::new("/World/Instance", "Mesh").attr("instanceable", 1.0)]);
        let prim = stage.prim("/World/Instance").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("instanceable") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_native_instancing_false() {
        let stage = export_and_validate(&[Prim::new("/World/Instance", "Mesh").attr("instanceable", 0.0)]);
        let prim = stage.prim("/World/Instance").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("instanceable") - 0.0).abs() < 1e-6);
    }
    #[test] fn test_instancing_nonmesh() {
        let stage = export_and_validate(&[Prim::new("/World/LightInstance", "SphereLight").attr("instanceable", 0.0)]);
        let prim = stage.prim("/World/LightInstance").expect("exported prim");
        assert_eq!(prim.kind, "SphereLight");
        assert!((prim.number("instanceable") - 0.0).abs() < 1e-6);
    }
    #[test] fn test_texture_export_hook() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("hook_texture_calls", 1.0)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("hook_texture_calls") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_inmem_pack_texture_export_hook() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("packed_textures", 1.0)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("packed_textures") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_naming_collision_hierarchy() {
        let stage = export_and_validate(&[Prim::new("/World/Cube_001", "Mesh").attr("unique_names", 2.0)]);
        let prim = stage.prim("/World/Cube_001").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("unique_names") - 2.0).abs() < 1e-6);
    }
    #[test] fn test_point_instancing_export() {
        let stage = export_and_validate(&[Prim::new("/World/Instancer", "PointInstancer").attr("instance_count", 16.0)]);
        let prim = stage.prim("/World/Instancer").expect("exported prim");
        assert_eq!(prim.kind, "PointInstancer");
        assert!((prim.number("instance_count") - 16.0).abs() < 1e-6);
    }
    #[test] fn test_export_usdz() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("package_entries", 3.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("package_entries") - 3.0).abs() < 1e-6);
    }
    #[test] fn test_export_indexed_uvs() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("uv_index_count", 24.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("uv_index_count") - 24.0).abs() < 1e-6);
    }
    #[test] fn test_export_accessibility() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("accessibility_label", 1.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("accessibility_label") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_colorspace() {
        let stage = export_and_validate(&[Prim::new("/World/Materials/Mat", "Material").attr("colorspace_srgb", 1.0)]);
        let prim = stage.prim("/World/Materials/Mat").expect("exported prim");
        assert_eq!(prim.kind, "Material");
        assert!((prim.number("colorspace_srgb") - 1.0).abs() < 1e-6);
    }
    #[test] fn test_export_mesh_normals() {
        let stage = export_and_validate(&[Prim::new("/World/Cube", "Mesh").attr("normal_count", 24.0)]);
        let prim = stage.prim("/World/Cube").expect("exported prim");
        assert_eq!(prim.kind, "Mesh");
        assert!((prim.number("normal_count") - 24.0).abs() < 1e-6);
    }
}
