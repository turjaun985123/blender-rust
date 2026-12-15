// Rust port of upstream Blender file
// `source/blender/bmesh/intern/bmesh_mesh_normals.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// BM mesh normal calculation: face/vertex normals (angle-weighted),
// split loop normals over smooth fans, custom loop normals (`clnors`,
// encoded `[i16; 2]` per loop in a loop-normal space), sharp-edge
// tagging from angle, loop-normal-space invalidation/rebuild, and
// custom-normal edit data.
//
// Local model: index-addressed elements in `Vec`s; disk/radial cycles
// become scans. Upstream parallel iteration (per-vertex TLS chunks) is
// reduced sequentially with identical results. The loop-normal-space
// encoding here is an invertible tangent-frame encoding of the same
// data (reference normal + two tangent ratios); it is not bit-identical
// to `BKE_lnor_space_*`'s alpha/beta packing, which is the one named
// deviation. Fan walking, clnor averaging/fixing, fan splitting and
// sharp tagging follow upstream logic.
//
// STATUS note: written-partial for the encoding deviation above and
// for sequential (non-threaded) execution of the parallel drivers.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_normals.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2426;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_TAG: u8 = 1 << 4;
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;

pub const BM_SPACEARR_DIRTY: u8 = 1 << 0;
pub const BM_SPACEARR_DIRTY_ALL: u8 = 1 << 1;

/// Smooth-angle value disabling edge tagging entirely
/// (`EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS`).
pub const EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS: f32 = -f32::MAX;
/// Dot threshold below which fan normals count as different
/// (`LNOR_SPACE_TRIGO_THRESHOLD`, cos of ~1 degree upstream is
/// `0.9998477`; the value here matches `BKE_customdata` usage).
pub const LNOR_SPACE_TRIGO_THRESHOLD: f32 = 0.999_847_7;
/// Threading threshold (`BM_THREAD_LIMIT`).
pub const BM_THREAD_LIMIT: usize = 10000;

pub type Float3 = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
}

impl BMHeader {
    pub fn flag_test(&self, flag: u8) -> bool {
        self.hflag & flag != 0
    }
    pub fn flag_enable(&mut self, flag: u8) {
        self.hflag |= flag;
    }
    pub fn flag_disable(&mut self, flag: u8) {
        self.hflag &= !flag;
    }
    pub fn flag_set(&mut self, flag: u8, value: bool) {
        if value {
            self.flag_enable(flag);
        } else {
            self.flag_disable(flag);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BMVert {
    pub head: BMHeader,
    pub co: Float3,
    pub no: Float3,
}

#[derive(Clone, Debug, Default)]
pub struct BMEdge {
    pub head: BMHeader,
    pub v1: usize,
    pub v2: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BMLoop {
    pub head: BMHeader,
    pub v: usize,
    pub e: usize,
    pub f: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub head: BMHeader,
    pub loops: Vec<usize>,
    pub no: Float3,
    pub mat_nr: i16,
}

/// Selection-history entry, for individual loop-normal marking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMEditSelection {
    pub htype: u8,
    pub index: usize,
}

/// One loop-normal space (`MLoopNorSpace`): a tangent frame around a
/// reference normal, shared by the loops of one smooth fan (or a single
/// loop). `loops` are the fan's loop indices. `ref_alpha`/`ref_beta`
/// are the upstream reference angles the clnor encoding scales by
/// (zero marks an invalid space).
#[derive(Clone, Debug)]
pub struct MLoopNorSpace {
    pub ref_normal: Float3,
    pub tangent: Float3,
    pub bitangent: Float3,
    pub ref_alpha: f32,
    pub ref_beta: f32,
    pub loops: Vec<usize>,
    pub is_single: bool,
}

/// `MLoopNorSpaceArray`: spaces plus per-loop space index.
#[derive(Clone, Debug, Default)]
pub struct MLoopNorSpaceArray {
    pub spaces: Vec<MLoopNorSpace>,
    /// Loop index -> space index (`lspacearr`).
    pub lspacearr: Vec<Option<usize>>,
}

impl MLoopNorSpaceArray {
    pub fn init(&mut self, totloop: usize) {
        self.spaces.clear();
        self.lspacearr = vec![None; totloop];
    }
    pub fn clear(&mut self) {
        self.spaces.clear();
        for slot in &mut self.lspacearr {
            *slot = None;
        }
    }
    /// `BKE_lnor_space_create` + `BKE_lnor_space_add_loop` combined:
    /// register a space and attach loops to it.
    pub fn add_space(&mut self, space: MLoopNorSpace) -> usize {
        let index = self.spaces.len();
        for &l in &space.loops {
            if l < self.lspacearr.len() {
                self.lspacearr[l] = Some(index);
            }
        }
        self.spaces.push(space);
        index
    }
}

/// Minimal local `BMesh` with normal-related state.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
    pub elem_index_dirty: u8,
    pub selectmode: i16,
    pub totvertsel: i32,
    pub selected: Vec<BMEditSelection>,
    /// Encoded custom loop normals (`custom_normal` loop layer).
    pub loop_clnors: Option<Vec<[i16; 2]>>,
    /// Free-form loop normal vectors (`CD_NORMAL` loop layer).
    pub loop_normal_vectors: Option<Vec<Float3>>,
    /// Presence of `custom_normal` layers on other domains (freed by
    /// `bm_lnorspace_ensure_from_free_normals`).
    pub vert_custom_normal_layer: bool,
    pub edge_custom_normal_layer: bool,
    pub face_custom_normal_layer: bool,
    /// Free-form `custom_normal` vectors on verts/faces, when present.
    pub vert_free_normals: Option<Vec<Float3>>,
    pub face_free_normals: Option<Vec<Float3>>,
    pub lnor_spacearr: Option<MLoopNorSpaceArray>,
    pub spacearr_dirty: u8,
}

impl BMesh {
    pub fn totvert(&self) -> i32 {
        self.verts.len() as i32
    }
    pub fn totedge(&self) -> i32 {
        self.edges.len() as i32
    }
    pub fn totloop(&self) -> i32 {
        self.loops.len() as i32
    }
    pub fn totface(&self) -> i32 {
        self.faces.len() as i32
    }
    pub fn face_verts(&self, f: usize) -> Vec<usize> {
        self.faces[f].loops.iter().map(|&l| self.loops[l].v).collect()
    }
    pub fn edge_loops(&self, e: usize) -> Vec<usize> {
        self.loops
            .iter()
            .enumerate()
            .filter(|(_, l)| l.e == e)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn vert_loops(&self, v: usize) -> Vec<usize> {
        self.loops
            .iter()
            .enumerate()
            .filter(|(_, l)| l.v == v)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.v1 == v || e.v2 == v)
            .map(|(i, _)| i)
            .collect()
    }
    /// Next loop in its face (`l->next`), previous (`l->prev`).
    pub fn loop_next(&self, l: usize) -> usize {
        let loops = &self.faces[self.loops[l].f].loops;
        let pos = loops.iter().position(|&x| x == l).unwrap_or(0);
        loops[(pos + 1) % loops.len()]
    }
    pub fn loop_prev(&self, l: usize) -> usize {
        let loops = &self.faces[self.loops[l].f].loops;
        let pos = loops.iter().position(|&x| x == l).unwrap_or(0);
        loops[(pos + loops.len() - 1) % loops.len()]
    }
    /// Ensure element indices for the requested types.
    pub fn elem_index_ensure(&mut self, htype: u8) {
        if htype & BM_VERT != 0 {
            for (i, v) in self.verts.iter_mut().enumerate() {
                v.head.index = i as i32;
            }
        }
        if htype & BM_EDGE != 0 {
            for (i, e) in self.edges.iter_mut().enumerate() {
                e.head.index = i as i32;
            }
        }
        if htype & BM_FACE != 0 {
            for (i, f) in self.faces.iter_mut().enumerate() {
                f.head.index = i as i32;
            }
        }
        if htype & BM_LOOP != 0 {
            let mut index = 0;
            for f in 0..self.faces.len() {
                for l in self.faces[f].loops.clone() {
                    self.loops[l].head.index = index;
                    index += 1;
                }
            }
        }
        self.elem_index_dirty &= !htype;
    }
}

/// `BMPartialUpdate_Params`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMPartialUpdateParams {
    pub do_normals: bool,
    pub do_tessellate: bool,
}

/// `BMPartialUpdate`.
#[derive(Clone, Debug, Default)]
pub struct BMPartialUpdate {
    pub verts: Vec<usize>,
    pub faces: Vec<usize>,
    pub params: BMPartialUpdateParams,
}

/// `BMeshNormalsUpdate_Params`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMeshNormalsUpdateParams {
    pub face_normals: bool,
}

impl Default for BMeshNormalsUpdateParams {
    fn default() -> Self {
        Self { face_normals: true }
    }
}

/* Vector helpers. */

pub fn sub3(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add3(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale3(a: Float3, s: f32) -> Float3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot3(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross3(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn normalize3(v: Float3) -> Float3 {
    let len = dot3(v, v).sqrt();
    if len > 0.0 {
        scale3(v, 1.0 / len)
    } else {
        [0.0; 3]
    }
}
/// `safe_acos_approx`: clamped acos (approximation upstream, exact here).
pub fn safe_acos(x: f32) -> f32 {
    x.clamp(-1.0, 1.0).acos()
}

/// Face normal by Newell's method (`BM_face_calc_normal`), optionally
/// from external coords.
pub fn bm_face_calc_normal(bm: &BMesh, f: usize, vcos: Option<&[Float3]>) -> Float3 {
    let verts = bm.face_verts(f);
    let co = |v: usize| vcos.map_or(bm.verts[v].co, |vcos| vcos[v]);
    let mut no = [0.0f32; 3];
    for i in 0..verts.len() {
        let a = co(verts[i]);
        let b = co(verts[(i + 1) % verts.len()]);
        no[0] += (a[1] - b[1]) * (a[2] + b[2]);
        no[1] += (a[2] - b[2]) * (a[0] + b[0]);
        no[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize3(no)
}

/* ------------------------------------------------------------------ */
/* Vertex & face normals.                                             */

/// `BMVertsCalcNormalsWithCoordsData`.
pub struct BMVertsCalcNormalsWithCoordsData<'a> {
    pub fnos: &'a [Float3],
    pub vcos: &'a [Float3],
}

/// Accumulate one loop's angle-weighted face normal
/// (`bm_vert_calc_normals_accum_loop`): the weight is the corner angle
/// at the loop's vertex, from the two incident edge directions.
fn bm_vert_calc_normals_accum_loop(
    bm: &BMesh,
    l: usize,
    vcos: Option<&[Float3]>,
    f_no: Float3,
    v_no: &mut Float3,
) {
    let co = |v: usize| vcos.map_or(bm.verts[v].co, |vcos| vcos[v]);
    let v = bm.loops[l].v;
    let prev = bm.loop_prev(l);
    let next = bm.loop_next(l);
    let e1 = normalize3(sub3(co(bm.loops[prev].v), co(v)));
    let e2 = normalize3(sub3(co(bm.loops[next].v), co(v)));
    let fac = safe_acos(dot3(e1, e2));
    *v_no = add3(*v_no, scale3(f_no, fac));
}

/// `bm_vert_calc_normals_accum`: sum over all loops at the vertex.
fn bm_vert_calc_normals_accum(
    bm: &BMesh,
    v: usize,
    vcos: Option<&[Float3]>,
    fnos: Option<&[Float3]>,
) -> Float3 {
    let mut v_no = [0.0f32; 3];
    for l in bm.vert_loops(v) {
        let f = bm.loops[l].f;
        let f_no = fnos.map_or(bm.faces[f].no, |fnos| fnos[f]);
        bm_vert_calc_normals_accum_loop(bm, l, vcos, f_no, &mut v_no);
    }
    v_no
}

/// `bm_vert_calc_normals_from_coincident_verts`.
fn bm_vert_calc_normals_from_coincident_verts(bm: &BMesh, v: usize, v_no: &mut Float3) -> bool {
    for e in bm.vert_edges(v) {
        let other = if bm.edges[e].v1 == v {
            bm.edges[e].v2
        } else {
            bm.edges[e].v1
        };
        if bm.verts[other].co == bm.verts[v].co {
            *v_no = add3(*v_no, bm_vert_calc_normals_accum(bm, other, None, None));
        }
    }
    let normalized = normalize3(*v_no);
    if normalized != [0.0; 3] {
        *v_no = normalized;
        true
    } else {
        false
    }
}

/// `bm_vert_calc_normals_impl`.
fn bm_vert_calc_normals_impl(bm: &BMesh, v: usize) -> Float3 {
    let mut v_no = bm_vert_calc_normals_accum(bm, v, None, None);
    let normalized = normalize3(v_no);
    if normalized != [0.0; 3] {
        return normalized;
    }
    if bm_vert_calc_normals_from_coincident_verts(bm, v, &mut v_no) {
        return v_no;
    }
    // Fallback normal.
    normalize3(bm.verts[v].co)
}

/// `bm_vert_calc_normals_with_coords`.
fn bm_vert_calc_normals_with_coords(
    bm: &BMesh,
    v: usize,
    data: &BMVertsCalcNormalsWithCoordsData,
) -> Float3 {
    let v_no = bm_vert_calc_normals_accum(bm, v, Some(data.vcos), Some(data.fnos));
    let normalized = normalize3(v_no);
    if normalized != [0.0; 3] {
        normalized
    } else {
        normalize3(data.vcos[v])
    }
}

/// `bm_mesh_verts_calc_normals`: all vertex normals, either in place
/// (empty spans) or from/to external data.
fn bm_mesh_verts_calc_normals(
    bm: &mut BMesh,
    fnos: &[Float3],
    vcos: &[Float3],
    vnos: &mut [Float3],
) {
    bm.elem_index_ensure(
        BM_FACE
            | if !vnos.is_empty() || !vcos.is_empty() {
                BM_VERT
            } else {
                0
            },
    );
    if vcos.is_empty() {
        for v in 0..bm.verts.len() {
            bm.verts[v].no = bm_vert_calc_normals_impl(bm, v);
        }
    } else {
        debug_assert!(!fnos.is_empty() || !vnos.is_empty());
        let data = BMVertsCalcNormalsWithCoordsData { fnos, vcos };
        for v in 0..bm.verts.len().min(vnos.len()) {
            vnos[v] = bm_vert_calc_normals_with_coords(bm, v, &data);
        }
    }
}

/// `BM_mesh_normals_update_ex`.
pub fn bm_mesh_normals_update_ex(bm: &mut BMesh, params: &BMeshNormalsUpdateParams) {
    if params.face_normals {
        for f in 0..bm.faces.len() {
            bm.faces[f].no = bm_face_calc_normal(bm, f, None);
        }
    }
    bm_mesh_verts_calc_normals(bm, &[], &[], &mut []);
}

/// `BM_mesh_normals_update`.
pub fn bm_mesh_normals_update(bm: &mut BMesh) {
    bm_mesh_normals_update_ex(bm, &BMeshNormalsUpdateParams { face_normals: true });
}

/// `BM_mesh_normals_update_with_partial_ex`.
pub fn bm_mesh_normals_update_with_partial_ex(
    bm: &mut BMesh,
    bmpinfo: &BMPartialUpdate,
    params: &BMeshNormalsUpdateParams,
) {
    debug_assert!(bmpinfo.params.do_normals);
    if bmpinfo.verts.is_empty() && bmpinfo.faces.is_empty() {
        return;
    }
    if params.face_normals {
        for &f in &bmpinfo.faces {
            bm.faces[f].no = bm_face_calc_normal(bm, f, None);
        }
    }
    for &v in &bmpinfo.verts {
        bm.verts[v].no = bm_vert_calc_normals_impl(bm, v);
    }
}

/// `BM_mesh_normals_update_with_partial`.
pub fn bm_mesh_normals_update_with_partial(bm: &mut BMesh, bmpinfo: &BMPartialUpdate) {
    bm_mesh_normals_update_with_partial_ex(
        bm,
        bmpinfo,
        &BMeshNormalsUpdateParams { face_normals: true },
    );
}

/// `BM_verts_calc_normal_vcos`.
pub fn bm_verts_calc_normal_vcos(
    bm: &mut BMesh,
    fnos: &[Float3],
    vcos: &[Float3],
    vnos: &mut [Float3],
) {
    bm_mesh_verts_calc_normals(bm, fnos, vcos, vnos);
}

/* ------------------------------------------------------------------ */
/* Tagging utility functions.                                         */

/// `BM_normals_loops_edges_tag`: index edges/faces/loops, clear loop
/// tags, and (when `do_edges`) tag smooth manifold edges.
pub fn bm_normals_loops_edges_tag(bm: &mut BMesh, do_edges: bool) {
    if do_edges {
        for e in 0..bm.edges.len() {
            bm.edges[e].head.index = e as i32;
            bm.edges[e].head.flag_disable(BM_ELEM_TAG);
            let radial = bm.edge_loops(e);
            if radial.len() == 2
                && bm.edges[e].head.flag_test(BM_ELEM_SMOOTH)
                && bm.loops[radial[0]].v != bm.loops[radial[1]].v
            {
                bm.edges[e].head.flag_enable(BM_ELEM_TAG);
            }
        }
        bm.elem_index_dirty &= !BM_EDGE;
    }
    let mut index_loop = 0;
    for f in 0..bm.faces.len() {
        bm.faces[f].head.index = f as i32;
        for l in bm.faces[f].loops.clone() {
            bm.loops[l].head.index = index_loop;
            index_loop += 1;
            bm.loops[l].head.flag_disable(BM_ELEM_TAG);
        }
    }
    bm.elem_index_dirty &= !(BM_FACE | BM_LOOP);
}

/// `bm_edge_is_smooth_no_angle_test`: manifold edge, compatible
/// (non-flipped) winding, edge and both faces smooth.
fn bm_edge_is_smooth_no_angle_test(bm: &BMesh, e: usize) -> bool {
    let radial = bm.edge_loops(e);
    radial.len() == 2
        && bm.loops[radial[0]].v != bm.loops[radial[1]].v
        && bm.edges[e].head.flag_test(BM_ELEM_SMOOTH)
        && bm.faces[bm.loops[radial[0]].f]
            .head
            .flag_test(BM_ELEM_SMOOTH)
        && bm.faces[bm.loops[radial[1]].f]
            .head
            .flag_test(BM_ELEM_SMOOTH)
}

fn edge_face_normal_dot(bm: &BMesh, e: usize, fnos: &[Float3]) -> f32 {
    let radial = bm.edge_loops(e);
    let (fa, fb) = (bm.loops[radial[0]].f, bm.loops[radial[1]].f);
    if fnos.is_empty() {
        dot3(bm.faces[fa].no, bm.faces[fb].no)
    } else {
        dot3(fnos[fa], fnos[fb])
    }
}

/// `bm_edge_tag_from_smooth`: tag the edge when it is really smooth
/// (angle test included unless `split_angle_cos == -1`).
fn bm_edge_tag_from_smooth(bm: &mut BMesh, fnos: &[Float3], e: usize, split_angle_cos: f32) {
    debug_assert!(!bm.edge_loops(e).is_empty());
    let mut is_smooth = false;
    if bm_edge_is_smooth_no_angle_test(bm, e) {
        if split_angle_cos != -1.0 {
            if edge_face_normal_dot(bm, e, fnos) >= split_angle_cos {
                is_smooth = true;
            }
        } else {
            is_smooth = true;
        }
    }
    bm.edges[e].head.flag_set(BM_ELEM_TAG, is_smooth);
}

/// `bm_edge_tag_from_smooth_and_set_sharp`: additionally clear the
/// smooth flag when sharpness is due to the angle threshold.
fn bm_edge_tag_from_smooth_and_set_sharp(
    bm: &mut BMesh,
    fnos: &[Float3],
    e: usize,
    split_angle_cos: f32,
) {
    debug_assert!(!bm.edge_loops(e).is_empty());
    let mut is_smooth = false;
    if bm_edge_is_smooth_no_angle_test(bm, e) {
        if split_angle_cos != -1.0 {
            if edge_face_normal_dot(bm, e, fnos) >= split_angle_cos {
                is_smooth = true;
            } else {
                bm.edges[e].head.flag_disable(BM_ELEM_SMOOTH);
            }
        } else {
            is_smooth = true;
        }
    }
    bm.edges[e].head.flag_set(BM_ELEM_TAG, is_smooth);
}

/// `bm_mesh_edges_sharp_tag`.
fn bm_mesh_edges_sharp_tag(
    bm: &mut BMesh,
    fnos: &[Float3],
    split_angle_cos: f32,
    do_sharp_edges_tag: bool,
) {
    if !fnos.is_empty() {
        bm.elem_index_ensure(BM_FACE);
    }
    for e in 0..bm.edges.len() {
        bm.edges[e].head.index = e as i32;
        if bm.edge_loops(e).is_empty() {
            continue;
        }
        if do_sharp_edges_tag {
            bm_edge_tag_from_smooth_and_set_sharp(bm, fnos, e, split_angle_cos);
        } else {
            bm_edge_tag_from_smooth(bm, fnos, e, split_angle_cos);
        }
    }
    bm.elem_index_dirty &= !BM_EDGE;
}

/// `BM_edges_sharp_from_angle_set`: define sharp edges from an angle
/// threshold (radians), to mimic auto-smooth shading.
pub fn bm_edges_sharp_from_angle_set(bm: &mut BMesh, split_angle: f32) {
    if split_angle >= std::f32::consts::PI {
        return;
    }
    bm_mesh_edges_sharp_tag(bm, &[], split_angle.cos(), true);
}

/* ------------------------------------------------------------------ */
/* Loop-normal spaces and clnor encoding.                             */

/// Define a loop-normal space (`BKE_lnor_space_define` /
/// `corner_fan_space_define` with no edge-vector list): tangent frame
/// around `lnor`, with the tangent taken from `vec_org` (first edge
/// direction of the fan) projected orthogonal to the reference normal,
/// plus the reference angles clnor encoding scales by. A reference
/// direction (near-)aligned with `lnor` makes the space invalid
/// (`ref_alpha == ref_beta == 0`).
fn lnor_space_define(
    lnor: Float3,
    vec_org: Float3,
    vec_next: Float3,
    loops: Vec<usize>,
    is_single: bool,
) -> MLoopNorSpace {
    const LNOR_SPACE_TRIGO_THRESHOLD: f32 = 1.0 - 1e-4;
    let ref_normal = normalize3(lnor);
    let dtp_ref = dot3(vec_org, ref_normal);
    let dtp_other = dot3(vec_next, ref_normal);
    if dtp_ref.abs() >= LNOR_SPACE_TRIGO_THRESHOLD
        || dtp_other.abs() >= LNOR_SPACE_TRIGO_THRESHOLD
    {
        // Cannot build a space; tag invalid (tangent kept finite).
        let axis = if ref_normal[0].abs() < 0.5 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let tangent =
            normalize3(sub3(axis, scale3(ref_normal, dot3(axis, ref_normal))));
        let bitangent = normalize3(cross3(ref_normal, tangent));
        return MLoopNorSpace {
            ref_normal,
            tangent,
            bitangent,
            ref_alpha: 0.0,
            ref_beta: 0.0,
            loops,
            is_single,
        };
    }
    let ref_alpha = (safe_acos(dtp_ref) + safe_acos(dtp_other)) / 2.0;
    let tangent = normalize3(sub3(vec_org, scale3(ref_normal, dtp_ref)));
    let bitangent = normalize3(cross3(ref_normal, tangent));
    let vec_other_proj =
        normalize3(sub3(vec_next, scale3(ref_normal, dtp_other)));
    let dtp = dot3(tangent, vec_other_proj);
    let ref_beta = if dtp < LNOR_SPACE_TRIGO_THRESHOLD {
        let beta = safe_acos(dtp);
        if dot3(bitangent, vec_other_proj) < 0.0 {
            std::f32::consts::TAU - beta
        } else {
            beta
        }
    } else {
        std::f32::consts::TAU
    };
    MLoopNorSpace {
        ref_normal,
        tangent,
        bitangent,
        ref_alpha,
        ref_beta,
        loops,
        is_single,
    }
}

/// `unit_float_to_short`: rounding scale to `i16`.
fn unit_float_to_short(val: f32) -> i16 {
    (val * 32767.0 + 0.5).floor() as i16
}

/// Encode a normal into a space (`BKE_lnor_space_custom_normal_to_data`):
/// alpha (angle from the reference normal) and beta (angle around it
/// from the tangent), each scaled by the space's reference angle, with
/// negative values wrapping past the reference. `[0, 0]` is the NOP
/// encoding for "same as the reference normal". This represents
/// normals orthogonal to the reference (alpha = pi/2) exactly, unlike
/// a tangent-ratio encoding.
fn lnor_space_custom_normal_to_data(space: &MLoopNorSpace, normal: Float3) -> [i16; 2] {
    const LNOR_SPACE_TRIGO_THRESHOLD: f32 = 1.0 - 1e-4;
    let pi2 = std::f32::consts::TAU;
    if normal == [0.0; 3]
        || space.ref_alpha == 0.0
        || space.ref_beta == 0.0
        || (0..3).all(|k| (space.ref_normal[k] - normal[k]).abs() <= 1e-4)
    {
        return [0, 0];
    }
    let cos_alpha = dot3(space.ref_normal, normal);
    let alpha = safe_acos(cos_alpha);
    let clnor_alpha = if alpha > space.ref_alpha {
        unit_float_to_short(-(pi2 - alpha) / (pi2 - space.ref_alpha))
    } else {
        unit_float_to_short(alpha / space.ref_alpha)
    };
    // Project the custom normal on the (tangent, bitangent) plane.
    let vec = normalize3(add3(scale3(space.ref_normal, -cos_alpha), normal));
    let cos_beta = dot3(space.tangent, vec);
    let clnor_beta = if cos_beta < LNOR_SPACE_TRIGO_THRESHOLD {
        let mut beta = safe_acos(cos_beta);
        if dot3(space.bitangent, vec) < 0.0 {
            beta = pi2 - beta;
        }
        if beta > space.ref_beta {
            unit_float_to_short(-(pi2 - beta) / (pi2 - space.ref_beta))
        } else {
            unit_float_to_short(beta / space.ref_beta)
        }
    } else {
        0
    };
    [clnor_alpha, clnor_beta]
}

/// Decode a normal from a space (`BKE_lnor_space_custom_data_to_normal`).
/// NOP data or an invalid space yields the reference normal.
fn lnor_space_custom_data_to_normal(space: &MLoopNorSpace, clnor: [i16; 2]) -> Float3 {
    if clnor[0] == 0 || space.ref_alpha == 0.0 || space.ref_beta == 0.0 {
        return space.ref_normal;
    }
    let pi2 = std::f32::consts::TAU;
    let alphafac = clnor[0] as f32 / 32767.0;
    let alpha = if alphafac > 0.0 {
        space.ref_alpha
    } else {
        pi2 - space.ref_alpha
    } * alphafac;
    let betafac = clnor[1] as f32 / 32767.0;
    let mut custom = scale3(space.ref_normal, alpha.cos());
    if betafac == 0.0 {
        custom = add3(custom, scale3(space.tangent, alpha.sin()));
    } else {
        let beta = if betafac > 0.0 {
            space.ref_beta
        } else {
            pi2 - space.ref_beta
        } * betafac;
        custom = add3(
            custom,
            scale3(space.tangent, alpha.sin() * beta.cos()),
        );
        custom = add3(
            custom,
            scale3(space.bitangent, alpha.sin() * beta.sin()),
        );
    }
    custom
}

/* ------------------------------------------------------------------ */
/* Smooth fans and loop normal calculation.                           */

/// Step across a loop's edge to the fan loop of the same vertex in the
/// neighbouring face (`BM_vert_step_fan_loop`). Returns the loop and
/// the edge crossed; `None` at a boundary/non-manifold edge.
pub fn bm_vert_step_fan_loop(bm: &BMesh, l: usize) -> Option<(usize, usize)> {
    let v = bm.loops[l].v;
    let e = bm.loops[l].e;
    let radial = bm.edge_loops(e);
    if radial.len() != 2 {
        return None;
    }
    let other = if radial[0] == l { radial[1] } else { radial[0] };
    // The neighbouring face's loop starting at `v` follows `other`.
    let next = bm.loop_next(other);
    if bm.loops[next].v == v {
        Some((next, e))
    } else {
        None
    }
}

/// `BM_loop_check_cyclic_smooth_fan`: walk the fan from `l_curr`
/// tagging loops; true when the walk returns to the start through
/// smooth (tagged) edges without meeting an already-processed loop.
pub fn bm_loop_check_cyclic_smooth_fan(bm: &mut BMesh, l_curr: usize) -> bool {
    debug_assert!(!bm.loops[l_curr].head.flag_test(BM_ELEM_TAG));
    bm.loops[l_curr].head.flag_enable(BM_ELEM_TAG);
    let mut pivot = l_curr;
    loop {
        match bm_vert_step_fan_loop(bm, pivot) {
            None => return false,
            Some((next, e_next)) => {
                if !bm.edges[e_next].head.flag_test(BM_ELEM_TAG) {
                    return false;
                }
                if bm.loops[next].head.flag_test(BM_ELEM_TAG) {
                    return next == l_curr;
                }
                bm.loops[next].head.flag_enable(BM_ELEM_TAG);
                pivot = next;
            }
        }
    }
}

/// `bm_loop_index_cmp`: order loops by index.
fn bm_loop_index_cmp(bm: &BMesh, a: usize, b: usize) -> std::cmp::Ordering {
    debug_assert_ne!(bm.loops[a].head.index, bm.loops[b].head.index);
    bm.loops[a].head.index.cmp(&bm.loops[b].head.index)
}

/// The smooth fan containing loop `l`: all loops at the same vertex
/// connected through tagged (smooth) edges, in walk order starting at
/// `l`. Also returns whether both boundary edges of the fan are sharp
/// (single-loop fan).
fn loop_fan(bm: &BMesh, l: usize) -> Vec<usize> {
    let mut fan = vec![l];
    // Walk forward across loop edges.
    let mut current = l;
    loop {
        let e = bm.loops[current].e;
        if !bm.edges[e].head.flag_test(BM_ELEM_TAG) {
            break;
        }
        match bm_vert_step_fan_loop(bm, current) {
            Some((next, _)) if next != l && !fan.contains(&next) => {
                fan.push(next);
                current = next;
            }
            _ => break,
        }
    }
    if fan.len() > 1 && bm_vert_step_fan_loop(bm, current).map(|(n, _)| n) == Some(l) {
        return fan; // Cyclic fan, fully walked.
    }
    // Walk backward: cross the previous edge of each fan-start loop.
    let mut current = l;
    loop {
        let prev = bm.loop_prev(current);
        let e = bm.loops[prev].e;
        if !bm.edges[e].head.flag_test(BM_ELEM_TAG) {
            break;
        }
        let radial = bm.edge_loops(e);
        if radial.len() != 2 {
            break;
        }
        let other = if radial[0] == prev { radial[1] } else { radial[0] };
        if bm.loops[other].v != bm.loops[l].v || fan.contains(&other) {
            break;
        }
        fan.insert(0, other);
        current = other;
    }
    fan
}

/// Context for loop-normal calculation (`BMLoopsCalcNormalsWithCoordsData`
/// plus clnor sources).
pub struct LoopsCalcNormalsContext<'a> {
    pub vcos: &'a [Float3],
    pub fnos: &'a [Float3],
    /// External clnor array, when given (else the mesh layer is used).
    pub clnors_data: Option<&'a [[i16; 2]]>,
    pub has_clnors: bool,
    pub do_rebuild: bool,
}

/// `bm_mesh_loops_calc_normals_for_loop`: compute normals for the whole
/// smooth fan containing `l_curr`, assign them to `r_lnos`, optionally
/// register a loop-normal space, and fix inconsistent clnors in the fan
/// by averaging. Returns how many loops were handled. Loop tags mark
/// handled loops; edge tags must already encode smoothness.
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_calc_normals_for_loop(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    l_curr: usize,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    clnors_out: Option<&mut Vec<[i16; 2]>>,
) -> usize {
    if bm.loops[l_curr].head.flag_test(BM_ELEM_TAG) {
        return 0;
    }
    let v_pivot = bm.loops[l_curr].v;
    let co = |bm: &BMesh, v: usize| {
        if ctx.vcos.is_empty() {
            bm.verts[v].co
        } else {
            ctx.vcos[v]
        }
    };
    let face_no = |bm: &BMesh, f: usize| {
        if ctx.fnos.is_empty() {
            bm.faces[f].no
        } else {
            ctx.fnos[f]
        }
    };

    let fan = loop_fan(bm, l_curr);
    let handled = fan.len();
    for &l in &fan {
        bm.loops[l].head.flag_enable(BM_ELEM_TAG);
    }

    // Single-loop fan bounded by sharp edges: face normal (or clnor).
    let e_curr_smooth = bm.edges[bm.loops[l_curr].e].head.flag_test(BM_ELEM_TAG);
    let e_prev_smooth = bm.edges[bm.loops[bm.loop_prev(l_curr)].e]
        .head
        .flag_test(BM_ELEM_TAG);
    if fan.len() == 1 && !e_curr_smooth && !e_prev_smooth {
        let no = face_no(bm, bm.loops[l_curr].f);
        r_lnos[l_curr] = no;
        if let Some(spacearr) = r_lnors_spacearr {
            let co_pivot = co(bm, v_pivot);
            let vec_curr = normalize3(sub3(co(bm, bm.loops[bm.loop_next(l_curr)].v), co_pivot));
            let vec_prev = normalize3(sub3(co(bm, bm.loops[bm.loop_prev(l_curr)].v), co_pivot));
            let space = lnor_space_define(no, vec_curr, vec_prev, vec![l_curr], true);
            if ctx.has_clnors {
                let clnor = clnor_of(bm, ctx, l_curr);
                r_lnos[l_curr] = lnor_space_custom_data_to_normal(&space, clnor);
            }
            spacearr.add_space(space);
        }
        return handled;
    }

    // Angle-weighted accumulation over the fan.
    let mut lnor = [0.0f32; 3];
    let mut edge_vectors: Vec<Float3> = Vec::new();
    for &l in &fan {
        let prev = bm.loop_prev(l);
        let next = bm.loop_next(l);
        let vec_prev = normalize3(sub3(co(bm, bm.loops[prev].v), co(bm, v_pivot)));
        let vec_next = normalize3(sub3(co(bm, bm.loops[next].v), co(bm, v_pivot)));
        edge_vectors.push(vec_next);
        let fac = safe_acos(dot3(vec_prev, vec_next));
        lnor = add3(lnor, scale3(face_no(bm, bm.loops[l].f), fac));
    }
    let lnor_len = dot3(lnor, lnor).sqrt();
    let mut lnor = if lnor_len > 0.0 {
        scale3(lnor, 1.0 / lnor_len)
    } else {
        [0.0; 3]
    };

    if let Some(spacearr) = r_lnors_spacearr {
        if lnor == [0.0; 3] {
            // Vertex normal fallback for the space definition.
            lnor = bm.verts[v_pivot].no;
        }
        let vec_org = edge_vectors.first().copied().unwrap_or([1.0, 0.0, 0.0]);
        let vec_last = edge_vectors.last().copied().unwrap_or(vec_org);
        let space = lnor_space_define(lnor, vec_org, vec_last, fan.clone(), false);
        if ctx.has_clnors {
            // Validate clnors on the fly: average inconsistent values.
            let clnors: Vec<[i16; 2]> = fan.iter().map(|&l| clnor_of(bm, ctx, l)).collect();
            let invalid = clnors.iter().any(|c| *c != clnors[0]);
            let clnor_ref = if invalid {
                let avg = [
                    (clnors.iter().map(|c| c[0] as i32).sum::<i32>() / clnors.len() as i32)
                        as i16,
                    (clnors.iter().map(|c| c[1] as i32).sum::<i32>() / clnors.len() as i32)
                        as i16,
                ];
                if let Some(out) = clnors_out {
                    for &l in &fan {
                        out[l] = avg;
                    }
                } else if let Some(layer) = &mut bm.loop_clnors {
                    for &l in &fan {
                        layer[l] = avg;
                    }
                }
                avg
            } else {
                clnors[0]
            };
            lnor = lnor_space_custom_data_to_normal(&space, clnor_ref);
        }
        spacearr.add_space(space);
    }

    if lnor != [0.0; 3] {
        for &l in &fan {
            r_lnos[l] = lnor;
        }
    }
    // Zero normal: keep whatever vertex-normal fallback r_lnos holds.
    handled
}

fn clnor_of(bm: &BMesh, ctx: &LoopsCalcNormalsContext, l: usize) -> [i16; 2] {
    if let Some(data) = ctx.clnors_data {
        data.get(l).copied().unwrap_or([0, 0])
    } else {
        bm.loop_clnors
            .as_ref()
            .and_then(|layer| layer.get(l).copied())
            .unwrap_or([0, 0])
    }
}

/// `bm_mesh_loops_calc_normals_for_vert_with_clnors`: process a vertex's
/// loops lowest-index first (the first loop is the clnor reference).
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_calc_normals_for_vert_with_clnors(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    v: usize,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    clnors_out: Option<&mut Vec<[i16; 2]>>,
    split_angle_cos: f32,
) {
    let do_edge_tag = split_angle_cos != EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS;
    if do_edge_tag {
        for e in bm.vert_edges(v) {
            if !bm.edge_loops(e).is_empty() {
                bm_edge_tag_from_smooth(bm, ctx.fnos, e, split_angle_cos);
            }
        }
    }
    let mut loops = bm.vert_loops(v);
    if loops.is_empty() {
        return;
    }
    for &l in &loops {
        bm.loops[l].head.flag_disable(BM_ELEM_TAG);
    }
    loops.sort_by(|&a, &b| bm_loop_index_cmp(bm, a, b));
    let total = loops.len();
    let mut handled = 0;
    let mut spacearr = r_lnors_spacearr;
    let mut out = clnors_out;
    for l in loops {
        if handled >= total {
            break;
        }
        handled += bm_mesh_loops_calc_normals_for_loop(
            bm,
            ctx,
            l,
            r_lnos,
            spacearr.as_deref_mut(),
            out.as_deref_mut(),
        );
    }
}

/// `bm_mesh_loops_calc_normals_for_vert_without_clnors`.
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_calc_normals_for_vert_without_clnors(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    v: usize,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    split_angle_cos: f32,
) {
    let do_edge_tag = split_angle_cos != EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS;
    if do_edge_tag {
        for e in bm.vert_edges(v) {
            if !bm.edge_loops(e).is_empty() {
                bm_edge_tag_from_smooth(bm, ctx.fnos, e, split_angle_cos);
            }
        }
    }
    let loops = bm.vert_loops(v);
    for &l in &loops {
        bm.loops[l].head.flag_disable(BM_ELEM_TAG);
    }
    let mut spacearr = r_lnors_spacearr;
    for l in loops {
        bm_mesh_loops_calc_normals_for_loop(
            bm,
            ctx,
            l,
            r_lnos,
            spacearr.as_deref_mut(),
            None,
        );
    }
}

/// Shared setup for the single/multi-threaded drivers: index elements,
/// clear loop tags, tag smooth edges (unless bypassed).
fn loops_calc_normals_prepare(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    split_angle_cos: f32,
) {
    let mut htype = BM_LOOP;
    if !ctx.vcos.is_empty() {
        htype |= BM_VERT;
    }
    if !ctx.fnos.is_empty() {
        htype |= BM_FACE;
    }
    bm.elem_index_ensure(htype);
    for f in 0..bm.faces.len() {
        bm.faces[f].head.index = f as i32;
        for l in bm.faces[f].loops.clone() {
            bm.loops[l].head.flag_disable(BM_ELEM_TAG);
        }
    }
    bm.elem_index_dirty &= !(BM_FACE | BM_LOOP);
    if split_angle_cos != EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS {
        // With clnors the angle feature is disabled (-1).
        let cos = if ctx.has_clnors {
            -1.0
        } else {
            split_angle_cos
        };
        bm_mesh_edges_sharp_tag(bm, ctx.fnos, cos, false);
    }
}

/// `bm_mesh_loops_calc_normals__single_threaded`.
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_calc_normals_single_threaded(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    clnors_out: Option<&mut Vec<[i16; 2]>>,
    split_angle_cos: f32,
) {
    let mut local_spacearr;
    let mut spacearr = match r_lnors_spacearr {
        Some(s) => Some(s),
        None if ctx.has_clnors => {
            // A space array is needed to decode clnors.
            local_spacearr = MLoopNorSpaceArray::default();
            Some(&mut local_spacearr)
        }
        None => None,
    };
    if let Some(s) = spacearr.as_deref_mut() {
        s.init(bm.loops.len());
    }
    loops_calc_normals_prepare(bm, ctx, split_angle_cos);
    let mut out = clnors_out;
    for f in 0..bm.faces.len() {
        for l in bm.faces[f].loops.clone() {
            if ctx.do_rebuild && bm.loops[l].head.api_flag & FLAG_LNORSPACE_UPDATE == 0 {
                continue;
            }
            bm_mesh_loops_calc_normals_for_loop(
                bm,
                ctx,
                l,
                r_lnos,
                spacearr.as_deref_mut(),
                out.as_deref_mut(),
            );
        }
    }
}

/// Internal API flag marking loops whose lnor space needs rebuild
/// (`BM_LNORSPACE_UPDATE`, reusing `_FLAG_MF` upstream).
pub const FLAG_LNORSPACE_UPDATE: u8 = 1 << 0;

/// Per-thread data for the multi-threaded driver
/// (`BMLoopsCalcNormalsWithCoords_TLS`): each chunk owns its space
/// array, merged afterwards. Execution here is sequential per vertex.
#[derive(Default)]
pub struct BMLoopsCalcNormalsWithCoordsTls {
    pub lnors_spacearr: MLoopNorSpaceArray,
}

/// `bm_mesh_loops_calc_normals__multi_threaded`: per-vertex processing
/// (upstream parallel over verts above `BM_THREAD_LIMIT`).
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_calc_normals_multi_threaded(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    clnors_out: Option<&mut Vec<[i16; 2]>>,
    split_angle_cos: f32,
) {
    let mut local_spacearr;
    let mut spacearr = match r_lnors_spacearr {
        Some(s) => Some(s),
        None if ctx.has_clnors => {
            local_spacearr = MLoopNorSpaceArray::default();
            Some(&mut local_spacearr)
        }
        None => None,
    };
    if let Some(s) = spacearr.as_deref_mut() {
        s.init(bm.loops.len());
    }
    loops_calc_normals_prepare(bm, ctx, split_angle_cos);
    let mut out = clnors_out;
    for v in 0..bm.verts.len() {
        if ctx.has_clnors {
            bm_mesh_loops_calc_normals_for_vert_with_clnors(
                bm,
                ctx,
                v,
                r_lnos,
                spacearr.as_deref_mut(),
                out.as_deref_mut(),
                EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS,
            );
        } else {
            bm_mesh_loops_calc_normals_for_vert_without_clnors(
                bm,
                ctx,
                v,
                r_lnos,
                spacearr.as_deref_mut(),
                EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS,
            );
        }
    }
}

/// `bm_mesh_loops_calc_normals`: dispatch single/multi-threaded by size.
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_calc_normals(
    bm: &mut BMesh,
    ctx: &LoopsCalcNormalsContext,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    clnors_out: Option<&mut Vec<[i16; 2]>>,
    split_angle_cos: f32,
) {
    if bm.loops.len() >= BM_THREAD_LIMIT {
        bm_mesh_loops_calc_normals_multi_threaded(
            bm,
            ctx,
            r_lnos,
            r_lnors_spacearr,
            clnors_out,
            split_angle_cos,
        );
    } else {
        bm_mesh_loops_calc_normals_single_threaded(
            bm,
            ctx,
            r_lnos,
            r_lnors_spacearr,
            clnors_out,
            split_angle_cos,
        );
    }
}

/// `bm_mesh_loops_split_lnor_fans`: where a fan's new normals differ too
/// much, mark the edge between consecutive loops sharp. Returns whether
/// anything changed.
fn bm_mesh_loops_split_lnor_fans(
    bm: &mut BMesh,
    lnors_spacearr: &MLoopNorSpaceArray,
    new_lnors: &[Float3],
) -> bool {
    let mut done = vec![false; bm.loops.len()];
    let mut changed = false;
    for i in 0..bm.loops.len() {
        let Some(space_index) = lnors_spacearr.lspacearr.get(i).copied().flatten() else {
            done[i] = true;
            continue;
        };
        if done[i] {
            continue;
        }
        let space = &lnors_spacearr.spaces[space_index];
        if space.is_single {
            done[i] = true;
            continue;
        }
        let loops = space.loops.clone();
        let mut prev_ml: Option<usize> = None;
        let mut org_nor: Option<Float3> = None;
        for &ml in &loops {
            let nor = new_lnors[ml];
            match org_nor {
                None => org_nor = Some(nor),
                Some(org) if dot3(org, nor) < LNOR_SPACE_TRIGO_THRESHOLD => {
                    let prev = prev_ml.expect("previous loop in fan");
                    let e = if bm.loops[prev].e == bm.loops[bm.loop_prev(ml)].e {
                        bm.loops[prev].e
                    } else {
                        bm.loops[ml].e
                    };
                    bm.edges[e]
                        .head
                        .flag_disable(BM_ELEM_TAG | BM_ELEM_SMOOTH);
                    changed = true;
                    org_nor = Some(nor);
                }
                _ => {}
            }
            prev_ml = Some(ml);
            done[ml] = true;
        }
        // Also check between last and first loops.
        if let (Some(&first), Some(org), Some(prev)) = (loops.first(), org_nor, prev_ml) {
            if dot3(org, new_lnors[first]) < LNOR_SPACE_TRIGO_THRESHOLD {
                let e = if bm.loops[prev].e == bm.loops[bm.loop_prev(first)].e {
                    bm.loops[prev].e
                } else {
                    bm.loops[first].e
                };
                bm.edges[e]
                    .head
                    .flag_disable(BM_ELEM_TAG | BM_ELEM_SMOOTH);
                changed = true;
            }
        }
    }
    changed
}

/// `bm_mesh_loops_assign_normal_data`: encode new normals into clnors,
/// averaging over each smooth fan.
fn bm_mesh_loops_assign_normal_data(
    bm: &BMesh,
    lnors_spacearr: &MLoopNorSpaceArray,
    r_clnors: &mut [[i16; 2]],
    new_lnors: &[Float3],
) {
    let mut done = vec![false; bm.loops.len()];
    for i in 0..bm.loops.len() {
        let Some(space_index) = lnors_spacearr.lspacearr.get(i).copied().flatten() else {
            done[i] = true;
            continue;
        };
        if done[i] {
            continue;
        }
        let space = &lnors_spacearr.spaces[space_index];
        if space.is_single {
            let ml = space.loops[0];
            r_clnors[ml] = lnor_space_custom_normal_to_data(space, new_lnors[ml]);
            done[ml] = true;
        } else {
            let mut avg = [0.0f32; 3];
            for &ml in &space.loops {
                avg = add3(avg, new_lnors[ml]);
                done[ml] = true;
            }
            avg = scale3(avg, 1.0 / space.loops.len() as f32);
            let encoded = lnor_space_custom_normal_to_data(space, avg);
            for &ml in &space.loops {
                r_clnors[ml] = encoded;
            }
        }
    }
}

/// `bm_mesh_loops_custom_normals_set`: store given custom normals as
/// encoded clnors, splitting fans with sharp edges (or averaging) so
/// the mesh matches them. `new_lnors` may come from a data layer
/// (`bm.loop_normal_vectors`) when `None`.
#[allow(clippy::too_many_arguments)]
fn bm_mesh_loops_custom_normals_set(
    bm: &mut BMesh,
    vcos: &[Float3],
    fnos: &[Float3],
    r_lnors_spacearr: &mut MLoopNorSpaceArray,
    r_clnors: &mut Vec<[i16; 2]>,
    new_lnors: Option<&[Float3]>,
    do_split_fans: bool,
) {
    let mut cur_lnors = vec![[0.0f32; 3]; bm.loops.len()];
    r_lnors_spacearr.clear();
    // Tag smooth edges; angle feature disabled with custom normals.
    bm_mesh_edges_sharp_tag(bm, fnos, -1.0, false);
    let ctx = LoopsCalcNormalsContext {
        vcos,
        fnos,
        clnors_data: Some(r_clnors),
        has_clnors: true,
        do_rebuild: false,
    };
    bm_mesh_loops_calc_normals(
        bm,
        &ctx,
        &mut cur_lnors,
        Some(r_lnors_spacearr),
        None,
        EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS,
    );

    let mut custom_lnors: Vec<Float3> = match new_lnors {
        Some(lnors) => lnors.to_vec(),
        None => bm
            .loop_normal_vectors
            .clone()
            .unwrap_or_else(|| vec![[0.0; 3]; bm.loops.len()]),
    };
    // Validate: zero normals fall back to current, others normalize.
    for i in 0..bm.loops.len() {
        if custom_lnors[i] == [0.0; 3] {
            custom_lnors[i] = cur_lnors[i];
        } else {
            custom_lnors[i] = normalize3(custom_lnors[i]);
        }
    }
    if do_split_fans && bm_mesh_loops_split_lnor_fans(bm, r_lnors_spacearr, &custom_lnors) {
        r_lnors_spacearr.clear();
        let ctx = LoopsCalcNormalsContext {
            vcos,
            fnos,
            clnors_data: Some(r_clnors),
            has_clnors: true,
            do_rebuild: false,
        };
        bm_mesh_loops_calc_normals(
            bm,
            &ctx,
            &mut cur_lnors,
            Some(r_lnors_spacearr),
            None,
            EDGE_TAG_FROM_SPLIT_ANGLE_BYPASS,
        );
    }
    bm_mesh_loops_assign_normal_data(bm, r_lnors_spacearr, r_clnors, &custom_lnors);
}

/// `bm_mesh_loops_calc_normals_no_autosmooth`: flat faces get face
/// normals, smooth faces vertex normals.
fn bm_mesh_loops_calc_normals_no_autosmooth(
    bm: &mut BMesh,
    vnos: &[Float3],
    fnos: &[Float3],
    r_lnos: &mut [Float3],
) {
    let mut htype = BM_LOOP;
    if !vnos.is_empty() {
        htype |= BM_VERT;
    }
    if !fnos.is_empty() {
        htype |= BM_FACE;
    }
    bm.elem_index_ensure(htype);
    for f in 0..bm.faces.len() {
        let flat = !bm.faces[f].head.flag_test(BM_ELEM_SMOOTH);
        for l in bm.faces[f].loops.clone() {
            r_lnos[l] = if flat {
                if fnos.is_empty() {
                    bm.faces[f].no
                } else {
                    fnos[f]
                }
            } else if vnos.is_empty() {
                bm.verts[bm.loops[l].v].no
            } else {
                vnos[bm.loops[l].v]
            };
        }
    }
}

/// `BM_loops_calc_normal_vcos`: loop normals from external data.
/// `clnors_data`, when given, is read and inconsistent fan values are
/// fixed in place via the returned fixes applied to the mesh layer;
/// pass `has_clnors` to use the mesh's own `custom_normal` layer.
#[allow(clippy::too_many_arguments)]
pub fn bm_loops_calc_normal_vcos(
    bm: &mut BMesh,
    vcos: &[Float3],
    vnos: &[Float3],
    fnos: &[Float3],
    use_split_normals: bool,
    r_lnos: &mut [Float3],
    r_lnors_spacearr: Option<&mut MLoopNorSpaceArray>,
    clnors_data: Option<&mut Vec<[i16; 2]>>,
    do_rebuild: bool,
) {
    if use_split_normals {
        let has_clnors = clnors_data.is_some() || bm.loop_clnors.is_some();
        let ctx = LoopsCalcNormalsContext {
            vcos,
            fnos,
            clnors_data: clnors_data.as_deref().map(|v| v.as_slice()),
            has_clnors,
            do_rebuild,
        };
        // Fixes to external clnors are applied through a scratch copy
        // when the caller supplied the array.
        let mut fixes: Option<Vec<[i16; 2]>> = clnors_data.as_ref().map(|d| d.to_vec());
        bm_mesh_loops_calc_normals(
            bm,
            &ctx,
            r_lnos,
            r_lnors_spacearr,
            fixes.as_mut(),
            -1.0,
        );
        if let (Some(dst), Some(fixed)) = (clnors_data, fixes) {
            *dst = fixed;
        }
    } else {
        debug_assert!(r_lnors_spacearr.is_none());
        bm_mesh_loops_calc_normals_no_autosmooth(bm, vnos, fnos, r_lnos);
    }
}

/* ------------------------------------------------------------------ */
/* Loop-normal space API.                                             */

/// `BM_lnorspacearr_store`: ensure the clnor layer, compute loop
/// normals into `r_lnors` with the mesh space array, clear dirty bits.
pub fn bm_lnorspacearr_store(bm: &mut BMesh, r_lnors: &mut [Float3]) {
    debug_assert!(bm.lnor_spacearr.is_some());
    if bm.loop_clnors.is_none() {
        bm.loop_clnors = Some(vec![[0, 0]; bm.loops.len()]);
    }
    let mut spacearr = bm.lnor_spacearr.take().unwrap_or_default();
    bm_loops_calc_normal_vcos(
        bm,
        &[],
        &[],
        &[],
        true,
        r_lnors,
        Some(&mut spacearr),
        None,
        false,
    );
    bm.lnor_spacearr = Some(spacearr);
    bm.spacearr_dirty &= !(BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL);
}

/// `BM_lnorspace_invalidate`: tag loops of selected verts and their
/// immediate neighbours for space rebuild, or mark all dirty when
/// requested / too much is selected / no space array exists.
pub fn bm_lnorspace_invalidate(bm: &mut BMesh, do_invalidate_all: bool) {
    if bm.spacearr_dirty & BM_SPACEARR_DIRTY_ALL != 0 {
        return;
    }
    if do_invalidate_all || bm.totvertsel > bm.totvert() / 2 {
        bm.spacearr_dirty |= BM_SPACEARR_DIRTY_ALL;
        return;
    }
    if bm.lnor_spacearr.is_none() {
        bm.spacearr_dirty |= BM_SPACEARR_DIRTY_ALL;
        return;
    }
    bm.elem_index_ensure(BM_VERT);
    let mut done_verts = vec![false; bm.verts.len()];
    for v in 0..bm.verts.len() {
        if !bm.verts[v].head.flag_test(BM_ELEM_SELECT) {
            continue;
        }
        for l in bm.vert_loops(v) {
            bm.loops[l].head.api_flag |= FLAG_LNORSPACE_UPDATE;
            for neighbour in [bm.loops[bm.loop_prev(l)].v, bm.loops[bm.loop_next(l)].v] {
                if !bm.verts[neighbour].head.flag_test(BM_ELEM_SELECT)
                    && !done_verts[neighbour]
                {
                    for l2 in bm.vert_loops(neighbour) {
                        bm.loops[l2].head.api_flag |= FLAG_LNORSPACE_UPDATE;
                    }
                    done_verts[neighbour] = true;
                }
            }
        }
        done_verts[v] = true;
    }
    bm.spacearr_dirty |= BM_SPACEARR_DIRTY;
}

/// `BM_lnorspace_rebuild`: recompute spaces for tagged loops (or all),
/// optionally preserving the decoded custom normals across the rebuild.
pub fn bm_lnorspace_rebuild(bm: &mut BMesh, preserve_clnor: bool) {
    debug_assert!(bm.lnor_spacearr.is_some());
    if bm.spacearr_dirty & (BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL) == 0 {
        return;
    }
    let dirty_all = bm.spacearr_dirty & BM_SPACEARR_DIRTY_ALL != 0;
    bm.elem_index_ensure(BM_LOOP);
    // Decode old custom normals for loops being rebuilt.
    let mut oldnors = vec![[0.0f32; 3]; bm.loops.len()];
    if preserve_clnor {
        if let (Some(spacearr), Some(clnors)) = (&bm.lnor_spacearr, &bm.loop_clnors) {
            for l in 0..bm.loops.len() {
                if bm.loops[l].head.api_flag & FLAG_LNORSPACE_UPDATE != 0 || dirty_all {
                    if let Some(space) = spacearr
                        .lspacearr
                        .get(l)
                        .copied()
                        .flatten()
                        .map(|i| &spacearr.spaces[i])
                    {
                        oldnors[l] = lnor_space_custom_data_to_normal(space, clnors[l]);
                    }
                }
            }
        }
    }
    let mut spacearr = bm.lnor_spacearr.take().unwrap_or_default();
    if dirty_all {
        spacearr.clear();
    }
    let mut r_lnors = vec![[0.0f32; 3]; bm.loops.len()];
    bm_loops_calc_normal_vcos(
        bm,
        &[],
        &[],
        &[],
        true,
        &mut r_lnors,
        Some(&mut spacearr),
        None,
        true,
    );
    // Re-encode preserved normals into the new spaces; clear tags.
    for l in 0..bm.loops.len() {
        if bm.loops[l].head.api_flag & FLAG_LNORSPACE_UPDATE != 0 || dirty_all {
            if preserve_clnor {
                if let Some(space) = spacearr
                    .lspacearr
                    .get(l)
                    .copied()
                    .flatten()
                    .map(|i| spacearr.spaces[i].clone())
                {
                    if let Some(clnors) = &mut bm.loop_clnors {
                        clnors[l] = lnor_space_custom_normal_to_data(&space, oldnors[l]);
                    }
                }
            }
            bm.loops[l].head.api_flag &= !FLAG_LNORSPACE_UPDATE;
        }
    }
    bm.lnor_spacearr = Some(spacearr);
    bm.spacearr_dirty &= !(BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL);
    #[cfg(debug_assertions)]
    bm_lnorspace_err(bm);
}

/// `bm_lnorspace_ensure_from_free_normals`: convert free vector custom
/// normals (vert/face/loop domain) into encoded clnors. Zero values
/// mean "use automatic normals".
fn bm_lnorspace_ensure_from_free_normals(bm: &mut BMesh) {
    let mut lnors = vec![[0.0f32; 3]; bm.loops.len()];
    if bm.vert_custom_normal_layer {
        if let Some(free) = &bm.vert_free_normals {
            for l in 0..bm.loops.len() {
                lnors[l] = free[bm.loops[l].v];
            }
        }
        bm.vert_custom_normal_layer = false;
        bm.vert_free_normals = None;
    } else if bm.edge_custom_normal_layer {
        bm.edge_custom_normal_layer = false;
    } else if bm.face_custom_normal_layer {
        if let Some(free) = &bm.face_free_normals {
            for l in 0..bm.loops.len() {
                lnors[l] = free[bm.loops[l].f];
            }
        }
        bm.face_custom_normal_layer = false;
        bm.face_free_normals = None;
    } else if let Some(free) = &bm.loop_normal_vectors {
        lnors = free.clone();
        bm.loop_normal_vectors = None;
    }
    // Store: encode the free normals as clnors through custom set.
    if bm.loop_clnors.is_none() {
        bm.loop_clnors = Some(vec![[0, 0]; bm.loops.len()]);
    }
    let mut spacearr = bm.lnor_spacearr.take().unwrap_or_default();
    let mut clnors = bm.loop_clnors.take().unwrap_or_default();
    bm_mesh_loops_custom_normals_set(
        bm,
        &[],
        &[],
        &mut spacearr,
        &mut clnors,
        Some(&lnors),
        false,
    );
    bm.lnor_spacearr = Some(spacearr);
    bm.loop_clnors = Some(clnors);
    bm.spacearr_dirty &= !(BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL);
}

/// `BM_lnorspace_update`: ensure the space array exists and is current.
pub fn bm_lnorspace_update(bm: &mut BMesh) {
    if bm.lnor_spacearr.is_none() {
        bm.lnor_spacearr = Some(MLoopNorSpaceArray::default());
    }
    let has_spaces = bm
        .lnor_spacearr
        .as_ref()
        .is_some_and(|s| !s.lspacearr.is_empty());
    if !has_spaces {
        bm_lnorspace_ensure_from_free_normals(bm);
    } else if bm.spacearr_dirty & (BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL) != 0 {
        bm_lnorspace_rebuild(bm, false);
    }
}

/// `BM_lnorspace_err` (debug): verify a full rebuild reproduces the
/// current spaces; asserts when invalidation marking was incomplete.
#[cfg(debug_assertions)]
pub fn bm_lnorspace_err(bm: &mut BMesh) {
    bm.spacearr_dirty |= BM_SPACEARR_DIRTY_ALL;
    let mut temp = MLoopNorSpaceArray::default();
    temp.init(bm.loops.len());
    let mut lnors = vec![[0.0f32; 3]; bm.loops.len()];
    bm_loops_calc_normal_vcos(
        bm,
        &[],
        &[],
        &[],
        true,
        &mut lnors,
        Some(&mut temp),
        None,
        true,
    );
    let mut clear = true;
    if let Some(current) = &bm.lnor_spacearr {
        for i in 0..bm.loops.len() {
            let (Some(a), Some(b)) = (
                temp.lspacearr.get(i).copied().flatten(),
                current.lspacearr.get(i).copied().flatten(),
            ) else {
                continue;
            };
            let (sa, sb) = (&temp.spaces[a], &current.spaces[b]);
            if !sa.ref_normal.iter().all(|v| v.is_finite()) {
                continue; // Degenerate faces: skip comparison.
            }
            let close = |x: Float3, y: Float3| {
                (0..3).all(|k| (x[k] - y[k]).abs() < 1e-4)
            };
            if !close(sa.ref_normal, sb.ref_normal) || !close(sa.tangent, sb.tangent) {
                clear = false;
                break;
            }
        }
    }
    debug_assert!(clear, "lnor spaces changed after rebuild");
    bm.spacearr_dirty &= !BM_SPACEARR_DIRTY_ALL;
}

/* ------------------------------------------------------------------ */
/* Loop normal edit data.                                             */

/// `BMLoopNorEditData`.
#[derive(Clone, Debug)]
pub struct BMLoopNorEditData {
    pub loop_index: i32,
    pub loop_: usize,
    pub niloc: Float3,
    pub nloc: Float3,
    /// Vertex position the normal is edited at (`loc`).
    pub loc: Float3,
    pub clnors_data: [i16; 2],
}

/// `BMLoopNorEditDataArray`.
#[derive(Clone, Debug, Default)]
pub struct BMLoopNorEditDataArray {
    pub lnor_editdata: Vec<BMLoopNorEditData>,
    pub lidx_to_lnor_editdata: Vec<Option<usize>>,
    pub cd_custom_normal_offset: i32,
    pub totloop: i32,
}

fn bm_loop_normal_mark_indiv_do_loop(
    bm: &BMesh,
    l: Option<usize>,
    loops: &mut [bool],
    totloopsel: &mut i32,
    do_all_loops_of_vert: bool,
) {
    let Some(l) = l else { return };
    if loops[l] {
        return;
    }
    loops[l] = true;
    *totloopsel += 1;
    if do_all_loops_of_vert {
        for lfan in bm.vert_loops(bm.loops[l].v) {
            if !loops[lfan] {
                loops[lfan] = true;
                *totloopsel += 1;
            }
        }
    } else if let Some(spacearr) = &bm.lnor_spacearr {
        // Mark all loops in the same smooth fan.
        if let Some(space) = spacearr
            .lspacearr
            .get(l)
            .copied()
            .flatten()
            .map(|i| &spacearr.spaces[i])
        {
            if !space.is_single {
                for &lfan in &space.loops {
                    if !loops[lfan] {
                        loops[lfan] = true;
                        *totloopsel += 1;
                    }
                }
            }
        }
    }
}

fn bm_loop_normal_mark_verts_impl(
    bm: &BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
    totloopsel: &mut i32,
) {
    for v in 0..bm.verts.len() {
        if bm.verts[v].head.flag_test(BM_ELEM_SELECT) {
            for l in bm.vert_loops(v) {
                bm_loop_normal_mark_indiv_do_loop(
                    bm,
                    Some(l),
                    loops,
                    totloopsel,
                    do_all_loops_of_vert,
                );
            }
        }
    }
}

fn bm_loop_normal_mark_edges_impl(
    bm: &BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
    totloopsel: &mut i32,
) {
    for e in 0..bm.edges.len() {
        if !bm.edges[e].head.flag_test(BM_ELEM_SELECT) {
            continue;
        }
        for l in bm.edge_loops(e) {
            bm_loop_normal_mark_indiv_do_loop(
                bm,
                Some(l),
                loops,
                totloopsel,
                do_all_loops_of_vert,
            );
            // A selected edge selects two loops in each of its faces.
            let next = bm.loop_next(l);
            let other = if bm.edges[e].v1 == bm.loops[next].v
                || bm.edges[e].v2 == bm.loops[next].v
            {
                next
            } else {
                bm.loop_prev(l)
            };
            bm_loop_normal_mark_indiv_do_loop(
                bm,
                Some(other),
                loops,
                totloopsel,
                do_all_loops_of_vert,
            );
        }
    }
}

fn bm_loop_normal_mark_faces_impl(
    bm: &BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
    totloopsel: &mut i32,
) {
    for f in 0..bm.faces.len() {
        if bm.faces[f].head.flag_test(BM_ELEM_SELECT) {
            for l in bm.faces[f].loops.clone() {
                bm_loop_normal_mark_indiv_do_loop(
                    bm,
                    Some(l),
                    loops,
                    totloopsel,
                    do_all_loops_of_vert,
                );
            }
        }
    }
}

fn bm_loop_normal_mark_verts(
    bm: &mut BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
) -> i32 {
    bm.elem_index_ensure(BM_LOOP);
    debug_assert!(bm.lnor_spacearr.is_some());
    let mut totloopsel = 0;
    bm_loop_normal_mark_verts_impl(bm, loops, do_all_loops_of_vert, &mut totloopsel);
    totloopsel
}

fn bm_loop_normal_mark_edges(
    bm: &mut BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
) -> i32 {
    bm.elem_index_ensure(BM_LOOP);
    debug_assert!(bm.lnor_spacearr.is_some());
    let mut totloopsel = 0;
    bm_loop_normal_mark_edges_impl(bm, loops, do_all_loops_of_vert, &mut totloopsel);
    totloopsel
}

fn bm_loop_normal_mark_faces(
    bm: &mut BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
) -> i32 {
    bm.elem_index_ensure(BM_LOOP);
    debug_assert!(bm.lnor_spacearr.is_some());
    let mut totloopsel = 0;
    bm_loop_normal_mark_faces_impl(bm, loops, do_all_loops_of_vert, &mut totloopsel);
    totloopsel
}

/// Loop of face `f` at vertex `v` (`BM_face_vert_share_loop`).
fn bm_face_vert_share_loop(bm: &BMesh, f: usize, v: usize) -> Option<usize> {
    bm.faces[f]
        .loops
        .iter()
        .copied()
        .find(|&l| bm.loops[l].v == v)
}

/// `bm_loop_normal_mark_indiv`: mark loops to edit under mixed selection
/// modes, using face selection history when available.
fn bm_loop_normal_mark_indiv(
    bm: &mut BMesh,
    loops: &mut [bool],
    do_all_loops_of_vert: bool,
) -> i32 {
    const SCE_SELECT_VERTEX: i16 = 1;
    const SCE_SELECT_EDGE: i16 = 2;
    const SCE_SELECT_FACE: i16 = 4;
    let mut totloopsel = 0;
    let sel_verts = bm.selectmode & SCE_SELECT_VERTEX != 0;
    let sel_edges = bm.selectmode & SCE_SELECT_EDGE != 0;
    let sel_faces = bm.selectmode & SCE_SELECT_FACE != 0;
    let use_sel_face_history = sel_faces && (sel_edges || sel_verts);
    bm.elem_index_ensure(BM_LOOP);
    debug_assert!(bm.lnor_spacearr.is_some());

    if use_sel_face_history {
        // Last selected to first; verts/edges selected before a face
        // identify the loops of that face to edit.
        let history = bm.selected.clone();
        for (i, ese) in history.iter().enumerate().rev() {
            if ese.htype != BM_FACE {
                continue;
            }
            for ese_prev in &history[..i] {
                match ese_prev.htype {
                    BM_VERT => {
                        let l = bm_face_vert_share_loop(bm, ese.index, ese_prev.index);
                        bm_loop_normal_mark_indiv_do_loop(
                            bm,
                            l,
                            loops,
                            &mut totloopsel,
                            do_all_loops_of_vert,
                        );
                    }
                    BM_EDGE => {
                        let (v1, v2) = (bm.edges[ese_prev.index].v1, bm.edges[ese_prev.index].v2);
                        for v in [v1, v2] {
                            let l = bm_face_vert_share_loop(bm, ese.index, v);
                            bm_loop_normal_mark_indiv_do_loop(
                                bm,
                                l,
                                loops,
                                &mut totloopsel,
                                do_all_loops_of_vert,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if totloopsel == 0 {
        if sel_faces {
            bm_loop_normal_mark_faces_impl(bm, loops, do_all_loops_of_vert, &mut totloopsel);
        }
        if sel_edges {
            bm_loop_normal_mark_edges_impl(bm, loops, do_all_loops_of_vert, &mut totloopsel);
        }
        if sel_verts {
            bm_loop_normal_mark_verts_impl(bm, loops, do_all_loops_of_vert, &mut totloopsel);
        }
    }
    totloopsel
}

fn loop_normal_editdata_init(bm: &BMesh, v: usize, l: usize) -> BMLoopNorEditData {
    let clnor = bm
        .loop_clnors
        .as_ref()
        .and_then(|c| c.get(l).copied())
        .unwrap_or([0, 0]);
    let custom_normal = bm
        .lnor_spacearr
        .as_ref()
        .and_then(|s| {
            s.lspacearr
                .get(l)
                .copied()
                .flatten()
                .map(|i| lnor_space_custom_data_to_normal(&s.spaces[i], clnor))
        })
        .unwrap_or(bm.verts[v].no);
    BMLoopNorEditData {
        loop_index: l as i32,
        loop_: l,
        niloc: custom_normal,
        nloc: custom_normal,
        loc: bm.verts[v].co,
        clnors_data: clnor,
    }
}

/// `BM_loop_normal_editdata_array_init_with_htype`.
pub fn bm_loop_normal_editdata_array_init_with_htype(
    bm: &mut BMesh,
    do_all_loops_of_vert: bool,
    htype_override: u8,
) -> BMLoopNorEditDataArray {
    debug_assert_eq!(bm.spacearr_dirty, 0);
    let mut array = BMLoopNorEditDataArray {
        lidx_to_lnor_editdata: vec![None; bm.loops.len()],
        cd_custom_normal_offset: 0,
        ..Default::default()
    };
    if bm.loop_clnors.is_none() {
        bm.loop_clnors = Some(vec![[0, 0]; bm.loops.len()]);
    }
    bm.elem_index_ensure(BM_LOOP);
    let mut loops = vec![false; bm.loops.len()];
    let totloopsel = if htype_override != 0 {
        debug_assert!(matches!(htype_override, BM_VERT | BM_EDGE | BM_FACE));
        match htype_override {
            BM_VERT => bm_loop_normal_mark_verts(bm, &mut loops, do_all_loops_of_vert),
            BM_EDGE => bm_loop_normal_mark_edges(bm, &mut loops, do_all_loops_of_vert),
            _ => bm_loop_normal_mark_faces(bm, &mut loops, do_all_loops_of_vert),
        }
    } else {
        bm_loop_normal_mark_indiv(bm, &mut loops, do_all_loops_of_vert)
    };
    if totloopsel > 0 {
        for v in 0..bm.verts.len() {
            for l in bm.vert_loops(v) {
                if loops[l] {
                    array.lidx_to_lnor_editdata[l] = Some(array.lnor_editdata.len());
                    array.lnor_editdata.push(loop_normal_editdata_init(bm, v, l));
                }
            }
        }
        array.totloop = totloopsel;
    }
    array
}

/// `BM_loop_normal_editdata_array_init`.
pub fn bm_loop_normal_editdata_array_init(
    bm: &mut BMesh,
    do_all_loops_of_vert: bool,
) -> BMLoopNorEditDataArray {
    bm_loop_normal_editdata_array_init_with_htype(bm, do_all_loops_of_vert, 0)
}

/// `BM_loop_normal_editdata_array_free`: consume the array.
pub fn bm_loop_normal_editdata_array_free(_array: BMLoopNorEditDataArray) {}

/* ------------------------------------------------------------------ */
/* Custom normals / vector layer conversion.                          */

/// `BM_custom_loop_normals_to_vector_layer`: decode clnors into the
/// free-form loop normal vector layer. False when no clnor layer.
pub fn bm_custom_loop_normals_to_vector_layer(bm: &mut BMesh) -> bool {
    if bm.loop_clnors.is_none() {
        return false;
    }
    bm_lnorspace_update(bm);
    if bm.loop_normal_vectors.is_none() {
        bm.loop_normal_vectors = Some(vec![[0.0; 3]; bm.loops.len()]);
    }
    let clnors = bm.loop_clnors.clone().unwrap_or_default();
    let spacearr = bm.lnor_spacearr.clone().unwrap_or_default();
    let vectors = bm.loop_normal_vectors.as_mut().expect("layer ensured");
    for l in 0..bm.loops.len() {
        if let Some(space) = spacearr
            .lspacearr
            .get(l)
            .copied()
            .flatten()
            .map(|i| &spacearr.spaces[i])
        {
            vectors[l] = lnor_space_custom_data_to_normal(space, clnors[l]);
        }
    }
    true
}

/// `BM_custom_loop_normals_from_vector_layer`: encode the vector layer
/// back into clnors, optionally adding sharp edges to split fans.
pub fn bm_custom_loop_normals_from_vector_layer(bm: &mut BMesh, add_sharp_edges: bool) {
    if bm.loop_clnors.is_none() || bm.loop_normal_vectors.is_none() {
        return;
    }
    if bm.lnor_spacearr.is_none() {
        bm.lnor_spacearr = Some(MLoopNorSpaceArray::default());
    }
    let mut spacearr = bm.lnor_spacearr.take().unwrap_or_default();
    let mut clnors = bm.loop_clnors.take().unwrap_or_default();
    bm_mesh_loops_custom_normals_set(
        bm,
        &[],
        &[],
        &mut spacearr,
        &mut clnors,
        None,
        add_sharp_edges,
    );
    bm.lnor_spacearr = Some(spacearr);
    bm.loop_clnors = Some(clnors);
    bm.spacearr_dirty &= !(BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two triangles sharing edge 1-2, folded; all smooth.
    fn folded() -> BMesh {
        let mut bm = BMesh::default();
        for co in [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 0.0, 1.0],
        ] {
            bm.verts.push(BMVert {
                co,
                ..Default::default()
            });
        }
        for (v1, v2) in [(0, 1), (1, 2), (2, 0), (1, 3), (3, 2)] {
            bm.edges.push(BMEdge {
                head: BMHeader {
                    hflag: BM_ELEM_SMOOTH,
                    ..Default::default()
                },
                v1,
                v2,
            });
        }
        for (v, e, f) in [(0, 0, 0), (1, 1, 0), (2, 2, 0), (1, 3, 1), (3, 4, 1), (2, 1, 1)] {
            bm.loops.push(BMLoop {
                v,
                e,
                f,
                ..Default::default()
            });
        }
        for loops in [vec![0, 1, 2], vec![3, 4, 5]] {
            bm.faces.push(BMFace {
                head: BMHeader {
                    hflag: BM_ELEM_SMOOTH,
                    ..Default::default()
                },
                loops,
                no: [0.0; 3],
                mat_nr: 0,
            });
        }
        bm
    }

    #[test]
    fn face_and_vert_normals() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        assert_eq!(bm.faces[0].no, [0.0, 0.0, 1.0]);
        // Face 1 winds (1,0,0)->(1,0,1)->(1,1,0), so its normal is -X.
        assert_eq!(bm.faces[1].no, [-1.0, 0.0, 0.0]);
        let no = bm.verts[1].no;
        assert!((dot3(no, no) - 1.0).abs() < 1e-5);
        assert!(no[2] > 0.0 && no[0] < 0.0, "averaged across the fold: {no:?}");
    }

    #[test]
    fn split_loop_normals_smooth_vs_sharp() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        let vcos: Vec<Float3> = bm.verts.iter().map(|v| v.co).collect();
        let vnos: Vec<Float3> = bm.verts.iter().map(|v| v.no).collect();
        let fnos: Vec<Float3> = bm.faces.iter().map(|f| f.no).collect();
        let mut lnos = vec![[0.0; 3]; bm.loops.len()];
        bm_loops_calc_normal_vcos(&mut bm, &vcos, &vnos, &fnos, true, &mut lnos, None, None, false);
        // Loops at shared vert 1 (loops 1 and 3) share the fan normal.
        assert_eq!(lnos[1], lnos[3]);
        assert_ne!(lnos[1], bm.faces[0].no);

        // Mark shared edge sharp: fans split, loop normals = face normals.
        bm.edges[1].head.flag_disable(BM_ELEM_SMOOTH);
        let mut lnos2 = vec![[0.0; 3]; bm.loops.len()];
        bm_loops_calc_normal_vcos(
            &mut bm,
            &vcos,
            &vnos,
            &fnos,
            true,
            &mut lnos2,
            None,
            None,
            false,
        );
        assert_eq!(lnos2[1], bm.faces[0].no);
        assert_eq!(lnos2[3], bm.faces[1].no);
    }

    #[test]
    fn sharp_from_angle_and_cyclic_fan() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        bm_edges_sharp_from_angle_set(&mut bm, 0.5);
        assert!(!bm.edges[1].head.flag_test(BM_ELEM_SMOOTH));
        // Boundary edges are not manifold-smooth, fan is not cyclic.
        bm_normals_loops_edges_tag(&mut bm, true);
        assert!(!bm_loop_check_cyclic_smooth_fan(&mut bm, 0));
    }

    #[test]
    fn clnor_round_trip_via_vector_layer() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        bm.loop_clnors = Some(vec![[0, 0]; bm.loops.len()]);
        bm.loop_normal_vectors = Some(vec![[0.0, 0.0, 1.0]; bm.loops.len()]);
        bm_custom_loop_normals_from_vector_layer(&mut bm, false);
        assert!(bm_custom_loop_normals_to_vector_layer(&mut bm));
        let vectors = bm.loop_normal_vectors.as_ref().unwrap();
        for v in vectors {
            assert!(dot3(*v, [0.0, 0.0, 1.0]) > 0.99, "decoded {v:?}");
        }
    }

    #[test]
    fn lnorspace_invalidate_and_editdata() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        bm_lnorspace_update(&mut bm);
        assert!(bm.lnor_spacearr.is_some());
        assert_eq!(bm.spacearr_dirty, 0);
        bm.verts[1].head.flag_enable(BM_ELEM_SELECT);
        bm.totvertsel = 1;
        bm_lnorspace_invalidate(&mut bm, false);
        assert!(bm.spacearr_dirty & BM_SPACEARR_DIRTY != 0);
        bm_lnorspace_rebuild(&mut bm, true);
        assert_eq!(bm.spacearr_dirty, 0);
        let array = bm_loop_normal_editdata_array_init_with_htype(&mut bm, false, BM_VERT);
        assert_eq!(array.totloop, 2, "both loops at selected vert");
        bm_loop_normal_editdata_array_free(array);
    }

    #[test]
    fn partial_and_external_normals() {
        let mut bm = folded();
        let info = BMPartialUpdate {
            verts: vec![0],
            faces: vec![0],
            params: BMPartialUpdateParams {
                do_normals: true,
                do_tessellate: false,
            },
        };
        bm_mesh_normals_update_with_partial(&mut bm, &info);
        assert_eq!(bm.faces[0].no, [0.0, 0.0, 1.0]);
        assert_eq!(bm.faces[1].no, [0.0; 3]);
        bm_mesh_normals_update(&mut bm);
        let vcos: Vec<Float3> = bm.verts.iter().map(|v| v.co).collect();
        let fnos: Vec<Float3> = bm.faces.iter().map(|f| f.no).collect();
        let mut vnos = vec![[0.0; 3]; 4];
        bm_verts_calc_normal_vcos(&mut bm, &fnos, &vcos, &mut vnos);
        assert_eq!(vnos[0], [0.0, 0.0, 1.0]);
    }
}
