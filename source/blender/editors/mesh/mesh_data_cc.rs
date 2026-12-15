//! Mesh data layers: UV maps, color attributes, skin / face-set /
//! mask / custom-split-normal layers, geometry element add/remove
//! bookkeeping and face splitting, over stand-in layer storage.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/mesh_data.cc";
pub const ORIGINAL_LINES: u32 = 1123;
pub const STATUS: &str = "written-partial: DNA CustomData internals, BKE attribute API, RNA/UI integration and depsgraph tagging omitted; layer lifecycle, UV reset/pin, element add/remove and split logic implemented over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub description: &'static str }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "MESH_OT_uv_texture_add", name: "Add UV Map", description: "Add UV map" },
    OperatorDef { idname: "MESH_OT_uv_texture_remove", name: "Remove UV Map", description: "Remove UV map" },
    OperatorDef { idname: "MESH_OT_customdata_face_sets_clear", name: "Clear Sculpt Face Sets", description: "Clear sculpt face set data from the mesh" },
    OperatorDef { idname: "MESH_OT_customdata_mask_clear", name: "Clear Sculpt Mask Data", description: "Clear vertex sculpt masking data from the mesh" },
    OperatorDef { idname: "MESH_OT_customdata_skin_add", name: "Add Skin Data", description: "Add a vertex skin layer" },
    OperatorDef { idname: "MESH_OT_customdata_skin_clear", name: "Clear Skin Data", description: "Clear vertex skin layer" },
    OperatorDef { idname: "MESH_OT_customdata_custom_splitnormals_add", name: "Add Custom Normals Data", description: "Add a custom normals layer, if none exists yet" },
    OperatorDef { idname: "MESH_OT_customdata_custom_splitnormals_clear", name: "Clear Custom Normals Data", description: "Remove the custom normals layer, if it exists" },
];
pub const MAX_UV_LAYERS: usize = 8;
pub const MAX_COLOR_LAYERS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct UvLayer {
    pub name: String,
    /// One UV per loop/corner.
    pub uvs: Vec<[f32; 2]>,
    pub pinned: Vec<bool>,
    pub active: bool,
    pub active_render: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ColorLayer { pub name: String, pub colors: Vec<[f32; 4]>, pub active: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub vert_count: usize,
    pub edge_count: usize,
    pub loop_count: usize,
    pub face_count: usize,
    pub uv_layers: Vec<UvLayer>,
    pub color_layers: Vec<ColorLayer>,
    pub skin_radii: Option<Vec<[f32; 2]>>,
    pub face_sets: Option<Vec<i32>>,
    pub sculpt_mask: Option<Vec<f32>>,
    pub custom_split_normals: Option<Vec<[f32; 3]>>,
}
fn unique_name(existing: &[String], base: &str) -> String {
    if !existing.iter().any(|n| n == base) { return base.to_string(); }
    for i in 1..1000 {
        let cand = format!("{base}.{i:03}");
        if !existing.iter().any(|n| n == &cand) { return cand; }
    }
    format!("{base}.999")
}
impl MeshData {
    /// ED_mesh_uv_add: returns the new layer index, or None at the cap.
    pub fn uv_add(&mut self, name: Option<&str>) -> Option<usize> {
        if self.uv_layers.len() >= MAX_UV_LAYERS { return None; }
        let names: Vec<String> = self.uv_layers.iter().map(|l| l.name.clone()).collect();
        let name = unique_name(&names, name.unwrap_or("UVMap"));
        let first = self.uv_layers.is_empty();
        self.uv_layers.push(UvLayer {
            name, uvs: vec![[0.0, 0.0]; self.loop_count],
            pinned: vec![false; self.loop_count], active: first, active_render: first,
        });
        Some(self.uv_layers.len() - 1)
    }
    pub fn uv_remove(&mut self, index: usize) -> bool {
        if index >= self.uv_layers.len() { return false; }
        let was_active = self.uv_layers[index].active;
        let was_render = self.uv_layers[index].active_render;
        self.uv_layers.remove(index);
        if was_active { if let Some(l) = self.uv_layers.first_mut() { l.active = true; } }
        if was_render { if let Some(l) = self.uv_layers.first_mut() { l.active_render = true; } }
        true
    }
    /// ED_mesh_uv_ensure: index of an existing or newly created layer.
    pub fn uv_ensure(&mut self) -> Option<usize> {
        if self.uv_layers.is_empty() { self.uv_add(None) } else { Some(self.uv_active_index()) }
    }
    pub fn uv_active_index(&self) -> usize {
        self.uv_layers.iter().position(|l| l.active).unwrap_or(0)
    }
    pub fn uv_set_active(&mut self, index: usize) -> bool {
        if index >= self.uv_layers.len() { return false; }
        for (i, l) in self.uv_layers.iter_mut().enumerate() { l.active = i == index; }
        true
    }
    /// Reset UVs of one layer from face loop layout: each face's loops
    /// are placed on a unit square pattern (reset_uvs_mesh stand-in).
    pub fn uv_loop_reset(&mut self, layer: usize, face_loop_counts: &[usize]) -> bool {
        let Some(uv) = self.uv_layers.get_mut(layer) else { return false };
        let mut pos = 0;
        for &count in face_loop_counts {
            for i in 0..count {
                if pos + i >= uv.uvs.len() { break; }
                let t = if count > 1 { i as f32 / (count - 1) as f32 } else { 0.0 };
                uv.uvs[pos + i] = [t, if i % 2 == 0 { 0.0 } else { 1.0 }];
            }
            pos += count;
        }
        true
    }
    pub fn uv_pin_layer_ensure(&mut self, layer: usize) -> bool {
        match self.uv_layers.get_mut(layer) {
            Some(uv) => { if uv.pinned.len() != uv.uvs.len() { uv.pinned = vec![false; uv.uvs.len()]; } true }
            None => false,
        }
    }
    pub fn color_add(&mut self, name: Option<&str>, corner_count: usize) -> Option<usize> {
        if self.color_layers.len() >= MAX_COLOR_LAYERS { return None; }
        let names: Vec<String> = self.color_layers.iter().map(|l| l.name.clone()).collect();
        let name = unique_name(&names, name.unwrap_or("Color"));
        let first = self.color_layers.is_empty();
        self.color_layers.push(ColorLayer { name, colors: vec![[1.0; 4]; corner_count], active: first });
        Some(self.color_layers.len() - 1)
    }
    pub fn color_ensure(&mut self, corner_count: usize) -> Option<usize> {
        if self.color_layers.is_empty() { self.color_add(None, corner_count) }
        else { Some(self.color_layers.iter().position(|l| l.active).unwrap_or(0)) }
    }
    pub fn skin_add(&mut self) -> bool {
        if self.skin_radii.is_some() { return false; }
        self.skin_radii = Some(vec![[0.25, 0.25]; self.vert_count]); true
    }
    pub fn skin_clear(&mut self) -> bool { self.skin_radii.take().is_some() }
    pub fn face_sets_clear(&mut self) -> bool { self.face_sets.take().is_some() }
    pub fn mask_clear(&mut self) -> bool { self.sculpt_mask.take().is_some() }
    pub fn split_normals_add(&mut self) -> bool {
        if self.custom_split_normals.is_some() { return false; }
        self.custom_split_normals = Some(vec![[0.0, 0.0, 1.0]; self.loop_count]); true
    }
    pub fn split_normals_clear(&mut self) -> bool { self.custom_split_normals.take().is_some() }

    // ED_mesh_*_add / *_remove: element-count bookkeeping that keeps
    // per-element layers sized consistently.
    pub fn verts_add(&mut self, count: usize) {
        self.vert_count += count;
        if let Some(s) = &mut self.skin_radii { s.resize(self.vert_count, [0.25, 0.25]); }
        if let Some(m) = &mut self.sculpt_mask { m.resize(self.vert_count, 0.0); }
    }
    pub fn verts_remove(&mut self, count: usize) {
        self.vert_count = self.vert_count.saturating_sub(count);
        if let Some(s) = &mut self.skin_radii { s.truncate(self.vert_count); }
        if let Some(m) = &mut self.sculpt_mask { m.truncate(self.vert_count); }
    }
    pub fn edges_add(&mut self, count: usize) { self.edge_count += count; }
    pub fn edges_remove(&mut self, count: usize) { self.edge_count = self.edge_count.saturating_sub(count); }
    pub fn loops_add(&mut self, count: usize) {
        self.loop_count += count;
        for l in &mut self.uv_layers { l.uvs.resize(self.loop_count, [0.0, 0.0]); l.pinned.resize(self.loop_count, false); }
        if let Some(n) = &mut self.custom_split_normals { n.resize(self.loop_count, [0.0, 0.0, 1.0]); }
    }
    pub fn loops_remove(&mut self, count: usize) {
        self.loop_count = self.loop_count.saturating_sub(count);
        for l in &mut self.uv_layers { l.uvs.truncate(self.loop_count); l.pinned.truncate(self.loop_count); }
        if let Some(n) = &mut self.custom_split_normals { n.truncate(self.loop_count); }
    }
    pub fn faces_add(&mut self, count: usize) {
        self.face_count += count;
        if let Some(s) = &mut self.face_sets { s.resize(self.face_count, 0); }
    }
    pub fn faces_remove(&mut self, count: usize) {
        self.face_count = self.face_count.saturating_sub(count);
        if let Some(s) = &mut self.face_sets { s.truncate(self.face_count); }
    }
    pub fn geometry_clear(&mut self) {
        self.vert_count = 0; self.edge_count = 0; self.loop_count = 0; self.face_count = 0;
        for l in &mut self.uv_layers { l.uvs.clear(); l.pinned.clear(); }
        if let Some(s) = &mut self.skin_radii { s.clear(); }
        if let Some(s) = &mut self.face_sets { s.clear(); }
        if let Some(m) = &mut self.sculpt_mask { m.clear(); }
        if let Some(n) = &mut self.custom_split_normals { n.clear(); }
    }
}

/// ED_mesh_split_faces: split faces along a per-face diagonal choice,
/// returning the new face list (quads become two tris when flagged).
pub fn split_faces(faces: &[Vec<usize>], split: &[bool]) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        if split.get(i).copied().unwrap_or(false) && f.len() == 4 {
            out.push(vec![f[0], f[1], f[2]]);
            out.push(vec![f[0], f[2], f[3]]);
        } else {
            out.push(f.clone());
        }
    }
    out
}
/// Mirror report helper: count verts without a mirrored partner.
pub fn report_mirror_missing(positions: &[[f32; 3]], axis: usize, tolerance: f32) -> usize {
    positions.iter().filter(|p| {
        let mut want = **p; want[axis] = -want[axis];
        !positions.iter().any(|q| (q[0]-want[0]).powi(2) + (q[1]-want[1]).powi(2) + (q[2]-want[2]).powi(2) <= tolerance * tolerance)
    }).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn uv_lifecycle() {
        let mut m = MeshData { loop_count: 4, ..Default::default() };
        assert_eq!(m.uv_ensure(), Some(0));
        assert_eq!(m.uv_add(None), Some(1));
        assert_eq!(m.uv_layers[1].name, "UVMap.001");
        assert!(m.uv_remove(0));
        assert!(m.uv_layers[0].active);
    }
    #[test] fn layers_and_counts() {
        let mut m = MeshData { vert_count: 8, face_count: 6, loop_count: 24, ..Default::default() };
        assert!(m.skin_add()); assert!(!m.skin_add());
        m.verts_add(2); assert_eq!(m.skin_radii.as_ref().unwrap().len(), 10);
        assert!(m.split_normals_add()); assert!(m.split_normals_clear());
        m.geometry_clear(); assert_eq!(m.vert_count, 0);
    }
    #[test] fn split_and_mirror() {
        assert_eq!(split_faces(&[vec![0,1,2,3]], &[true]).len(), 2);
        assert_eq!(report_mirror_missing(&[[1.0,0.0,0.0],[-1.0,0.0,0.0],[2.0,0.0,0.0]], 0, 0.001), 1);
    }
}
