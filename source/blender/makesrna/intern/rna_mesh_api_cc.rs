//! RNA API functions for `Mesh` (`bpy.data.meshes[...]` methods).
//!
//! Ports the function definitions (names, descriptions, parameters,
//! ranges, defaults) and the runtime behaviour over a local mesh model:
//! sharp-edge derivation from face angles, UV tangent computation,
//! corner triangulation, smooth groups (plain and bitflag), custom split
//! normals, matrix transform, face flipping, edge recalculation,
//! selection counting, geometry clearing and validation. Effects that
//! need the live kernel (depsgraph tagging, window-manager notifiers,
//! GPU batch cache, edit-mesh split, geometry comparison internals) are
//! recorded as counters/flags on the model instead of being performed.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_mesh_api.cc";
pub const ORIGINAL_LINES: u32 = 427;
pub const STATUS: &str = "written-partial: function metadata and accessor logic ported over a local mesh model (sharp-from-angle, tangents, corner tris, smooth groups incl. bitflags, custom normals, transform, flip, update, clear, validate, selection count); omitted live-kernel effects: BKE geometry-compare mismatch taxonomy (local position/count comparison only), ED_mesh_split_faces edit-mesh implementation, depsgraph ID tagging, WM notifiers, GPU batch-cache dirtying beyond a flag, tessface/runtime cache clearing beyond flags, shape-key keyblock transform beyond stored key positions, animdata freeing beyond a flag";

/// `MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX` from DNA_customdata_types.h.
pub const MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX: usize = 64;

// ---------------------------------------------------------------------------
// Function / parameter metadata
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Bool,
    Int,
    IntArray,
    Float,
    FloatArray,
    String,
    Pointer,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamDef {
    pub identifier: &'static str,
    pub kind: ParamKind,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub array_len: usize,
    pub range: (f64, f64),
    pub soft_range: (f64, f64),
    pub step: f64,
    pub default_float: f64,
    pub default_string: &'static str,
    pub maxlength: usize,
    pub struct_type: &'static str,
    pub required: bool,
    pub dynamic: bool,
    pub is_output: bool,
    pub is_return: bool,
}

const fn param(identifier: &'static str, kind: ParamKind) -> ParamDef {
    ParamDef {
        identifier,
        kind,
        subtype: "",
        label: "",
        description: "",
        array_len: 0,
        range: (f64::NEG_INFINITY, f64::INFINITY),
        soft_range: (f64::NEG_INFINITY, f64::INFINITY),
        step: 0.0,
        default_float: 0.0,
        default_string: "",
        maxlength: 0,
        struct_type: "",
        required: false,
        dynamic: false,
        is_output: false,
        is_return: false,
    }
}

impl ParamDef {
    const fn label(mut self, v: &'static str) -> Self { self.label = v; self }
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn subtype(mut self, v: &'static str) -> Self { self.subtype = v; self }
    const fn array_len(mut self, v: usize) -> Self { self.array_len = v; self }
    const fn range(mut self, lo: f64, hi: f64) -> Self { self.range = (lo, hi); self }
    const fn soft_range(mut self, lo: f64, hi: f64) -> Self { self.soft_range = (lo, hi); self }
    const fn step(mut self, v: f64) -> Self { self.step = v; self }
    const fn default_float(mut self, v: f64) -> Self { self.default_float = v; self }
    const fn default_string(mut self, v: &'static str) -> Self { self.default_string = v; self }
    const fn maxlength(mut self, v: usize) -> Self { self.maxlength = v; self }
    const fn struct_type(mut self, v: &'static str) -> Self { self.struct_type = v; self }
    const fn required(mut self) -> Self { self.required = true; self }
    const fn dynamic(mut self) -> Self { self.dynamic = true; self }
    const fn output(mut self) -> Self { self.is_output = true; self }
    const fn function_return(mut self) -> Self { self.is_return = true; self }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub use_context: bool,
    pub params: &'static [ParamDef],
}

const fn func(identifier: &'static str, impl_name: &'static str) -> FunctionDef {
    FunctionDef {
        identifier,
        impl_name,
        description: "",
        use_reports: false,
        use_context: false,
        params: &[],
    }
}

impl FunctionDef {
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn reports(mut self) -> Self { self.use_reports = true; self }
    const fn context(mut self) -> Self { self.use_context = true; self }
    const fn params(mut self, v: &'static [ParamDef]) -> Self { self.params = v; self }
}

const PARAMS_TRANSFORM: &[ParamDef] = &[
    param("matrix", ParamKind::FloatArray).subtype("PROP_MATRIX").array_len(16)
        .desc("Matrix").soft_range(0.0, 0.0).step(1.0).required(),
    param("shape_keys", ParamKind::Bool).desc("Transform Shape Keys"),
];
const PARAMS_SHARP: &[ParamDef] = &[
    param("angle", ParamKind::Float).label("Angle")
        .desc("Angle between faces beyond which edges are marked sharp")
        .default_float(std::f64::consts::PI).range(0.0, std::f64::consts::PI).step(1.0),
];
const PARAMS_TANGENTS: &[ParamDef] = &[
    param("uvmap", ParamKind::String)
        .desc("Name of the UV map to use for tangent space computation")
        .maxlength(MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX),
];
const PARAMS_SMOOTH: &[ParamDef] = &[
    param("use_bitflags", ParamKind::Bool)
        .desc("Produce bitflags groups instead of simple numeric values"),
    param("use_boundary_vertices_for_bitflags", ParamKind::Bool).desc(
        "Also consider different smoothgroups sharing only vertices (but without any common edge) as neighbors, preventing them from sharing the same bitflag value. Only effective when ``use_bitflags`` is set. WARNING: Will overflow (run out of available bits) easily with some types of topology, e.g. large fans of sharp edges"),
    param("poly_groups", ParamKind::IntArray).array_len(1).dynamic()
        .desc("Smooth Groups").soft_range(0.0, 0.0).output(),
    param("groups", ParamKind::Int).label("groups")
        .desc("Total number of groups").range(0.0, i32::MAX as f64).output(),
];
const PARAMS_NORMALS: &[ParamDef] = &[
    param("normals", ParamKind::FloatArray).array_len(3).desc("Normals")
        .range(-1.0, 1.0).soft_range(0.0, 0.0).step(1.0).dynamic().required(),
];
const PARAMS_UPDATE: &[ParamDef] = &[
    param("calc_edges", ParamKind::Bool).label("Calculate Edges")
        .desc("Force recalculation of edges"),
    param("calc_edges_loose", ParamKind::Bool).label("Calculate Loose Edges")
        .desc("Calculate the loose state of each edge"),
];
const PARAMS_COMPARE: &[ParamDef] = &[
    param("mesh", ParamKind::Pointer).struct_type("Mesh").desc("Mesh to compare to"),
    param("threshold", ParamKind::Float).subtype("PROP_FACTOR").label("Threshold")
        .desc("Comparison tolerance threshold")
        .default_float(f32::EPSILON as f64 * 60.0).range(0.0, f32::MAX as f64).step(1.0),
    param("result", ParamKind::String).label("Return value")
        .desc("String description of result of comparison")
        .maxlength(64).default_string("nothing").function_return(),
];
const PARAMS_VALIDATE: &[ParamDef] = &[
    param("verbose", ParamKind::Bool).label("Verbose")
        .desc("Output information about the errors found"),
    param("clean_customdata", ParamKind::Bool).label("Clean Custom Data")
        .desc("Deprecated, has no effect").default_float(1.0),
    param("result", ParamKind::Bool).label("Result").function_return(),
];
const PARAMS_RESULT_BOOL: &[ParamDef] = &[
    param("result", ParamKind::Bool).label("Result").function_return(),
];
const PARAMS_COUNT: &[ParamDef] = &[
    param("result", ParamKind::IntArray).subtype("PROP_XYZ").array_len(3)
        .label("Result").range(0.0, i32::MAX as f64).output(),
];

/// Every function `RNA_api_mesh` registers, in registration order.
pub const MESH_FUNCTIONS: &[FunctionDef] = &[
    func("transform", "rna_Mesh_transform")
        .desc("Transform mesh vertices by a matrix (Warning: inverts normals if matrix is negative)")
        .params(PARAMS_TRANSFORM),
    func("flip_normals", "rna_Mesh_flip_normals")
        .desc("Invert winding of all polygons (clears tessellation, does not handle custom normals)"),
    func("set_sharp_from_angle", "rna_Mesh_sharp_from_angle_set")
        .desc("Reset and fill the \"sharp_edge\" attribute based on the angle of faces neighboring manifold edges")
        .params(PARAMS_SHARP),
    func("split_faces", "ED_mesh_split_faces").desc("Split faces based on the edge angle"),
    func("calc_tangents", "rna_Mesh_calc_tangents").reports()
        .desc("Compute tangents and bitangent signs, to be used together with the custom normals to get a complete tangent space for normal mapping (custom normals are also computed if not yet present)")
        .params(PARAMS_TANGENTS),
    func("free_tangents", "rna_Mesh_free_tangents").desc("Free tangents"),
    func("calc_loop_triangles", "rna_Mesh_calc_corner_tri")
        .desc("Calculate loop triangle tessellation (supports editmode too)"),
    func("calc_smooth_groups", "rna_Mesh_calc_smooth_groups")
        .desc("Calculate smooth groups from sharp edges").params(PARAMS_SMOOTH),
    func("normals_split_custom_set", "rna_Mesh_normals_split_custom_set").reports()
        .desc("Define custom normals of this mesh (use zero-vectors to keep auto ones)")
        .params(PARAMS_NORMALS),
    func("normals_split_custom_set_from_vertices",
         "rna_Mesh_normals_split_custom_set_from_vertices").reports()
        .desc("Define custom normals of this mesh, from vertices' normals (use zero-vectors to keep auto ones)")
        .params(PARAMS_NORMALS),
    func("update", "rna_Mesh_update").context().params(PARAMS_UPDATE),
    func("update_gpu_tag", "rna_Mesh_update_gpu_tag"),
    func("unit_test_compare", "rna_Mesh_unit_test_compare").params(PARAMS_COMPARE),
    func("clear_geometry", "rna_Mesh_clear_geometry")
        .desc("Remove all geometry from the mesh. Note that this does not free shape keys or materials."),
    func("validate", "rna_Mesh_validate")
        .desc("Validate geometry, return True when the mesh has had invalid geometry corrected/removed")
        .params(PARAMS_VALIDATE),
    func("validate_material_indices", "rna_Mesh_validate_material_indices")
        .desc("Validate material indices of polygons, return True when the mesh has had invalid indices corrected (to default 0)")
        .params(PARAMS_RESULT_BOOL),
    // Upstream registers the impl name with a trailing space; kept verbatim.
    func("count_selected_items", "rna_Mesh_count_selected_items ")
        .desc("Return the number of selected items (vert, edge, face)").params(PARAMS_COUNT),
];

pub fn mesh_function(identifier: &str) -> Option<&'static FunctionDef> {
    MESH_FUNCTIONS.iter().find(|f| f.identifier == identifier)
}

// ---------------------------------------------------------------------------
// Local mesh model
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[u32; 2]>,
    /// Faces as corner vertex indices, in winding order.
    pub faces: Vec<Vec<u32>>,
    pub material_indices: Vec<i32>,
    /// Number of material slots (`totcol`); valid indices are `0..totcol`.
    pub totcol: i32,
    pub sharp_edge: Option<Vec<bool>>,
    pub sharp_face: Option<Vec<bool>>,
    pub select_vert: Vec<bool>,
    pub select_edge: Vec<bool>,
    pub select_face: Vec<bool>,
    /// Named corner UV layers; the first entry is the active map.
    pub uv_layers: Vec<(String, Vec<[f32; 2]>)>,
    pub custom_corner_normals: Option<Vec<[f32; 3]>>,
    pub loop_tangents: Option<Vec<[f32; 4]>>,
    pub tangents_temporary: bool,
    pub corner_tris: Vec<[u32; 3]>,
    /// Shape-key position sets, transformed only on request.
    pub shape_key_positions: Vec<Vec<[f32; 3]>>,
    pub has_animdata: bool,
    pub has_tessface: bool,
    // Recorded live-kernel effects.
    pub id_tag_updates: u32,
    pub geometry_recalc_tags: u32,
    pub notifiers: u32,
    pub gpu_dirty_all: bool,
    pub loose_edges_dirty: bool,
    pub normals_caches_dirty: bool,
    pub runtime_geometry_cleared: u32,
}

impl Mesh {
    pub fn corners_num(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }

    /// Corner vertex indices flattened in face order.
    pub fn corner_verts(&self) -> Vec<u32> {
        self.faces.iter().flat_map(|f| f.iter().copied()).collect()
    }

    /// Corner edge indices flattened in face order (`u32::MAX` if absent).
    pub fn corner_edges(&self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.corners_num());
        for face in &self.faces {
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                let idx = self.edges.iter().position(|e| {
                    (e[0] == a && e[1] == b) || (e[0] == b && e[1] == a)
                });
                out.push(idx.map(|i| i as u32).unwrap_or(u32::MAX));
            }
        }
        out
    }

    pub fn active_uv_map_name(&self) -> &str {
        self.uv_layers.first().map(|(n, _)| n.as_str()).unwrap_or("")
    }

    fn face_normal(&self, face: &[u32]) -> [f32; 3] {
        // Newell's method: robust for planar n-gons.
        let mut n = [0.0f32; 3];
        for i in 0..face.len() {
            let a = self.positions[face[i] as usize];
            let b = self.positions[face[(i + 1) % face.len()] as usize];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }

    fn corner_normals(&self) -> Vec<[f32; 3]> {
        if let Some(custom) = &self.custom_corner_normals {
            if custom.len() == self.corners_num() {
                return custom.clone();
            }
        }
        let mut out = Vec::with_capacity(self.corners_num());
        for face in &self.faces {
            let n = self.face_normal(face);
            for _ in face {
                out.push(n);
            }
        }
        out
    }
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        [0.0; 3]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// ---------------------------------------------------------------------------
// Runtime functions
// ---------------------------------------------------------------------------

/// `unit_test_compare`: "Same" when counts and positions agree within
/// the threshold, otherwise a short mismatch description.
pub fn rna_mesh_unit_test_compare(mesh: &Mesh, other: &Mesh, threshold: f32) -> String {
    if mesh.positions.len() != other.positions.len() {
        return format!(
            "Vertex count mismatch: {} vs {}",
            mesh.positions.len(),
            other.positions.len()
        );
    }
    if mesh.faces.len() != other.faces.len() {
        return format!(
            "Face count mismatch: {} vs {}",
            mesh.faces.len(),
            other.faces.len()
        );
    }
    for (i, (a, b)) in mesh.positions.iter().zip(&other.positions).enumerate() {
        for axis in 0..3 {
            if (a[axis] - b[axis]).abs() > threshold {
                return format!("Vertex {i} position mismatch on axis {axis}");
            }
        }
    }
    "Same".to_string()
}

/// `set_sharp_from_angle`: drop existing sharp attributes, then mark
/// manifold edges whose neighbouring face angle exceeds `angle`.
pub fn rna_mesh_sharp_from_angle_set(mesh: &mut Mesh, angle: f32) {
    mesh.sharp_edge = None;
    mesh.sharp_face = None;
    let mut sharp = vec![false; mesh.edges.len()];
    for (ei, edge) in mesh.edges.iter().enumerate() {
        let mut normals: Vec<[f32; 3]> = Vec::new();
        for face in &mesh.faces {
            let has = |v: u32| face.contains(&v);
            // The edge must appear as a consecutive corner pair.
            let consecutive = (0..face.len()).any(|i| {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                (a == edge[0] && b == edge[1]) || (a == edge[1] && b == edge[0])
            });
            if consecutive && has(edge[0]) && has(edge[1]) {
                normals.push(mesh.face_normal(face));
            }
        }
        if normals.len() == 2 {
            let cos = dot(normals[0], normals[1]).clamp(-1.0, 1.0);
            if cos.acos() > angle {
                sharp[ei] = true;
            }
        }
    }
    mesh.sharp_edge = Some(sharp);
    mesh.geometry_recalc_tags += 1;
}

/// `calc_tangents`: per-corner tangent + bitangent sign from a UV layer.
/// An empty/missing layer is a report error and leaves tangents zeroed.
pub fn rna_mesh_calc_tangents(mesh: &mut Mesh, uvmap: Option<&str>) -> Result<(), String> {
    let corners = mesh.corners_num();
    let existed = mesh.loop_tangents.is_some();
    mesh.loop_tangents = Some(vec![[0.0; 4]; corners]);
    mesh.tangents_temporary = !existed;
    let name = uvmap.unwrap_or_else(|| mesh.active_uv_map_name()).to_string();
    let uv: Vec<[f32; 2]> = mesh
        .uv_layers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, data)| data.clone())
        .unwrap_or_default();
    if uv.is_empty() || uv.len() != corners {
        return Err(format!(
            "Tangent space computation needs a UV Map, \"{name}\" not found, aborting"
        ));
    }
    let normals = mesh.corner_normals();
    let mut tangents = vec![[0.0f32; 4]; corners];
    let mut corner_base = 0usize;
    for face in &mesh.faces {
        // Fan triangles (0, i, i+1) accumulate into every corner.
        for i in 1..face.len().saturating_sub(1) {
            let idx = [0usize, i, i + 1];
            let p: Vec<[f32; 3]> =
                idx.iter().map(|&k| mesh.positions[face[k] as usize]).collect();
            let w: Vec<[f32; 2]> = idx.iter().map(|&k| uv[corner_base + k]).collect();
            let e1 = sub(p[1], p[0]);
            let e2 = sub(p[2], p[0]);
            let d1 = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let d2 = [w[2][0] - w[0][0], w[2][1] - w[0][1]];
            let det = d1[0] * d2[1] - d2[0] * d1[1];
            if det.abs() < f32::EPSILON {
                continue;
            }
            let r = 1.0 / det;
            let tangent = [
                (e1[0] * d2[1] - e2[0] * d1[1]) * r,
                (e1[1] * d2[1] - e2[1] * d1[1]) * r,
                (e1[2] * d2[1] - e2[2] * d1[1]) * r,
            ];
            let bitangent = [
                (e2[0] * d1[0] - e1[0] * d2[0]) * r,
                (e2[1] * d1[0] - e1[1] * d2[0]) * r,
                (e2[2] * d1[0] - e1[2] * d2[0]) * r,
            ];
            for &k in &idx {
                let n = normals[corner_base + k];
                // Orthogonalise against the normal, then derive the sign.
                let t = normalize([
                    tangent[0] - n[0] * dot(n, tangent),
                    tangent[1] - n[1] * dot(n, tangent),
                    tangent[2] - n[2] * dot(n, tangent),
                ]);
                let sign = if dot(cross(n, t), bitangent) < 0.0 { -1.0 } else { 1.0 };
                tangents[corner_base + k] = [t[0], t[1], t[2], sign];
            }
        }
        corner_base += face.len();
    }
    mesh.loop_tangents = Some(tangents);
    Ok(())
}

/// `free_tangents`.
pub fn rna_mesh_free_tangents(mesh: &mut Mesh) {
    mesh.loop_tangents = None;
    mesh.tangents_temporary = false;
}

/// `calc_loop_triangles`: fan triangulation, corner indices.
pub fn rna_mesh_calc_corner_tri(mesh: &mut Mesh) -> &[[u32; 3]] {
    let mut tris = Vec::new();
    let mut base = 0u32;
    for face in &mesh.faces {
        for i in 1..face.len().saturating_sub(1) {
            tris.push([base, base + i as u32, base + i as u32 + 1]);
        }
        base += face.len() as u32;
    }
    mesh.corner_tris = tris;
    &mesh.corner_tris
}

/// `calc_smooth_groups`: faces joined across non-sharp edges (and not
/// separated by a sharp face) share a group. With `use_bitflags`, each
/// group instead gets a bit that differs from all neighbouring groups.
pub fn rna_mesh_calc_smooth_groups(
    mesh: &Mesh,
    use_bitflags: bool,
    use_boundary_vertices_for_bitflags: bool,
) -> (Vec<i32>, i32) {
    let face_count = mesh.faces.len();
    let sharp_edge = mesh.sharp_edge.clone().unwrap_or_default();
    let sharp_face = mesh.sharp_face.clone().unwrap_or_default();
    let is_sharp_edge = |ei: usize| sharp_edge.get(ei).copied().unwrap_or(false);
    let is_sharp_face = |fi: usize| sharp_face.get(fi).copied().unwrap_or(false);

    // Face adjacency through shared edges, split by sharpness.
    let mut smooth_adj: Vec<Vec<usize>> = vec![Vec::new(); face_count];
    let mut all_adj: Vec<Vec<usize>> = vec![Vec::new(); face_count];
    for (ei, edge) in mesh.edges.iter().enumerate() {
        let users: Vec<usize> = mesh
            .faces
            .iter()
            .enumerate()
            .filter(|(_, face)| {
                (0..face.len()).any(|i| {
                    let a = face[i];
                    let b = face[(i + 1) % face.len()];
                    (a == edge[0] && b == edge[1]) || (a == edge[1] && b == edge[0])
                })
            })
            .map(|(fi, _)| fi)
            .collect();
        for &a in &users {
            for &b in &users {
                if a != b {
                    all_adj[a].push(b);
                    if !is_sharp_edge(ei) && !is_sharp_face(a) && !is_sharp_face(b) {
                        smooth_adj[a].push(b);
                    }
                }
            }
        }
    }

    // Connected components over smooth adjacency.
    let mut group_of = vec![-1i32; face_count];
    let mut total = 0i32;
    for start in 0..face_count {
        if group_of[start] >= 0 {
            continue;
        }
        let mut stack = vec![start];
        group_of[start] = total;
        while let Some(f) = stack.pop() {
            for &next in &smooth_adj[f] {
                if group_of[next] < 0 {
                    group_of[next] = total;
                    stack.push(next);
                }
            }
        }
        total += 1;
    }
    if !use_bitflags {
        return (group_of, total);
    }

    // Bitflag mode: neighbouring groups must not share a bit.
    let mut group_neighbours: Vec<Vec<usize>> = vec![Vec::new(); total as usize];
    let mut add_neighbour = |a: usize, b: usize, table: &mut Vec<Vec<usize>>| {
        if a != b && !table[a].contains(&b) {
            table[a].push(b);
        }
    };
    for f in 0..face_count {
        for &other in &all_adj[f] {
            let (a, b) = (group_of[f] as usize, group_of[other] as usize);
            add_neighbour(a, b, &mut group_neighbours);
            add_neighbour(b, a, &mut group_neighbours);
        }
    }
    if use_boundary_vertices_for_bitflags {
        for v in 0..mesh.positions.len() as u32 {
            let users: Vec<usize> = mesh
                .faces
                .iter()
                .enumerate()
                .filter(|(_, face)| face.contains(&v))
                .map(|(fi, _)| fi)
                .collect();
            for &a in &users {
                for &b in &users {
                    let (ga, gb) = (group_of[a] as usize, group_of[b] as usize);
                    add_neighbour(ga, gb, &mut group_neighbours);
                }
            }
        }
    }
    let mut bit_of = vec![0i32; total as usize];
    for g in 0..total as usize {
        let mut used = 0i32;
        for &n in &group_neighbours[g] {
            used |= bit_of[n];
        }
        let mut bit = 1i32;
        while used & bit != 0 {
            bit <<= 1;
        }
        bit_of[g] = bit;
    }
    let groups: Vec<i32> = group_of.iter().map(|&g| bit_of[g as usize]).collect();
    (groups, total)
}

/// `normals_split_custom_set`: one normal per corner (loop).
pub fn rna_mesh_normals_split_custom_set(
    mesh: &mut Mesh,
    normals: &[f32],
) -> Result<(), String> {
    let numloops = mesh.corners_num();
    if normals.len() != numloops * 3 {
        return Err(format!(
            "Number of custom normals is not number of loops ({} / {})",
            normals.len() as f32 / 3.0,
            numloops
        ));
    }
    mesh.custom_corner_normals = Some(
        normals
            .chunks_exact(3)
            .map(|c| [c[0], c[1], c[2]])
            .collect(),
    );
    mesh.id_tag_updates += 1;
    Ok(())
}

/// `normals_split_custom_set_from_vertices`: one normal per vertex,
/// expanded to corners; zero vectors stay zero (keep auto normal).
pub fn rna_mesh_normals_split_custom_set_from_vertices(
    mesh: &mut Mesh,
    normals: &[f32],
) -> Result<(), String> {
    let numverts = mesh.positions.len();
    if normals.len() != numverts * 3 {
        return Err(format!(
            "Number of custom normals is not number of vertices ({} / {})",
            normals.len() as f32 / 3.0,
            numverts
        ));
    }
    let per_vert: Vec<[f32; 3]> =
        normals.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    mesh.custom_corner_normals = Some(
        mesh.corner_verts()
            .iter()
            .map(|&v| per_vert[v as usize])
            .collect(),
    );
    mesh.id_tag_updates += 1;
    Ok(())
}

/// `transform`: row-major 4x4 matrix applied to positions (and shape
/// keys when requested). Custom normals follow the inverse transpose of
/// the upper 3x3 so non-uniform scale stays correct.
pub fn rna_mesh_transform(mesh: &mut Mesh, mat: &[f32; 16], shape_keys: bool) {
    let apply = |p: [f32; 3]| -> [f32; 3] {
        [
            mat[0] * p[0] + mat[1] * p[1] + mat[2] * p[2] + mat[3],
            mat[4] * p[0] + mat[5] * p[1] + mat[6] * p[2] + mat[7],
            mat[8] * p[0] + mat[9] * p[1] + mat[10] * p[2] + mat[11],
        ]
    };
    for p in &mut mesh.positions {
        *p = apply(*p);
    }
    if shape_keys {
        for key in &mut mesh.shape_key_positions {
            for p in key.iter_mut() {
                *p = apply(*p);
            }
        }
    }
    if let Some(normals) = &mut mesh.custom_corner_normals {
        // Cofactor matrix = inverse transpose up to determinant scale.
        let (a, b, c) = (mat[0], mat[1], mat[2]);
        let (d, e, f) = (mat[4], mat[5], mat[6]);
        let (g, h, i) = (mat[8], mat[9], mat[10]);
        let cof = [
            [e * i - f * h, f * g - d * i, d * h - e * g],
            [c * h - b * i, a * i - c * g, b * g - a * h],
            [b * f - c * e, c * d - a * f, a * e - b * d],
        ];
        for n in normals.iter_mut() {
            if *n != [0.0; 3] {
                *n = normalize([
                    cof[0][0] * n[0] + cof[0][1] * n[1] + cof[0][2] * n[2],
                    cof[1][0] * n[0] + cof[1][1] * n[1] + cof[1][2] * n[2],
                    cof[2][0] * n[0] + cof[2][1] * n[1] + cof[2][2] * n[2],
                ]);
            }
        }
    }
    mesh.id_tag_updates += 1;
}

/// `flip_normals`: reverse every face winding; tessellation and runtime
/// geometry are dropped. Custom normals are left alone, as documented.
pub fn rna_mesh_flip_normals(mesh: &mut Mesh) {
    for face in &mut mesh.faces {
        face.reverse();
    }
    mesh.has_tessface = false;
    mesh.corner_tris.clear();
    mesh.runtime_geometry_cleared += 1;
    mesh.id_tag_updates += 1;
}

/// `update`: rebuild edges when forced or when faces exist without
/// edges, drop tessellation, dirty the normal caches, tag + notify.
pub fn rna_mesh_update(mesh: &mut Mesh, calc_edges: bool, calc_edges_loose: bool) {
    if calc_edges || (!mesh.faces.is_empty() && mesh.edges.is_empty()) {
        let mut edges: Vec<[u32; 2]> = Vec::new();
        for face in &mesh.faces {
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                let key = if a < b { [a, b] } else { [b, a] };
                if !edges.contains(&key) {
                    edges.push(key);
                }
            }
        }
        mesh.edges = edges;
        if let Some(sharp) = &mut mesh.sharp_edge {
            sharp.resize(mesh.edges.len(), false);
        }
        mesh.select_edge.resize(mesh.edges.len(), false);
    }
    if calc_edges_loose {
        mesh.loose_edges_dirty = true;
    }
    mesh.has_tessface = false;
    mesh.normals_caches_dirty = true;
    mesh.id_tag_updates += 1;
    mesh.notifiers += 1;
}

/// `update_gpu_tag`.
pub fn rna_mesh_update_gpu_tag(mesh: &mut Mesh) {
    mesh.gpu_dirty_all = true;
}

/// `count_selected_items`: (verts, edges, faces) selected.
pub fn rna_mesh_count_selected_items(mesh: &Mesh) -> [i32; 3] {
    let count = |flags: &[bool]| flags.iter().filter(|&&s| s).count() as i32;
    [
        count(&mesh.select_vert),
        count(&mesh.select_edge),
        count(&mesh.select_face),
    ]
}

/// `clear_geometry`: geometry, metadata and animdata go; shape keys and
/// materials stay. Required data layers are re-ensured (empty here).
pub fn rna_mesh_clear_geometry(mesh: &mut Mesh) {
    mesh.positions.clear();
    mesh.edges.clear();
    mesh.faces.clear();
    mesh.material_indices.clear();
    mesh.sharp_edge = None;
    mesh.sharp_face = None;
    mesh.select_vert.clear();
    mesh.select_edge.clear();
    mesh.select_face.clear();
    mesh.uv_layers.clear();
    mesh.custom_corner_normals = None;
    mesh.loop_tangents = None;
    mesh.corner_tris.clear();
    mesh.has_animdata = false;
    mesh.geometry_recalc_tags += 1;
    mesh.notifiers += 1;
}

/// `validate`: remove faces with out-of-range or repeated corners and
/// edges with out-of-range endpoints. Returns true when anything was
/// corrected, matching the RNA return convention.
pub fn rna_mesh_validate(mesh: &mut Mesh, _verbose: bool, _clean_customdata: bool) -> bool {
    let vert_count = mesh.positions.len() as u32;
    let before_faces = mesh.faces.len();
    mesh.faces.retain(|face| {
        face.len() >= 3
            && face.iter().all(|&v| v < vert_count)
            && (0..face.len()).all(|i| face[i] != face[(i + 1) % face.len()])
    });
    let before_edges = mesh.edges.len();
    mesh.edges
        .retain(|e| e[0] < vert_count && e[1] < vert_count && e[0] != e[1]);
    let corrected = mesh.faces.len() != before_faces || mesh.edges.len() != before_edges;
    if mesh.material_indices.len() != mesh.faces.len() {
        mesh.material_indices.resize(mesh.faces.len(), 0);
    }
    corrected
}

/// `validate_material_indices`: clamp invalid indices to the default 0.
pub fn rna_mesh_validate_material_indices(mesh: &mut Mesh) -> bool {
    let mut corrected = false;
    for index in &mut mesh.material_indices {
        if *index < 0 || *index >= mesh.totcol {
            if *index != 0 {
                corrected = true;
            }
            *index = 0;
        }
    }
    corrected
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        Mesh {
            name: "Quad".to_string(),
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            faces: vec![vec![0, 1, 2, 3]],
            material_indices: vec![0],
            totcol: 1,
            select_vert: vec![true, false, true, false],
            select_edge: vec![true, false, false, false],
            select_face: vec![true],
            uv_layers: vec![(
                "UVMap".to_string(),
                vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            )],
            ..Mesh::default()
        }
    }

    #[test]
    fn metadata_covers_all_functions() {
        assert_eq!(MESH_FUNCTIONS.len(), 17);
        let sharp = mesh_function("set_sharp_from_angle").unwrap();
        assert_eq!(sharp.params[0].default_float, std::f64::consts::PI);
        assert!(mesh_function("calc_tangents").unwrap().use_reports);
        assert!(mesh_function("update").unwrap().use_context);
    }

    #[test]
    fn tangents_and_tris() {
        let mut mesh = quad_mesh();
        rna_mesh_calc_tangents(&mut mesh, None).unwrap();
        let tangents = mesh.loop_tangents.clone().unwrap();
        assert_eq!(tangents.len(), 4);
        assert!((tangents[0][0] - 1.0).abs() < 1e-6);
        assert_eq!(rna_mesh_calc_corner_tri(&mut mesh).len(), 2);
        rna_mesh_free_tangents(&mut mesh);
        assert!(mesh.loop_tangents.is_none());
    }

    #[test]
    fn tangents_missing_uv_reports() {
        let mut mesh = quad_mesh();
        mesh.uv_layers.clear();
        let err = rna_mesh_calc_tangents(&mut mesh, Some("Nope")).unwrap_err();
        assert!(err.contains("\"Nope\" not found"));
    }

    #[test]
    fn smooth_groups_split_on_sharp_edge() {
        let mut mesh = quad_mesh();
        mesh.positions.push([2.0, 0.0, 0.0]);
        mesh.positions.push([2.0, 1.0, 0.0]);
        mesh.edges.extend([[1, 4], [4, 5], [5, 2]]);
        mesh.faces.push(vec![1, 4, 5, 2]);
        let (groups, total) = rna_mesh_calc_smooth_groups(&mesh, false, false);
        assert_eq!((groups, total), (vec![0, 0], 1));
        mesh.sharp_edge = Some(vec![false, true, false, false, false, false, false]);
        let (groups, total) = rna_mesh_calc_smooth_groups(&mesh, false, false);
        assert_eq!((groups, total), (vec![0, 1], 2));
        let (bits, _) = rna_mesh_calc_smooth_groups(&mesh, true, false);
        assert_eq!(bits[0] & bits[1], 0);
    }

    #[test]
    fn custom_normals_validate_counts() {
        let mut mesh = quad_mesh();
        assert!(rna_mesh_normals_split_custom_set(&mut mesh, &[0.0; 6]).is_err());
        rna_mesh_normals_split_custom_set_from_vertices(&mut mesh, &[0.0, 0.0, 1.0].repeat(4))
            .unwrap();
        assert_eq!(mesh.custom_corner_normals.as_ref().unwrap().len(), 4);
    }

    #[test]
    fn transform_flip_update_clear() {
        let mut mesh = quad_mesh();
        let mut mat = [0.0f32; 16];
        mat[0] = 2.0;
        mat[5] = 1.0;
        mat[10] = 1.0;
        mat[15] = 1.0;
        mat[3] = 10.0;
        rna_mesh_transform(&mut mesh, &mat, false);
        assert_eq!(mesh.positions[1], [12.0, 0.0, 0.0]);
        rna_mesh_flip_normals(&mut mesh);
        assert_eq!(mesh.faces[0], vec![3, 2, 1, 0]);
        mesh.edges.clear();
        rna_mesh_update(&mut mesh, false, true);
        assert_eq!(mesh.edges.len(), 4);
        assert!(mesh.loose_edges_dirty);
        assert_eq!(rna_mesh_count_selected_items(&mesh), [2, 1, 1]);
        rna_mesh_clear_geometry(&mut mesh);
        assert!(mesh.positions.is_empty() && mesh.faces.is_empty());
    }

    #[test]
    fn validate_and_compare() {
        let mut mesh = quad_mesh();
        mesh.faces.push(vec![0, 1, 99]);
        mesh.material_indices = vec![7, -2];
        assert!(rna_mesh_validate(&mut mesh, false, true));
        assert_eq!(mesh.faces.len(), 1);
        assert!(rna_mesh_validate_material_indices(&mut mesh));
        assert_eq!(mesh.material_indices[0], 0);
        let other = quad_mesh();
        assert_eq!(rna_mesh_unit_test_compare(&other, &other, 0.001), "Same");
    }
}
