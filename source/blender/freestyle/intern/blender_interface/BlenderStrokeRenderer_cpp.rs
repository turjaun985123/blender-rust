//! BlenderStrokeRenderer.cpp: stroke grouping/mesh/shader logic over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/blender_interface/BlenderStrokeRenderer.cpp";
pub const ORIGINAL_LINES: u32 = 912;
pub const STATUS: &str = "written-partial: Blender scene/mesh/material/node-tree construction and rendering";
pub const UV_NAMES: &[&str] = &["along_stroke", "along_stroke_tips"];
pub const CAMERA_CLIP_START: f32 = 0.1;
pub const CAMERA_CLIP_END: f32 = 100.0;
pub const INITIAL_Z_DELTA: f32 = 0.00001;
pub const Z_RANGE: f32 = 0.9;
pub const INITIAL_MESH_ID: u32 = 0xffffffff;
pub const MESH_ATTRIBUTES: &[(&str, &str)] = &[("position","Point"),(".edge_verts","Edge"),
    (".corner_vert","Corner"),(".corner_edge","Corner"),("material_index","Face"),
    ("Color","Corner"),("Alpha","Corner")];
/// Shader node graph built by GetStrokeShader: (node type, x, y).
pub const SHADER_NODES: &[(&str, f32, f32)] = &[
    ("SH_NODE_ATTRIBUTE:Color", 0.0, -200.0), ("SH_NODE_MIX_RGB_LEGACY", 200.0, -200.0),
    ("SH_NODE_ATTRIBUTE:Alpha", 400.0, 300.0), ("SH_NODE_MIX_RGB_LEGACY", 600.0, 300.0),
    ("SH_NODE_EMISSION", 400.0, -200.0), ("SH_NODE_LIGHT_PATH", 400.0, 100.0),
    ("SH_NODE_MIX_SHADER", 600.0, -100.0), ("SH_NODE_BSDF_TRANSPARENT", 600.0, 100.0),
    ("SH_NODE_MIX_SHADER", 800.0, 100.0), ("SH_NODE_OUTPUT_MATERIAL", 1000.0, 100.0)];
pub fn scene_name(render_count: i32, scene_name: &str) -> String {
    format!("FRS{render_count}_{scene_name}") }
pub fn mesh_object_name(mesh_id: u32) -> String { format!("0{mesh_id:08x}OB") }
pub fn mesh_data_name(mesh_id: u32) -> String { format!("0{mesh_id:08x}ME") }
pub fn ortho_scale(rectx: i32, recty: i32) -> i32 { rectx.max(recty) }
pub fn camera_location(xmin: f32, ymin: f32, rectx: f32, recty: f32) -> [f32; 3] {
    [xmin + 0.5 * rectx, ymin + 0.5 * recty, 1.0] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeGroup { pub strokes: Vec<u64>, pub materials: Vec<(u64, i32)>,
    pub totvert: i32, pub totedge: i32, pub faces_num: i32, pub totloop: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct Renderer { pub width: f32, pub height: f32, pub z: f32, pub z_delta: f32,
    pub mesh_id: u32, pub stroke_groups: Vec<StrokeGroup>,
    pub textured_stroke_groups: Vec<StrokeGroup> }
impl Renderer {
    pub fn new(width: f32, height: f32) -> Self { Self { width, height,
        z: CAMERA_CLIP_START + INITIAL_Z_DELTA, z_delta: INITIAL_Z_DELTA,
        mesh_id: INITIAL_MESH_ID, stroke_groups: Vec::new(),
        textured_stroke_groups: Vec::new() } }
    pub fn get_stroke_vertex_z(&mut self) -> f32 {
        let z = self.z; self.z += self.z_delta; -z }
    pub fn get_stroke_mesh_id(&mut self) -> u32 {
        let id = self.mesh_id; self.mesh_id = self.mesh_id.wrapping_sub(1); id }
    pub fn get_stroke_count(&self) -> usize {
        self.stroke_groups.len() + self.textured_stroke_groups.len() }
    pub fn test_triangle_visibility(&self, p: [[f64; 2]; 3]) -> bool {
        let (mut xl, mut xu, mut yl, mut yu) = (0, 0, 0, 0);
        for q in p { if q[0] < 0.0 { xl += 1; } else if q[0] > self.width as f64 { xu += 1; }
            if q[1] < 0.0 { yl += 1; } else if q[1] > self.height as f64 { yu += 1; } }
        !(xl == 3 || xu == 3 || yl == 3 || yu == 3) }
    pub fn test_strip_visibility(&self, pts: &[[f64; 2]]) -> (i32, i32) {
        let (mut faces, mut segs, mut vis) = (0, 0, false);
        for n in 2..pts.len() {
            if self.test_triangle_visibility([pts[n-2], pts[n-1], pts[n]]) {
                faces += 1; if !vis { segs += 1; } vis = true; }
            else { vis = false; } }
        (faces, segs) }
    /// RenderStrokeRepBasic counting + grouping (limits passed in).
    pub fn add_stroke_rep(&mut self, id: u64, material: u64, has_tex: bool,
                          strips: &[Vec<[f64; 2]>], max_verts: i32, max_mat: usize) {
        let (mut tv, mut te, mut tf, mut tl) = (0, 0, 0, 0);
        for strip in strips {
            let (faces, segs) = self.test_strip_visibility(strip);
            if faces == 0 { continue; }
            tv += faces + segs * 2; te += faces * 2 + segs;
            tf += faces; tl += faces * 3; }
        let groups = if has_tex { &mut self.textured_stroke_groups }
                     else { &mut self.stroke_groups };
        let need_new = groups.is_empty() || !(groups.last().unwrap().totvert + tv < max_verts
            && groups.last().unwrap().materials.len() + 1 < max_mat);
        if need_new { groups.push(StrokeGroup::default()); }
        let g = groups.last_mut().unwrap();
        g.strokes.push(id); g.totvert += tv; g.totedge += te;
        g.faces_num += tf; g.totloop += tl;
        if !g.materials.iter().any(|(m, _)| *m == material) {
            let slot = g.materials.len() as i32; g.materials.push((material, slot)); } }
    /// GenerateScene z-delta computation; returns stroke (group) count.
    pub fn generate_scene_z(&mut self) -> usize {
        let verts: i32 = self.stroke_groups.iter().chain(&self.textured_stroke_groups)
            .map(|g| g.totvert).sum();
        self.z_delta = if verts > 0 { Z_RANGE / verts as f32 } else { Z_RANGE };
        if self.z_delta > 1e-5 { self.z_delta = 1e-5; }
        self.z = CAMERA_CLIP_START + self.z_delta;
        self.get_stroke_count() }
    pub fn free_stroke_groups(&mut self) {
        self.stroke_groups.clear(); self.textured_stroke_groups.clear(); }
    pub fn should_render(&self, render: bool) -> bool {
        render && self.get_stroke_count() > 0 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(UV_NAMES, ["along_stroke", "along_stroke_tips"]);
        assert_eq!(scene_name(2, "Scene"), "FRS2_Scene");
        assert_eq!(mesh_object_name(0xffffffff), "0ffffffffOB");
        let mut r = Renderer::new(100.0, 100.0);
        assert_eq!(r.get_stroke_mesh_id(), 0xffffffff);
        assert_eq!(r.get_stroke_mesh_id(), 0xfffffffe);
        let strip = vec![[0.0,0.0],[10.0,0.0],[0.0,10.0],[10.0,10.0]];
        r.add_stroke_rep(1, 7, false, &[strip], 1000, 100);
        assert_eq!(r.stroke_groups[0].faces_num, 2);
        assert_eq!(r.stroke_groups[0].totvert, 4);
        assert_eq!(r.stroke_groups[0].totloop, 6);
        assert_eq!(r.generate_scene_z(), 1);
        assert!((r.z_delta - 1e-5).abs() < 1e-12);
        assert!(r.should_render(true)); assert!(!r.should_render(false)); } }
