//! GPU subdivision draw cache over stand-in coarse geometry: layout
//! counts, patch coordinates, coarse-face flags, material offsets,
//! compute dispatch sizing and loose-edge subdivision. OpenSubdiv
//! evaluation and compute shaders are recorded requests.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_subdivision.cc";
pub const ORIGINAL_LINES: u32 = 1819;
pub const STATUS: &str = "written-partial: layout, patch coords, flags, dispatch and loose-geom \
    math converted; OpenSubdiv evaluator and compute extraction are recorded requests";

pub type Vec3 = [f32; 3];

pub const COARSE_FACE_FLAG_SMOOTH: u32 = 1;
pub const COARSE_FACE_FLAG_SELECT: u32 = 2;
pub const COARSE_FACE_FLAG_ACTIVE: u32 = 4;
pub const COARSE_FACE_FLAG_HIDDEN: u32 = 8;
pub const COARSE_FACE_FLAG_OFFSET: u32 = 28;
pub const COARSE_FACE_LOOP_START_MASK: u32 = !((COARSE_FACE_FLAG_SMOOTH
    | COARSE_FACE_FLAG_SELECT
    | COARSE_FACE_FLAG_ACTIVE
    | COARSE_FACE_FLAG_HIDDEN)
    << COARSE_FACE_FLAG_OFFSET);
pub const SUBDIV_LOCAL_WORK_GROUP_SIZE: u32 = 64;
pub const ORIGINDEX_NONE: i32 = -1;

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: &'static str, format: &'static str, vert_count: usize },
    Compute { name: &'static str, dispatch: [u32; 3], elements: u32 },
    Discard { name: &'static str },
}

/// Patch coordinate: ptex face plus UV quantized to 16 bits each,
/// packed as `u << 16 | v`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompressedPatchCoord {
    pub ptex_face_index: i32,
    pub encoded_uv: u32,
}

pub fn make_patch_coord(ptex_face_index: i32, u: f32, v: f32) -> CompressedPatchCoord {
    CompressedPatchCoord {
        ptex_face_index,
        encoded_uv: (((u * 65535.0) as u32) << 16) | ((v * 65535.0) as u32),
    }
}

impl CompressedPatchCoord {
    pub fn uv(&self) -> (f32, f32) {
        (
            (self.encoded_uv >> 16) as f32 / 65535.0,
            (self.encoded_uv & 0xffff) as f32 / 65535.0,
        )
    }
}

pub const PATCH_HANDLE_FORMAT: &str =
    "vert_index:SINT_32,array_index:SINT_32,patch_index:SINT_32";
pub const QUADTREE_FORMAT: &str = "child:UINT_32_32_32_32";
pub const PATCH_COORDS_FORMAT: &str = "ptex_face_index:UINT_32,uv:UINT_32";
pub const ORIGINDEX_FORMAT: &str = "index:SINT_32";

pub fn tris_count_from_number_of_loops(number_of_loops: u32) -> u32 {
    (number_of_loops / 4) * 2
}

/// Origindex buffer: source indices plus zeroed loose tail.
pub fn build_origindex_buffer(origindex: &[i32], loose_len: usize) -> Vec<i32> {
    let mut out = origindex.to_vec();
    out.resize(origindex.len() + loose_len, 0);
    out
}

/// Stand-in coarse mesh.
#[derive(Clone, Debug, Default)]
pub struct CoarseMesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
    pub face_material: Vec<i32>,
    pub face_smooth: Vec<bool>,
    pub face_selected: Vec<bool>,
    pub face_hidden: Vec<bool>,
    pub active_face: i32,
    pub loose_edges: Vec<u32>,
    pub loose_verts: Vec<u32>,
    pub has_orco: bool,
}

impl CoarseMesh {
    pub fn corner_len(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }
}

/// Uniform-grid layout counts for a resolution. Each coarse face
/// produces `resolution^2` quads in the stand-in layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdivLayout {
    pub resolution: u32,
    pub num_coarse_faces: usize,
    pub num_subdiv_quads: usize,
    pub num_subdiv_loops: usize,
    pub num_subdiv_verts: usize,
    pub num_subdiv_edges: usize,
}

pub fn build_layout(mesh: &CoarseMesh, resolution: u32) -> SubdivLayout {
    let res = resolution.max(1) as usize;
    let faces = mesh.faces.len();
    let quads = faces * res * res;
    SubdivLayout {
        resolution,
        num_coarse_faces: faces,
        num_subdiv_quads: quads,
        num_subdiv_loops: quads * 4,
        // Grid verts per face, shared corners counted once per face in
        // this stand-in (upstream deduplicates through the evaluator).
        num_subdiv_verts: faces * (res + 1) * (res + 1),
        num_subdiv_edges: faces * 2 * res * (res + 1),
    }
}

#[derive(Clone, Debug, Default)]
pub struct PatchMap {
    pub handles_count: usize,
    pub quadtree_count: usize,
    pub min_patch_face: i32,
    pub max_patch_face: i32,
    pub max_depth: i32,
    pub patches_are_triangular: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SubdivCache {
    pub layout: SubdivLayout,
    pub patch_coords: Option<Vec<CompressedPatchCoord>>,
    pub corner_patch_coords: Option<Vec<CompressedPatchCoord>>,
    pub verts_orig_index: Option<Vec<i32>>,
    pub edges_orig_index: Option<Vec<i32>>,
    pub extra_coarse_face_data: Option<Vec<u32>>,
    pub face_mat_offset: Option<Vec<i32>>,
    pub face_ptex_offset: Vec<i32>,
    pub subdiv_face_offset: Vec<usize>,
    pub gpu_patch_map: PatchMap,
    pub loose_edge_positions: Vec<Vec3>,
    pub may_have_loose_geom: bool,
    pub resolution: u32,
    pub uploads: Vec<UploadRequest>,
}

impl SubdivCache {
    pub fn need_face_data(&self) -> bool {
        self.layout.num_coarse_faces > 0
    }
    pub fn num_subdiv_quads(&self) -> usize {
        self.layout.num_subdiv_quads
    }
}

/// One coarse-face flag word: loop start in the low bits, flags at
/// [`COARSE_FACE_FLAG_OFFSET`].
pub fn coarse_face_flag(
    loop_start: u32,
    smooth: bool,
    selected: bool,
    active: bool,
    hidden: bool,
) -> u32 {
    let mut flags = 0u32;
    if smooth {
        flags |= COARSE_FACE_FLAG_SMOOTH;
    }
    if selected {
        flags |= COARSE_FACE_FLAG_SELECT;
    }
    if active {
        flags |= COARSE_FACE_FLAG_ACTIVE;
    }
    if hidden {
        flags |= COARSE_FACE_FLAG_HIDDEN;
    }
    (loop_start & COARSE_FACE_LOOP_START_MASK) | (flags << COARSE_FACE_FLAG_OFFSET)
}

pub fn extra_coarse_face_data(mesh: &CoarseMesh) -> Vec<u32> {
    let mut loop_start = 0u32;
    mesh.faces
        .iter()
        .enumerate()
        .map(|(i, face)| {
            let flag = coarse_face_flag(
                loop_start,
                mesh.face_smooth.get(i).copied().unwrap_or(false),
                mesh.face_selected.get(i).copied().unwrap_or(false),
                i as i32 == mesh.active_face,
                mesh.face_hidden.get(i).copied().unwrap_or(false),
            );
            loop_start += face.len() as u32;
            flag
        })
        .collect()
}

/// Patch coordinates for every subdiv loop of every coarse face:
/// grid UVs at quad corners, ptex face = coarse face index.
pub fn build_patch_coords(mesh: &CoarseMesh, resolution: u32) -> Vec<CompressedPatchCoord> {
    let res = resolution.max(1);
    let mut out = Vec::new();
    for face_i in 0..mesh.faces.len() {
        for gy in 0..res {
            for gx in 0..res {
                for (du, dv) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    let u = (gx + du) as f32 / res as f32;
                    let v = (gy + dv) as f32 / res as f32;
                    out.push(make_patch_coord(face_i as i32, u, v));
                }
            }
        }
    }
    out
}

/// Per-face material offsets: cumulative subdiv tri counts grouped by
/// material, relative to the single-material case.
pub fn ensure_mat_offsets(mesh: &CoarseMesh, resolution: u32, mat_len: usize) -> Vec<i32> {
    let res = resolution.max(1) as i32;
    let tris_per_face = res * res * 2;
    if mat_len <= 1 {
        return vec![0; mesh.faces.len()];
    }
    // Offset of each material's slice in the sorted tri buffer.
    let mut mat_tri_counts = vec![0i32; mat_len];
    for (i, _) in mesh.faces.iter().enumerate() {
        let mat = mesh
            .face_material
            .get(i)
            .copied()
            .unwrap_or(0)
            .clamp(0, mat_len as i32 - 1) as usize;
        mat_tri_counts[mat] += tris_per_face;
    }
    let mut mat_offsets = vec![0i32; mat_len];
    let mut acc = 0;
    for mat in 0..mat_len {
        mat_offsets[mat] = acc;
        acc += mat_tri_counts[mat];
    }
    let mut seen_in_mat = vec![0i32; mat_len];
    mesh.faces
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let mat = mesh
                .face_material
                .get(i)
                .copied()
                .unwrap_or(0)
                .clamp(0, mat_len as i32 - 1) as usize;
            let offset = mat_offsets[mat] + seen_in_mat[mat];
            seen_in_mat[mat] += tris_per_face;
            offset
        })
        .collect()
}

/// Work-group count for `total` elements.
pub fn get_dispatch_size(total: u32) -> u32 {
    total.div_ceil(SUBDIV_LOCAL_WORK_GROUP_SIZE)
}

/// 2D dispatch shape, folding into a near-square grid when the x
/// dimension would exceed the device limit.
pub fn dispatch_shape(total: u32, max_work_group_count_x: u32) -> [u32; 3] {
    let dispatch_size = get_dispatch_size(total);
    if dispatch_size == 0 {
        return [0, 1, 1];
    }
    let mut rx = dispatch_size;
    let mut ry = 1u32;
    if rx > max_work_group_count_x.max(1) {
        let side = (dispatch_size as f32).sqrt().ceil() as u32;
        rx = side;
        ry = side;
        if rx * (ry - 1) >= dispatch_size {
            ry -= 1;
        }
    }
    [rx, ry.max(1), 1]
}

#[derive(Clone, Debug, Default)]
pub struct SubdivUboStorage {
    pub src_offset: u32,
    pub dst_offset: u32,
    pub total_dispatch_size: u32,
    pub has_sculpt_mask: bool,
    pub edge_loose_offset: u32,
    pub dispatch: [u32; 3],
}

/// Record one compute extraction step.
pub fn compute_dispatch(
    cache: &mut SubdivCache,
    name: &'static str,
    elements: u32,
    max_work_group_count_x: u32,
) -> SubdivUboStorage {
    let dispatch = dispatch_shape(elements, max_work_group_count_x);
    if elements > 0 {
        cache.uploads.push(UploadRequest::Compute { name, dispatch, elements });
    }
    SubdivUboStorage {
        total_dispatch_size: elements,
        dispatch,
        ..Default::default()
    }
}

/// Initialize the cache for a coarse mesh at a resolution.
pub fn init_cache(mesh: &CoarseMesh, resolution: u32) -> SubdivCache {
    let layout = build_layout(mesh, resolution);
    let mut cache = SubdivCache {
        layout,
        resolution,
        may_have_loose_geom: !mesh.loose_edges.is_empty() || !mesh.loose_verts.is_empty(),
        face_ptex_offset: (0..mesh.faces.len() as i32).collect(),
        subdiv_face_offset: (0..mesh.faces.len())
            .map(|i| i * layout.num_subdiv_quads / mesh.faces.len().max(1))
            .collect(),
        ..Default::default()
    };
    // Buffers exist even for loose-only geometry upstream.
    let patch_coords = build_patch_coords(mesh, resolution);
    cache.uploads.push(UploadRequest::VertBuf {
        name: "patch_coords",
        format: PATCH_COORDS_FORMAT,
        vert_count: patch_coords.len(),
    });
    cache.corner_patch_coords = Some(patch_coords.clone());
    cache.patch_coords = Some(patch_coords);
    cache.verts_orig_index = Some(build_origindex_buffer(
        &(0..mesh.positions.len() as i32).collect::<Vec<_>>(),
        mesh.loose_verts.len(),
    ));
    cache.edges_orig_index = Some(build_origindex_buffer(
        &(0..mesh.edges.len() as i32).collect::<Vec<_>>(),
        mesh.loose_edges.len(),
    ));
    cache.extra_coarse_face_data = Some(extra_coarse_face_data(mesh));
    cache.gpu_patch_map = PatchMap {
        handles_count: mesh.faces.len(),
        quadtree_count: mesh.faces.len(),
        min_patch_face: 0,
        max_patch_face: mesh.faces.len().saturating_sub(1) as i32,
        max_depth: 0,
        patches_are_triangular: mesh.faces.iter().any(|f| f.len() == 3),
    };
    cache
}

pub fn cache_free(cache: &mut SubdivCache) {
    for (present, name) in [
        (cache.patch_coords.take().is_some(), "patch_coords"),
        (cache.corner_patch_coords.take().is_some(), "corner_patch_coords"),
        (cache.extra_coarse_face_data.take().is_some(), "extra_coarse_face_data"),
        (cache.face_mat_offset.take().is_some(), "face_mat_offset"),
    ] {
        if present {
            cache.uploads.push(UploadRequest::Discard { name });
        }
    }
    cache.verts_orig_index = None;
    cache.edges_orig_index = None;
    cache.face_ptex_offset.clear();
    cache.subdiv_face_offset.clear();
    cache.gpu_patch_map = PatchMap::default();
    cache.loose_edge_positions.clear();
    cache.resolution = 0;
    cache.layout = SubdivLayout::default();
    cache.may_have_loose_geom = false;
}

pub fn free_material_data(cache: &mut SubdivCache) {
    if cache.face_mat_offset.take().is_some() {
        cache.uploads.push(UploadRequest::Discard { name: "face_mat_offset" });
    }
}

/// Subdivide loose edges into `resolution` points each by linear
/// interpolation between endpoints.
pub fn subdivide_loose_geom(cache: &mut SubdivCache, mesh: &CoarseMesh) {
    if mesh.loose_edges.is_empty() || !cache.loose_edge_positions.is_empty() {
        return;
    }
    let resolution = cache.resolution.max(1) as usize;
    let mut positions = Vec::with_capacity(mesh.loose_edges.len() * resolution);
    for &edge_i in &mesh.loose_edges {
        let edge = mesh.edges.get(edge_i as usize).copied().unwrap_or([0, 0]);
        let a = mesh.positions.get(edge[0] as usize).copied().unwrap_or([0.0; 3]);
        let b = mesh.positions.get(edge[1] as usize).copied().unwrap_or([0.0; 3]);
        for k in 0..resolution {
            let t = if resolution > 1 {
                k as f32 / (resolution - 1) as f32
            } else {
                0.0
            };
            positions.push([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]);
        }
    }
    cache.loose_edge_positions = positions;
}

/// Which subdiv buffers the caller requested.
#[derive(Clone, Copy, Debug, Default)]
pub struct Requested {
    pub positions: bool,
    pub uvs: bool,
    pub corner_normals: bool,
    pub sculpt_data: bool,
    pub tris: bool,
    pub fdots: bool,
    pub lines: bool,
    pub edge_factor: bool,
    pub loop_normals: bool,
    pub paint_overlay: bool,
    pub edituv_stretch_area: bool,
    pub edituv_stretch_angle: bool,
}

/// Record the compute steps for requested buffers. Loose-only meshes
/// skip face extraction, matching upstream early-outs.
pub fn create_requested_buffers(
    cache: &mut SubdivCache,
    mesh: &CoarseMesh,
    requested: Requested,
    mat_len: usize,
    max_work_group_count_x: u32,
) {
    if cache.face_mat_offset.is_none() {
        let offsets = ensure_mat_offsets(mesh, cache.resolution, mat_len);
        cache.uploads.push(UploadRequest::VertBuf {
            name: "face_mat_offset",
            format: ORIGINDEX_FORMAT,
            vert_count: offsets.len(),
        });
        cache.face_mat_offset = Some(offsets);
    }
    let quads = cache.layout.num_subdiv_quads as u32;
    let verts = cache.layout.num_subdiv_verts as u32;
    let faces = cache.layout.num_coarse_faces as u32;
    let steps: [(bool, &'static str, u32); 12] = [
        (requested.positions, "extract_pos", quads),
        (requested.uvs, "extract_uvs", quads),
        (requested.corner_normals, "interp_corner_normals", quads),
        (requested.sculpt_data, "build_sculpt_data", quads),
        (requested.tris, "build_tris", quads),
        (requested.fdots, "build_fdots", faces),
        (requested.lines, "build_lines", quads),
        (requested.edge_factor, "build_edge_fac", quads),
        (requested.loop_normals, "build_lnor", quads),
        (requested.paint_overlay, "build_paint_overlay_flag", quads),
        (requested.edituv_stretch_area, "build_edituv_stretch_area", quads),
        (requested.edituv_stretch_angle, "build_edituv_stretch_angle", quads),
    ];
    for (wanted, name, elements) in steps {
        if wanted {
            compute_dispatch(cache, name, elements, max_work_group_count_x);
        }
    }
    if requested.corner_normals {
        compute_dispatch(cache, "accumulate_normals", verts, max_work_group_count_x);
    }
    if !mesh.loose_edges.is_empty() {
        subdivide_loose_geom(cache, mesh);
        compute_dispatch(
            cache,
            "build_lines_loose",
            mesh.loose_edges.len() as u32,
            max_work_group_count_x,
        );
    }
}

/// Evaluator-cache user counting (upstream guards a shared cache).
#[derive(Clone, Debug, Default)]
pub struct EvaluatorCacheUsers {
    pub users: u64,
    pub free_queue_len: usize,
}

impl EvaluatorCacheUsers {
    pub fn acquire(&mut self) {
        self.users += 1;
    }
    /// Release one user; returns true when the cache may be freed.
    pub fn release(&mut self) -> bool {
        self.users = self.users.saturating_sub(1);
        if self.users == 0 {
            self.free_queue_len = 0;
            true
        } else {
            false
        }
    }
    pub fn queue_free(&mut self) {
        self.free_queue_len += 1;
    }
    pub fn free_old(&mut self) -> usize {
        let n = self.free_queue_len;
        self.free_queue_len = 0;
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> CoarseMesh {
        CoarseMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [0, 2]],
            faces: vec![vec![0, 1, 2, 3]],
            face_smooth: vec![true],
            loose_edges: vec![4],
            ..Default::default()
        }
    }

    #[test]
    fn patch_coord_round_trip() {
        let coord = make_patch_coord(7, 0.5, 1.0);
        assert_eq!(coord.ptex_face_index, 7);
        let (u, v) = coord.uv();
        assert!((u - 0.5).abs() < 0.001);
        assert!((v - 1.0).abs() < 0.001);
        assert_eq!(tris_count_from_number_of_loops(8), 4);
    }

    #[test]
    fn coarse_flag_packing() {
        let flag = coarse_face_flag(12, true, false, true, false);
        assert_eq!(flag & COARSE_FACE_LOOP_START_MASK, 12);
        assert_eq!(flag >> COARSE_FACE_FLAG_OFFSET, COARSE_FACE_FLAG_SMOOTH | COARSE_FACE_FLAG_ACTIVE);
    }

    #[test]
    fn layout_and_dispatch() {
        let mesh = quad();
        let layout = build_layout(&mesh, 4);
        assert_eq!(layout.num_subdiv_quads, 16);
        assert_eq!(layout.num_subdiv_loops, 64);
        assert_eq!(get_dispatch_size(64), 1);
        assert_eq!(get_dispatch_size(65), 2);
        assert_eq!(dispatch_shape(64 * 100, 10), [10, 10, 1]);
        assert_eq!(dispatch_shape(0, 10), [0, 1, 1]);
    }

    #[test]
    fn cache_init_and_loose() {
        let mesh = quad();
        let mut cache = init_cache(&mesh, 2);
        assert_eq!(cache.patch_coords.as_ref().unwrap().len(), 16);
        assert!(cache.may_have_loose_geom);
        create_requested_buffers(
            &mut cache,
            &mesh,
            Requested { positions: true, tris: true, ..Default::default() },
            1,
            65535,
        );
        assert_eq!(cache.loose_edge_positions.len(), 2);
        assert!(cache.uploads.iter().any(|u| matches!(u, UploadRequest::Compute { name: "extract_pos", .. })));
        cache_free(&mut cache);
        assert_eq!(cache.resolution, 0);
    }

    #[test]
    fn mat_offsets_grouped() {
        let mut mesh = quad();
        mesh.faces.push(vec![0, 1, 2, 3]);
        mesh.face_material = vec![1, 0];
        // Resolution 1: 2 tris per face; material 0 slice first.
        assert_eq!(ensure_mat_offsets(&mesh, 1, 2), vec![2, 0]);
        assert_eq!(ensure_mat_offsets(&mesh, 1, 1), vec![0, 0]);
    }
}
