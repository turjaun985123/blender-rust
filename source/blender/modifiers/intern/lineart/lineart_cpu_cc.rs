// CPU line-art pipeline: geometry loading and feature-edge
// identification, near/far culling, perspective division, tile
// (bounding-area) linking, triangle-triangle intersections and
// image-space occlusion cutting.
// Arena indices replace pointers; task-pool threading becomes plain
// sequential loops with the same partitioning helpers.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str =
    "source/blender/modifiers/intern/lineart/lineart_cpu.cc";
pub const ORIGINAL_LINES: u32 = 5594;
pub const STATUS: &str =
    "written-partial: depsgraph/scene object loading, task-pool threading, fuzzy intersection and material-transparency refinements omitted; mesh input is a local stand-in";

pub const MOD_LINEART_EDGE_FLAG_EDGE_MARK: u16 = 1 << 0;
pub const MOD_LINEART_EDGE_FLAG_CONTOUR: u16 = 1 << 1;
pub const MOD_LINEART_EDGE_FLAG_CREASE: u16 = 1 << 2;
pub const MOD_LINEART_EDGE_FLAG_MATERIAL: u16 = 1 << 3;
pub const MOD_LINEART_EDGE_FLAG_INTERSECTION: u16 = 1 << 4;
pub const MOD_LINEART_EDGE_FLAG_LOOSE: u16 = 1 << 5;
pub const MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR: u16 = 1 << 6;
pub const MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW: u16 = 1 << 8;
pub const MOD_LINEART_EDGE_FLAG_CHAIN_PICKED: u16 = 1 << 10;
pub const MOD_LINEART_EDGE_FLAG_CLIPPED: u16 = 1 << 11;
pub const MOD_LINEART_EDGE_FLAG_INHIBIT: u16 = 1 << 14;
pub const MOD_LINEART_EDGE_FLAG_NEXT_IS_DUPLICATION: u16 = 1 << 15;
pub const MOD_LINEART_EDGE_FLAG_ALL_TYPE: u16 = 0x01ff;
pub const LRT_CULL_USED: u8 = 1 << 0;
pub const LRT_CULL_DISCARD: u8 = 1 << 1;
pub const LRT_CULL_GENERATED: u8 = 1 << 2;
pub const LRT_TRIANGLE_INTERSECTION_ONLY: u8 = 1 << 3;
pub const LRT_TRIANGLE_NO_INTERSECTION: u8 = 1 << 4;
pub const LRT_TILE_RECURSIVE_PERSPECTIVE: i32 = 16;
pub const LRT_TILE_RECURSIVE_ORTHO: i32 = 10;
pub const LRT_TILE_SPLITTING_TRIANGLE_LIMIT: usize = 100;
pub const LRT_THREAD_EDGE_COUNT: usize = 1000;
pub const LRT_ISECT_TRIANGLE_PER_THREAD: usize = 4096;
pub const LRT_BA_ROWS: usize = 10;
pub const DBL_TRIANGLE_LIM: f64 = 1e-8;
pub const DBL_EDGE_LIM: f64 = 1e-9;
pub const NULL_INDEX: usize = usize::MAX;

// ---------------------------------------------------------------- types

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartVert {
    pub gloc: [f64; 3],
    pub fbcoord: [f64; 4],
    pub index: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartEdgeSegment {
    pub ratio: f64,
    pub occlusion: u8,
    pub material_mask_bits: u8,
    pub shadow_mask_bits: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartEdge {
    pub v1: usize,
    pub v2: usize,
    pub t1: usize,
    pub t2: usize,
    pub segments: Vec<LineartEdgeSegment>,
    pub min_occ: i8,
    pub flags: u16,
    pub intersection_mask: u8,
    pub edge_identifier: u64,
    pub target_reference: u64,
    pub object_ref: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LineartTriangle {
    pub v: [usize; 3],
    pub gn: [f64; 3],
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub mat_occlusion: u8,
    pub flags: u8,
    pub target_reference: u32,
    pub intersection_priority: u8,
    pub intersecting_verts: Vec<usize>,
    /// Adjacent edge indices, valid before the intersection stage.
    pub adjacent_edges: [usize; 3],
}

#[derive(Clone, Debug, Default)]
pub struct BoundingArea {
    pub l: f64,
    pub r: f64,
    pub u: f64,
    pub b: f64,
    pub cx: f64,
    pub cy: f64,
    pub child: usize,
    pub lp: Vec<usize>,
    pub rp: Vec<usize>,
    pub up: Vec<usize>,
    pub bp: Vec<usize>,
    pub linked_triangles: Vec<usize>,
    pub linked_lines: Vec<usize>,
    pub insider_triangle_count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct PendingEdges {
    pub array: Vec<usize>,
    pub max: i32,
    pub next: i32,
}

impl PendingEdges {
    pub fn active(&self) -> &[usize] {
        &self.array[..(self.next.max(0) as usize).min(self.array.len())]
    }
}

#[derive(Clone, Debug)]
pub struct Conf {
    pub view_projection: [[f64; 4]; 4],
    pub view: [[f64; 4]; 4],
    pub overscan: f32,
    pub max_occlusion_level: i32,
    pub crease_cos: f64,
    pub use_contour: bool,
    pub use_crease: bool,
    pub use_material: bool,
    pub use_edge_marks: bool,
    pub use_intersections: bool,
    pub use_loose: bool,
    pub use_light_contour: bool,
    pub use_shadow: bool,
    pub fuzzy_intersections: bool,
    pub fuzzy_everything: bool,
    pub allow_boundaries: bool,
    pub allow_overlapping_edges: bool,
    pub use_loose_as_contour: bool,
    pub use_back_face_culling: bool,
    pub filter_face_mark: bool,
    pub filter_face_mark_invert: bool,
    pub force_crease: bool,
    pub sharp_as_crease: bool,
    pub cam_is_persp: bool,
    pub camera_pos: [f64; 3],
    pub near_clip: f64,
    pub far_clip: f64,
    pub crease_threshold: f32,
    pub view_vector: [f64; 3],
    pub edge_types: u16,
}

impl Default for Conf {
    fn default() -> Self {
        Self {
            view_projection: identity4(),
            view: identity4(),
            overscan: 0.1,
            max_occlusion_level: 2,
            crease_cos: (140.0f64).to_radians().cos(),
            use_contour: true,
            use_crease: true,
            use_material: false,
            use_edge_marks: true,
            use_intersections: true,
            use_loose: true,
            use_light_contour: false,
            use_shadow: false,
            fuzzy_intersections: false,
            fuzzy_everything: false,
            allow_boundaries: true,
            allow_overlapping_edges: false,
            use_loose_as_contour: false,
            use_back_face_culling: false,
            filter_face_mark: false,
            filter_face_mark_invert: false,
            force_crease: false,
            sharp_as_crease: true,
            cam_is_persp: true,
            camera_pos: [0.0; 3],
            near_clip: 0.1,
            far_clip: 100.0,
            crease_threshold: (140.0f32).to_radians(),
            view_vector: [0.0, 0.0, -1.0],
            edge_types: 0x37,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LineartData {
    pub w: i32,
    pub h: i32,
    pub thread_count: i32,
    pub verts: Vec<LineartVert>,
    pub edges: Vec<LineartEdge>,
    pub triangles: Vec<LineartTriangle>,
    pub bounding_areas: Vec<BoundingArea>,
    pub initial_tiles: Vec<usize>,
    pub tile_count_x: usize,
    pub tile_count_y: usize,
    pub recursive_level: i32,
    pub conf: Conf,
    pub pending_edges: PendingEdges,
    pub wasted_cuts: Vec<LineartEdgeSegment>,
    pub scheduled_count: i32,
    pub object_count: i32,
}

/// Local mesh stand-in for geometry loading.
#[derive(Clone, Debug, Default)]
pub struct MeshInput {
    pub positions: Vec<[f64; 3]>,
    /// Triangles as vertex-index triples.
    pub triangles: Vec<[u32; 3]>,
    pub face_materials: Vec<u8>,
    pub face_marked: Vec<bool>,
    /// Explicit edges (for loose edges not in any face).
    pub edges: Vec<[u32; 2]>,
    pub edge_marked: Vec<bool>,
    pub edge_crease: Vec<f32>,
    pub model_view_proj: [[f64; 4]; 4],
    pub object_ref: usize,
    pub obindex: i32,
    pub intersection_mask: u8,
    pub intersection_priority: u8,
    pub material_mask_bits: u8,
}

pub fn identity4() -> [[f64; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

fn apply_mat4(m: [[f64; 4]; 4], p: [f64; 3]) -> [f64; 4] {
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row];
    }
    out
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize3(a: [f64; 3]) -> [f64; 3] {
    let l = dot3(a, a).sqrt();
    if l > 1e-30 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0; 3]
    }
}

// ------------------------------------------------------- segment cutting

pub fn lineart_discard_segment(ld: &mut LineartData, es: LineartEdgeSegment) {
    ld.wasted_cuts.push(es);
}

pub fn lineart_give_segment(ld: &mut LineartData) -> LineartEdgeSegment {
    ld.wasted_cuts.pop().unwrap_or_default()
}

/// Record that edge interval `[start, end]` has the given occlusion /
/// material / shadow properties, splitting existing segments at the
/// boundaries and merging neighbours that end up equal.
pub fn lineart_edge_cut(
    ld: &mut LineartData,
    edge_idx: usize,
    start: f64,
    end: f64,
    material_mask_bits: u8,
    mat_occlusion: u8,
    shadow_bits: u32,
) {
    let (start, end) = (start.clamp(0.0, 1.0), end.clamp(0.0, 1.0));
    if end <= start {
        return;
    }
    let edge = &mut ld.edges[edge_idx];
    if edge.segments.is_empty() {
        edge.segments.push(LineartEdgeSegment::default());
    }
    // Ensure boundary cuts exist.
    for boundary in [start, end] {
        if boundary > 0.0
            && boundary < 1.0
            && !edge.segments.iter().any(|s| (s.ratio - boundary).abs() < 1e-12)
        {
            let inherited = edge
                .segments
                .iter()
                .filter(|s| s.ratio <= boundary)
                .last()
                .copied()
                .unwrap_or_default();
            let pos = edge
                .segments
                .iter()
                .position(|s| s.ratio > boundary)
                .unwrap_or(edge.segments.len());
            edge.segments.insert(
                pos,
                LineartEdgeSegment { ratio: boundary, ..inherited },
            );
        }
    }
    for seg in &mut edge.segments {
        if seg.ratio >= start - 1e-12 && seg.ratio < end - 1e-12 {
            seg.occlusion = seg.occlusion.max(mat_occlusion);
            seg.material_mask_bits |= material_mask_bits;
            seg.shadow_mask_bits |= shadow_bits;
        }
    }
    edge.min_occ = edge
        .segments
        .iter()
        .map(|s| s.occlusion as i8)
        .min()
        .unwrap_or(0);
    // Merge adjacent equal segments.
    let mut merged: Vec<LineartEdgeSegment> = Vec::new();
    for seg in std::mem::take(&mut edge.segments) {
        match merged.last() {
            Some(prev)
                if prev.occlusion == seg.occlusion
                    && prev.material_mask_bits == seg.material_mask_bits
                    && prev.shadow_mask_bits == seg.shadow_mask_bits =>
            {
                // Covered by previous segment.
            }
            _ => merged.push(seg),
        }
    }
    edge.segments = merged;
}

// ------------------------------------------------------------ point tests

pub fn lineart_point_inside_triangle(v: [f64; 2], tri: [[f64; 2]; 3]) -> bool {
    let sign = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (a[0] - c[0]) * (b[1] - c[1]) - (b[0] - c[0]) * (a[1] - c[1])
    };
    let d1 = sign(v, tri[0], tri[1]);
    let d2 = sign(v, tri[1], tri[2]);
    let d3 = sign(v, tri[2], tri[0]);
    let neg = d1 < -DBL_TRIANGLE_LIM || d2 < -DBL_TRIANGLE_LIM || d3 < -DBL_TRIANGLE_LIM;
    let pos = d1 > DBL_TRIANGLE_LIM || d2 > DBL_TRIANGLE_LIM || d3 > DBL_TRIANGLE_LIM;
    !(neg && pos)
}

/// 0 = not on segment, 1 = on segment interior, 2 = at an endpoint.
pub fn lineart_point_on_line_segment(v: [f64; 2], v0: [f64; 2], v1: [f64; 2]) -> i32 {
    let d = [v1[0] - v0[0], v1[1] - v0[1]];
    let len2 = d[0] * d[0] + d[1] * d[1];
    if len2 < 1e-30 {
        return 0;
    }
    let t = ((v[0] - v0[0]) * d[0] + (v[1] - v0[1]) * d[1]) / len2;
    let q = [v0[0] + d[0] * t, v0[1] + d[1] * t];
    let dist = ((v[0] - q[0]).powi(2) + (v[1] - q[1]).powi(2)).sqrt();
    if dist > DBL_TRIANGLE_LIM {
        return 0;
    }
    if t < -DBL_EDGE_LIM || t > 1.0 + DBL_EDGE_LIM {
        0
    } else if t <= DBL_EDGE_LIM || t >= 1.0 - DBL_EDGE_LIM {
        2
    } else {
        1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineartPointTri {
    Outside,
    Inside,
    OnEdge,
    OnVertex,
}

pub fn lineart_point_triangle_relation(v: [f64; 2], tri: [[f64; 2]; 3]) -> LineartPointTri {
    for i in 0..3 {
        match lineart_point_on_line_segment(v, tri[i], tri[(i + 1) % 3]) {
            2 => return LineartPointTri::OnVertex,
            1 => return LineartPointTri::OnEdge,
            _ => {}
        }
    }
    if lineart_point_inside_triangle(v, tri) {
        LineartPointTri::Inside
    } else {
        LineartPointTri::Outside
    }
}

pub fn lineart_point_inside_triangle3d(v: [f64; 3], tri: [[f64; 3]; 3]) -> bool {
    let v0 = sub3(tri[1], tri[0]);
    let v1 = sub3(tri[2], tri[0]);
    let v2 = sub3(v, tri[0]);
    let d00 = dot3(v0, v0);
    let d01 = dot3(v0, v1);
    let d11 = dot3(v1, v1);
    let d20 = dot3(v2, v0);
    let d21 = dot3(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-30 {
        return false;
    }
    let u = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    u >= -1e-9 && w >= -1e-9 && u + w <= 1.0 + 1e-9
}

// --------------------------------------------------------- pending edges

pub fn lineart_add_edge_to_array(pe: &mut PendingEdges, e: usize) {
    if (pe.next as usize) < pe.array.len() {
        pe.array[pe.next as usize] = e;
    } else {
        pe.array.push(e);
    }
    pe.next += 1;
    pe.max = pe.max.max(pe.next);
}

pub fn lineart_finalize_object_edge_array_reserve(pe: &mut PendingEdges, count: i32) {
    if count > pe.array.len() as i32 {
        pe.array.resize(count as usize, NULL_INDEX);
    }
    pe.max = pe.max.max(count);
}

/// Edge types that may duplicate one geometric edge (mesh edge types).
pub const LRT_MESH_EDGE_TYPES: [u16; 6] = [
    MOD_LINEART_EDGE_FLAG_EDGE_MARK,
    MOD_LINEART_EDGE_FLAG_CONTOUR,
    MOD_LINEART_EDGE_FLAG_CREASE,
    MOD_LINEART_EDGE_FLAG_MATERIAL,
    MOD_LINEART_EDGE_FLAG_LOOSE,
    MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR,
];

pub fn lineart_edge_type_duplication_count(eflag: u16) -> usize {
    LRT_MESH_EDGE_TYPES
        .iter()
        .filter(|&&t| eflag & t != 0)
        .count()
}

// ------------------------------------------------------- geometry loading

#[derive(Clone, Copy, Debug, Default)]
pub struct LineartEdgeNeighbor {
    pub tri_count: i32,
    pub first_tri: usize,
    pub second_tri: usize,
}

#[derive(Clone, Debug, Default)]
pub struct VertData {
    pub index: usize,
}

#[derive(Clone, Debug, Default)]
pub struct EdgeFeatData {
    pub v1: u32,
    pub v2: u32,
    pub flags: u16,
    pub tris: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct LooseEdgeData {
    pub v1: u32,
    pub v2: u32,
}

#[derive(Clone, Debug, Default)]
pub struct TriData {
    pub start: usize,
    pub count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct EdgeNeighborData {
    pub neighbors: Vec<LineartEdgeNeighbor>,
}

pub fn lineart_sort_adjacent_items(items: &mut [(u32, u32, u32)]) {
    items.sort();
}

/// Load one mesh: transform vertices, build triangles, identify feature
/// edges (contour / crease / material / edge-mark / loose / boundary).
pub fn lineart_geometry_object_load(ld: &mut LineartData, mesh: &MeshInput) {
    let vert_offset = ld.verts.len();
    let global_offset = ld.verts.len() as i32;
    for (i, p) in mesh.positions.iter().enumerate() {
        ld.verts.push(LineartVert {
            gloc: *p,
            fbcoord: apply_mat4(mesh.model_view_proj, *p),
            index: global_offset + i as i32,
        });
    }
    let tri_offset = ld.triangles.len();
    for (ti, tri) in mesh.triangles.iter().enumerate() {
        let v = [
            vert_offset + tri[0] as usize,
            vert_offset + tri[1] as usize,
            vert_offset + tri[2] as usize,
        ];
        let gn = normalize3(cross3(
            sub3(mesh.positions[tri[1] as usize], mesh.positions[tri[0] as usize]),
            sub3(mesh.positions[tri[2] as usize], mesh.positions[tri[0] as usize]),
        ));
        ld.triangles.push(LineartTriangle {
            v,
            gn,
            material_mask_bits: mesh.material_mask_bits,
            intersection_mask: mesh.intersection_mask,
            mat_occlusion: 0,
            flags: LRT_CULL_USED,
            target_reference: ((mesh.obindex as u32) << 20) | (ti as u32 & 0x0f_ffff),
            intersection_priority: mesh.intersection_priority,
            intersecting_verts: Vec::new(),
            adjacent_edges: [NULL_INDEX; 3],
        });
    }

    // Collect geometric edges with their adjacent triangles.
    let mut edge_map: HashMap<(u32, u32), EdgeFeatData> = HashMap::new();
    let mut edge_order: Vec<(u32, u32)> = Vec::new();
    for (ti, tri) in mesh.triangles.iter().enumerate() {
        for i in 0..3 {
            let (a, b) = (tri[i], tri[(i + 1) % 3]);
            let key = if a < b { (a, b) } else { (b, a) };
            let entry = edge_map.entry(key).or_insert_with(|| {
                edge_order.push(key);
                EdgeFeatData { v1: key.0, v2: key.1, flags: 0, tris: Vec::new() }
            });
            entry.tris.push(tri_offset + ti);
        }
    }
    let marked: HashMap<(u32, u32), (bool, f32)> = mesh
        .edges
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let key = if e[0] < e[1] { (e[0], e[1]) } else { (e[1], e[0]) };
            (
                key,
                (
                    mesh.edge_marked.get(i).copied().unwrap_or(false),
                    mesh.edge_crease.get(i).copied().unwrap_or(0.0),
                ),
            )
        })
        .collect();

    let view = ld.conf.view_vector;
    for key in &edge_order {
        let feat = &edge_map[key];
        let mut flags: u16 = 0;
        let tris = &feat.tris;
        if tris.len() == 1 {
            if ld.conf.allow_boundaries {
                flags |= MOD_LINEART_EDGE_FLAG_CONTOUR;
            }
        } else if tris.len() >= 2 {
            let (t1, t2) = (&ld.triangles[tris[0]], &ld.triangles[tris[1]]);
            let facing1 = dot3(t1.gn, view);
            let facing2 = dot3(t2.gn, view);
            if ld.conf.use_contour && (facing1 > 0.0) != (facing2 > 0.0) {
                flags |= MOD_LINEART_EDGE_FLAG_CONTOUR;
            }
            let cos_angle = dot3(t1.gn, t2.gn).clamp(-1.0, 1.0);
            if ld.conf.use_crease
                && (cos_angle < ld.conf.crease_cos || ld.conf.force_crease)
            {
                flags |= MOD_LINEART_EDGE_FLAG_CREASE;
            }
            if ld.conf.use_material {
                let m1 = mesh
                    .face_materials
                    .get(tris[0] - tri_offset)
                    .copied()
                    .unwrap_or(0);
                let m2 = mesh
                    .face_materials
                    .get(tris[1] - tri_offset)
                    .copied()
                    .unwrap_or(0);
                if m1 != m2 {
                    flags |= MOD_LINEART_EDGE_FLAG_MATERIAL;
                }
            }
            if ld.conf.filter_face_mark {
                let f1 = mesh.face_marked.get(tris[0] - tri_offset).copied().unwrap_or(false);
                let f2 = mesh.face_marked.get(tris[1] - tri_offset).copied().unwrap_or(false);
                if f1 == f2 && !ld.conf.filter_face_mark_invert {
                    flags |= MOD_LINEART_EDGE_FLAG_INHIBIT;
                }
            }
        }
        if let Some(&(is_marked, crease)) = marked.get(key) {
            if is_marked && ld.conf.use_edge_marks {
                flags |= MOD_LINEART_EDGE_FLAG_EDGE_MARK;
            }
            if crease > 0.0 && ld.conf.sharp_as_crease {
                flags |= MOD_LINEART_EDGE_FLAG_CREASE;
            }
        }
        flags &= ld.conf.edge_types | MOD_LINEART_EDGE_FLAG_INHIBIT;
        if flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE == 0 {
            continue;
        }
        let v1 = vert_offset + key.0 as usize;
        let v2 = vert_offset + key.1 as usize;
        let edge_idx = ld.edges.len();
        ld.edges.push(LineartEdge {
            v1,
            v2,
            t1: tris.first().copied().unwrap_or(NULL_INDEX),
            t2: tris.get(1).copied().unwrap_or(NULL_INDEX),
            segments: vec![LineartEdgeSegment::default()],
            min_occ: 0,
            flags,
            intersection_mask: mesh.intersection_mask,
            edge_identifier: (((mesh.obindex as u32)
                | (ld.verts[v1].index as u32 & 0x0f_ffff)) as u64)
                << 32
                | ((mesh.obindex as u32) | (ld.verts[v2].index as u32 & 0x0f_ffff)) as u64,
            target_reference: 0,
            object_ref: mesh.object_ref,
        });
        for &ti in tris {
            let tri = &mut ld.triangles[ti];
            for slot in &mut tri.adjacent_edges {
                if *slot == NULL_INDEX {
                    *slot = edge_idx;
                    break;
                }
            }
        }
        lineart_add_edge_to_array(&mut ld.pending_edges, edge_idx);
    }

    // Loose edges: explicit edges in no face.
    if ld.conf.use_loose {
        for e in &mesh.edges {
            let key = if e[0] < e[1] { (e[0], e[1]) } else { (e[1], e[0]) };
            if edge_map.contains_key(&key) {
                continue;
            }
            let flags = if ld.conf.use_loose_as_contour {
                MOD_LINEART_EDGE_FLAG_CONTOUR
            } else {
                MOD_LINEART_EDGE_FLAG_LOOSE
            };
            if flags & ld.conf.edge_types == 0 {
                continue;
            }
            let edge_idx = ld.edges.len();
            ld.edges.push(LineartEdge {
                v1: vert_offset + e[0] as usize,
                v2: vert_offset + e[1] as usize,
                t1: NULL_INDEX,
                t2: NULL_INDEX,
                segments: vec![LineartEdgeSegment::default()],
                flags,
                intersection_mask: mesh.intersection_mask,
                object_ref: mesh.object_ref,
                ..Default::default()
            });
            lineart_add_edge_to_array(&mut ld.pending_edges, edge_idx);
        }
    }
    ld.object_count += 1;
}

/// Load all meshes (scene/depsgraph traversal is the caller's job).
pub fn lineart_main_load_geometries(ld: &mut LineartData, meshes: &[MeshInput]) {
    for mesh in meshes {
        lineart_geometry_object_load(ld, mesh);
    }
}

pub fn lineart_intersection_mask_check(object_mask: u8, collection_mask: u8) -> u8 {
    object_mask | collection_mask
}
pub fn lineart_intersection_priority_check(object_prio: u8, collection_prio: u8) -> u8 {
    object_prio.max(collection_prio)
}
/// Usage bits: 1 = occluder, 2 = line source, 4 = intersection source.
pub fn lineart_usage_check(is_render: bool, has_lines: bool, occludes: bool) -> i32 {
    let mut usage = 0;
    if occludes {
        usage |= 1;
    }
    if has_lines {
        usage |= 2;
    }
    if is_render {
        usage |= 4;
    }
    usage
}

pub fn lineart_geometry_check_visible(model_view_proj: [[f64; 4]; 4], bounds: [[f64; 3]; 8]) -> bool {
    bounds.iter().any(|p| {
        let c = apply_mat4(model_view_proj, *p);
        c[3] > 0.0 && c[0].abs() <= c[3] * 2.0 && c[1].abs() <= c[3] * 2.0
    })
}

// ------------------------------------------------------------- culling

fn clip_polygon_plane(poly: &[[f64; 4]], keep_above: bool, limit: f64) -> Vec<[f64; 4]> {
    // Plane on fbcoord z (view depth): near keeps z >= limit in the
    // pre-division convention used here, far keeps z <= limit.
    let inside = |p: [f64; 4]| {
        if keep_above {
            p[2] >= limit
        } else {
            p[2] <= limit
        }
    };
    let mut out = Vec::new();
    if poly.is_empty() {
        return out;
    }
    let mut prev = poly[poly.len() - 1];
    let mut prev_in = inside(prev);
    for &cur in poly {
        let cur_in = inside(cur);
        if cur_in != prev_in {
            let t = (limit - prev[2]) / (cur[2] - prev[2]);
            let mut p = [0.0; 4];
            for i in 0..4 {
                p[i] = prev[i] + (cur[i] - prev[i]) * t;
            }
            out.push(p);
        }
        if cur_in {
            out.push(cur);
        }
        prev = cur;
        prev_in = cur_in;
    }
    out
}

/// Cut triangles at the near (or far) plane, generating replacement
/// triangles for the trimmed part.
pub fn lineart_main_cull_triangles(ld: &mut LineartData, clip_far: bool) {
    let limit = if clip_far { ld.conf.far_clip } else { ld.conf.near_clip };
    let mut new_triangles: Vec<LineartTriangle> = Vec::new();
    for tri in &ld.triangles {
        if tri.flags & LRT_CULL_DISCARD != 0 {
            continue;
        }
        let poly: Vec<[f64; 4]> = tri.v.iter().map(|&v| ld.verts[v].fbcoord).collect();
        let clipped = clip_polygon_plane(&poly, !clip_far, limit);
        if clipped.len() < 3 {
            continue;
        }
        if clipped.len() == 3
            && clipped
                .iter()
                .zip(poly.iter())
                .all(|(a, b)| (a[2] - b[2]).abs() < 1e-12)
        {
            new_triangles.push(tri.clone());
            continue;
        }
        // Fan-triangulate the clipped polygon with fresh vertices.
        let mut indices = Vec::new();
        for p in &clipped {
            indices.push(ld.verts.len());
            ld.verts.push(LineartVert {
                gloc: [p[0], p[1], p[2]],
                fbcoord: *p,
                index: -1,
            });
        }
        for i in 1..indices.len() - 1 {
            let mut t = tri.clone();
            t.v = [indices[0], indices[i], indices[i + 1]];
            t.flags |= LRT_CULL_GENERATED;
            new_triangles.push(t);
        }
    }
    ld.triangles = new_triangles;
}

pub fn lineart_main_free_adjacent_data(ld: &mut LineartData) {
    for tri in &mut ld.triangles {
        tri.adjacent_edges = [NULL_INDEX; 3];
    }
}

/// Divide frame-buffer coordinates by w (perspective) or pass through.
pub fn lineart_main_perspective_division(ld: &mut LineartData) {
    if !ld.conf.cam_is_persp {
        return;
    }
    for v in &mut ld.verts {
        let w = v.fbcoord[3];
        if w.abs() > 1e-30 {
            v.fbcoord[0] /= w;
            v.fbcoord[1] /= w;
            v.fbcoord[2] /= w;
        }
    }
}

/// Discard edges completely outside the frame (with overscan margin).
pub fn lineart_main_discard_out_of_frame_edges(ld: &mut LineartData) {
    let limit = 1.0 + ld.conf.overscan as f64;
    let out_of_bound = |v: &LineartVert| {
        v.fbcoord[0] < -limit
            || v.fbcoord[0] > limit
            || v.fbcoord[1] < -limit
            || v.fbcoord[1] > limit
    };
    for e in &mut ld.edges {
        if out_of_bound(&ld.verts[e.v1]) && out_of_bound(&ld.verts[e.v2]) {
            e.flags |= MOD_LINEART_EDGE_FLAG_CLIPPED;
            e.flags &= !MOD_LINEART_EDGE_FLAG_ALL_TYPE;
        }
    }
    ld.pending_edges.array.retain(|&ei| {
        ld.edges[ei].flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE != 0
    });
    ld.pending_edges.next = ld.pending_edges.array.len() as i32;
}

// --------------------------------------------------------- view / tiles

pub fn lineart_main_get_view_vector(ld: &mut LineartData) {
    // Third row of the view matrix points from camera into the scene.
    let v = [ld.conf.view[0][2], ld.conf.view[1][2], ld.conf.view[2][2]];
    let n = normalize3(v);
    ld.conf.view_vector = if dot3(n, n) > 0.5 { n } else { [0.0, 0.0, -1.0] };
}

pub fn lineart_main_bounding_area_make_initial(ld: &mut LineartData) {
    let rows = LRT_BA_ROWS;
    let aspect = if ld.h > 0 {
        ld.w as f64 / ld.h as f64
    } else {
        1.0
    };
    let cols = ((rows as f64 * aspect).round() as usize).max(1);
    ld.tile_count_x = cols;
    ld.tile_count_y = rows;
    ld.recursive_level = if ld.conf.cam_is_persp {
        LRT_TILE_RECURSIVE_PERSPECTIVE
    } else {
        LRT_TILE_RECURSIVE_ORTHO
    };
    ld.bounding_areas.clear();
    ld.initial_tiles.clear();
    let extent = 1.0 + ld.conf.overscan as f64;
    for row in 0..rows {
        for col in 0..cols {
            let l = -extent + 2.0 * extent * col as f64 / cols as f64;
            let r = -extent + 2.0 * extent * (col + 1) as f64 / cols as f64;
            let b = -extent + 2.0 * extent * row as f64 / rows as f64;
            let u = -extent + 2.0 * extent * (row + 1) as f64 / rows as f64;
            ld.initial_tiles.push(ld.bounding_areas.len());
            ld.bounding_areas.push(BoundingArea {
                l,
                r,
                u,
                b,
                cx: (l + r) * 0.5,
                cy: (b + u) * 0.5,
                child: NULL_INDEX,
                ..Default::default()
            });
        }
    }
}

/// Connect neighbouring tiles (left/right/up/down lists).
pub fn lineart_main_bounding_areas_connect_post(ld: &mut LineartData) {
    let (cols, rows) = (ld.tile_count_x, ld.tile_count_y);
    for row in 0..rows {
        for col in 0..cols {
            let idx = ld.initial_tiles[row * cols + col];
            let mut lp = Vec::new();
            let mut rp = Vec::new();
            let mut up = Vec::new();
            let mut bp = Vec::new();
            if col > 0 {
                lp.push(ld.initial_tiles[row * cols + col - 1]);
            }
            if col + 1 < cols {
                rp.push(ld.initial_tiles[row * cols + col + 1]);
            }
            if row > 0 {
                bp.push(ld.initial_tiles[(row - 1) * cols + col]);
            }
            if row + 1 < rows {
                up.push(ld.initial_tiles[(row + 1) * cols + col]);
            }
            let ba = &mut ld.bounding_areas[idx];
            ba.lp = lp;
            ba.rp = rp;
            ba.up = up;
            ba.bp = bp;
        }
    }
}

fn segment_intersects_area(a: [f64; 2], b: [f64; 2], ba: &BoundingArea) -> bool {
    // Bounding-box overlap is the conservative tile test.
    let min_x = a[0].min(b[0]);
    let max_x = a[0].max(b[0]);
    let min_y = a[1].min(b[1]);
    let max_y = a[1].max(b[1]);
    min_x <= ba.r && max_x >= ba.l && min_y <= ba.u && max_y >= ba.b
}

pub fn lineart_bounding_area_link_triangle(ld: &mut LineartData, tri_idx: usize) {
    let tri = ld.triangles[tri_idx].clone();
    let pts: Vec<[f64; 2]> = tri
        .v
        .iter()
        .map(|&v| [ld.verts[v].fbcoord[0], ld.verts[v].fbcoord[1]])
        .collect();
    for ba_idx in ld.initial_tiles.clone() {
        let ba = &ld.bounding_areas[ba_idx];
        let overlaps = (0..3).any(|i| segment_intersects_area(pts[i], pts[(i + 1) % 3], ba))
            || lineart_point_inside_triangle(
                [ba.cx, ba.cy],
                [pts[0], pts[1], pts[2]],
            );
        if overlaps {
            ld.bounding_areas[ba_idx].linked_triangles.push(tri_idx);
        }
    }
}

pub fn lineart_bounding_area_link_edge(ld: &mut LineartData, edge_idx: usize) {
    let e = ld.edges[edge_idx].clone();
    let a = [ld.verts[e.v1].fbcoord[0], ld.verts[e.v1].fbcoord[1]];
    let b = [ld.verts[e.v2].fbcoord[0], ld.verts[e.v2].fbcoord[1]];
    for ba_idx in ld.initial_tiles.clone() {
        if segment_intersects_area(a, b, &ld.bounding_areas[ba_idx]) {
            ld.bounding_areas[ba_idx].linked_lines.push(edge_idx);
        }
    }
}

pub fn lineart_main_link_lines(ld: &mut LineartData) {
    for ba in &mut ld.bounding_areas {
        ba.linked_lines.clear();
    }
    for &ei in &ld.pending_edges.active().to_vec() {
        lineart_bounding_area_link_edge(ld, ei);
    }
}

pub fn lineart_main_clear_linked_edges(ld: &mut LineartData) {
    for ba in &mut ld.bounding_areas {
        ba.linked_lines.clear();
        ba.linked_triangles.clear();
    }
}

pub fn mod_lineart_get_parent_bounding_area(ld: &LineartData, x: f64, y: f64) -> Option<usize> {
    ld.initial_tiles.iter().copied().find(|&i| {
        let ba = &ld.bounding_areas[i];
        x >= ba.l && x <= ba.r && y >= ba.b && y <= ba.u
    })
}

pub fn mod_lineart_get_bounding_area(ld: &LineartData, x: f64, y: f64) -> Option<usize> {
    // Leaves are the initial tiles in this implementation (no splitting
    // below the initial grid; splitting only affects performance).
    mod_lineart_get_parent_bounding_area(ld, x, y)
        .or_else(|| ld.initial_tiles.first().copied())
}

/// Marching helper: next tile along the segment, or None at the end.
pub fn lineart_bounding_area_next(
    ld: &LineartData,
    _area: usize,
    fb1: [f64; 2],
    fb2: [f64; 2],
    x: f64,
    y: f64,
) -> Option<(usize, f64, f64)> {
    let dx = fb2[0] - fb1[0];
    let dy = fb2[1] - fb1[1];
    let t = if dx.abs() > dy.abs() {
        if dx.abs() < 1e-30 {
            return None;
        }
        (x - fb1[0]) / dx
    } else {
        if dy.abs() < 1e-30 {
            return None;
        }
        (y - fb1[1]) / dy
    };
    let next_t = t + 0.01;
    if next_t >= 1.0 {
        return None;
    }
    let nx = fb1[0] + dx * next_t;
    let ny = fb1[1] + dy * next_t;
    mod_lineart_get_bounding_area(ld, nx, ny).map(|a| (a, nx, ny))
}

pub fn lineart_edge_first_bounding_area(
    ld: &LineartData,
    fb1: [f64; 2],
    _fb2: [f64; 2],
) -> Option<usize> {
    mod_lineart_get_bounding_area(ld, fb1[0], fb1[1])
}

// ------------------------------------------------------------ occlusion

fn tri_fb(ld: &LineartData, tri: &LineartTriangle) -> [[f64; 4]; 3] {
    [
        ld.verts[tri.v[0]].fbcoord,
        ld.verts[tri.v[1]].fbcoord,
        ld.verts[tri.v[2]].fbcoord,
    ]
}

/// Image-space occlusion of one edge by one triangle: returns the ratio
/// interval of the edge covered by the triangle at a closer depth.
pub fn lineart_triangle_edge_image_space_occlusion(
    ld: &LineartData,
    tri: &LineartTriangle,
    edge: &LineartEdge,
) -> Option<(f64, f64)> {
    let t = tri_fb(ld, tri);
    let tri2 = [[t[0][0], t[0][1]], [t[1][0], t[1][1]], [t[2][0], t[2][1]]];
    let a = ld.verts[edge.v1].fbcoord;
    let b = ld.verts[edge.v2].fbcoord;
    // Sample the covered interval via segment/triangle-edge crossings
    // plus endpoint containment.
    let mut ratios: Vec<f64> = Vec::new();
    if lineart_point_inside_triangle([a[0], a[1]], tri2) {
        ratios.push(0.0);
    }
    if lineart_point_inside_triangle([b[0], b[1]], tri2) {
        ratios.push(1.0);
    }
    for i in 0..3 {
        if let Some(r) = seg_seg_ratio(
            [a[0], a[1]],
            [b[0], b[1]],
            tri2[i],
            tri2[(i + 1) % 3],
        ) {
            ratios.push(r);
        }
    }
    if ratios.len() < 2 {
        return None;
    }
    ratios.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let (start, end) = (ratios[0], ratios[ratios.len() - 1]);
    if end - start < 1e-12 {
        return None;
    }
    // Depth test at the interval midpoint: triangle must be in front
    // (smaller view depth in this convention) than the edge.
    let mid = (start + end) * 0.5;
    let p = [
        a[0] + (b[0] - a[0]) * mid,
        a[1] + (b[1] - a[1]) * mid,
    ];
    let edge_z = a[2] + (b[2] - a[2]) * mid;
    let tri_z = barycentric_z(p, t)?;
    if tri_z < edge_z - DBL_TRIANGLE_LIM {
        Some((start, end))
    } else {
        None
    }
}

fn barycentric_z(p: [f64; 2], t: [[f64; 4]; 3]) -> Option<f64> {
    let v0 = [t[1][0] - t[0][0], t[1][1] - t[0][1]];
    let v1 = [t[2][0] - t[0][0], t[2][1] - t[0][1]];
    let v2 = [p[0] - t[0][0], p[1] - t[0][1]];
    let denom = v0[0] * v1[1] - v1[0] * v0[1];
    if denom.abs() < 1e-30 {
        return None;
    }
    let u = (v2[0] * v1[1] - v1[0] * v2[1]) / denom;
    let w = (v0[0] * v2[1] - v2[0] * v0[1]) / denom;
    Some(t[0][2] + u * (t[1][2] - t[0][2]) + w * (t[2][2] - t[0][2]))
}

pub fn seg_seg_ratio(a1: [f64; 2], a2: [f64; 2], b1: [f64; 2], b2: [f64; 2]) -> Option<f64> {
    let d1 = [a2[0] - a1[0], a2[1] - a1[1]];
    let d2 = [b2[0] - b1[0], b2[1] - b1[1]];
    let div = d1[0] * d2[1] - d1[1] * d2[0];
    if div.abs() < 1e-30 {
        return None;
    }
    let t = ((b1[0] - a1[0]) * d2[1] - (b1[1] - a1[1]) * d2[0]) / div;
    let u = ((b1[0] - a1[0]) * d1[1] - (b1[1] - a1[1]) * d1[0]) / div;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(t)
    } else {
        None
    }
}

pub fn lineart_edge_from_triangle(
    tri: &LineartTriangle,
    edge: &LineartEdge,
    allow_overlapping_edges: bool,
) -> bool {
    let shared = tri.v.contains(&edge.v1) as u32 + tri.v.contains(&edge.v2) as u32;
    if allow_overlapping_edges {
        shared >= 1
    } else {
        shared == 2
    }
}

/// Occlude one line against triangles in its tiles.
pub fn lineart_occlusion_single_line(ld: &mut LineartData, edge_idx: usize) {
    let edge = ld.edges[edge_idx].clone();
    let a = [ld.verts[edge.v1].fbcoord[0], ld.verts[edge.v1].fbcoord[1]];
    let b = [ld.verts[edge.v2].fbcoord[0], ld.verts[edge.v2].fbcoord[1]];
    let mut candidate_tris: Vec<usize> = Vec::new();
    for &ba_idx in &ld.initial_tiles {
        if segment_intersects_area(a, b, &ld.bounding_areas[ba_idx]) {
            candidate_tris.extend(ld.bounding_areas[ba_idx].linked_triangles.iter().copied());
        }
    }
    candidate_tris.sort_unstable();
    candidate_tris.dedup();
    if candidate_tris.is_empty() {
        candidate_tris = (0..ld.triangles.len()).collect();
    }
    for ti in candidate_tris {
        let tri = ld.triangles[ti].clone();
        if tri.flags & LRT_CULL_DISCARD != 0 {
            continue;
        }
        if lineart_edge_from_triangle(&tri, &edge, ld.conf.allow_overlapping_edges) {
            continue;
        }
        if ld.conf.use_back_face_culling && dot3(tri.gn, ld.conf.view_vector) < 0.0 {
            continue;
        }
        if let Some((start, end)) =
            lineart_triangle_edge_image_space_occlusion(ld, &tri, &edge)
        {
            let occ = (tri.mat_occlusion + 1).min(ld.conf.max_occlusion_level.max(0) as u8);
            lineart_edge_cut(
                ld,
                edge_idx,
                start,
                end,
                tri.material_mask_bits,
                occ,
                0,
            );
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderTaskInfo {
    pub thread_id: i32,
    pub edge_start: usize,
    pub edge_count: usize,
}

/// Partition pending edges into per-thread tasks of LRT_THREAD_EDGE_COUNT.
pub fn lineart_occlusion_make_task_info(ld: &LineartData) -> Vec<RenderTaskInfo> {
    let total = ld.pending_edges.active().len();
    let mut tasks = Vec::new();
    let mut start = 0;
    let mut thread_id = 0;
    while start < total {
        let count = LRT_THREAD_EDGE_COUNT.min(total - start);
        tasks.push(RenderTaskInfo { thread_id, edge_start: start, edge_count: count });
        start += count;
        thread_id += 1;
    }
    tasks
}

pub fn lineart_occlusion_worker(ld: &mut LineartData, task: &RenderTaskInfo) {
    let edges: Vec<usize> = ld.pending_edges.active()
        [task.edge_start..task.edge_start + task.edge_count]
        .to_vec();
    for ei in edges {
        lineart_occlusion_single_line(ld, ei);
    }
}

pub fn lineart_main_occlusion_begin(ld: &mut LineartData) {
    // Link triangles into tiles first.
    for ba in &mut ld.bounding_areas {
        ba.linked_triangles.clear();
    }
    for ti in 0..ld.triangles.len() {
        lineart_bounding_area_link_triangle(ld, ti);
    }
    let tasks = lineart_occlusion_make_task_info(ld);
    ld.scheduled_count = tasks.len() as i32;
    for task in &tasks {
        lineart_occlusion_worker(ld, task);
    }
}

// ---------------------------------------------------------- intersections

#[derive(Clone, Debug, Default)]
pub struct LineartIsecSingle {
    pub tri1: usize,
    pub tri2: usize,
    pub p1: [f64; 3],
    pub p2: [f64; 3],
}

#[derive(Clone, Debug, Default)]
pub struct LineartIsecThread {
    pub thread_id: i32,
    pub results: Vec<LineartIsecSingle>,
    pub scheduled: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LineartIsecData {
    pub threads: Vec<LineartIsecThread>,
}

pub fn lineart_triangle_share_edge(a: &LineartTriangle, b: &LineartTriangle) -> bool {
    a.v.iter().filter(|v| b.v.contains(v)).count() >= 2
}

pub fn lineart_triangle_share_point(
    a: &LineartTriangle,
    b: &LineartTriangle,
) -> Option<usize> {
    a.v.iter().copied().find(|v| b.v.contains(v))
}

/// One edge against one triangle (upstream
/// `lineart_triangle_2v_intersection_math`): the point where the edge
/// crosses the triangle's plane, if that point lies inside the triangle.
/// Edges on one side of the plane, or lying in it, do not count.
fn lineart_triangle_2v_intersection_math(
    p: [f64; 3],
    q: [f64; 3],
    tri: [[f64; 3]; 3],
    gn: [f64; 3],
) -> Option<[f64; 3]> {
    let dp = dot3(sub3(p, tri[0]), gn);
    let dq = dot3(sub3(q, tri[0]), gn);
    if dp * dq > 0.0 || (dp == 0.0 && dq == 0.0) {
        return None;
    }
    let t = dp.abs() / (dp.abs() + dq.abs());
    let hit = [
        p[0] + (q[0] - p[0]) * t,
        p[1] + (q[1] - p[1]) * t,
        p[2] + (q[2] - p[2]) * t,
    ];
    if lineart_point_inside_triangle3d(hit, tri) {
        Some(hit)
    } else {
        None
    }
}

/// Triangle-triangle intersection segment, mirroring upstream
/// `lineart_triangle_intersect_math`: all six edges are tested (the three
/// edges of `ta` against `tb`, then the three edges of `tb` against
/// `ta`), because each endpoint of the segment may come from either
/// triangle -- testing one direction only can yield a single point for
/// genuinely crossing triangles. The first two distinct hits form the
/// segment. Triangles sharing a vertex start from that vertex and test
/// only the opposite edge of each triangle.
pub fn lineart_triangle_intersect_math(
    ld: &LineartData,
    ta: &LineartTriangle,
    tb: &LineartTriangle,
) -> Option<([f64; 3], [f64; 3])> {
    let pa: Vec<[f64; 3]> = ta.v.iter().map(|&v| ld.verts[v].gloc).collect();
    let pb: Vec<[f64; 3]> = tb.v.iter().map(|&v| ld.verts[v].gloc).collect();
    let tri_a = [pa[0], pa[1], pa[2]];
    let tri_b = [pb[0], pb[1], pb[2]];

    if let Some(shared) = lineart_triangle_share_point(ta, tb) {
        let others = |t: &LineartTriangle, pts: &[[f64; 3]]| {
            let rest: Vec<[f64; 3]> = t
                .v
                .iter()
                .zip(pts.iter())
                .filter(|(&v, _)| v != shared)
                .map(|(_, &p)| p)
                .collect();
            (rest[0], rest[1])
        };
        let (a1, a2) = others(ta, &pa);
        let (b1, b2) = others(tb, &pb);
        let start = ld.verts[shared].gloc;
        if let Some(hit) = lineart_triangle_2v_intersection_math(a1, a2, tri_b, tb.gn) {
            return Some((start, hit));
        }
        if let Some(hit) = lineart_triangle_2v_intersection_math(b1, b2, tri_a, ta.gn) {
            return Some((start, hit));
        }
        return None;
    }

    let mut points: Vec<[f64; 3]> = Vec::new();
    let mut collect = |hit: Option<[f64; 3]>| {
        if let Some(hit) = hit {
            // Upstream rejects a repeat of the point already found.
            let duplicate = points.iter().any(|p| {
                (p[0] - hit[0]).abs() <= DBL_EDGE_LIM
                    && (p[1] - hit[1]).abs() <= DBL_EDGE_LIM
                    && (p[2] - hit[2]).abs() <= DBL_EDGE_LIM
            });
            if !duplicate {
                points.push(hit);
            }
        }
    };
    for i in 0..3 {
        collect(lineart_triangle_2v_intersection_math(
            pa[i],
            pa[(i + 1) % 3],
            tri_b,
            tb.gn,
        ));
        if points.len() == 2 {
            return Some((points[0], points[1]));
        }
    }
    for i in 0..3 {
        collect(lineart_triangle_2v_intersection_math(
            pb[i],
            pb[(i + 1) % 3],
            tri_a,
            ta.gn,
        ));
        if points.len() == 2 {
            return Some((points[0], points[1]));
        }
    }
    None
}

pub fn lineart_init_isec_thread(thread_count: usize) -> LineartIsecData {
    LineartIsecData {
        threads: (0..thread_count.max(1))
            .map(|i| LineartIsecThread { thread_id: i as i32, ..Default::default() })
            .collect(),
    }
}

/// Intersect one triangle against others sharing its tiles.
pub fn lineart_triangle_intersect_in_bounding_area(
    ld: &LineartData,
    tri_idx: usize,
    results: &mut Vec<LineartIsecSingle>,
) {
    let tri = &ld.triangles[tri_idx];
    if tri.flags & (LRT_CULL_DISCARD | LRT_TRIANGLE_NO_INTERSECTION) != 0 {
        return;
    }
    for (other_idx, other) in ld.triangles.iter().enumerate() {
        if other_idx <= tri_idx {
            continue;
        }
        if other.flags & (LRT_CULL_DISCARD | LRT_TRIANGLE_NO_INTERSECTION) != 0 {
            continue;
        }
        if lineart_triangle_share_edge(tri, other) {
            continue;
        }
        // Intersection mask gate: both zero means always test.
        if tri.intersection_mask != 0
            && other.intersection_mask != 0
            && tri.intersection_mask & other.intersection_mask == 0
        {
            continue;
        }
        let seg = lineart_triangle_intersect_math(ld, tri, other)
            .or_else(|| lineart_triangle_intersect_math(ld, other, tri));
        if let Some((p1, p2)) = seg {
            let d = sub3(p2, p1);
            if dot3(d, d) > DBL_EDGE_LIM {
                results.push(LineartIsecSingle {
                    tri1: tri_idx,
                    tri2: other_idx,
                    p1,
                    p2,
                });
            }
        }
    }
}

pub fn lineart_create_edges_from_isec_data(ld: &mut LineartData, data: &LineartIsecData) {
    for thread in &data.threads {
        for isec in &thread.results {
            let (t1, t2) = (ld.triangles[isec.tri1].clone(), ld.triangles[isec.tri2].clone());
            let make_vert = |ld: &mut LineartData, p: [f64; 3]| {
                // Project with the view-projection matrix.
                let fb = apply_mat4(ld.conf.view_projection, p);
                ld.verts.push(LineartVert { gloc: p, fbcoord: fb, index: -1 });
                ld.verts.len() - 1
            };
            let v1 = make_vert(ld, isec.p1);
            let v2 = make_vert(ld, isec.p2);
            let edge_idx = ld.edges.len();
            ld.edges.push(LineartEdge {
                v1,
                v2,
                t1: isec.tri1,
                t2: isec.tri2,
                segments: vec![LineartEdgeSegment::default()],
                flags: MOD_LINEART_EDGE_FLAG_INTERSECTION,
                intersection_mask: t1.intersection_mask | t2.intersection_mask,
                edge_identifier: ((t1.target_reference as u64) << 32)
                    | t2.target_reference as u64,
                target_reference: 0,
                object_ref: NULL_INDEX,
                min_occ: 0,
            });
            lineart_add_edge_to_array(&mut ld.pending_edges, edge_idx);
        }
    }
}

/// Add triangles stage: compute all intersection lines.
pub fn lineart_main_add_triangles(ld: &mut LineartData) {
    if !ld.conf.use_intersections {
        return;
    }
    let mut data = lineart_init_isec_thread(ld.thread_count.max(1) as usize);
    let mut results = Vec::new();
    for ti in 0..ld.triangles.len() {
        lineart_triangle_intersect_in_bounding_area(ld, ti, &mut results);
    }
    data.threads[0].results = results;
    lineart_create_edges_from_isec_data(ld, &data);
}

pub fn lineart_count_intersection_segment_count(ld: &LineartData) -> usize {
    ld.edges
        .iter()
        .filter(|e| e.flags & MOD_LINEART_EDGE_FLAG_INTERSECTION != 0)
        .count()
}

// ------------------------------------------------------------ lifecycle

#[derive(Clone, Debug, Default)]
pub struct LineartCache {
    pub chains_count: usize,
    pub all_enabled_edge_types: u16,
    pub shadow_elns: Vec<usize>,
}

pub fn mod_lineart_init_cache() -> LineartCache {
    LineartCache::default()
}

pub fn mod_lineart_clear_cache(cache: &mut Option<LineartCache>) {
    *cache = None;
}

pub fn lineart_destroy_render_data_keep_init(ld: &mut LineartData) {
    ld.verts.clear();
    ld.edges.clear();
    ld.triangles.clear();
    ld.pending_edges = PendingEdges::default();
    ld.wasted_cuts.clear();
    for ba in &mut ld.bounding_areas {
        ba.linked_lines.clear();
        ba.linked_triangles.clear();
    }
}

pub fn lineart_triangle_size_get(thread_count: i32) -> usize {
    // Base triangle plus one testing-edge slot per thread.
    std::mem::size_of::<LineartTriangle>() + (thread_count.max(1) as usize) * 8
}

#[derive(Clone, Debug, Default)]
pub struct LineartChainWriteInfo {
    pub chain_index: usize,
    pub point_count: usize,
    pub level: u8,
}

/// Full feature-line computation over already-loaded meshes.
/// Returns true when any feature edge was produced.
pub fn mod_lineart_compute_feature_lines(ld: &mut LineartData, meshes: &[MeshInput]) -> bool {
    lineart_main_get_view_vector(ld);
    lineart_main_load_geometries(ld, meshes);
    lineart_main_cull_triangles(ld, false);
    lineart_main_cull_triangles(ld, true);
    lineart_main_perspective_division(ld);
    lineart_main_add_triangles(ld);
    lineart_main_discard_out_of_frame_edges(ld);
    lineart_main_bounding_area_make_initial(ld);
    lineart_main_bounding_areas_connect_post(ld);
    lineart_main_link_lines(ld);
    lineart_main_occlusion_begin(ld);
    lineart_main_free_adjacent_data(ld);
    !ld.pending_edges.active().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_mesh() -> MeshInput {
        // Two triangles forming a quad facing +Z, plus a loose edge.
        MeshInput {
            positions: vec![
                [-0.5, -0.5, 0.0],
                [0.5, -0.5, 0.0],
                [0.5, 0.5, 0.0],
                [-0.5, 0.5, 0.0],
                [0.0, 0.0, 1.0],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            face_materials: vec![0, 0],
            edges: vec![[0, 4]],
            model_view_proj: identity4(),
            object_ref: 0,
            obindex: 1,
            ..Default::default()
        }
    }

    #[test]
    fn edge_cut_splits_and_merges() {
        let mut ld = LineartData::default();
        ld.edges.push(LineartEdge {
            segments: vec![LineartEdgeSegment::default()],
            ..Default::default()
        });
        lineart_edge_cut(&mut ld, 0, 0.25, 0.75, 0, 1, 0);
        let segs = &ld.edges[0].segments;
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[1].occlusion, 1);
        assert_eq!(ld.edges[0].min_occ, 0);
    }

    #[test]
    fn point_triangle_relation() {
        let tri = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert_eq!(lineart_point_triangle_relation([0.1, 0.1], tri), LineartPointTri::Inside);
        assert_eq!(lineart_point_triangle_relation([0.9, 0.9], tri), LineartPointTri::Outside);
        assert_eq!(lineart_point_triangle_relation([0.5, 0.0], tri), LineartPointTri::OnEdge);
    }

    #[test]
    fn load_identifies_boundary_and_loose() {
        let mut ld = LineartData::default();
        ld.conf.edge_types = 0x01ff;
        lineart_geometry_object_load(&mut ld, &cube_mesh());
        assert!(ld.edges.iter().any(|e| e.flags & MOD_LINEART_EDGE_FLAG_CONTOUR != 0));
        assert!(ld.edges.iter().any(|e| e.flags & MOD_LINEART_EDGE_FLAG_LOOSE != 0));
    }

    #[test]
    fn compute_pipeline_runs() {
        let mut ld = LineartData { w: 100, h: 100, ..Default::default() };
        ld.conf.edge_types = 0x01ff;
        ld.conf.near_clip = -10.0;
        ld.conf.far_clip = 10.0;
        assert!(mod_lineart_compute_feature_lines(&mut ld, &[cube_mesh()]));
        assert!(!ld.bounding_areas.is_empty());
    }

    #[test]
    fn intersecting_triangles_make_edge() {
        let mut ld = LineartData::default();
        ld.conf.view_projection = identity4();
        // Two crossing triangles.
        let a = MeshInput {
            positions: vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            model_view_proj: identity4(),
            ..Default::default()
        };
        let b = MeshInput {
            positions: vec![[0.0, -1.0, -0.5], [0.0, 1.0, -0.5], [0.0, 0.0, 0.5]],
            triangles: vec![[0, 1, 2]],
            model_view_proj: identity4(),
            object_ref: 1,
            obindex: 2,
            ..Default::default()
        };
        lineart_main_load_geometries(&mut ld, &[a, b]);
        lineart_main_add_triangles(&mut ld);
        assert!(lineart_count_intersection_segment_count(&ld) >= 1);
    }

    #[test]
    fn task_partitioning() {
        let mut ld = LineartData::default();
        for i in 0..2500 {
            lineart_add_edge_to_array(&mut ld.pending_edges, i);
        }
        let tasks = lineart_occlusion_make_task_info(&ld);
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[2].edge_count, 500);
    }
}
