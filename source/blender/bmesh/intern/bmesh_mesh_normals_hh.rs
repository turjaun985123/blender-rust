//! Rust port of upstream Blender file
//! `source/blender/bmesh/intern/bmesh_mesh_normals.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Normal-calculation API declarations. Element types come from
//! `bmesh_class.hh`; minimal index-addressed local copies keep this file
//! self-contained, with miniature implementations of the core entry
//! points. The full port (loop-normal fans, custom normals, lnor spaces)
//! is `bmesh_mesh_normals_cc.rs`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_normals.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 119;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_TAG: u8 = 1 << 4;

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

/// Minimal local `BMesh`, including the loop-normal-space state the
/// header's lnor functions manipulate.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
    pub selectmode: i16,
    pub totvertsel: i32,
    /// Encoded custom loop normals (`custom_normal` layer), per loop.
    pub loop_clnors: Option<Vec<[i16; 2]>>,
    /// Free-form loop normal vectors (`CD_NORMAL` layer), per loop.
    pub loop_normal_vectors: Option<Vec<Float3>>,
    /// `spacearr_dirty` bits (`BM_SPACEARR_DIRTY*`).
    pub spacearr_dirty: u8,
    /// Whether a loop-normal space array exists (`lnor_spacearr`).
    pub has_lnor_spacearr: bool,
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
    /// Loops using edge `e` (radial cycle).
    pub fn edge_loops(&self, e: usize) -> Vec<usize> {
        self.loops
            .iter()
            .enumerate()
            .filter(|(_, l)| l.e == e)
            .map(|(i, _)| i)
            .collect()
    }
}

pub const BM_SPACEARR_DIRTY: u8 = 1 << 0;
pub const BM_SPACEARR_DIRTY_ALL: u8 = 1 << 1;

/// `BMPartialUpdate_Params` (from `bmesh_mesh_partial_update.hh`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMPartialUpdateParams {
    pub do_normals: bool,
    pub do_tessellate: bool,
}

/// `BMPartialUpdate`: cached subset of geometry for partial updates.
#[derive(Clone, Debug, Default)]
pub struct BMPartialUpdate {
    pub verts: Vec<usize>,
    pub faces: Vec<usize>,
    pub params: BMPartialUpdateParams,
}

/// `BMeshNormalsUpdate_Params`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMeshNormalsUpdateParams {
    /// When calculating tessellation as well as normals, tessellate &
    /// calculate face normals for improved performance.
    pub face_normals: bool,
}

impl Default for BMeshNormalsUpdateParams {
    fn default() -> Self {
        Self { face_normals: true }
    }
}

/* Small vector helpers (BLI_math_vector equivalents). */

pub fn sub(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn dot(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn normalize(v: Float3) -> Float3 {
    let len = dot(v, v).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0; 3]
    }
}

/// Face normal by Newell's method (`BM_face_calc_normal`).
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
    normalize(no)
}

/// Angle-weighted vertex normal accumulation for one vertex, mirroring
/// `bm_vert_calc_normals_accum`: each incident face contributes its
/// normal weighted by the corner angle at this vertex.
fn vert_normal_accum(bm: &BMesh, v: usize, vcos: Option<&[Float3]>, fnos: Option<&[Float3]>) -> Float3 {
    let co = |i: usize| vcos.map_or(bm.verts[i].co, |vcos| vcos[i]);
    let mut no = [0.0f32; 3];
    for (f, face) in bm.faces.iter().enumerate() {
        let verts = bm.face_verts(f);
        for (i, &fv) in verts.iter().enumerate() {
            if fv != v {
                continue;
            }
            let prev = verts[(i + verts.len() - 1) % verts.len()];
            let next = verts[(i + 1) % verts.len()];
            let e1 = normalize(sub(co(prev), co(v)));
            let e2 = normalize(sub(co(next), co(v)));
            let angle = dot(e1, e2).clamp(-1.0, 1.0).acos();
            let f_no = fnos.map_or(face.no, |fnos| fnos[f]);
            no = add(no, [f_no[0] * angle, f_no[1] * angle, f_no[2] * angle]);
        }
    }
    no
}

fn vert_normal(bm: &BMesh, v: usize, vcos: Option<&[Float3]>, fnos: Option<&[Float3]>) -> Float3 {
    let no = normalize(vert_normal_accum(bm, v, vcos, fnos));
    if no != [0.0; 3] {
        return no;
    }
    // Coincident-vertex fallback, then position fallback (upstream).
    let co_v = vcos.map_or(bm.verts[v].co, |vcos| vcos[v]);
    let mut accum = [0.0f32; 3];
    for e in &bm.edges {
        let other = if e.v1 == v {
            Some(e.v2)
        } else if e.v2 == v {
            Some(e.v1)
        } else {
            None
        };
        if let Some(other) = other {
            let co_other = vcos.map_or(bm.verts[other].co, |vcos| vcos[other]);
            if co_other == co_v {
                accum = add(accum, vert_normal_accum(bm, other, vcos, fnos));
            }
        }
    }
    let no = normalize(accum);
    if no != [0.0; 3] {
        no
    } else {
        normalize(co_v)
    }
}

/// `BM_mesh_normals_update_ex`: update face (optionally) and vertex normals.
pub fn bm_mesh_normals_update_ex(bm: &mut BMesh, params: &BMeshNormalsUpdateParams) {
    if params.face_normals {
        for f in 0..bm.faces.len() {
            bm.faces[f].no = bm_face_calc_normal(bm, f, None);
        }
    }
    for v in 0..bm.verts.len() {
        bm.verts[v].no = vert_normal(bm, v, None, None);
    }
}

/// `BM_mesh_normals_update`.
pub fn bm_mesh_normals_update(bm: &mut BMesh) {
    bm_mesh_normals_update_ex(bm, &BMeshNormalsUpdateParams { face_normals: true });
}

/// `BM_mesh_normals_update_with_partial_ex`: update only the listed
/// faces/verts. No-op when both lists are empty.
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
        bm.verts[v].no = vert_normal(bm, v, None, None);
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

/// `BM_verts_calc_normal_vcos`: vertex normals from external coords and
/// face normals into `vnos`.
pub fn bm_verts_calc_normal_vcos(bm: &BMesh, fnos: &[Float3], vcos: &[Float3], vnos: &mut [Float3]) {
    for v in 0..bm.verts.len().min(vnos.len()) {
        vnos[v] = vert_normal(bm, v, Some(vcos), Some(fnos));
    }
}

/// `BM_normals_loops_edges_tag`: clear loop tags; when `do_edges`, tag
/// smooth manifold edges whose radial loops have opposite verts.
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
    }
    let mut loop_index = 0;
    for f in 0..bm.faces.len() {
        bm.faces[f].head.index = f as i32;
        for l in bm.faces[f].loops.clone() {
            bm.loops[l].head.index = loop_index;
            loop_index += 1;
            bm.loops[l].head.flag_disable(BM_ELEM_TAG);
        }
    }
}

/// Whether an edge is smooth ignoring the angle test
/// (`bm_edge_is_smooth_no_angle_test`): manifold, compatible winding,
/// edge and both faces smooth.
pub fn bm_edge_is_smooth_no_angle_test(bm: &BMesh, e: usize) -> bool {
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

/// `BM_edges_sharp_from_angle_set`: mark edges sharp (clear `SMOOTH`)
/// where the face-normal angle exceeds `split_angle` radians.
pub fn bm_edges_sharp_from_angle_set(bm: &mut BMesh, split_angle: f32) {
    if split_angle >= std::f32::consts::PI {
        return;
    }
    let split_angle_cos = split_angle.cos();
    for e in 0..bm.edges.len() {
        if bm.edge_loops(e).is_empty() {
            continue;
        }
        let mut is_smooth = false;
        if bm_edge_is_smooth_no_angle_test(bm, e) {
            let radial = bm.edge_loops(e);
            let d = dot(
                bm.faces[bm.loops[radial[0]].f].no,
                bm.faces[bm.loops[radial[1]].f].no,
            );
            if d >= split_angle_cos {
                is_smooth = true;
            } else {
                // Only tag sharp when it is due to the angle threshold.
                bm.edges[e].head.flag_disable(BM_ELEM_SMOOTH);
            }
        }
        bm.edges[e].head.flag_set(BM_ELEM_TAG, is_smooth);
    }
}

/// Step from a loop to the next loop of the same vertex around a smooth
/// fan (`BM_vert_step_fan_loop`): cross the loop's edge to the radial
/// loop, then take its `next` loop if that lands on the same vertex.
/// Returns the loop and the edge crossed.
pub fn bm_vert_step_fan_loop(bm: &BMesh, l: usize) -> Option<(usize, usize)> {
    let v = bm.loops[l].v;
    let e = bm.loops[l].e;
    let radial = bm.edge_loops(e);
    if radial.len() != 2 {
        return None;
    }
    let other = if radial[0] == l { radial[1] } else { radial[0] };
    // The loop after `other` in its face starts at other's next vertex;
    // the fan continues at the loop of that face whose vert is `v`.
    let f = bm.loops[other].f;
    let loops = &bm.faces[f].loops;
    let pos = loops.iter().position(|&x| x == other)?;
    let next_loop = loops[(pos + 1) % loops.len()];
    if bm.loops[next_loop].v == v {
        Some((next_loop, e))
    } else {
        None
    }
}

/// `BM_loop_check_cyclic_smooth_fan`: walk the fan from `l_curr`, tagging
/// loops; true when the walk returns to the start through smooth
/// (tagged) edges only. Edge tags must be set up beforehand
/// (`BM_normals_loops_edges_tag` / sharp tagging).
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

/// `BM_loops_calc_normal_vcos` (miniature): loop normals from external
/// coords. Without split normals, smooth faces use vertex normals and
/// flat faces face normals; with split normals this miniature averages
/// face normals over each smooth fan (full fan/clnor handling in the
/// `.cc` port).
pub fn bm_loops_calc_normal_vcos(
    bm: &BMesh,
    vcos: &[Float3],
    vnos: &[Float3],
    fnos: &[Float3],
    use_split_normals: bool,
    r_lnos: &mut [Float3],
) {
    if !use_split_normals {
        for (f, face) in bm.faces.iter().enumerate() {
            let flat = !face.head.flag_test(BM_ELEM_SMOOTH);
            for &l in &face.loops {
                r_lnos[l] = if flat {
                    fnos.get(f).copied().unwrap_or(face.no)
                } else {
                    vnos.get(bm.loops[l].v)
                        .copied()
                        .unwrap_or(bm.verts[bm.loops[l].v].no)
                };
            }
        }
        return;
    }
    // Split normals: angle-weighted average over faces connected through
    // smooth edges at each vertex, computed per loop by fan walk.
    let mut edge_smooth = vec![false; bm.edges.len()];
    for e in 0..bm.edges.len() {
        edge_smooth[e] = bm_edge_is_smooth_no_angle_test(bm, e);
    }
    for l in 0..bm.loops.len() {
        let v = bm.loops[l].v;
        let mut fan_faces = vec![bm.loops[l].f];
        // Walk both directions around the vertex through smooth edges.
        for _ in 0..2 {
            let mut current = l;
            loop {
                let e = bm.loops[current].e;
                if !edge_smooth[e] {
                    break;
                }
                match bm_vert_step_fan_loop(bm, current) {
                    Some((next, _)) if next != l && !fan_faces.contains(&bm.loops[next].f) => {
                        fan_faces.push(bm.loops[next].f);
                        current = next;
                    }
                    _ => break,
                }
            }
            // Other direction: start from the previous loop of the face.
            let f = bm.loops[l].f;
            let loops = &bm.faces[f].loops;
            let pos = loops.iter().position(|&x| x == l).unwrap_or(0);
            let prev = loops[(pos + loops.len() - 1) % loops.len()];
            let e = bm.loops[prev].e;
            if edge_smooth[e] {
                let radial = bm.edge_loops(e);
                if radial.len() == 2 {
                    let other = if radial[0] == prev { radial[1] } else { radial[0] };
                    if bm.loops[other].v == v && !fan_faces.contains(&bm.loops[other].f) {
                        fan_faces.push(bm.loops[other].f);
                    }
                }
            }
            break;
        }
        let mut no = [0.0f32; 3];
        for &f in &fan_faces {
            let verts = bm.face_verts(f);
            if let Some(i) = verts.iter().position(|&fv| fv == v) {
                let prev = verts[(i + verts.len() - 1) % verts.len()];
                let next = verts[(i + 1) % verts.len()];
                let e1 = normalize(sub(vcos[prev], vcos[v]));
                let e2 = normalize(sub(vcos[next], vcos[v]));
                let angle = dot(e1, e2).clamp(-1.0, 1.0).acos();
                let f_no = fnos.get(f).copied().unwrap_or(bm.faces[f].no);
                no = add(no, [f_no[0] * angle, f_no[1] * angle, f_no[2] * angle]);
            }
        }
        let no = normalize(no);
        r_lnos[l] = if no == [0.0; 3] {
            fnos.get(bm.loops[l].f)
                .copied()
                .unwrap_or(bm.faces[bm.loops[l].f].no)
        } else {
            no
        };
    }
}

/// `BM_lnorspace_invalidate` (miniature): mark the loop-normal space
/// dirty; all-dirty when requested or when more than half the verts are
/// selected (upstream threshold).
pub fn bm_lnorspace_invalidate(bm: &mut BMesh, do_invalidate_all: bool) {
    if bm.spacearr_dirty & BM_SPACEARR_DIRTY_ALL != 0 {
        return;
    }
    if do_invalidate_all || bm.totvertsel > bm.totvert() / 2 {
        bm.spacearr_dirty |= BM_SPACEARR_DIRTY_ALL;
    } else {
        bm.spacearr_dirty |= BM_SPACEARR_DIRTY;
    }
}

/// `BM_lnorspace_update` (miniature): recompute loop normals into the
/// encoded layer's presence and clear dirty bits. Encoding itself is in
/// the `.cc` port.
pub fn bm_lnorspace_update(bm: &mut BMesh) {
    if bm.loop_clnors.is_none() {
        bm.loop_clnors = Some(vec![[0, 0]; bm.loops.len()]);
    }
    bm.has_lnor_spacearr = true;
    bm.spacearr_dirty &= !(BM_SPACEARR_DIRTY | BM_SPACEARR_DIRTY_ALL);
}

/// `BMLoopNorEditData`: per-loop data for custom-normal editing.
#[derive(Clone, Debug)]
pub struct BMLoopNorEditData {
    pub loop_index: i32,
    pub loop_: usize,
    /// Initial normal location.
    pub niloc: Float3,
    /// Current normal location.
    pub nloc: Float3,
    /// Encoded custom normal for this loop, when present.
    pub clnors_data: Option<[i16; 2]>,
}

/// `BMLoopNorEditDataArray`.
#[derive(Clone, Debug, Default)]
pub struct BMLoopNorEditDataArray {
    pub lnor_editdata: Vec<BMLoopNorEditData>,
    /// Loop index -> edit-data index, `None` for unmarked loops.
    pub lidx_to_lnor_editdata: Vec<Option<usize>>,
    pub cd_custom_normal_offset: i32,
    pub totloop: i32,
}

/// `BM_loop_normal_editdata_array_init_with_htype` (miniature): mark
/// loops of selected elements of the given type (or the mesh select
/// mode when `htype_override` is 0).
pub fn bm_loop_normal_editdata_array_init_with_htype(
    bm: &mut BMesh,
    do_all_loops_of_vert: bool,
    htype_override: u8,
) -> BMLoopNorEditDataArray {
    if bm.loop_clnors.is_none() {
        bm.loop_clnors = Some(vec![[0, 0]; bm.loops.len()]);
    }
    let mut marked = vec![false; bm.loops.len()];
    let htype = if htype_override != 0 {
        htype_override
    } else if bm.selectmode & 1 != 0 {
        1 // BM_VERT
    } else if bm.selectmode & 2 != 0 {
        2 // BM_EDGE
    } else {
        8 // BM_FACE
    };
    match htype {
        1 => {
            for l in 0..bm.loops.len() {
                if bm.verts[bm.loops[l].v].head.flag_test(BM_ELEM_SELECT) {
                    marked[l] = true;
                }
            }
        }
        2 => {
            for l in 0..bm.loops.len() {
                if bm.edges[bm.loops[l].e].head.flag_test(BM_ELEM_SELECT) {
                    marked[l] = true;
                }
            }
        }
        _ => {
            for f in 0..bm.faces.len() {
                if bm.faces[f].head.flag_test(BM_ELEM_SELECT) {
                    for &l in &bm.faces[f].loops {
                        marked[l] = true;
                    }
                }
            }
        }
    }
    if do_all_loops_of_vert {
        let verts: Vec<usize> = (0..bm.loops.len())
            .filter(|&l| marked[l])
            .map(|l| bm.loops[l].v)
            .collect();
        for l in 0..bm.loops.len() {
            if verts.contains(&bm.loops[l].v) {
                marked[l] = true;
            }
        }
    }
    let mut array = BMLoopNorEditDataArray {
        lidx_to_lnor_editdata: vec![None; bm.loops.len()],
        cd_custom_normal_offset: 0,
        totloop: bm.totloop(),
        ..Default::default()
    };
    for l in 0..bm.loops.len() {
        if marked[l] {
            array.lidx_to_lnor_editdata[l] = Some(array.lnor_editdata.len());
            let no = bm.verts[bm.loops[l].v].no;
            array.lnor_editdata.push(BMLoopNorEditData {
                loop_index: l as i32,
                loop_: l,
                niloc: no,
                nloc: no,
                clnors_data: bm.loop_clnors.as_ref().map(|c| c[l]),
            });
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two triangles sharing an edge, folded 90 degrees.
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
        // Face 0: 0,1,2 (normal +Z). Face 1: 1,3,2.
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
                ..Default::default()
            });
        }
        bm
    }

    #[test]
    fn normals_update_face_and_vert() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        assert_eq!(bm.faces[0].no, [0.0, 0.0, 1.0]);
        // Shared vert normal is between the two face normals, unit length.
        let no = bm.verts[1].no;
        assert!((dot(no, no) - 1.0).abs() < 1e-5);
        assert!(no[2] > 0.0);
    }

    #[test]
    fn sharp_from_angle_marks_fold() {
        let mut bm = folded();
        bm_mesh_normals_update(&mut bm);
        bm_edges_sharp_from_angle_set(&mut bm, 0.5); // ~28 degrees
        assert!(!bm.edges[1].head.flag_test(BM_ELEM_SMOOTH));
        assert!(!bm.edges[1].head.flag_test(BM_ELEM_TAG));
    }

    #[test]
    fn partial_update_only_listed() {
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
    }
}
