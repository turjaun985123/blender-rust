//! Rust equivalent of upstream `intern/cycles/subd/osd.cpp`.
//! Topology validation, face-varying merging, Sdc options, refinement
//! build and patch evaluation.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/osd.cpp";
pub const ORIGINAL_LINES: u32 = 406;
pub const STATUS: &str = "written-partial: OpenSubdiv Far/Sdc replaced by uniform Catmull-Clark refinement (no adaptive isolation, creases, Gregory endcaps or inf-sharp patches); patch basis approximated by bicubic Bezier over refined quad";

use std::collections::HashMap;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0 / l) } else { Self::new(0.0, 0.0, 1.0) }
    }
}
/// Value type for primvar refinement (Clear/AddWithWeight protocol).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OsdValue<T> { pub value: T }
impl OsdValue<Float3> {
    pub fn clear(&mut self) { self.value = Float3::default(); }
    pub fn add_with_weight(&mut self, src: &OsdValue<Float3>, weight: f32) {
        self.value = self.value.add(src.value.scale(weight));
    }
}
impl OsdValue<f32> {
    pub fn clear(&mut self) { self.value = 0.0; }
    pub fn add_with_weight(&mut self, src: &OsdValue<f32>, weight: f32) {
        self.value += src.value * weight;
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FVarLinearInterpolation {
    None, CornersOnly, CornersPlus1, CornersPlus2, Boundaries, All,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation { None, EdgeOnly, EdgeAndCorner }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdcOptions {
    pub fvar_linear: FVarLinearInterpolation,
    pub vtx_boundary: VtxBoundaryInterpolation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement { Vertex, Corner, Face, Voxel }
#[derive(Clone, Debug)]
pub struct MeshAttribute {
    pub name: String, pub element: AttributeElement,
    pub is_uv: bool, pub subdivide_smooth_fvar: bool,
    pub corner_values: Vec<[f32; 4]>,
}
#[derive(Clone, Debug, Default)]
pub struct OsdMeshData {
    pub positions: Vec<Float3>,
    pub faces: Vec<Vec<usize>>, // corner vertex indices per face
    pub fvar_linear: Option<FVarLinearInterpolation>,
    pub boundary: Option<VtxBoundaryInterpolation>,
    pub attributes: Vec<MeshAttribute>,
    pub crease_edges: HashMap<(usize, usize), f32>,
}
#[derive(Clone, Debug)]
pub struct MergedFVar {
    pub attr_index: usize, pub channel: i32, pub values: Vec<[f32; 4]>,
    pub corner_indices: Vec<usize>,
}
#[derive(Debug, Default)]
pub struct OsdMesh {
    pub mesh: OsdMeshData,
    pub merged_fvars: Vec<MergedFVar>,
}
impl OsdMesh {
    pub fn new(mesh: OsdMeshData) -> Self { Self { mesh, merged_fvars: Vec::new() } }
    pub fn sdc_options(&self) -> SdcOptions {
        SdcOptions {
            fvar_linear: self.mesh.fvar_linear.unwrap_or(FVarLinearInterpolation::All),
            vtx_boundary: self.mesh.boundary.unwrap_or(VtxBoundaryInterpolation::EdgeAndCorner),
        }
    }
    pub fn use_smooth_fvar_attr(&self, attr: &MeshAttribute) -> bool {
        self.mesh.fvar_linear != Some(FVarLinearInterpolation::All)
            && attr.element == AttributeElement::Corner
            && (attr.is_uv || attr.subdivide_smooth_fvar)
    }
    pub fn use_smooth_fvar(&self) -> bool {
        self.mesh.attributes.iter().any(|a| self.use_smooth_fvar_attr(a))
    }
    /// Merge face-varying corners with identical values into channels.
    pub fn build_merged_fvars(&mut self) {
        self.merged_fvars.clear();
        let mut channel = 0;
        for (attr_index, attr) in self.mesh.attributes.iter().enumerate() {
            if !self.use_smooth_fvar_attr(attr) { continue; }
            let mut values: Vec<[f32; 4]> = Vec::new();
            let mut corner_indices = Vec::new();
            for value in &attr.corner_values {
                let pos = values.iter().position(|v| {
                    v.iter().zip(value.iter()).all(|(a, b)| (a - b).abs() < 1e-9)
                });
                match pos {
                    Some(p) => corner_indices.push(p),
                    None => { corner_indices.push(values.len()); values.push(*value); }
                }
            }
            self.merged_fvars.push(MergedFVar {
                attr_index, channel, values, corner_indices });
            channel += 1;
        }
    }
    pub fn validate_topology(&self) -> Result<(), String> {
        for (i, face) in self.mesh.faces.iter().enumerate() {
            if face.len() < 3 {
                return Err(format!("face {} has fewer than 3 corners", i));
            }
            for &v in face {
                if v >= self.mesh.positions.len() {
                    return Err(format!("face {} references missing vertex {}", i, v));
                }
            }
        }
        Ok(())
    }
}
/// One Catmull-Clark refinement level result.
#[derive(Clone, Debug, Default)]
pub struct RefinedLevel {
    pub positions: Vec<Float3>,
    pub faces: Vec<Vec<usize>>,
}
/// Catmull-Clark subdivision (uniform, boundary edge-and-corner rule).
pub fn catmull_clark_step(mesh: &OsdMeshData) -> RefinedLevel {
    let num_verts = mesh.positions.len();
    // Face points.
    let face_points: Vec<Float3> = mesh.faces.iter().map(|face| {
        let mut sum = Float3::default();
        for &v in face { sum = sum.add(mesh.positions[v]); }
        sum.scale(1.0 / face.len() as f32)
    }).collect();
    // Edge map: (min,max) -> (edge point index offset, adjacent face points, endpoints)
    let mut edge_index: HashMap<(usize, usize), usize> = HashMap::new();
    let mut edge_faces: Vec<Vec<usize>> = Vec::new();
    let mut edge_ends: Vec<(usize, usize)> = Vec::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            let key = (a.min(b), a.max(b));
            let idx = *edge_index.entry(key).or_insert_with(|| {
                edge_faces.push(Vec::new());
                edge_ends.push(key);
                edge_faces.len() - 1
            });
            edge_faces[idx].push(fi);
        }
    }
    let edge_points: Vec<Float3> = edge_ends.iter().enumerate().map(|(i, &(a, b))| {
        let mid = mesh.positions[a].add(mesh.positions[b]).scale(0.5);
        if edge_faces[i].len() == 2 {
            let f = face_points[edge_faces[i][0]].add(face_points[edge_faces[i][1]]);
            mid.add(f.scale(0.5)).scale(0.5)
        } else {
            mid // boundary edge point
        }
    }).collect();
    // Vertex points.
    let mut vert_faces: Vec<Vec<usize>> = vec![Vec::new(); num_verts];
    for (fi, face) in mesh.faces.iter().enumerate() {
        for &v in face { vert_faces[v].push(fi); }
    }
    let mut vert_edges: Vec<Vec<usize>> = vec![Vec::new(); num_verts];
    for (ei, &(a, b)) in edge_ends.iter().enumerate() {
        vert_edges[a].push(ei);
        vert_edges[b].push(ei);
    }
    let vertex_points: Vec<Float3> = (0..num_verts).map(|v| {
        let boundary_edges: Vec<usize> = vert_edges[v].iter().copied()
            .filter(|&ei| edge_faces[ei].len() == 1).collect();
        if boundary_edges.len() == 2 {
            // Boundary rule: (6P + neighbors) / 8.
            let mut sum = mesh.positions[v].scale(6.0);
            for ei in boundary_edges {
                let (a, b) = edge_ends[ei];
                sum = sum.add(mesh.positions[if a == v { b } else { a }]);
            }
            return sum.scale(1.0 / 8.0);
        }
        if !boundary_edges.is_empty() {
            return mesh.positions[v]; // corner
        }
        let n = vert_faces[v].len() as f32;
        if n == 0.0 { return mesh.positions[v]; }
        let mut f_sum = Float3::default();
        for &fi in &vert_faces[v] { f_sum = f_sum.add(face_points[fi]); }
        let f_avg = f_sum.scale(1.0 / n);
        let mut r_sum = Float3::default();
        for &ei in &vert_edges[v] {
            let (a, b) = edge_ends[ei];
            r_sum = r_sum.add(mesh.positions[a].add(mesh.positions[b]).scale(0.5));
        }
        let r_avg = r_sum.scale(1.0 / vert_edges[v].len().max(1) as f32);
        f_avg.add(r_avg.scale(2.0))
            .add(mesh.positions[v].scale(n - 3.0))
            .scale(1.0 / n)
    }).collect();
    // Assemble: vertex points, edge points, face points.
    let mut positions = vertex_points;
    let edge_offset = positions.len();
    positions.extend_from_slice(&edge_points);
    let face_offset = positions.len();
    positions.extend_from_slice(&face_points);
    let mut faces = Vec::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        for i in 0..face.len() {
            let v = face[i];
            let prev = face[(i + face.len() - 1) % face.len()];
            let next = face[(i + 1) % face.len()];
            let e_prev = edge_offset + edge_index[&(prev.min(v), prev.max(v))];
            let e_next = edge_offset + edge_index[&(v.min(next), v.max(next))];
            faces.push(vec![v, e_next, face_offset + fi, e_prev]);
        }
    }
    RefinedLevel { positions, faces }
}
#[derive(Debug, Default)]
pub struct OsdData {
    pub levels: Vec<RefinedLevel>,
    pub refined_verts: Vec<Float3>,
    pub max_isolation: i32,
    pub has_fvar: bool,
}
impl OsdData {
    pub fn build(&mut self, osd_mesh: &mut OsdMesh) {
        self.max_isolation = 3;
        self.has_fvar = osd_mesh.use_smooth_fvar();
        osd_mesh.build_merged_fvars();
        self.levels.clear();
        self.refined_verts = osd_mesh.mesh.positions.clone();
        let mut current = OsdMeshData {
            positions: osd_mesh.mesh.positions.clone(),
            faces: osd_mesh.mesh.faces.clone(),
            ..Default::default()
        };
        for _ in 0..self.max_isolation {
            let level = catmull_clark_step(&current);
            self.refined_verts.extend_from_slice(&level.positions);
            current = OsdMeshData {
                positions: level.positions.clone(), faces: level.faces.clone(),
                ..Default::default()
            };
            self.levels.push(level);
        }
    }
    pub fn num_patches(&self) -> usize {
        self.levels.last().map(|l| l.faces.len()).unwrap_or(0)
    }
}
#[derive(Clone, Debug)]
pub struct OsdPatch {
    pub patch_index: i32, pub shader: i32, pub smooth: bool,
    pub corners: [Float3; 4],
}
impl OsdPatch {
    pub fn eval(&self, u: f32, v: f32) -> (Float3, Float3, Float3, Float3) {
        // Bicubic Bezier basis over the refined quad's control hull
        // (approximation of OpenSubdiv patch basis evaluation).
        let bernstein = |t: f32| -> [f32; 4] {
            let s = 1.0 - t;
            [s*s*s, 3.0*s*s*t, 3.0*s*t*t, t*t*t]
        };
        let bernstein_d = |t: f32| -> [f32; 4] {
            let s = 1.0 - t;
            [-3.0*s*s, 3.0*s*s - 6.0*s*t, 6.0*s*t - 3.0*t*t, 3.0*t*t]
        };
        // Control hull: corners extended by edge extrapolation.
        let c = self.corners;
        let hull = |i: usize, j: usize| -> Float3 {
            let fx = i as f32 / 3.0;
            let fy = j as f32 / 3.0;
            let bottom = c[0].add(c[1].sub(c[0]).scale(fx));
            let top = c[3].add(c[2].sub(c[3]).scale(fx));
            bottom.add(top.sub(bottom).scale(fy))
        };
        let (bu, bv) = (bernstein(u), bernstein(v));
        let (du_w, dv_w) = (bernstein_d(u), bernstein_d(v));
        let (mut p, mut du, mut dv) =
            (Float3::default(), Float3::default(), Float3::default());
        for j in 0..4 { for i in 0..4 {
            let cp = hull(i, j);
            p = p.add(cp.scale(bu[i] * bv[j]));
            du = du.add(cp.scale(du_w[i] * bv[j]));
            dv = dv.add(cp.scale(bu[i] * dv_w[j]));
        } }
        (p, du, dv, du.cross(dv).normalize())
    }
}

#[cfg(test)]
mod tests { use super::*;
    fn cube() -> OsdMeshData {
        let positions = vec![
            Float3::new(0.,0.,0.), Float3::new(1.,0.,0.),
            Float3::new(1.,1.,0.), Float3::new(0.,1.,0.),
            Float3::new(0.,0.,1.), Float3::new(1.,0.,1.),
            Float3::new(1.,1.,1.), Float3::new(0.,1.,1.)];
        let faces = vec![
            vec![0,3,2,1], vec![4,5,6,7], vec![0,1,5,4],
            vec![1,2,6,5], vec![2,3,7,6], vec![3,0,4,7]];
        OsdMeshData { positions, faces, ..Default::default() }
    }
    #[test] fn catmull_clark_cube() {
        let level = catmull_clark_step(&cube());
        // 8 vertex + 12 edge + 6 face points; 24 quads.
        assert_eq!(level.positions.len(), 26);
        assert_eq!(level.faces.len(), 24);
        assert!(level.faces.iter().all(|f| f.len() == 4));
    }
    #[test] fn build_levels_and_patch_eval() {
        let mut mesh = OsdMesh::new(cube());
        assert!(mesh.validate_topology().is_ok());
        let mut data = OsdData::default();
        data.build(&mut mesh);
        assert_eq!(data.levels.len(), 3);
        assert_eq!(data.num_patches(), 24 * 16);
        let patch = OsdPatch { patch_index: 0, shader: 0, smooth: true,
            corners: [Float3::new(0.,0.,0.), Float3::new(1.,0.,0.),
                      Float3::new(1.,1.,0.), Float3::new(0.,1.,0.)] };
        let (p, _, _, n) = patch.eval(0.5, 0.5);
        assert!((p.x - 0.5).abs() < 1e-6 && (p.y - 0.5).abs() < 1e-6);
        assert!((n.z - 1.0).abs() < 1e-6);
    }
    #[test] fn fvar_merging() {
        let mut data = cube();
        data.fvar_linear = Some(FVarLinearInterpolation::CornersOnly);
        data.attributes.push(MeshAttribute {
            name: "UV".into(), element: AttributeElement::Corner,
            is_uv: true, subdivide_smooth_fvar: false,
            corner_values: vec![[0.,0.,0.,0.], [1.,0.,0.,0.], [0.,0.,0.,0.]] });
        let mut mesh = OsdMesh::new(data);
        assert!(mesh.use_smooth_fvar());
        mesh.build_merged_fvars();
        assert_eq!(mesh.merged_fvars[0].values.len(), 2);
        assert_eq!(mesh.merged_fvars[0].corner_indices, vec![0, 1, 0]);
    }
}
