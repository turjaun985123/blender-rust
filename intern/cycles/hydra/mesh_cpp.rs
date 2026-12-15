//! Rust port of `intern/cycles/hydra/mesh.cpp`: translating Hydra mesh
//! topology (triangulated or subdivision), points, normals and primvars
//! into a Cycles mesh, including geom-subset material assignment.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/mesh.cpp";
pub const ORIGINAL_LINES: u32 = 617;
pub const STATUS: &str = "written-partial: HdMeshUtil triangulation, scene-index subset reads and Cycles Mesh storage are stand-ins (fan triangulation models the index mapping)";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyBits(pub u32);
impl DirtyBits {
    pub const CLEAN: Self = Self(0);
    pub const PRIM_ID: Self = Self(1 << 0);
    pub const TRANSFORM: Self = Self(1 << 1);
    pub const MATERIAL_ID: Self = Self(1 << 2);
    pub const VISIBILITY: Self = Self(1 << 3);
    pub const INSTANCER: Self = Self(1 << 4);
    pub const POINTS: Self = Self(1 << 5);
    pub const NORMALS: Self = Self(1 << 6);
    pub const PRIMVAR: Self = Self(1 << 7);
    pub const TOPOLOGY: Self = Self(1 << 8);
    pub const DISPLAY_STYLE: Self = Self(1 << 9);
    pub const SUBDIV_TAGS: Self = Self(1 << 10);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn union(self, o: Self) -> Self { Self(self.0 | o.0) }
}
pub fn initial_dirty_bits_mask() -> DirtyBits {
    DirtyBits::PRIM_ID.union(DirtyBits::TRANSFORM).union(DirtyBits::MATERIAL_ID)
        .union(DirtyBits::VISIBILITY).union(DirtyBits::INSTANCER)
        .union(DirtyBits::POINTS).union(DirtyBits::NORMALS).union(DirtyBits::PRIMVAR)
        .union(DirtyBits::TOPOLOGY).union(DirtyBits::DISPLAY_STYLE)
        .union(DirtyBits::SUBDIV_TAGS)
}
pub fn propagate_dirty_bits(mut bits: DirtyBits) -> DirtyBits {
    if bits.contains(DirtyBits::MATERIAL_ID) {
        bits = bits.union(DirtyBits::TOPOLOGY); // subset shader refresh
    }
    if bits.contains(DirtyBits::TOPOLOGY) || bits.contains(DirtyBits::DISPLAY_STYLE)
        || bits.contains(DirtyBits::SUBDIV_TAGS) {
        bits = bits.union(DirtyBits::TOPOLOGY).union(DirtyBits::DISPLAY_STYLE)
            .union(DirtyBits::SUBDIV_TAGS);
    }
    if bits.contains(DirtyBits::TOPOLOGY) {
        bits = bits.union(DirtyBits::POINTS).union(DirtyBits::NORMALS)
            .union(DirtyBits::PRIMVAR);
    }
    bits
}

/// Hydra (row-vector) matrix to Cycles 3x4 transform.
pub fn convert_transform(m: &[[f64; 4]; 4]) -> [[f64; 4]; 3] {
    [[m[0][0], m[1][0], m[2][0], m[3][0]],
     [m[0][1], m[1][1], m[2][1], m[3][1]],
     [m[0][2], m[1][2], m[2][2], m[3][2]]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Uniform, Varying, Vertex, FaceVarying, Instance, Count }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement { Corner, Face, Vertex, Object }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeStandard { None, Uv, VertexColor, VertexNormal }
pub const PRIMVAR_INTERPOLATIONS: &[(Interpolation, AttributeElement)] = &[
    (Interpolation::FaceVarying, AttributeElement::Corner),
    (Interpolation::Uniform, AttributeElement::Face),
    (Interpolation::Vertex, AttributeElement::Vertex),
    (Interpolation::Varying, AttributeElement::Vertex),
    (Interpolation::Constant, AttributeElement::Object),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivisionType { None, Linear, CatmullClark }
pub fn subdivision_type(scheme: &str, refine_level: i32) -> SubdivisionType {
    if refine_level <= 0 { return SubdivisionType::None; }
    match scheme {
        "bilinear" => SubdivisionType::Linear,
        "catmullClark" => SubdivisionType::CatmullClark,
        _ => SubdivisionType::None,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeomSubset { pub face_indices: Vec<i32>, pub material_id: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubdivTags {
    pub corner_indices: Vec<i32>, pub corner_weights: Vec<f32>,
    pub crease_indices: Vec<i32>, pub crease_lengths: Vec<i32>,
    pub crease_weights: Vec<f32>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopologyInput {
    pub scheme: String, pub orientation: String,
    pub face_vertex_counts: Vec<i32>, pub face_vertex_indices: Vec<i32>,
    pub hole_indices: Vec<i32>, pub refine_level: i32,
    pub flat_shading: bool,
    pub subsets: Vec<GeomSubset>,
    pub subset_materials: HashMap<String, String>, // material id -> shader name
    pub subdiv_tags: SubdivTags,
}
impl TopologyInput {
    pub fn num_faces(&self) -> usize { self.face_vertex_counts.len() }
    pub fn num_points(&self) -> usize {
        self.face_vertex_indices.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0)
    }
}

/// Fan-triangulate polygons; also yields the coarse face index per triangle
/// (the role of HdMeshUtil primitive params upstream).
pub fn triangulate(counts: &[i32], indices: &[i32]) -> (Vec<[i32; 3]>, Vec<i32>) {
    let mut tris = Vec::new();
    let mut face_of_tri = Vec::new();
    let mut offset = 0usize;
    for (face, &count) in counts.iter().enumerate() {
        let n = count.max(0) as usize;
        if n >= 3 && offset + n <= indices.len() {
            for k in 1..n - 1 {
                tris.push([indices[offset], indices[offset + k], indices[offset + k + 1]]);
                face_of_tri.push(face as i32);
            }
        }
        offset += n;
    }
    (tris, face_of_tri)
}
/// Expand a per-face (uniform) primvar to per-triangle values.
pub fn triangulated_uniform<T: Clone>(values: &[T], face_of_tri: &[i32]) -> Vec<T> {
    face_of_tri.iter().filter_map(|&f| values.get(f as usize).cloned()).collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshGeom {
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[i32; 3]>,
    pub shader: Vec<i32>,
    pub smooth: Vec<bool>,
    pub used_shaders: Vec<String>,
    pub vertex_normals: Option<Vec<[f32; 3]>>,
    pub attributes: Vec<(String, AttributeElement, AttributeStandard, usize)>,
    pub object_color: Option<[f32; 3]>,
    pub subdivision: SubdivisionType,
    pub subd_face_corners: Vec<i32>,
    pub subd_start_corner: Vec<i32>,
    pub subd_num_corners: Vec<i32>,
    pub subd_ptex_offset: Vec<i32>,
    pub subd_shader: Vec<i32>,
    pub subd_smooth: Vec<bool>,
    pub edge_creases: Vec<(i32, i32, f32)>,
    pub vertex_creases: Vec<(i32, f32)>,
    pub subd_dicing_rate: f32,
    pub subd_max_level: i32,
    pub cleared: bool,
}
impl Default for SubdivisionType { fn default() -> Self { SubdivisionType::None } }
impl MeshGeom {
    pub fn clear(&mut self) {
        let used = std::mem::take(&mut self.used_shaders);
        *self = MeshGeom { used_shaders: used, cleared: true, ..Default::default() };
    }
    pub fn is_subdivided(&self) -> bool { self.subdivision != SubdivisionType::None }
}

#[derive(Clone, Debug)]
pub struct Primvar {
    pub name: String, pub role: String, pub interpolation: Interpolation,
    pub is_empty: bool, pub element_count: usize,
    pub constant_color: Option<[f32; 3]>,
    pub standard_needed: bool, pub name_needed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesMesh {
    pub id: String,
    pub geom: MeshGeom,
    pub topology: TopologyInput,
    pub primitive_params: Vec<i32>, // coarse face index per triangle
}
impl HdCyclesMesh {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), ..Default::default() }
    }

    pub fn populate(&mut self, bits: DirtyBits, input: &MeshInput) -> bool {
        if bits.contains(DirtyBits::TOPOLOGY) { self.populate_topology(&input.topology); }
        if bits.contains(DirtyBits::POINTS) { self.populate_points(input.points.as_deref()); }
        // Normals after topology so attribute size is known.
        if bits.contains(DirtyBits::NORMALS) {
            self.populate_normals(input.normals.as_deref(), input.normals_interpolation);
        }
        if bits.contains(DirtyBits::PRIMVAR) { self.populate_primvars(&input.primvars); }
        self.geom.is_subdivided() // rebuild proxy: subd arrays changed
    }

    pub fn populate_points(&mut self, points: Option<&[[f32; 3]]>) {
        let Some(points) = points else { return };
        // Subdivision positions live in the subd attribute; same values.
        self.geom.positions = points.to_vec();
    }

    pub fn populate_normals(&mut self, normals: Option<&[[f32; 3]]>,
                            interp: Interpolation) {
        self.geom.vertex_normals = None;
        if self.geom.is_subdivided() { return; } // authored normals: tri meshes only
        if interp == Interpolation::Count { return; } // missing normals ignored
        let Some(normals) = normals else { return };
        match interp {
            Interpolation::Constant => {
                if normals.len() != 1 { return; }
                let n = self.geom.positions.len().max(self.topology.num_points());
                self.geom.vertex_normals = Some(vec![normals[0]; n]);
            }
            Interpolation::Uniform => {
                // Face normals are computed on demand in the kernel.
            }
            Interpolation::Vertex | Interpolation::Varying => {
                self.geom.vertex_normals = Some(normals.to_vec());
            }
            Interpolation::FaceVarying => {
                // Triangulated per-corner normals; Cycles has no per-corner
                // normal attribute, stored here as the triangulated array.
                self.geom.vertex_normals = Some(normals.to_vec());
            }
            _ => {}
        }
    }

    pub fn populate_primvars(&mut self, primvars: &[Primvar]) {
        let subdivision = self.geom.is_subdivided();
        for &(interp, elem) in PRIMVAR_INTERPOLATIONS {
            for pv in primvars.iter().filter(|p| p.interpolation == interp) {
                if pv.name == "points" || pv.name == "normals" || pv.is_empty { continue; }
                let mut std = AttributeStandard::None;
                if pv.role == "textureCoordinate" {
                    std = AttributeStandard::Uv;
                } else if interp == Interpolation::Vertex {
                    if pv.name == "displayColor" || pv.role == "color" {
                        std = AttributeStandard::VertexColor;
                    } else if pv.name == "normals" {
                        std = AttributeStandard::VertexNormal;
                    }
                } else if pv.name == "displayColor" && interp == Interpolation::Constant {
                    if let Some(c) = pv.constant_color { self.geom.object_color = Some(c); }
                }
                let needed = (std != AttributeStandard::None && pv.standard_needed)
                    || pv.name_needed;
                if !needed { continue; }
                // Non-subdivided uniform/face-varying data expands to the
                // triangulated element count.
                let count = if !subdivision && interp == Interpolation::Uniform {
                    self.primitive_params.len()
                } else if !subdivision && interp == Interpolation::FaceVarying {
                    self.geom.triangles.len() * 3
                } else { pv.element_count };
                self.geom.attributes.push((pv.name.clone(), elem, std, count));
            }
        }
    }

    pub fn populate_topology(&mut self, input: &TopologyInput) {
        self.geom.clear();
        self.topology = input.clone();
        self.geom.subdivision = subdivision_type(&input.scheme, input.refine_level);
        let smooth = !input.flat_shading;
        let subdivision = self.geom.is_subdivided();

        // Per-face shader lookup from geom subsets.
        let mut face_shaders = vec![0i32; input.num_faces()];
        if !input.subsets.is_empty() {
            self.geom.used_shaders.truncate(1);
            if self.geom.used_shaders.is_empty() {
                self.geom.used_shaders.push("default".to_string());
            }
            let mut materials: HashMap<String, i32> = HashMap::new();
            for subset in &input.subsets {
                let shader = if let Some(&s) = materials.get(&subset.material_id) {
                    s
                } else if let Some(name) = input.subset_materials.get(&subset.material_id) {
                    let s = self.geom.used_shaders.len() as i32;
                    self.geom.used_shaders.push(name.clone());
                    materials.insert(subset.material_id.clone(), s);
                    s
                } else { 0 };
                for &face in &subset.face_indices {
                    if let Some(slot) = face_shaders.get_mut(face as usize) {
                        *slot = shader;
                    }
                }
            }
        }

        if !subdivision {
            let (tris, face_of_tri) = triangulate(
                &input.face_vertex_counts, &input.face_vertex_indices);
            self.primitive_params = face_of_tri;
            self.geom.shader = self.primitive_params.iter()
                .map(|&f| face_shaders.get(f as usize).copied().unwrap_or(0)).collect();
            self.geom.smooth = vec![smooth; tris.len()];
            self.geom.triangles = tris;
        } else {
            let tags = &input.subdiv_tags;
            self.geom.subd_face_corners = input.face_vertex_indices.clone();
            let mut ptex_offset = 0i32;
            let mut index_offset = 0i32;
            for &count in &input.face_vertex_counts {
                self.geom.subd_start_corner.push(index_offset);
                self.geom.subd_num_corners.push(count);
                self.geom.subd_ptex_offset.push(ptex_offset);
                ptex_offset += if count == 4 { 1 } else { count };
                index_offset += count;
            }
            self.geom.subd_shader = face_shaders;
            self.geom.subd_smooth = vec![smooth; input.num_faces()];

            // Creases: each polyline contributes length-1 edge creases;
            // weights may be per-crease or per-segment.
            let mut index_offset = 0usize;
            let mut crease_offset = 0usize;
            let mut weight_offset = 0usize;
            for &len in &tags.crease_lengths {
                for j in 0..(len - 1).max(0) as usize {
                    let v0 = tags.crease_indices.get(index_offset + j).copied().unwrap_or(0);
                    let v1 = tags.crease_indices.get(index_offset + j + 1).copied().unwrap_or(0);
                    let weight = if tags.crease_weights.len() == tags.crease_lengths.len() {
                        tags.crease_weights.get(crease_offset).copied().unwrap_or(0.0)
                    } else {
                        tags.crease_weights.get(weight_offset).copied().unwrap_or(0.0)
                    };
                    self.geom.edge_creases.push((v0, v1, weight));
                    weight_offset += 1;
                }
                index_offset += len.max(0) as usize;
                crease_offset += 1;
            }
            for (i, &corner) in tags.corner_indices.iter().enumerate() {
                let w = tags.corner_weights.get(i).copied().unwrap_or(0.0);
                self.geom.vertex_creases.push((corner, w));
            }
            self.geom.subd_dicing_rate = 1.0;
            self.geom.subd_max_level = input.refine_level;
        }
    }

    pub fn finalize(&mut self) {
        self.topology = TopologyInput::default();
        self.primitive_params.clear();
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshInput {
    pub topology: TopologyInput,
    pub points: Option<Vec<[f32; 3]>>,
    pub normals: Option<Vec<[f32; 3]>>,
    pub normals_interpolation: Interpolation,
    pub primvars: Vec<Primvar>,
}
impl Default for Interpolation { fn default() -> Self { Interpolation::Count } }

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> TopologyInput {
        TopologyInput { scheme: "none".into(), orientation: "rightHanded".into(),
            face_vertex_counts: vec![4], face_vertex_indices: vec![0, 1, 2, 3],
            ..Default::default() }
    }
    #[test]
    fn quad_triangulates_with_subset_shader() {
        let mut input = quad();
        input.subsets = vec![GeomSubset { face_indices: vec![0],
                                          material_id: "/red".into() }];
        input.subset_materials.insert("/red".into(), "red_shader".into());
        let mut m = HdCyclesMesh::new("/mesh");
        m.geom.used_shaders = vec!["prim".into()];
        m.populate_topology(&input);
        assert_eq!(m.geom.triangles, [[0, 1, 2], [0, 2, 3]]);
        assert_eq!(m.geom.shader, [1, 1]);
        assert_eq!(m.geom.smooth, [true, true]);
        assert_eq!(triangulated_uniform(&[9], &m.primitive_params), [9, 9]);
    }
    #[test]
    fn subdiv_ptex_and_creases() {
        let mut input = quad();
        input.scheme = "catmullClark".into();
        input.refine_level = 2;
        input.face_vertex_counts = vec![4, 3];
        input.face_vertex_indices = vec![0, 1, 2, 3, 3, 2, 4];
        input.subdiv_tags = SubdivTags {
            corner_indices: vec![0], corner_weights: vec![1.0],
            crease_indices: vec![0, 1, 2], crease_lengths: vec![3],
            crease_weights: vec![0.5],
        };
        let mut m = HdCyclesMesh::new("/mesh");
        m.populate_topology(&input);
        assert_eq!(m.geom.subdivision, SubdivisionType::CatmullClark);
        assert_eq!(m.geom.subd_ptex_offset, [0, 1]); // quad=1, tri=3 after
        assert_eq!(m.geom.edge_creases.len(), 2);
        assert!(m.geom.edge_creases.iter().all(|c| c.2 == 0.5));
        assert_eq!(m.geom.vertex_creases, [(0, 1.0)]);
        assert_eq!(m.geom.subd_max_level, 2);
    }
    #[test]
    fn dirty_propagation_chain() {
        let bits = propagate_dirty_bits(DirtyBits::MATERIAL_ID);
        assert!(bits.contains(DirtyBits::TOPOLOGY));
        assert!(bits.contains(DirtyBits::POINTS));
        assert!(initial_dirty_bits_mask().contains(DirtyBits::SUBDIV_TAGS));
    }
}
