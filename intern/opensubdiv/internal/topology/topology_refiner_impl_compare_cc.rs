//! Rust port of upstream Blender file `intern/opensubdiv/internal/topology/topology_refiner_impl_compare.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/topology/topology_refiner_impl_compare.cc";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written";

//! isEqualToConverter: preliminary (scheme + fvar options), base-mesh
//! topology, then UV-layer comparison against the stored copy and the
//! refiner base level.

pub const OPENSUBDIV_SHARPNESS_INFINITE: f32 = 10.0;
pub const SHARPNESS_EPSILON: f32 = 1e-6;

#[derive(Clone, Debug, Default)]
pub struct UvLayer {
    pub uvs_num: i32,
    pub corner_uv_indices: Vec<i32>,
}
#[derive(Clone, Debug, Default)]
pub struct Converter {
    pub verts_num: i32,
    pub edges: Vec<(i32, i32)>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edge_sharpness: Vec<f32>,
    pub vert_sharpness: Vec<f32>,
    pub uv_layers: Vec<UvLayer>,
    pub scheme_type: i32,
    pub vtx_boundary_interpolation: i32,
    pub fvar_linear_interpolation: i32,
}
impl Converter {
    pub fn faces_num(&self) -> usize { faces_num_from_offsets(&self.face_offsets) }
}
pub fn faces_num_from_offsets(face_offsets: &[i32]) -> usize {
    if face_offsets.is_empty() { 0 } else { face_offsets.len() - 1 }
}
pub fn total_size_from_offsets(face_offsets: &[i32]) -> i32 {
    if face_offsets.is_empty() { 0 }
    else { face_offsets[face_offsets.len() - 1] - face_offsets[0] }
}

/// Stored impl state + refiner base-level facts.
#[derive(Clone, Debug, Default)]
pub struct TopologyRefinerImpl {
    pub scheme_type: i32,
    pub fvar_linear_interpolation: i32,
    pub base_verts_num: i32,
    pub base_edges_sparse: Vec<(i32, i32)>,
    pub base_edge_sharpness: Vec<f32>,
    pub base_face_offsets: Vec<i32>,
    pub base_corner_verts: Vec<i32>,
    pub base_vert_sharpness: Vec<f32>,
    /// Base level: per channel (num fvar values, per-face UV indices).
    pub base_fvar_channels: Vec<(i32, Vec<Vec<i32>>)>,
    pub base_num_faces: i32,
}

pub fn check_scheme_type_matches(impl_: &TopologyRefinerImpl, c: &Converter) -> bool {
    c.scheme_type == impl_.scheme_type
}
pub fn check_options_matches(impl_: &TopologyRefinerImpl, c: &Converter) -> bool {
    // Only fvar linear interpolation is compared upstream.
    c.fvar_linear_interpolation == impl_.fvar_linear_interpolation
}
pub fn check_preliminary_matches(impl_: &TopologyRefinerImpl, c: &Converter) -> bool {
    check_scheme_type_matches(impl_, c) && check_options_matches(impl_, c)
}

pub fn check_base_mesh_topology_matches(impl_: &TopologyRefinerImpl, c: &Converter)
    -> bool {
    if impl_.base_verts_num != c.verts_num { return false; }
    if c.face_offsets != impl_.base_face_offsets { return false; }
    if c.corner_verts != impl_.base_corner_verts { return false; }
    if c.edge_sharpness != impl_.base_edge_sharpness { return false; }
    if c.vert_sharpness != impl_.base_vert_sharpness { return false; }
    // Sharp edges must still connect the same vertex pair; non-sharp
    // edge content is derivable from faces and not compared.
    for (i, &base_edge) in impl_.base_edges_sparse.iter().enumerate() {
        if impl_.base_edge_sharpness[i] < SHARPNESS_EPSILON { continue; }
        if base_edge != c.edges[i] { return false; }
    }
    true
}

pub fn check_uv_layers_match(impl_: &TopologyRefinerImpl, c: &Converter) -> bool {
    if impl_.base_fvar_channels.len() != c.uv_layers.len() { return false; }
    let num_faces = impl_.base_num_faces.max(0) as usize;
    for (channel, layer) in c.uv_layers.iter().enumerate() {
        let (num_values, per_face) = &impl_.base_fvar_channels[channel];
        if *num_values != layer.uvs_num { return false; }
        for face in 0..num_faces {
            let base_uvs = &per_face[face];
            let start = c.face_offsets[face] as usize;
            let face_uvs = &layer.corner_uv_indices[start..start + base_uvs.len()];
            if face_uvs != base_uvs.as_slice() { return false; }
        }
    }
    true
}

pub fn check_topology_attributes_match(impl_: &TopologyRefinerImpl, c: &Converter)
    -> bool {
    check_uv_layers_match(impl_, c)
}

impl TopologyRefinerImpl {
    pub fn is_equal_to_converter(&self, converter: &Converter) -> bool {
        if !check_preliminary_matches(self, converter) { return false; }
        if !check_base_mesh_topology_matches(self, converter) { return false; }
        // After geometry check, so indexing is safe.
        if !check_topology_attributes_match(self, converter) { return false; }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn converter() -> Converter {
        Converter {
            verts_num: 4,
            edges: vec![(0, 1), (1, 2), (2, 3), (3, 0)],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            edge_sharpness: vec![5.0, 0.0, 0.0, 0.0],
            uv_layers: vec![UvLayer { uvs_num: 4, corner_uv_indices: vec![0, 1, 2, 3] }],
            scheme_type: 1, fvar_linear_interpolation: 0,
            ..Default::default()
        }
    }
    fn impl_from(c: &Converter) -> TopologyRefinerImpl {
        TopologyRefinerImpl {
            scheme_type: c.scheme_type,
            fvar_linear_interpolation: c.fvar_linear_interpolation,
            base_verts_num: c.verts_num,
            base_edges_sparse: c.edges[..1].to_vec(),
            base_edge_sharpness: c.edge_sharpness.clone(),
            base_face_offsets: c.face_offsets.clone(),
            base_corner_verts: c.corner_verts.clone(),
            base_vert_sharpness: c.vert_sharpness.clone(),
            base_fvar_channels: vec![(4, vec![vec![0, 1, 2, 3]])],
            base_num_faces: 1,
        }
    }
    #[test]
    fn equal_and_mismatches() {
        let c = converter();
        let i = impl_from(&c);
        assert!(i.is_equal_to_converter(&c));
        let mut c2 = c.clone();
        c2.scheme_type = 2;
        assert!(!i.is_equal_to_converter(&c2));
        let mut c3 = c.clone();
        c3.edges[0] = (0, 2); // sharp edge endpoints changed
        assert!(!i.is_equal_to_converter(&c3));
        let mut c4 = c.clone();
        c4.uv_layers[0].corner_uv_indices[1] = 9;
        assert!(!i.is_equal_to_converter(&c4));
        // Non-sharp edge content is ignored.
        let mut c5 = c.clone();
        c5.edges[1] = (9, 9);
        assert!(i.is_equal_to_converter(&c5));
    }
}
