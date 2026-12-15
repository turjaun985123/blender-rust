//! Building the OpenSubdiv converter payload from a mesh: manifold
//! (non-loose) index remapping, edge/vertex sharpness from creases, and
//! face-varying UV layers. The simple-scheme workaround (Catmark with
//! infinitely sharp edges/verts) is preserved.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_converter_mesh.cc";
pub const ORIGINAL_LINES: u32 = 366;
pub const STATUS: &str = "written-partial: mesh attribute/CustomData access and calc_uv_verts winding grouping are explicit inputs; UV grouping is by exact UV per vertex without winding split";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation { None = 0, EdgeOnly = 1, EdgeAndCorner = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FVarLinearInterpolation {
    None = 0, CornersOnly = 1, CornersAndJunctions = 2,
    CornersJunctionsAndConcave = 3, Boundaries = 4, All = 5,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub is_simple: bool,
    pub is_adaptive: bool,
    pub level: i32,
    pub use_creases: bool,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FVarLinearInterpolation,
}

pub const OSD_SCHEME_BILINEAR: i32 = 0;
pub const OSD_SCHEME_CATMARK: i32 = 1;
pub const OPENSUBDIV_SHARPNESS_INFINITE: f32 = 10.0;
/// The bilinear CPU evaluator workaround is enabled upstream.
pub const BUGGY_SIMPLE_SCHEME_WORKAROUND: bool = true;

pub fn crease_to_sharpness(crease: f32) -> f32 { crease * crease * 10.0 }

fn get_scheme_type(settings: &Settings) -> i32 {
    if BUGGY_SIMPLE_SCHEME_WORKAROUND {
        OSD_SCHEME_CATMARK
    } else if settings.is_simple {
        OSD_SCHEME_BILINEAR
    } else {
        OSD_SCHEME_CATMARK
    }
}

/// Mesh inputs the converter reads.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub verts_num: i32,
    pub edges: Vec<(i32, i32)>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    /// Vertices not used by any face.
    pub loose_verts: Vec<i32>,
    /// Edges not used by any face.
    pub loose_edges: Vec<i32>,
    pub crease_vert: Option<Vec<f32>>,
    pub crease_edge: Option<Vec<f32>>,
    /// UV layers, per corner.
    pub uv_layers: Vec<Vec<[f32; 2]>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvLayer {
    pub uvs_num: i32,
    pub corner_uv_indices: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct OpenSubdivConverter {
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

/// Storage owned by the converter (the C++ ConverterStorage/user_data).
#[derive(Clone, Debug, Default)]
pub struct ConverterStorage {
    pub settings: Option<Settings>,
    pub edges_manifold: Vec<(i32, i32)>,
    pub corner_verts_manifold: Vec<i32>,
    pub manifold_vert_to_orig: Vec<i32>,
    pub manifold_edge_to_orig: Vec<i32>,
    pub num_manifold_vertices: i32,
    pub num_manifold_edges: i32,
}

fn unused_is_trailing_range(unused: &[i32], num_elements: i32) -> bool {
    if unused.is_empty() { return true; }
    let mut sorted = unused.to_vec();
    sorted.sort_unstable();
    // Contiguous run ending at num_elements.
    sorted.iter().enumerate().all(|(i, &v)| v == num_elements - (sorted.len() - i) as i32)
}

/// Build manifold index maps skipping `unused`. Returns
/// (num_manifold, forward map if non-identity, reverse map if non-identity).
/// Identity when unused elements are a trailing run.
fn initialize_manifold_index_map(unused: &[i32], num_elements: i32)
    -> (i32, Option<Vec<i32>>, Vec<i32>)
{
    let num_manifold = num_elements - unused.len() as i32;
    if unused_is_trailing_range(unused, num_elements) {
        return (num_manifold, None, Vec::new());
    }
    let unused_set: std::collections::HashSet<i32> = unused.iter().copied().collect();
    let mut forward = vec![-1; num_elements as usize];
    let mut reverse = Vec::with_capacity(num_manifold as usize);
    for i in 0..num_elements {
        if !unused_set.contains(&i) {
            forward[i as usize] = reverse.len() as i32;
            reverse.push(i);
        }
    }
    (num_manifold, Some(forward), reverse)
}

fn original_to_manifold(forward: &Option<Vec<i32>>, original: i32) -> i32 {
    match forward { Some(map) => map[original as usize], None => original }
}
fn manifold_to_original(reverse: &[i32], manifold: i32) -> i32 {
    if reverse.is_empty() { manifold } else { reverse[manifold as usize] }
}

fn gather_manifold_sharpness(creases: &[f32], manifold_to_orig: &[i32], count: usize) -> Vec<f32> {
    let mut sharpness: Vec<f32> = if manifold_to_orig.is_empty() {
        creases.iter().take(count).copied().collect()
    } else {
        manifold_to_orig.iter().map(|&i| creases[i as usize]).collect()
    };
    sharpness.resize(count, 0.0);
    for value in &mut sharpness {
        *value = crease_to_sharpness(*value);
    }
    sharpness
}

/// Group corners of each vertex by exact UV, assigning dense UV-vertex
/// indices (calc_uv_verts without the winding split).
fn calc_uv_verts(corner_verts: &[i32], uv_map: &[[f32; 2]], verts_num: i32) -> UvLayer {
    let mut corner_uv_indices = vec![0; corner_verts.len()];
    let mut next_index = 0;
    // Per-vertex groups in first-seen order, offsets accumulated per vertex.
    let mut per_vert: Vec<Vec<([f32; 2], i32)>> = vec![Vec::new(); verts_num.max(0) as usize];
    let mut vert_offsets = vec![0i32; verts_num.max(0) as usize];
    // First pass counts groups per vertex to get global offsets.
    for (corner, &vert) in corner_verts.iter().enumerate() {
        let uv = uv_map[corner];
        let groups = &mut per_vert[vert as usize];
        if !groups.iter().any(|(g, _)| *g == uv) {
            groups.push((uv, groups.len() as i32));
        }
    }
    let mut offset = 0;
    for (vert, groups) in per_vert.iter().enumerate() {
        vert_offsets[vert] = offset;
        offset += groups.len() as i32;
    }
    next_index = offset;
    for (corner, &vert) in corner_verts.iter().enumerate() {
        let uv = uv_map[corner];
        let local = per_vert[vert as usize].iter().find(|(g, _)| *g == uv).unwrap().1;
        corner_uv_indices[corner] = vert_offsets[vert as usize] + local;
    }
    UvLayer { uvs_num: next_index, corner_uv_indices }
}

pub fn converter_init_for_mesh(settings: &Settings, mesh: &MeshData)
    -> (OpenSubdivConverter, ConverterStorage)
{
    let mut storage = ConverterStorage { settings: Some(*settings), ..Default::default() };

    // Manifold vertex/edge remapping (skipping loose elements).
    let (num_manifold_verts, forward_verts, reverse_verts) =
        initialize_manifold_index_map(&mesh.loose_verts, mesh.verts_num);
    storage.num_manifold_vertices = num_manifold_verts;
    storage.manifold_vert_to_orig = reverse_verts;
    let corner_verts: Vec<i32> = if forward_verts.is_none() {
        mesh.corner_verts.clone()
    } else {
        storage.corner_verts_manifold = mesh.corner_verts.iter()
            .map(|&v| original_to_manifold(&forward_verts, v)).collect();
        storage.corner_verts_manifold.clone()
    };

    let (num_manifold_edges, _forward_edges, reverse_edges) =
        initialize_manifold_index_map(&mesh.loose_edges, mesh.edges.len() as i32);
    storage.num_manifold_edges = num_manifold_edges;
    storage.manifold_edge_to_orig = reverse_edges;
    let edges: Vec<(i32, i32)> = if storage.manifold_edge_to_orig.is_empty() && forward_verts.is_none() {
        mesh.edges.iter().take(num_manifold_edges as usize).copied().collect()
    } else {
        storage.edges_manifold = (0..num_manifold_edges).map(|manifold_edge| {
            let edge = mesh.edges[manifold_to_original(&storage.manifold_edge_to_orig, manifold_edge) as usize];
            (original_to_manifold(&forward_verts, edge.0),
             original_to_manifold(&forward_verts, edge.1))
        }).collect();
        storage.edges_manifold.clone()
    };

    // Edge sharpness.
    let edge_sharpness = if BUGGY_SIMPLE_SCHEME_WORKAROUND && settings.is_simple {
        vec![OPENSUBDIV_SHARPNESS_INFINITE; num_manifold_edges as usize]
    } else if settings.use_creases {
        match &mesh.crease_edge {
            Some(creases) if !creases.is_empty() => gather_manifold_sharpness(
                creases, &storage.manifold_edge_to_orig, num_manifold_edges as usize),
            _ => Vec::new(),
        }
    } else { Vec::new() };

    // Vertex sharpness, plus infinite sharpness next to loose edges.
    let vert_sharpness = if BUGGY_SIMPLE_SCHEME_WORKAROUND && settings.is_simple {
        vec![OPENSUBDIV_SHARPNESS_INFINITE; num_manifold_verts as usize]
    } else {
        let creases = if settings.use_creases { mesh.crease_vert.as_ref() } else { None };
        if creases.map(|c| c.is_empty()).unwrap_or(true) && mesh.loose_edges.is_empty() {
            Vec::new()
        } else {
            let mut sharpness = match creases {
                Some(c) if !c.is_empty() => gather_manifold_sharpness(
                    c, &storage.manifold_vert_to_orig, num_manifold_verts as usize),
                _ => vec![0.0; num_manifold_verts as usize],
            };
            if !mesh.loose_edges.is_empty() {
                let mut infinite = vec![false; mesh.verts_num as usize];
                for &edge_index in &mesh.loose_edges {
                    let edge = mesh.edges[edge_index as usize];
                    infinite[edge.0 as usize] = true;
                    infinite[edge.1 as usize] = true;
                }
                for manifold in 0..num_manifold_verts {
                    let vert = manifold_to_original(&storage.manifold_vert_to_orig, manifold);
                    if infinite[vert as usize] {
                        sharpness[manifold as usize] = OPENSUBDIV_SHARPNESS_INFINITE;
                    }
                }
            }
            sharpness
        }
    };

    // UV layers group by original vertex indices.
    let uv_layers = mesh.uv_layers.iter()
        .map(|uv_map| calc_uv_verts(&mesh.corner_verts, uv_map, mesh.verts_num))
        .collect();

    let converter = OpenSubdivConverter {
        verts_num: num_manifold_verts,
        edges,
        face_offsets: mesh.face_offsets.clone(),
        corner_verts,
        edge_sharpness,
        vert_sharpness,
        uv_layers,
        scheme_type: get_scheme_type(settings),
        vtx_boundary_interpolation: settings.vtx_boundary_interpolation as i32,
        fvar_linear_interpolation: match settings.fvar_linear_interpolation {
            FVarLinearInterpolation::CornersAndJunctions => 2,
            FVarLinearInterpolation::CornersJunctionsAndConcave => 3,
            other => other as i32,
        },
    };
    (converter, storage)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings(simple: bool) -> Settings {
        Settings { is_simple: simple, is_adaptive: false, level: 1, use_creases: true,
                   vtx_boundary_interpolation: VtxBoundaryInterpolation::EdgeOnly,
                   fvar_linear_interpolation: FVarLinearInterpolation::Boundaries }
    }
    #[test]
    fn manifold_remap_skips_loose_in_middle() {
        // Vert 1 loose (not trailing), edge 1 loose.
        let mesh = MeshData {
            verts_num: 5,
            edges: vec![(0, 2), (1, 4), (2, 3)],
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 2, 3],
            loose_verts: vec![1],
            loose_edges: vec![1],
            crease_vert: Some(vec![0.0, 0.0, 0.5, 0.0, 1.0]),
            crease_edge: Some(vec![0.5, 0.0, 1.0]),
            uv_layers: vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]],
        };
        let (conv, storage) = converter_init_for_mesh(&settings(false), &mesh);
        assert_eq!(conv.verts_num, 4);
        assert_eq!(storage.manifold_vert_to_orig, [0, 2, 3, 4]);
        assert_eq!(conv.corner_verts, [0, 1, 2]);
        assert_eq!(conv.edges, [(0, 1), (1, 2)]);
        // Edge creases gathered from original edges 0 and 2: .25*10, 1*10.
        assert_eq!(conv.edge_sharpness, [2.5, 10.0]);
        // Vert 4 touches loose edge -> infinite; vert 2 crease .5 -> 2.5.
        assert_eq!(conv.vert_sharpness, [0.0, 2.5, 0.0, OPENSUBDIV_SHARPNESS_INFINITE]);
        assert_eq!(conv.uv_layers[0].uvs_num, 3);
        assert_eq!(conv.scheme_type, OSD_SCHEME_CATMARK);
    }
    #[test]
    fn trailing_loose_is_identity_and_simple_is_infinitely_sharp() {
        let mesh = MeshData {
            verts_num: 4, edges: vec![(0, 1), (2, 3)], face_offsets: vec![0, 2],
            corner_verts: vec![0, 1], loose_verts: vec![3], loose_edges: vec![1],
            ..Default::default()
        };
        let (conv, storage) = converter_init_for_mesh(&settings(true), &mesh);
        assert!(storage.manifold_vert_to_orig.is_empty());
        assert_eq!(conv.verts_num, 3);
        assert_eq!(conv.edges, [(0, 1)]);
        assert_eq!(conv.edge_sharpness, [OPENSUBDIV_SHARPNESS_INFINITE]);
        assert_eq!(conv.vert_sharpness, vec![OPENSUBDIV_SHARPNESS_INFINITE; 3]);
    }
}
