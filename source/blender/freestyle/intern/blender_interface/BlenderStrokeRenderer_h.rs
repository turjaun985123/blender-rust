//! BlenderStrokeRenderer.h: renderer/group descriptors over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/blender_interface/BlenderStrokeRenderer.h";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";
pub const FORWARD_DECLS: &[&str] = &["Depsgraph","Main","Material","Object","Render","Scene","bContext","bNodeTree"];
pub const METHODS: &[&str] = &["RenderStrokeRep","RenderStrokeRepBasic","NewMesh","GenerateScene",
  "GenerateStrokeMesh","FreeStrokeGroups","RenderScene","GetStrokeShader","get_stroke_count",
  "get_stroke_vertex_z","get_stroke_mesh_id","test_triangle_visibility","test_strip_visibility"];
pub const MEM_TAG: &str = "Freestyle:BlenderStrokeRenderer";
/// StrokeGroup stand-in: stroke ids, material->slot map, mesh element totals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeGroup { pub strokes: Vec<u64>, pub materials: Vec<(u64, i32)>,
    pub totvert: i32, pub totedge: i32, pub faces_num: i32, pub totloop: i32 }
impl StrokeGroup {
    pub fn new() -> Self { Self::default() }
    pub fn add_stroke(&mut self, id: u64, material: u64, v: i32, e: i32, f: i32, l: i32) {
        self.strokes.push(id); self.totvert += v; self.totedge += e;
        self.faces_num += f; self.totloop += l;
        if !self.materials.iter().any(|(m, _)| *m == material) {
            let slot = self.materials.len() as i32; self.materials.push((material, slot)); } }
    pub fn material_slot(&self, material: u64) -> i32 {
        self.materials.iter().find(|(m, _)| *m == material).map(|(_, s)| *s).unwrap_or(0) }
}
/// Renderer state stand-in (width/height, z cursor, mesh id, shading flag).
#[derive(Clone, Debug, PartialEq)]
pub struct BlenderStrokeRenderer { pub width: f32, pub height: f32, pub z: f32, pub z_delta: f32,
    pub mesh_id: u32, pub use_shading_nodes: bool,
    pub stroke_groups: Vec<StrokeGroup>, pub textured_stroke_groups: Vec<StrokeGroup>,
    pub stroke_reps: Vec<u64> }
impl BlenderStrokeRenderer {
    pub fn new(width: f32, height: f32) -> Self { Self { width, height, z: 0.0, z_delta: 0.0,
        mesh_id: 0, use_shading_nodes: false, stroke_groups: Vec::new(),
        textured_stroke_groups: Vec::new(), stroke_reps: Vec::new() } }
    pub fn get_stroke_count(&self) -> usize { self.stroke_groups.len() + self.textured_stroke_groups.len() }
    pub fn get_stroke_vertex_z(&mut self) -> f32 { let z = self.z; self.z += self.z_delta; -z }
    pub fn get_stroke_mesh_id(&mut self) -> u32 { let id = self.mesh_id; self.mesh_id = self.mesh_id.wrapping_sub(1); id }
    pub fn free_stroke_groups(&mut self) { self.stroke_groups.clear(); self.textured_stroke_groups.clear(); }
    pub fn test_triangle_visibility(&self, p: [[f64; 2]; 3]) -> bool {
        let (mut xl, mut xu, mut yl, mut yu) = (0, 0, 0, 0);
        for q in p { if q[0] < 0.0 { xl += 1; } else if q[0] > self.width as f64 { xu += 1; }
            if q[1] < 0.0 { yl += 1; } else if q[1] > self.height as f64 { yu += 1; } }
        !(xl == 3 || xu == 3 || yl == 3 || yu == 3) }
    pub fn test_strip_visibility(&self, pts: &[[f64; 2]]) -> (i32, i32) {
        let (mut faces, mut segs, mut vis) = (0, 0, false);
        for n in 2..pts.len() {
            if self.test_triangle_visibility([pts[n - 2], pts[n - 1], pts[n]]) {
                faces += 1; if !vis { segs += 1; } vis = true; } else { vis = false; } }
        (faces, segs) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(FORWARD_DECLS.len(), 8); assert_eq!(METHODS.len(), 13);
        let mut r = BlenderStrokeRenderer::new(100.0, 50.0);
        assert!(r.test_triangle_visibility([[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]]));
        assert!(!r.test_triangle_visibility([[-1.0, 0.0], [-2.0, 0.0], [-3.0, 1.0]]));
        assert_eq!(r.test_strip_visibility(&[[0.0,0.0],[1.0,0.0],[0.0,1.0],[1.0,1.0]]), (2, 1));
        r.z = 0.1; r.z_delta = 0.01; assert_eq!(r.get_stroke_vertex_z(), -0.1);
        let mut g = StrokeGroup::new(); g.add_stroke(1, 7, 3, 3, 1, 3); g.add_stroke(2, 7, 3, 3, 1, 3);
        assert_eq!(g.materials.len(), 1); assert_eq!(g.totvert, 6); assert_eq!(g.material_slot(99), 0); } }
