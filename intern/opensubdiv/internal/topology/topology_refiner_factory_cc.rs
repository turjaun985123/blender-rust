//! Rust port of upstream Blender file `intern/opensubdiv/internal/topology/topology_refiner_factory.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/topology/topology_refiner_factory.cc";
pub const ORIGINAL_LINES: u32 = 270;
pub const STATUS: &str = "written-partial: OpenSubdiv TopologyRefinerFactory<TopologyRefinerData>::Create and refiner mutation (setNumBase*/findBaseEdge/setBase*Sharpness/createBaseFVarChannel) are stand-in records; resize/assign/tags/fvar logic, SDC options and base-topology storage ported";

//! Topology refiner factory callbacks over the converter.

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

/// SDC options assembled in getSDCOptions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdcOptions {
    pub vtx_boundary_interpolation: i32,
    /// CREASE_UNIFORM always.
    pub creasing_method_uniform: bool,
    pub fvar_linear_interpolation: i32,
}
pub fn get_sdc_options(converter: &Converter) -> SdcOptions {
    SdcOptions {
        vtx_boundary_interpolation: converter.vtx_boundary_interpolation,
        creasing_method_uniform: true,
        fvar_linear_interpolation: converter.fvar_linear_interpolation,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopologyRefinerOptions {
    pub scheme_type: i32,
    pub sdc: SdcOptions,
    /// False upstream (debug-only full validation).
    pub validate_full_topology: bool,
}
pub fn get_topology_refiner_options(converter: &Converter) -> TopologyRefinerOptions {
    TopologyRefinerOptions {
        scheme_type: converter.scheme_type,
        sdc: get_sdc_options(converter),
        validate_full_topology: false,
    }
}

/// Refiner stand-in recording factory callback effects.
#[derive(Clone, Debug, Default)]
pub struct RefinerStandIn {
    pub num_base_vertices: i32,
    pub num_base_faces: i32,
    pub face_vertex_counts: Vec<i32>,
    pub face_vertices: Vec<Vec<i32>>,
    /// Reconstructed base edges (from faces), for findBaseEdge.
    pub base_edges: Vec<(i32, i32)>,
    pub edge_sharpness: Vec<f32>,
    pub vertex_sharpness: Vec<f32>,
    /// Per-vertex incident base edge indices.
    pub vertex_edges: Vec<Vec<i32>>,
    pub fvar_channels: Vec<(i32, Vec<Vec<i32>>)>, // (uvs_num, per-face uvs)
    pub errors: Vec<String>,
}
pub const INDEX_INVALID: i32 = -1;

impl RefinerStandIn {
    pub fn find_base_edge(&self, v0: i32, v1: i32) -> i32 {
        self.base_edges.iter()
            .position(|&(a, b)| (a == v0 && b == v1) || (a == v1 && b == v0))
            .map(|i| i as i32).unwrap_or(INDEX_INVALID)
    }
}

/// resizeComponentTopology.
pub fn resize_component_topology(refiner: &mut RefinerStandIn,
                                 converter: &Converter) -> bool {
    refiner.num_base_vertices = converter.verts_num;
    let num_faces = converter.faces_num();
    refiner.num_base_faces = num_faces as i32;
    refiner.face_vertex_counts = (0..num_faces)
        .map(|f| converter.face_offsets[f + 1] - converter.face_offsets[f])
        .collect();
    true
}

/// assignComponentTopology (+ base-edge reconstruction stand-in).
pub fn assign_component_topology(refiner: &mut RefinerStandIn,
                                 converter: &Converter) -> bool {
    let num_faces = converter.faces_num();
    refiner.face_vertices = (0..num_faces).map(|f| {
        let start = converter.face_offsets[f] as usize;
        let end = converter.face_offsets[f + 1] as usize;
        converter.corner_verts[start..end].to_vec()
    }).collect();
    // Reconstruct unique undirected edges in first-seen order.
    let mut edges: Vec<(i32, i32)> = Vec::new();
    for face in &refiner.face_vertices {
        for i in 0..face.len() {
            let e = (face[i], face[(i + 1) % face.len()]);
            if !edges.iter().any(|&(a, b)| (a == e.0 && b == e.1) || (a == e.1 && b == e.0)) {
                edges.push(e);
            }
        }
    }
    refiner.base_edges = edges;
    refiner.edge_sharpness = vec![0.0; refiner.base_edges.len()];
    refiner.vertex_edges = vec![Vec::new(); converter.verts_num.max(0) as usize];
    for (i, &(a, b)) in refiner.base_edges.iter().enumerate() {
        if a >= 0 && (a as usize) < refiner.vertex_edges.len() {
            refiner.vertex_edges[a as usize].push(i as i32);
        }
        if b >= 0 && (b as usize) < refiner.vertex_edges.len() {
            refiner.vertex_edges[b as usize].push(i as i32);
        }
    }
    true
}

pub fn is_infinite_sharpness(s: f32) -> bool { s >= OPENSUBDIV_SHARPNESS_INFINITE }

/// assignComponentTags: edge creases (skip < 1e-6), then vertex creases
/// with the two-edge corner adjustment.
pub fn assign_component_tags(refiner: &mut RefinerStandIn,
                             converter: &Converter) -> bool {
    for (edge_index, &sharpness) in converter.edge_sharpness.iter().enumerate() {
        if sharpness < SHARPNESS_EPSILON { continue; }
        let (v0, v1) = converter.edges[edge_index];
        let base = refiner.find_base_edge(v0, v1);
        if base == INDEX_INVALID {
            refiner.errors.push(
                "OpenSubdiv Error: failed to find reconstructed edge".to_string());
            return false;
        }
        refiner.edge_sharpness[base as usize] = sharpness;
    }
    refiner.vertex_sharpness = vec![0.0; converter.verts_num.max(0) as usize];
    for vertex in 0..converter.verts_num.max(0) {
        let mut sharpness = if converter.vert_sharpness.is_empty() {
            0.0
        } else { converter.vert_sharpness[vertex as usize] };
        let vertex_edges = &refiner.vertex_edges[vertex as usize];
        if !is_infinite_sharpness(sharpness) && vertex_edges.len() == 2 {
            let s0 = refiner.edge_sharpness[vertex_edges[0] as usize];
            let s1 = refiner.edge_sharpness[vertex_edges[1] as usize];
            sharpness += s0.min(s1);
            sharpness = sharpness.min(OPENSUBDIV_SHARPNESS_INFINITE);
        }
        refiner.vertex_sharpness[vertex as usize] = sharpness;
    }
    true
}

/// assignFaceVaryingTopology: one channel per UV layer.
pub fn assign_face_varying_topology(refiner: &mut RefinerStandIn,
                                    converter: &Converter) -> bool {
    let num_faces = refiner.num_base_faces.max(0) as usize;
    for layer in &converter.uv_layers {
        debug_assert_eq!(layer.corner_uv_indices.len(), converter.corner_verts.len());
        let per_face: Vec<Vec<i32>> = (0..num_faces).map(|f| {
            let start = converter.face_offsets[f] as usize;
            let count = refiner.face_vertex_counts[f] as usize;
            layer.corner_uv_indices[start..start + count].to_vec()
        }).collect();
        refiner.fvar_channels.push((layer.uvs_num, per_face));
    }
    true
}

/// reportInvalidTopology: printf("OpenSubdiv Error: %s\n", msg).
pub fn report_invalid_topology(msg: &str) -> String {
    format!("OpenSubdiv Error: {msg}")
}

/// Stored base topology (storeBaseMeshTopology).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredBaseTopology {
    pub base_verts_num: i32,
    pub base_edges_sparse: Vec<(i32, i32)>,
    pub base_edge_sharpness: Vec<f32>,
    pub base_face_offsets: Vec<i32>,
    pub base_corner_verts: Vec<i32>,
    pub base_vert_sharpness: Vec<f32>,
}
pub fn store_base_mesh_topology(converter: &Converter) -> StoredBaseTopology {
    debug_assert_eq!(converter.corner_verts.len() as i32,
                     total_size_from_offsets(&converter.face_offsets));
    debug_assert!(converter.edge_sharpness.is_empty()
        || converter.edge_sharpness.len() == converter.edges.len());
    debug_assert!(converter.vert_sharpness.is_empty()
        || converter.vert_sharpness.len() == converter.verts_num.max(0) as usize);
    // Only up to the last sharp edge.
    let mut stored_edges_num = 0usize;
    for i in (0..converter.edge_sharpness.len()).rev() {
        if converter.edge_sharpness[i] >= SHARPNESS_EPSILON {
            stored_edges_num = i + 1;
            break;
        }
    }
    StoredBaseTopology {
        base_verts_num: converter.verts_num,
        base_edges_sparse: converter.edges[..stored_edges_num].to_vec(),
        base_edge_sharpness: converter.edge_sharpness.clone(),
        base_face_offsets: converter.face_offsets.clone(),
        base_corner_verts: converter.corner_verts.clone(),
        base_vert_sharpness: converter.vert_sharpness.clone(),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TopologyRefinerSettings { pub is_adaptive: bool, pub level: i32 }

#[derive(Clone, Debug)]
pub struct TopologyRefinerImplStandIn {
    pub refiner: RefinerStandIn,
    pub settings: TopologyRefinerSettings,
    pub stored: StoredBaseTopology,
    pub options: TopologyRefinerOptions,
}

/// createFromConverter: store topology, run factory callbacks; None
/// when the factory fails (nullptr upstream).
pub fn create_from_converter(converter: &Converter,
                             settings: TopologyRefinerSettings)
    -> Option<TopologyRefinerImplStandIn> {
    let stored = store_base_mesh_topology(converter);
    let options = get_topology_refiner_options(converter);
    let mut refiner = RefinerStandIn::default();
    if !resize_component_topology(&mut refiner, converter) { return None; }
    if !assign_component_topology(&mut refiner, converter) { return None; }
    if !assign_component_tags(&mut refiner, converter) { return None; }
    if !assign_face_varying_topology(&mut refiner, converter) { return None; }
    Some(TopologyRefinerImplStandIn { refiner, settings, stored, options })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad(sharp: bool) -> Converter {
        Converter {
            verts_num: 4,
            edges: vec![(0, 1), (1, 2), (2, 3), (3, 0)],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            edge_sharpness: if sharp { vec![10.0, 0.0, 0.0, 10.0] } else { vec![] },
            ..Default::default()
        }
    }
    #[test]
    fn create_quad_with_sharp_corner() {
        let impl_ = create_from_converter(&quad(true),
            TopologyRefinerSettings { is_adaptive: true, level: 2 }).unwrap();
        assert_eq!(impl_.refiner.num_base_faces, 1);
        // Vertex 0 has 2 incident sharp edges (10,10): 0+min=10 capped.
        assert_eq!(impl_.refiner.vertex_sharpness[0], 10.0);
        // Sparse edges stop after last sharp (index 3).
        assert_eq!(impl_.stored.base_edges_sparse.len(), 4);
        assert!(!impl_.options.validate_full_topology);
        assert!(impl_.options.sdc.creasing_method_uniform);
    }
    #[test]
    fn no_sharp_edges_stores_none() {
        let stored = store_base_mesh_topology(&quad(false));
        assert!(stored.base_edges_sparse.is_empty());
    }
    #[test]
    fn missing_edge_fails() {
        let mut c = quad(true);
        c.edges[0] = (0, 2); // diagonal, not reconstructed
        assert!(create_from_converter(&c, TopologyRefinerSettings::default()).is_none());
    }
}
