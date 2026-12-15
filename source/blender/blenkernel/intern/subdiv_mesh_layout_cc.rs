//! Layout of a subdivided mesh: how many verts/edges/faces/corners a
//! given resolution produces, where each coarse face's inner elements
//! live, and traversals filling ptex coords, edges and face corners
//! for both regular (quad) and special (non-quad) coarse faces.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_mesh_layout.cc";
pub const ORIGINAL_LINES: u32 = 1227;
pub const STATUS: &str = "written-partial: parallel_for chunking replaced by sequential loops; Mesh access reduced to plain topology slices";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PtexCoord {
    pub ptex_face_index: i32,
    pub u: f32,
    pub v: f32,
}
impl PtexCoord {
    fn new(ptex: i32, u: f32, v: f32) -> Self {
        Self {
            ptex_face_index: ptex,
            u,
            v,
        }
    }
}

/// Coarse topology slices the layout code reads.
#[derive(Clone, Copy, Debug)]
pub struct CoarseMesh<'a> {
    pub verts_num: i32,
    pub edges: &'a [(i32, i32)],
    /// (start corner, corner count) per face.
    pub faces: &'a [(i32, i32)],
    pub corner_verts: &'a [i32],
    pub corner_edges: &'a [i32],
}

pub fn num_ptex_faces_per_face_get(face_size: i32) -> i32 {
    if face_size == 4 {
        1
    } else {
        face_size
    }
}
pub fn num_edges_per_ptex_face_get(resolution: i32) -> i32 {
    2 * (resolution - 1) * resolution
}
pub fn num_inner_edges_per_ptex_face_get(resolution: i32) -> i32 {
    if resolution < 2 {
        0
    } else {
        (resolution - 2) * resolution + (resolution - 1) * (resolution - 1)
    }
}
pub fn num_faces_per_ptex_get(resolution: i32) -> i32 {
    (resolution - 1) * (resolution - 1)
}
pub fn ptex_face_resolution_get(face_size: i32, resolution: i32) -> i32 {
    if face_size == 4 {
        resolution
    } else {
        (resolution >> 1) + 1
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshLayout {
    pub resolution: i32,
    pub verts_num: i32,
    pub edges_num: i32,
    pub faces_num: i32,
    pub corners_num: i32,
    pub edge_verts_start: i32,
    pub inner_verts_start: i32,
    pub inner_edges_start: i32,
    pub inner_vert_offsets: Vec<i32>,
    pub inner_edge_offsets: Vec<i32>,
    pub face_offsets: Vec<i32>,
}
impl MeshLayout {
    pub fn base_edge_verts(&self, edge: i32) -> (i32, i32) {
        let per = self.resolution - 2;
        (self.edge_verts_start + edge * per, per)
    }
    fn range(offsets: &[i32], face: usize) -> (i32, i32) {
        (offsets[face], offsets[face + 1] - offsets[face])
    }
    pub fn inner_verts_by_face(&self, face: usize) -> (i32, i32) {
        Self::range(&self.inner_vert_offsets, face)
    }
    pub fn inner_edges_by_face(&self, face: usize) -> (i32, i32) {
        Self::range(&self.inner_edge_offsets, face)
    }
    pub fn faces_by_base_face(&self, face: usize) -> (i32, i32) {
        Self::range(&self.face_offsets, face)
    }
}

pub fn build_mesh_layout(coarse: &CoarseMesh, resolution: i32) -> MeshLayout {
    let res2 = resolution - 2;
    let no_quad_res = (resolution >> 1) + 1;
    let irregular_per_patch = (no_quad_res - 2) * (no_quad_res - 1);
    let verts_per_edge = resolution - 2;
    let edges_per_edge = resolution - 1;
    let mut layout = MeshLayout {
        resolution,
        edge_verts_start: coarse.verts_num,
        inner_verts_start: coarse.verts_num + coarse.edges.len() as i32 * verts_per_edge,
        inner_edges_start: coarse.edges.len() as i32 * edges_per_edge,
        inner_vert_offsets: vec![0; coarse.faces.len() + 1],
        inner_edge_offsets: vec![0; coarse.faces.len() + 1],
        face_offsets: vec![0; coarse.faces.len() + 1],
        ..Default::default()
    };
    let (mut vert_off, mut edge_off, mut face_off) = (0, 0, 0);
    for (i, &(_, size)) in coarse.faces.iter().enumerate() {
        layout.inner_vert_offsets[i] = vert_off;
        layout.inner_edge_offsets[i] = edge_off;
        layout.face_offsets[i] = face_off;
        let ptex = num_ptex_faces_per_face_get(size);
        if ptex == 1 {
            vert_off += res2 * res2;
            edge_off += num_edges_per_ptex_face_get(resolution - 2) + 4 * verts_per_edge;
            face_off += num_faces_per_ptex_get(resolution);
        } else {
            vert_off += 1 + ptex * irregular_per_patch;
            edge_off += ptex
                * (num_inner_edges_per_ptex_face_get(no_quad_res - 1)
                    + (no_quad_res - 2)
                    + verts_per_edge);
            if no_quad_res >= 3 {
                edge_off += size;
            }
            face_off += ptex * num_faces_per_ptex_get(no_quad_res);
        }
    }
    let n = coarse.faces.len();
    layout.inner_vert_offsets[n] = vert_off;
    layout.inner_edge_offsets[n] = edge_off;
    layout.face_offsets[n] = face_off;
    layout.verts_num = layout.inner_verts_start + vert_off;
    layout.edges_num = layout.inner_edges_start + edge_off;
    layout.faces_num = face_off;
    layout.corners_num = face_off * 4;
    layout
}

struct TraversalContext<'a> {
    coarse: &'a CoarseMesh<'a>,
    layout: &'a MeshLayout,
}
impl<'a> TraversalContext<'a> {
    fn face(&self, i: usize) -> (i32, i32) {
        self.coarse.faces[i]
    }
    fn corner_vert(&self, face: (i32, i32), corner: i32) -> i32 {
        self.coarse.corner_verts[(face.0 + corner) as usize]
    }
    fn corner_edge(&self, face: (i32, i32), corner: i32) -> i32 {
        self.coarse.corner_edges[(face.0 + corner) as usize]
    }
}

// --- Inner vertex ptex coords ---

fn foreach_inner_vertices_regular(
    ctx: &TraversalContext,
    ptex: i32,
    out: &mut [PtexCoord],
) {
    let res = ctx.layout.resolution;
    let inv = 1.0 / (res - 1) as f32;
    let mut idx = 0;
    for y in 1..res - 1 {
        for x in 1..res - 1 {
            out[idx] = PtexCoord::new(ptex, x as f32 * inv, y as f32 * inv);
            idx += 1;
        }
    }
}

fn foreach_inner_vertices_special(
    ctx: &TraversalContext,
    face_index: usize,
    mut ptex: i32,
    out: &mut [PtexCoord],
) {
    let res = ctx.layout.resolution;
    let (_, size) = ctx.face(face_index);
    let pres = ptex_face_resolution_get(size, res);
    let inv = 1.0 / (pres - 1) as f32;
    let mut idx = 0;
    out[idx] = PtexCoord::new(ptex, 1.0, 1.0); // face centre
    idx += 1;
    for _corner in 0..size {
        for y in 1..pres - 1 {
            for x in 1..pres {
                out[idx] = PtexCoord::new(ptex, x as f32 * inv, y as f32 * inv);
                idx += 1;
            }
        }
        ptex += 1;
    }
}

pub fn face_corner_ptex_coord(face_size: i32, face_ptex_offset: i32, corner: i32) -> PtexCoord {
    if face_size == 4 {
        let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let (u, v) = uvs[corner as usize];
        PtexCoord::new(face_ptex_offset, u, v)
    } else {
        PtexCoord::new(face_ptex_offset + corner, 0.0, 0.0)
    }
}

/// Ptex coords of the subdiv verts along one coarse face edge.
pub fn fill_face_corner_edge_ptex_coords(
    layout: &MeshLayout,
    face_size: i32,
    face_ptex_offset: i32,
    corner: i32,
    flip: bool,
    out: &mut [PtexCoord],
) {
    let res = layout.resolution;
    let per_edge = res - 2;
    debug_assert_eq!(out.len() as i32, per_edge);
    if per_edge <= 0 {
        return;
    }
    if face_size == 4 {
        let inv = 1.0 / (res - 1) as f32;
        for i in 0..per_edge {
            let mut fac = (i + 1) as f32 * inv;
            if flip {
                fac = 1.0 - fac;
            }
            if corner >= 2 {
                fac = 1.0 - fac;
            }
            let (u, v) = if corner & 1 == 0 {
                (fac, if corner == 2 { 1.0 } else { 0.0 })
            } else {
                (if corner == 1 { 1.0 } else { 0.0 }, fac)
            };
            out[i as usize] = PtexCoord::new(face_ptex_offset, u, v);
        }
        return;
    }
    // First half of edge in this corner's ptex face, second half in next.
    let per_ptex = (res >> 1) + 1;
    let inv = 1.0 / (per_ptex - 1) as f32;
    let ptex = face_ptex_offset + corner;
    let next_ptex = face_ptex_offset + (corner + 1) % face_size;
    let (mut idx, delta) = if flip {
        (per_edge - 1, -1)
    } else {
        (0, 1)
    };
    for i in 1..per_ptex {
        out[idx as usize] = PtexCoord::new(ptex, i as f32 * inv, 0.0);
        idx += delta;
    }
    for i in 1..per_ptex - 1 {
        out[idx as usize] = PtexCoord::new(next_ptex, 0.0, 1.0 - i as f32 * inv);
        idx += delta;
    }
}

pub fn fill_inner_vert_ptex_coords(
    layout: &MeshLayout,
    coarse: &CoarseMesh,
    face_ptex_offset: &[i32],
    out: &mut [PtexCoord],
) {
    let ctx = TraversalContext { coarse, layout };
    for face in 0..coarse.faces.len() {
        let (start, count) = layout.inner_verts_by_face(face);
        let slice = &mut out[start as usize..(start + count) as usize];
        if coarse.faces[face].1 == 4 {
            foreach_inner_vertices_regular(&ctx, face_ptex_offset[face], slice);
        } else {
            foreach_inner_vertices_special(&ctx, face, face_ptex_offset[face], slice);
        }
    }
}

// --- Edges ---

fn edges_row(edges: &mut [(i32, i32)], mut at: i32, start_vert: i32, per_row: i32) -> i32 {
    let mut v = start_vert;
    for _ in 0..per_row - 1 {
        edges[at as usize] = (v, v + 1);
        at += 1;
        v += 1;
    }
    at
}
fn edges_column(edges: &mut [(i32, i32)], mut at: i32, start_vert: i32, per_row: i32) -> i32 {
    let mut v = start_vert;
    for _ in 0..per_row {
        edges[at as usize] = (v, v + per_row);
        at += 1;
        v += 1;
    }
    at
}

fn foreach_edges_regular(ctx: &TraversalContext, face_index: usize, edges: &mut [(i32, i32)]) {
    let face = ctx.face(face_index);
    let res = ctx.layout.resolution;
    let start_vert = ctx.layout.inner_verts_start + ctx.layout.inner_vert_offsets[face_index];
    let per_edge = res - 2;
    let mut at = edges_row(edges, 0, start_vert, res - 2);
    for row in 0..res - 3 {
        let row_start = start_vert + row * (res - 2);
        at = edges_column(edges, at, row_start, res - 2);
        at = edges_row(edges, at, row_start + res - 2, res - 2);
    }
    for corner in 0..face.1 {
        let coarse_vert = ctx.corner_vert(face, corner);
        let coarse_edge_i = ctx.corner_edge(face, corner);
        let coarse_edge = ctx.coarse.edges[coarse_edge_i as usize];
        let start_edge_vert = ctx.layout.edge_verts_start + coarse_edge_i * per_edge;
        let flip = coarse_edge.1 == coarse_vert;
        let (side_start, side_stride) = match corner {
            0 => (start_vert, 1),
            1 => (start_vert + res - 3, res - 2),
            2 => (start_vert + per_edge * per_edge - 1, -1),
            _ => (start_vert + per_edge * (per_edge - 1), -(res - 2)),
        };
        for i in 0..res - 2 {
            let v1 = if flip {
                start_edge_vert + (res - i - 3)
            } else {
                start_edge_vert + i
            };
            edges[at as usize] = (v1, side_start + side_stride * i);
            at += 1;
        }
    }
}

fn foreach_edges_special(ctx: &TraversalContext, face_index: usize, edges: &mut [(i32, i32)]) {
    let res = ctx.layout.resolution;
    let face = ctx.face(face_index);
    let pres = ptex_face_resolution_get(face.1, res);
    let pinner = pres - 2;
    let inner_per_ptex = (pres - 1) * (pres - 2);
    let per_edge = res - 2;
    let center = ctx.layout.inner_verts_start + ctx.layout.inner_vert_offsets[face_index];
    let start_vert = center + 1;
    let mut at = 0;
    for corner in 0..face.1 {
        let patch_start = start_vert + corner * inner_per_ptex;
        at = edges_row(edges, at, patch_start, pinner + 1);
        for row in 0..pinner - 1 {
            let row_start = patch_start + row * (pinner + 1);
            at = edges_column(edges, at, row_start, pinner + 1);
            at = edges_row(edges, at, row_start + pinner + 1, pinner + 1);
        }
    }
    // Connections between ptex patches.
    for corner in 0..face.1 {
        let next = (corner + 1) % face.1;
        let mut cur = start_vert + corner * inner_per_ptex + pinner;
        let mut nxt = start_vert + next * inner_per_ptex + inner_per_ptex - pres + 1;
        for _ in 0..pinner {
            edges[at as usize] = (cur, nxt);
            at += 1;
            cur += pinner + 1;
            nxt += 1;
        }
    }
    if pres >= 3 {
        for corner in 0..face.1 {
            let end = start_vert + corner * inner_per_ptex + inner_per_ptex - 1;
            edges[at as usize] = (center, end);
            at += 1;
        }
    }
    // Connect patches to boundary.
    let mut prev_corner = face.1 - 1;
    for corner in 0..face.1 {
        let coarse_vert = ctx.corner_vert(face, corner);
        let edge_i = ctx.corner_edge(face, corner);
        let prev_edge_i = ctx.corner_edge(face, prev_corner);
        {
            let coarse_edge = ctx.coarse.edges[edge_i as usize];
            let start_edge_vert = ctx.layout.edge_verts_start + edge_i * per_edge;
            let flip = coarse_edge.1 == coarse_vert;
            let side_start = if pres >= 3 {
                start_vert + inner_per_ptex * corner
            } else {
                center
            };
            for i in 0..pres - 1 {
                let v1 = if flip {
                    start_edge_vert + (res - i - 3)
                } else {
                    start_edge_vert + i
                };
                edges[at as usize] = (v1, side_start + i);
                at += 1;
            }
        }
        if pres >= 3 {
            let coarse_edge = ctx.coarse.edges[prev_edge_i as usize];
            let start_edge_vert = ctx.layout.edge_verts_start + prev_edge_i * per_edge;
            let flip = coarse_edge.1 == coarse_vert;
            let side_start = start_vert + inner_per_ptex * corner;
            for i in 0..pres - 2 {
                let v1 = if flip {
                    start_edge_vert + (res - i - 3)
                } else {
                    start_edge_vert + i
                };
                edges[at as usize] = (v1, side_start + (pinner + 1) * i);
                at += 1;
            }
        }
        prev_corner = corner;
    }
}

pub fn fill_base_edge_edges(
    layout: &MeshLayout,
    base_edges: &[(i32, i32)],
    selection: &[i32],
    edges: &mut [(i32, i32)],
) {
    let per = layout.resolution - 1;
    debug_assert_eq!(edges.len() as i32, selection.len() as i32 * per);
    for (pos, &edge_i) in selection.iter().enumerate() {
        let coarse_edge = base_edges[edge_i as usize];
        let (verts_start, _) = layout.base_edge_verts(edge_i);
        let dst = &mut edges[pos * per as usize..(pos + 1) * per as usize];
        let mut last = coarse_edge.0;
        for i in 0..per - 1 {
            dst[i as usize] = (last, verts_start + i);
            last = verts_start + i;
        }
        dst[(per - 1) as usize] = (last, coarse_edge.1);
    }
}

pub fn fill_inner_edges(layout: &MeshLayout, coarse: &CoarseMesh, edges: &mut [(i32, i32)]) {
    let ctx = TraversalContext { coarse, layout };
    for face in 0..coarse.faces.len() {
        let (start, count) = layout.inner_edges_by_face(face);
        let slice = &mut edges[start as usize..(start + count) as usize];
        if coarse.faces[face].1 == 4 {
            foreach_edges_regular(&ctx, face, slice);
        } else {
            foreach_edges_special(&ctx, face, slice);
        }
    }
}

// --- Face corners (loops) ---

pub struct FaceCornerOutputs<'a> {
    pub corner_verts: Option<&'a mut [i32]>,
    pub corner_edges: Option<&'a mut [i32]>,
    pub corner_ptex_coords: Option<&'a mut [PtexCoord]>,
    pub face_base_corners: Option<&'a mut [i32]>,
}
impl FaceCornerOutputs<'_> {
    pub fn empty() -> Self {
        Self {
            corner_verts: None,
            corner_edges: None,
            corner_ptex_coords: None,
            face_base_corners: None,
        }
    }
}

fn rotate_indices(rot: i32, v: &mut [i32; 4]) {
    let old = *v;
    for i in 0..4 {
        v[i] = old[((i as i32 - rot).rem_euclid(4)) as usize];
    }
}

#[allow(clippy::too_many_arguments)]
fn loops_of_face(
    out: &mut FaceCornerOutputs,
    loop_start: i32,
    ptex: i32,
    coarse_corner: i32,
    rotation: i32,
    mut verts: [i32; 4],
    mut edges: [i32; 4],
    u: f32,
    v: f32,
    du: f32,
    dv: f32,
) {
    rotate_indices(rotation, &mut verts);
    rotate_indices(rotation, &mut edges);
    let s = loop_start as usize;
    if let Some(cv) = &mut out.corner_verts {
        cv[s..s + 4].copy_from_slice(&verts);
    }
    if let Some(ce) = &mut out.corner_edges {
        ce[s..s + 4].copy_from_slice(&edges);
    }
    if let Some(cp) = &mut out.corner_ptex_coords {
        cp[s] = PtexCoord::new(ptex, u, v);
        cp[s + 1] = PtexCoord::new(ptex, u + du, v);
        cp[s + 2] = PtexCoord::new(ptex, u + du, v + dv);
        cp[s + 3] = PtexCoord::new(ptex, u, v + dv);
    }
    if let Some(fbc) = &mut out.face_base_corners {
        fbc[s / 4] = coarse_corner;
    }
}

fn loops_corner_index(u: f32, v: f32, du: f32, dv: f32) -> i32 {
    if u + du <= 0.5 && v + dv <= 0.5 {
        0
    } else if u >= 0.5 && v + dv <= 0.5 {
        1
    } else if u >= 0.5 && v >= 0.5 {
        2
    } else {
        3
    }
}

fn foreach_loops_regular(
    ctx: &TraversalContext,
    face_index: usize,
    ptex: i32,
    out: &mut FaceCornerOutputs,
) {
    let res = ctx.layout.resolution;
    let face = ctx.face(face_index);
    let pres = ptex_face_resolution_get(face.1, res);
    let pinner = pres - 2;
    let edges_per_coarse = res - 1;
    let verts_per_coarse = res - 2;
    let inv = 1.0 / (pres - 1) as f32;
    let start_vert = ctx.layout.inner_verts_start + ctx.layout.inner_vert_offsets[face_index];
    let start_edge = ctx.layout.inner_edges_start + ctx.layout.inner_edge_offsets[face_index];
    let (du, dv) = (inv, inv);
    let mut loop_index = 0;
    for y in 1..pres - 2 {
        let v = y as f32 * inv;
        let inner_y = y - 1;
        for x in 1..pres - 2 {
            let inner_x = x - 1;
            let u = x as f32 * inv;
            let v0 = start_vert + inner_y * pinner + inner_x;
            let e0 = start_edge + inner_y * (2 * pinner - 1) + inner_x;
            loops_of_face(
                out,
                loop_index,
                ptex,
                loops_corner_index(u, v, du, dv),
                0,
                [v0, v0 + 1, v0 + pinner + 1, v0 + pinner],
                [
                    e0,
                    e0 + pinner,
                    e0 + 2 * pinner - 1,
                    e0 + pinner - 1,
                ],
                u,
                v,
                du,
                dv,
            );
            loop_index += 4;
        }
    }
    let mut prev_corner = face.1 - 1;
    for corner in 0..face.1 {
        let coarse_vert = ctx.corner_vert(face, corner);
        let edge_i = ctx.corner_edge(face, corner);
        let prev_vert = ctx.corner_vert(face, prev_corner);
        let prev_edge_i = ctx.corner_edge(face, prev_corner);
        let coarse_edge = ctx.coarse.edges[edge_i as usize];
        let prev_edge = ctx.coarse.edges[prev_edge_i as usize];
        let start_edge_vert = ctx.layout.edge_verts_start + edge_i * verts_per_coarse;
        let flip = coarse_edge.1 == coarse_vert;
        let (mut v3, mut e3) = if prev_vert == prev_edge.0 {
            (
                ctx.layout.edge_verts_start + prev_edge_i * verts_per_coarse + verts_per_coarse
                    - 1,
                (prev_edge_i + 1) * edges_per_coarse - 1,
            )
        } else {
            (
                ctx.layout.edge_verts_start + prev_edge_i * verts_per_coarse,
                prev_edge_i * edges_per_coarse,
            )
        };
        let (side_start, side_stride, e2_offset, e2_stride, u, v, delta_u, delta_v) =
            match corner {
                0 => (start_vert, 1, 0, 1, 0.0, 0.0, du, 0.0),
                1 => (
                    start_vert + res - 3,
                    res - 2,
                    2 * edges_per_coarse - 4,
                    2 * edges_per_coarse - 3,
                    1.0 - du,
                    0.0,
                    0.0,
                    dv,
                ),
                2 => (
                    start_vert + verts_per_coarse * verts_per_coarse - 1,
                    -1,
                    num_edges_per_ptex_face_get(res - 2) - 1,
                    -1,
                    1.0 - du,
                    1.0 - dv,
                    -du,
                    0.0,
                ),
                _ => (
                    start_vert + verts_per_coarse * (verts_per_coarse - 1),
                    -(res - 2),
                    num_edges_per_ptex_face_get(res - 2) - (2 * edges_per_coarse - 3),
                    -(2 * edges_per_coarse - 3),
                    0.0,
                    1.0 - dv,
                    0.0,
                    -dv,
                ),
            };
        let mut v0 = coarse_vert;
        for i in 0..res - 2 {
            let v1 = if flip {
                start_edge_vert + (res - i - 3)
            } else {
                start_edge_vert + i
            };
            let v2 = side_start + side_stride * i;
            let e0 = if flip {
                (edge_i + 1) * edges_per_coarse - i - 1
            } else {
                edge_i * edges_per_coarse + i
            };
            let e1 = start_edge
                + num_edges_per_ptex_face_get(res - 2)
                + corner * verts_per_coarse
                + i;
            let e2 = if i == 0 {
                start_edge
                    + num_edges_per_ptex_face_get(res - 2)
                    + (corner - 1).rem_euclid(face.1) * verts_per_coarse
                    + verts_per_coarse
                    - 1
            } else {
                start_edge + e2_offset + e2_stride * (i - 1)
            };
            let loop_u = u + delta_u * i as f32;
            let loop_v = v + delta_v * i as f32;
            loops_of_face(
                out,
                loop_index,
                ptex,
                loops_corner_index(loop_u, loop_v, du, dv),
                corner,
                [v0, v1, v2, v3],
                [e0, e1, e2, e3],
                loop_u,
                loop_v,
                du,
                dv,
            );
            loop_index += 4;
            v0 = v1;
            v3 = v2;
            e3 = e1;
        }
        prev_corner = corner;
    }
}

fn foreach_loops_special(
    ctx: &TraversalContext,
    face_index: usize,
    ptex: i32,
    out: &mut FaceCornerOutputs,
) {
    let res = ctx.layout.resolution;
    let face = ctx.face(face_index);
    let pres = ptex_face_resolution_get(face.1, res);
    let pinner = pres - 2;
    let inv = 1.0 / (pres - 1) as f32;
    let inner_per_ptex = (pres - 1) * (pres - 2);
    let inner_edges_per_ptex = num_inner_edges_per_ptex_face_get(pinner + 1);
    let verts_per_coarse = res - 2;
    let edges_per_coarse = res - 1;
    let center = ctx.layout.inner_verts_start + ctx.layout.inner_vert_offsets[face_index];
    let start_vert = center + 1;
    let start_edge = ctx.layout.inner_edges_start + ctx.layout.inner_edge_offsets[face_index];
    let (du, dv) = (inv, inv);
    let mut loop_index = 0;
    // Inner patch faces.
    for corner in 0..face.1 {
        let corner_vert = start_vert + corner * inner_per_ptex;
        let corner_edge = start_edge + corner * inner_edges_per_ptex;
        for y in 1..pinner {
            let v = y as f32 * inv;
            let inner_y = y - 1;
            for x in 1..pinner + 1 {
                let inner_x = x - 1;
                let u = x as f32 * inv;
                let v0 = corner_vert + inner_y * (pinner + 1) + inner_x;
                let e0 = corner_edge + inner_y * (2 * pinner + 1) + inner_x;
                loops_of_face(
                    out,
                    loop_index,
                    ptex + corner,
                    corner,
                    0,
                    [v0, v0 + 1, v0 + pinner + 2, v0 + pinner + 1],
                    [e0, e0 + pinner + 1, e0 + 2 * pinner + 1, e0 + pinner],
                    u,
                    v,
                    du,
                    dv,
                );
                loop_index += 4;
            }
        }
    }
    // Connections between patches.
    for corner in 0..face.1 {
        let next = (corner + 1) % face.1;
        let corner_edge = start_edge + corner * inner_edges_per_ptex;
        let next_edge = start_edge + next * inner_edges_per_ptex;
        let mut cur_patch = start_vert + corner * inner_per_ptex + pinner;
        let mut next_patch = start_vert + next * inner_per_ptex + inner_per_ptex - pres + 1;
        let (mut v0, mut v1) = (cur_patch, next_patch);
        cur_patch += pinner + 1;
        next_patch += 1;
        let mut e0 = start_edge + face.1 * inner_edges_per_ptex + corner * (pres - 2);
        let mut e1 = next_edge + inner_edges_per_ptex - pres + 2;
        let mut e3 = corner_edge + 2 * pres - 4;
        for row in 1..pinner {
            let (v2, v3) = (next_patch, cur_patch);
            let e2 = e0 + 1;
            loops_of_face(
                out,
                loop_index,
                ptex + next,
                next,
                3,
                [v0, v1, v2, v3],
                [e0, e1, e2, e3],
                row as f32 * du,
                1.0 - dv,
                du,
                dv,
            );
            loop_index += 4;
            cur_patch += pinner + 1;
            next_patch += 1;
            v0 = v3;
            v1 = v2;
            e0 = e2;
            e1 += 1;
            e3 += 2 * pres - 3;
        }
    }
    // Faces around the centre.
    if pres >= 3 {
        let start_center_edge =
            start_edge + (inner_edges_per_ptex + pinner) * face.1;
        let start_boundary_edge =
            start_edge + face.1 * inner_edges_per_ptex + pinner - 1;
        let mut prev_corner = face.1 - 1;
        for corner in 0..face.1 {
            let corner_edge = start_edge + corner * inner_edges_per_ptex;
            let end = start_vert + corner * inner_per_ptex + inner_per_ptex - 1;
            let prev_end = start_vert + prev_corner * inner_per_ptex + inner_per_ptex - 1;
            loops_of_face(
                out,
                loop_index,
                ptex + corner,
                corner,
                2,
                [center, prev_end, end - 1, end],
                [
                    start_center_edge + prev_corner,
                    start_boundary_edge + prev_corner * pinner,
                    corner_edge + inner_edges_per_ptex - 1,
                    start_center_edge + corner,
                ],
                1.0 - du,
                1.0 - dv,
                du,
                dv,
            );
            loop_index += 4;
            prev_corner = corner;
        }
    }
    // Boundary faces along U then V.
    let mut prev_corner = face.1 - 1;
    for corner in 0..face.1 {
        let coarse_vert = ctx.corner_vert(face, corner);
        let edge_i = ctx.corner_edge(face, corner);
        let prev_vert = ctx.corner_vert(face, prev_corner);
        let prev_edge_i = ctx.corner_edge(face, prev_corner);
        let coarse_edge = ctx.coarse.edges[edge_i as usize];
        let prev_edge = ctx.coarse.edges[prev_edge_i as usize];
        let flip = coarse_edge.1 == coarse_vert;
        let start_edge_vert = ctx.layout.edge_verts_start + edge_i * verts_per_coarse;
        let corner_vert = start_vert + corner * inner_per_ptex;
        let corner_edge = start_edge + corner * inner_edges_per_ptex;
        let mut v0 = coarse_vert;
        let (mut v3, mut e3) = if prev_vert == prev_edge.0 {
            (
                ctx.layout.edge_verts_start + prev_edge_i * verts_per_coarse + verts_per_coarse
                    - 1,
                (prev_edge_i + 1) * edges_per_coarse - 1,
            )
        } else {
            (
                ctx.layout.edge_verts_start + prev_edge_i * verts_per_coarse,
                prev_edge_i * edges_per_coarse,
            )
        };
        for i in 0..=pinner {
            let v1 = if flip {
                start_edge_vert + (res - i - 3)
            } else {
                start_edge_vert + i
            };
            let v2 = if pinner >= 1 { corner_vert + i } else { center };
            let e0 = if flip {
                (edge_i + 1) * edges_per_coarse - i - 1
            } else {
                edge_i * edges_per_coarse + i
            };
            let mut e1 = start_edge + corner * (2 * pinner + 1);
            if pres >= 3 {
                e1 += face.1 * (inner_edges_per_ptex + pinner + 1) + i;
            }
            let e2 = if i == 0 && pres >= 3 {
                start_edge
                    + face.1 * (inner_edges_per_ptex + pinner + 1)
                    + corner * (2 * pinner + 1)
                    + pinner
                    + 1
            } else if i == 0 {
                start_edge + prev_corner * (2 * pinner + 1)
            } else {
                corner_edge + i - 1
            };
            loops_of_face(
                out,
                loop_index,
                ptex + corner,
                corner,
                0,
                [v0, v1, v2, v3],
                [e0, e1, e2, e3],
                du * i as f32,
                0.0,
                du,
                dv,
            );
            loop_index += 4;
            v0 = v1;
            v3 = v2;
            e3 = e1;
        }
        // V axis.
        let flip_prev = prev_edge.1 == coarse_vert;
        let mut v0 = corner_vert;
        let mut v3 = if prev_vert == prev_edge.0 {
            ctx.layout.edge_verts_start + prev_edge_i * verts_per_coarse + verts_per_coarse - 1
        } else {
            ctx.layout.edge_verts_start + prev_edge_i * verts_per_coarse
        };
        let mut e3 = start_edge
            + face.1 * (inner_edges_per_ptex + pinner + 1)
            + corner * (2 * pinner + 1)
            + pinner
            + 1;
        for i in 0..=pinner - 1 {
            let (v1, e0, e1) = if i == pinner - 1 {
                (
                    start_vert + prev_corner * inner_per_ptex + pinner,
                    start_edge + face.1 * inner_edges_per_ptex + prev_corner * pinner,
                    start_edge
                        + face.1 * (inner_edges_per_ptex + pinner + 1)
                        + prev_corner * (2 * pinner + 1)
                        + pinner,
                )
            } else {
                (
                    v0 + pinner + 1,
                    corner_edge + pinner + i * (2 * pinner + 1),
                    e3 + 1,
                )
            };
            let v2 = if flip_prev { v3 - 1 } else { v3 + 1 };
            let e2 = if flip_prev {
                prev_edge_i * edges_per_coarse + edges_per_coarse - 2 - i
            } else {
                prev_edge_i * edges_per_coarse + 1 + i
            };
            loops_of_face(
                out,
                loop_index,
                ptex + corner,
                corner,
                1,
                [v0, v1, v2, v3],
                [e0, e1, e2, e3],
                0.0,
                du * (i + 1) as f32,
                du,
                dv,
            );
            loop_index += 4;
            v0 = v1;
            v3 = v2;
            e3 = e1;
        }
        prev_corner = corner;
    }
}

fn foreach_loops(
    ctx: &TraversalContext,
    face: usize,
    ptex: i32,
    out: &mut FaceCornerOutputs,
) {
    if ctx.coarse.faces[face].1 == 4 {
        foreach_loops_regular(ctx, face, ptex, out);
    } else {
        foreach_loops_special(ctx, face, ptex, out);
    }
}

pub fn fill_corner_verts_and_edges(
    layout: &MeshLayout,
    coarse: &CoarseMesh,
    corner_verts: Option<&mut [i32]>,
    corner_edges: Option<&mut [i32]>,
) {
    let ctx = TraversalContext { coarse, layout };
    let mut cv = corner_verts;
    let mut ce = corner_edges;
    for face in 0..coarse.faces.len() {
        let (start, count) = layout.faces_by_base_face(face);
        let (cs, cc) = (start * 4, count * 4);
        let mut out = FaceCornerOutputs::empty();
        if let Some(all) = cv.as_deref_mut() {
            out.corner_verts = Some(&mut all[cs as usize..(cs + cc) as usize]);
        }
        if let Some(all) = ce.as_deref_mut() {
            out.corner_edges = Some(&mut all[cs as usize..(cs + cc) as usize]);
        }
        foreach_loops(&ctx, face, 0, &mut out);
    }
}

pub fn fill_corner_ptex_coords(
    layout: &MeshLayout,
    coarse: &CoarseMesh,
    face_ptex_offset: &[i32],
    corner_ptex_coords: Option<&mut [PtexCoord]>,
    face_base_corners: Option<&mut [i32]>,
) {
    let ctx = TraversalContext { coarse, layout };
    let mut cp = corner_ptex_coords;
    let mut fbc = face_base_corners;
    for face in 0..coarse.faces.len() {
        let (start, count) = layout.faces_by_base_face(face);
        let mut out = FaceCornerOutputs::empty();
        if let Some(all) = cp.as_deref_mut() {
            out.corner_ptex_coords =
                Some(&mut all[(start * 4) as usize..((start + count) * 4) as usize]);
        }
        if let Some(all) = fbc.as_deref_mut() {
            out.face_base_corners = Some(&mut all[start as usize..(start + count) as usize]);
        }
        foreach_loops(&ctx, face, face_ptex_offset[face], &mut out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> (Vec<(i32, i32)>, Vec<(i32, i32)>, Vec<i32>, Vec<i32>) {
        (
            vec![(0, 1), (1, 2), (2, 3), (3, 0)],
            vec![(0, 4)],
            vec![0, 1, 2, 3],
            vec![0, 1, 2, 3],
        )
    }

    #[test]
    fn quad_layout_counts() {
        let (edges, faces, cv, ce) = quad();
        let coarse = CoarseMesh {
            verts_num: 4,
            edges: &edges,
            faces: &faces,
            corner_verts: &cv,
            corner_edges: &ce,
        };
        // Resolution 3 = one subdivision level: 3x3 verts, 12 edges, 4 faces.
        let layout = build_mesh_layout(&coarse, 3);
        assert_eq!(layout.verts_num, 9);
        assert_eq!(layout.edges_num, 12);
        assert_eq!(layout.faces_num, 4);
        assert_eq!(layout.corners_num, 16);
        let mut corner_verts = vec![-1; 16];
        let mut corner_edges = vec![-1; 16];
        fill_corner_verts_and_edges(
            &layout,
            &coarse,
            Some(&mut corner_verts),
            Some(&mut corner_edges),
        );
        assert!(corner_verts.iter().all(|&v| (0..9).contains(&v)));
        assert!(corner_edges.iter().all(|&e| (0..12).contains(&e)));
        let mut inner = vec![PtexCoord::default(); 1];
        fill_inner_vert_ptex_coords(&layout, &coarse, &[0], &mut inner);
        assert_eq!(inner[0], PtexCoord::new(0, 0.5, 0.5));
    }

    #[test]
    fn triangle_layout_counts() {
        let edges = vec![(0, 1), (1, 2), (2, 0)];
        let faces = vec![(0, 3)];
        let cv = vec![0, 1, 2];
        let ce = vec![0, 1, 2];
        let coarse = CoarseMesh {
            verts_num: 3,
            edges: &edges,
            faces: &faces,
            corner_verts: &cv,
            corner_edges: &ce,
        };
        let layout = build_mesh_layout(&coarse, 5);
        // ptex res 3 per corner: 3 patches * 4 faces.
        assert_eq!(layout.faces_num, 12);
        let mut corner_verts = vec![-1; layout.corners_num as usize];
        fill_corner_verts_and_edges(&layout, &coarse, Some(&mut corner_verts), None);
        assert!(corner_verts
            .iter()
            .all(|&v| v >= 0 && v < layout.verts_num));
        let mut inner_edges =
            vec![(0, 0); layout.inner_edges_by_face(0).1 as usize];
        fill_inner_edges(&layout, &coarse, &mut inner_edges);
        assert!(inner_edges
            .iter()
            .all(|&(a, b)| a >= 0 && b >= 0 && a < layout.verts_num && b < layout.verts_num));
    }

    #[test]
    fn helpers() {
        assert_eq!(num_ptex_faces_per_face_get(4), 1);
        assert_eq!(num_ptex_faces_per_face_get(5), 5);
        assert_eq!(ptex_face_resolution_get(3, 9), 5);
        assert_eq!(num_faces_per_ptex_get(3), 4);
        assert_eq!(
            face_corner_ptex_coord(4, 7, 2),
            PtexCoord::new(7, 1.0, 1.0)
        );
    }
}
