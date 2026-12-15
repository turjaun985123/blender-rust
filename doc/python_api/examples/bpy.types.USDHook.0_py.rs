//! USD hook example: export/import hooks, MaterialX standard-surface round-trip.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.USDHook.0.py";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: bpy USDHook registration and pxr Usd/UsdShade/Sdf/Gf stage access (hook logic over stand-ins)";
pub const BL_INFO: (&str, (u32, u32, u32)) = ("USD Hook Example", (4, 4, 0));
pub const BL_IDNAME: &str = "usd_hook_example"; pub const BL_LABEL: &str = "Example";
pub const SHADER_ID: &str = "ND_standard_surface_surfaceshader";
pub const SHADER_PRIM_NAME: &str = "mtlxstandard_surface";
pub const RENDER_CONTEXT: &str = "mtlx";
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)] pub struct Stage { pub root_layer_custom_data: BTreeMap<String, String>,
    pub root_layer_real_path: String }
/// on_export: stamp the .blend filepath into root-layer custom data.
pub fn on_export(stage: Option<&mut Stage>, blender_filepath: Option<&str>) -> bool {
    let (Some(stage), Some(filepath)) = (stage, blender_filepath) else { return false };
    stage.root_layer_custom_data.insert("blenderFilepath".into(), filepath.into()); true }
#[derive(Clone, Debug, PartialEq)] pub struct MaterialExport { pub shader_path: String,
    pub shader_id: &'static str, pub surface_output: &'static str, pub base_color: [f64; 3] }
/// on_material_export: define an mtlxstandard_surface shader under the
/// material prim, connect the `mtlx` surface output, set base_color from
/// the Blender material diffuse color (RGB of the RGBA).
pub fn on_material_export(material_prim_path: &str, diffuse_color: [f64; 4]) -> MaterialExport {
    MaterialExport { shader_path: format!("{}/{}", material_prim_path, SHADER_PRIM_NAME),
        shader_id: SHADER_ID, surface_output: RENDER_CONTEXT,
        base_color: [diffuse_color[0], diffuse_color[1], diffuse_color[2]] } }
fn wrap80(line: &str) -> String { // textwrap.fill(line, width=80), word-boundary wrap
    let mut out = String::new(); let mut col = 0usize;
    for word in line.split(' ') { if col > 0 && col + 1 + word.len() > 80 { out.push('\n'); col = 0; }
        if col > 0 { out.push(' '); col += 1; } out.push_str(word); col += word.len(); } out }
/// on_import text body: real path, then each custom-data item wrapped at 80.
/// Also records `prim_path` custom props on imported data-blocks (returned).
pub fn on_import(stage: Option<&Stage>, prim_map: &[(String, Vec<String>)])
        -> Option<(String, Vec<(String, String)>)> {
    let mut assignments = Vec::new();
    for (prim_path, data_blocks) in prim_map { for block in data_blocks {
        assignments.push((block.clone(), prim_path.clone())); } }
    let stage = stage?;
    let mut text = stage.root_layer_real_path.clone();
    for (key, value) in &stage.root_layer_custom_data {
        text.push('\n'); text.push_str(&wrap80(&format!("{}: {}", key, value))); }
    Some((text, assignments)) }
pub const TEXT_OBJECT_NAME: &str = "layer_data";
/// material_import_poll: an `mtlx` surface output exists.
pub fn material_import_poll(has_mtlx_surface_output: bool) -> bool { has_mtlx_surface_output }
#[derive(Clone, Debug, PartialEq)] pub struct MaterialImport { pub output_node: &'static str,
    pub bsdf_node: &'static str, pub bsdf_offset_factor: f64, pub link: (&'static str, &'static str),
    pub base_color: [f64; 4] }
/// on_material_import: validate the connected shader, then build
/// Principled BSDF -> Material Output with base color (alpha forced to 1).
/// The BSDF node is shifted left by 1.5x its width.
pub fn on_material_import(has_output: bool, has_connected_source: bool, shader_id: Option<&str>,
        base_color: Option<[f64; 3]>) -> Option<MaterialImport> {
    if !has_output || !has_connected_source { return None; }
    if shader_id != Some(SHADER_ID) { return None; }
    let color = base_color?;
    Some(MaterialImport { output_node: "ShaderNodeOutputMaterial", bsdf_node: "ShaderNodeBsdfPrincipled",
        bsdf_offset_factor: -1.5, link: ("Surface", "BSDF"),
        base_color: [color[0], color[1], color[2], 1.0] }) }
pub fn register() -> Vec<&'static str> { vec!["expose_bundled_modules()", "register_class(USDHookExample)"] }
pub fn unregister() -> Vec<&'static str> { vec!["unregister_class(USDHookExample)"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn hooks() { let mut stage = Stage::default();
        assert!(on_export(Some(&mut stage), Some("/tmp/a.blend")));
        assert!(!on_export(None, Some("/tmp/a.blend")));
        assert_eq!(on_material_export("/M", [1.0, 0.5, 0.0, 1.0]).base_color, [1.0, 0.5, 0.0]);
        assert!(on_material_import(true, true, Some(SHADER_ID), Some([0.1, 0.2, 0.3])).is_some());
        assert!(on_material_import(true, true, Some("other"), Some([0.0; 3])).is_none()); } }
