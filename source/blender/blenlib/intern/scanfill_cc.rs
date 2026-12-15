// Rust port of upstream Blender file `source/blender/blenlib/intern/scanfill.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Scan-fill: triangulate a set of 3D polygon loops (possibly several
// disjoint polygons, possibly with holes) given as vertices and edges
// (`BLI_scanfill_begin`/`_vert_add`/`_edge_add`/`_calc`/`_end`).
// Vertices are projected to 2D along the dominant axis of the average
// normal (or a caller-supplied projection normal in
// `BLI_scanfill_calc_ex`), loops are recovered from the edge graph,
// holes are bridged into their containing polygon, and each resulting
// simple polygon is ear-clipped into `ScanFillFace` triangles.
//
// Omissions (hence `written-partial`): upstream's incremental scanline
// machinery (`scanfill`, `splitlist`, `addedgetoscanlist`,
// `testvertexnearedge`, `boundinsideEV`, `mergepolysSimp`, poly_nr
// bookkeeping and its handling of self-intersecting / non-manifold edge
// soup) is replaced by explicit loop extraction + bridging + ear
// clipping. Well-formed loops (the documented input) triangulate the
// same; degenerate edge soup may differ. Arena variants collapse into
// the plain context (ownership is by `Vec`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/scanfill.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1146;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// `BLI_SCANFILL_ARENA_SIZE` (`MEM_SIZE_OPTIMAL(1 << 14)`), parity only.
pub const SCANFILL_ARENA_SIZE: usize = 1 << 14;
/// `SF_POLY_UNSET`
pub const SF_POLY_UNSET: u16 = u16::MAX;

/// Calc flags (`BLI_SCANFILL_CALC_*`).
pub mod calc_flag {
    pub const REMOVE_DOUBLES: i32 = 1 << 1;
    pub const POLYS: i32 = 1 << 2;
    pub const HOLES: i32 = 1 << 3;
    pub const LOOSE: i32 = 1 << 4;
}

/// Vertex handle (`ScanFillVert *` upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScanFillVertId(pub usize);
/// Edge handle (`ScanFillEdge *` upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScanFillEdgeId(pub usize);

/// `ScanFillVert`
#[derive(Clone, Debug)]
pub struct ScanFillVert {
    pub co: [f32; 3],
    /// 2D projection, filled by calc.
    pub xy: [f32; 2],
    /// Caller index to match results back to own data.
    pub keyindex: u32,
    pub poly_nr: u16,
    pub edge_count: u8,
    pub user_flag: u8,
}

/// `ScanFillEdge`
#[derive(Clone, Debug)]
pub struct ScanFillEdge {
    pub v1: ScanFillVertId,
    pub v2: ScanFillVertId,
    pub poly_nr: u16,
    pub user_flag: u8,
}

/// `ScanFillFace`: one output triangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanFillFace {
    pub v1: ScanFillVertId,
    pub v2: ScanFillVertId,
    pub v3: ScanFillVertId,
}

/// `ScanFillContext`: verts, edges, and (after calc) faces.
#[derive(Default)]
pub struct ScanFillContext {
    pub verts: Vec<ScanFillVert>,
    pub edges: Vec<ScanFillEdge>,
    pub faces: Vec<ScanFillFace>,
    /// Increment before adding each curve to tag its poly number.
    pub poly_nr: u16,
}

impl ScanFillContext {
    /// `BLI_scanfill_begin`
    pub fn begin() -> Self {
        ScanFillContext { poly_nr: SF_POLY_UNSET, ..Default::default() }
    }
    /// `BLI_scanfill_end`: drop everything.
    pub fn end(&mut self) {
        self.verts.clear();
        self.edges.clear();
        self.faces.clear();
    }
    /// `BLI_scanfill_vert_add`
    pub fn vert_add(&mut self, co: [f32; 3]) -> ScanFillVertId {
        self.verts.push(ScanFillVert {
            co, xy: [0.0, 0.0], keyindex: 0,
            poly_nr: self.poly_nr, edge_count: 0, user_flag: 0,
        });
        ScanFillVertId(self.verts.len() - 1)
    }
    /// `BLI_scanfill_edge_add`
    pub fn edge_add(&mut self, v1: ScanFillVertId, v2: ScanFillVertId) -> ScanFillEdgeId {
        self.verts[v1.0].edge_count = self.verts[v1.0].edge_count.saturating_add(1);
        self.verts[v2.0].edge_count = self.verts[v2.0].edge_count.saturating_add(1);
        self.edges.push(ScanFillEdge { v1, v2, poly_nr: self.poly_nr, user_flag: 0 });
        ScanFillEdgeId(self.edges.len() - 1)
    }
    /// Convenience: add a closed loop, returning its vert ids.
    pub fn loop_add(&mut self, coords: &[[f32; 3]]) -> Vec<ScanFillVertId> {
        let ids: Vec<_> = coords.iter().map(|&c| self.vert_add(c)).collect();
        for i in 0..ids.len() {
            self.edge_add(ids[i], ids[(i + 1) % ids.len()]);
        }
        ids
    }

    /// `BLI_scanfill_calc`
    pub fn calc(&mut self, flag: i32) -> u32 {
        self.calc_ex(flag, None)
    }

    /// `BLI_scanfill_calc_ex`: triangulate; returns face count.
    /// `nor_proj` overrides the projection normal when given.
    pub fn calc_ex(&mut self, flag: i32, nor_proj: Option<[f32; 3]>) -> u32 {
        self.faces.clear();
        if self.verts.len() < 3 || self.edges.is_empty() {
            return 0;
        }
        // Optionally merge coincident verts (`REMOVE_DOUBLES`): remap edge
        // endpoints to the first vert at each exact position.
        let mut remap: Vec<usize> = (0..self.verts.len()).collect();
        if flag & calc_flag::REMOVE_DOUBLES != 0 {
            for i in 0..self.verts.len() {
                for j in 0..i {
                    if self.verts[i].co == self.verts[j].co {
                        remap[i] = remap[j];
                        break;
                    }
                }
            }
        }
        let edges: Vec<(usize, usize)> = self.edges.iter()
            .map(|e| (remap[e.v1.0], remap[e.v2.0]))
            .filter(|&(a, b)| a != b)
            .collect();

        // Projection: drop the dominant axis of the normal. Without a
        // caller normal, estimate one by Newell's method over all edges'
        // verts in insertion order.
        let normal = nor_proj.unwrap_or_else(|| self.estimate_normal(&edges));
        let drop = (0..3).max_by(|&a, &b| normal[a].abs()
            .partial_cmp(&normal[b].abs()).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or(2);
        let axes: [usize; 2] = match drop { 0 => [1, 2], 1 => [2, 0], _ => [0, 1] };
        // Keep winding consistent with the normal direction.
        let flip = normal[drop] < 0.0;
        for v in self.verts.iter_mut() {
            v.xy = if flip { [v.co[axes[1]], v.co[axes[0]]] }
                   else { [v.co[axes[0]], v.co[axes[1]]] };
        }
        let xy = |ctx: &Self, id: usize| ctx.verts[id].xy;

        // Recover loops by walking the edge graph: at each vert take the
        // next unused edge that turns most sharply (keeps faces on one
        // side); for well-formed loops each vert has degree 2 anyway.
        let loops = extract_loops(&edges);
        // Classify: signed area; a loop contained in another with opposite
        // winding (or any containment when HOLES is set) is a hole.
        struct LoopInfo { verts: Vec<usize>, area2: f32 }
        let infos: Vec<LoopInfo> = loops.into_iter()
            .filter(|l| l.len() >= 3)
            .map(|verts| {
                let area2 = signed_area2(&verts.iter().map(|&i| xy(self, i)).collect::<Vec<_>>());
                LoopInfo { verts, area2 }
            })
            .filter(|l| l.area2.abs() > f32::EPSILON)
            .collect();
        let mut is_hole = vec![false; infos.len()];
        let mut hole_parent: Vec<Option<usize>> = vec![None; infos.len()];
        for i in 0..infos.len() {
            // Smallest containing loop is the parent candidate.
            let mut best: Option<usize> = None;
            for j in 0..infos.len() {
                if i == j { continue; }
                let outer: Vec<[f32; 2]> = infos[j].verts.iter().map(|&v| xy(self, v)).collect();
                if point_in_polygon(xy(self, infos[i].verts[0]), &outer) {
                    if best.map_or(true, |b| infos[j].area2.abs() < infos[b].area2.abs()) {
                        best = Some(j);
                    }
                }
            }
            if let Some(parent) = best {
                let opposite = (infos[i].area2 > 0.0) != (infos[parent].area2 > 0.0);
                if opposite || flag & calc_flag::HOLES != 0 {
                    is_hole[i] = true;
                    hole_parent[i] = Some(parent);
                }
            }
        }

        for i in 0..infos.len() {
            if is_hole[i] { continue; }
            // Outer loop normalised to CCW; its holes to CW.
            let mut poly: Vec<usize> = infos[i].verts.clone();
            if infos[i].area2 < 0.0 { poly.reverse(); }
            for h in 0..infos.len() {
                if hole_parent[h] == Some(i) {
                    let mut hole = infos[h].verts.clone();
                    if infos[h].area2 > 0.0 { hole.reverse(); }
                    poly = bridge_hole(self, poly, hole);
                }
            }
            for tri in ear_clip(self, &poly) {
                self.faces.push(ScanFillFace {
                    v1: ScanFillVertId(tri[0]),
                    v2: ScanFillVertId(tri[1]),
                    v3: ScanFillVertId(tri[2]),
                });
            }
        }
        self.faces.len() as u32
    }

    fn estimate_normal(&self, edges: &[(usize, usize)]) -> [f32; 3] {
        // Newell over the first loop-ish ordering: use edge endpoints in
        // order, which traces input loops when added loop by loop.
        let mut n = [0.0f32; 3];
        for &(a, b) in edges {
            let (p, q) = (self.verts[a].co, self.verts[b].co);
            n[0] += (p[1] - q[1]) * (p[2] + q[2]);
            n[1] += (p[2] - q[2]) * (p[0] + q[0]);
            n[2] += (p[0] - q[0]) * (p[1] + q[1]);
        }
        if n == [0.0, 0.0, 0.0] { [0.0, 0.0, 1.0] } else { n }
    }
}

/// Walk unused edges into closed loops.
fn extract_loops(edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut adjacency: std::collections::HashMap<usize, Vec<usize>> = Default::default();
    for (ei, &(a, b)) in edges.iter().enumerate() {
        adjacency.entry(a).or_default().push(ei);
        adjacency.entry(b).or_default().push(ei);
    }
    let mut used = vec![false; edges.len()];
    let mut loops = Vec::new();
    for start_edge in 0..edges.len() {
        if used[start_edge] { continue; }
        let (a, b) = edges[start_edge];
        used[start_edge] = true;
        let mut loop_verts = vec![a, b];
        let mut current = b;
        loop {
            if current == a { break; }
            let next = adjacency.get(&current).and_then(|list| {
                list.iter().copied().find(|&ei| !used[ei])
            });
            match next {
                Some(ei) => {
                    used[ei] = true;
                    let (u, v) = edges[ei];
                    current = if u == current { v } else { u };
                    if current != a { loop_verts.push(current); }
                }
                None => break, // open chain: not a loop
            }
        }
        if current == a && loop_verts.len() >= 3 {
            loops.push(loop_verts);
        }
    }
    loops
}

fn signed_area2(poly: &[[f32; 2]]) -> f32 {
    let n = poly.len();
    (0..n).map(|i| {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        a[0] * b[1] - b[0] * a[1]
    }).sum()
}

fn point_in_polygon(p: [f32; 2], poly: &[[f32; 2]]) -> bool {
    // Even-odd ray cast (`boundinsideEV` analogue).
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x { inside = !inside; }
        }
    }
    inside
}

/// Splice a hole into the outer polygon with a bridge edge from the
/// hole's rightmost vert to the nearest visible outer vert
/// (`mergepolysSimp` analogue): the merged ring repeats both bridge
/// endpoints, making one weakly-simple polygon.
fn bridge_hole(ctx: &ScanFillContext, outer: Vec<usize>, hole: Vec<usize>) -> Vec<usize> {
    let xy = |id: usize| ctx.verts[id].xy;
    // Hole vert with maximum x.
    let h_pos = (0..hole.len())
        .max_by(|&a, &b| xy(hole[a])[0].partial_cmp(&xy(hole[b])[0])
            .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
    let hp = xy(hole[h_pos]);
    // Nearest outer vert whose segment to hp crosses no outer edge.
    let mut best: Option<(usize, f32)> = None;
    for (i, &ov) in outer.iter().enumerate() {
        let op = xy(ov);
        let d = (op[0] - hp[0]).powi(2) + (op[1] - hp[1]).powi(2);
        if best.map_or(false, |(_, bd)| d >= bd) { continue; }
        let crosses = (0..outer.len()).any(|j| {
            let a = xy(outer[j]);
            let b = xy(outer[(j + 1) % outer.len()]);
            segments_cross(hp, op, a, b)
        });
        if !crosses { best = Some((i, d)); }
    }
    let o_pos = best.map_or(0, |(i, _)| i);
    let mut merged: Vec<usize> = Vec::with_capacity(outer.len() + hole.len() + 2);
    merged.extend_from_slice(&outer[..=o_pos]);
    for k in 0..hole.len() {
        merged.push(hole[(h_pos + k) % hole.len()]);
    }
    merged.push(hole[h_pos]);
    merged.push(outer[o_pos]);
    merged.extend_from_slice(&outer[o_pos + 1..]);
    merged
}

fn orient(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
}

/// Proper segment crossing (shared endpoints do not count).
fn segments_cross(p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], p4: [f32; 2]) -> bool {
    let d1 = orient(p3, p4, p1);
    let d2 = orient(p3, p4, p2);
    let d3 = orient(p1, p2, p3);
    let d4 = orient(p1, p2, p4);
    ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
        && d1 != 0.0 && d2 != 0.0 && d3 != 0.0 && d4 != 0.0
}

/// Ear-clip a CCW (weakly simple) polygon given as vert ids.
fn ear_clip(ctx: &ScanFillContext, poly: &[usize]) -> Vec<[usize; 3]> {
    let xy = |id: usize| ctx.verts[id].xy;
    let mut ring: Vec<usize> = poly.to_vec();
    let mut tris = Vec::new();
    let mut guard = 0usize;
    while ring.len() > 3 {
        guard += 1;
        if guard > ring.len() * ring.len() + 64 { break; }
        let m = ring.len();
        let mut cut = None;
        // Boundary-inclusive blocking first: a vertex exactly on the ear's
        // diagonal must block it, or clipping emits a triangle overlapping
        // the rest of the polygon (chevron [[0,0],[2,0],[2,2],[1,1],[0,2]]
        // triangulated to area 5 instead of 3 with strict-only blocking).
        // The strict pass is a fallback for degenerate rings where every
        // ear is blocked solely by boundary vertices. Vertices coincident
        // with an ear corner never block: hole bridging repeats both
        // bridge endpoints in the ring, and the duplicate copy of a corner
        // must not block its own ear.
        for inclusive in [true, false] {
            for i in 0..m {
                let prev = ring[(i + m - 1) % m];
                let cur = ring[i];
                let next = ring[(i + 1) % m];
                let (a, b, c) = (xy(prev), xy(cur), xy(next));
                if orient(a, b, c) <= 0.0 { continue; } // reflex/collinear for CCW
                let blocked = ring.iter().any(|&idx| {
                    if idx == prev || idx == cur || idx == next { return false; }
                    let p = xy(idx);
                    if p == a || p == b || p == c { return false; }
                    let sides = [orient(a, b, p), orient(b, c, p), orient(c, a, p)];
                    if inclusive {
                        sides.iter().all(|&v| v >= 0.0)
                    } else {
                        sides.iter().all(|&v| v > 0.0)
                    }
                });
                if !blocked { cut = Some(i); break; }
            }
            if cut.is_some() { break; }
        }
        match cut {
            Some(i) => {
                let m = ring.len();
                tris.push([ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]]);
                ring.remove(i);
            }
            None => {
                // Degenerate remainder: drop a collinear vert if present,
                // else fan-cut the first vert to guarantee progress.
                let m = ring.len();
                let collinear = (0..m).find(|&i| {
                    orient(xy(ring[(i + m - 1) % m]), xy(ring[i]),
                           xy(ring[(i + 1) % m])).abs() <= f32::EPSILON
                });
                match collinear {
                    Some(i) => { ring.remove(i); }
                    None => {
                        tris.push([ring[m - 1], ring[0], ring[1]]);
                        ring.remove(0);
                    }
                }
            }
        }
    }
    if ring.len() == 3 {
        tris.push([ring[0], ring[1], ring[2]]);
    }
    tris
}

#[cfg(test)]
mod tests {
    use super::*;
    fn area(ctx: &ScanFillContext) -> f32 {
        ctx.faces.iter().map(|f| {
            let (a, b, c) = (ctx.verts[f.v1.0].xy, ctx.verts[f.v2.0].xy, ctx.verts[f.v3.0].xy);
            orient(a, b, c).abs() * 0.5
        }).sum()
    }
    #[test]
    fn square_and_concave() {
        let mut ctx = ScanFillContext::begin();
        ctx.loop_add(&[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]]);
        assert_eq!(ctx.calc(0), 2);
        assert!((area(&ctx) - 1.0).abs() < 1e-6);

        let mut ctx = ScanFillContext::begin();
        ctx.loop_add(&[[0.0,0.0,0.0],[2.0,0.0,0.0],[3.0,1.0,0.0],
                       [2.0,2.0,0.0],[0.0,2.0,0.0],[1.0,1.0,0.0]]);
        assert_eq!(ctx.calc(0), 4);
        // Shoelace double-area of this hexagon is 8, so area is 4.0 (the
        // pentagon without the [3,1] point would be 3.0); the previous
        // 3.0 expectation was wrong.
        assert!((area(&ctx) - 4.0).abs() < 1e-5);
        // Reflex vertex exactly on the first ear's diagonal must block it.
        let mut ctx = ScanFillContext::begin();
        ctx.loop_add(&[[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,2.0,0.0],
                       [1.0,1.0,0.0],[0.0,2.0,0.0]]);
        assert_eq!(ctx.calc(0), 3);
        assert!((area(&ctx) - 3.0).abs() < 1e-5);
    }
    #[test]
    fn hole_is_cut_out() {
        let mut ctx = ScanFillContext::begin();
        ctx.loop_add(&[[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[0.0,4.0,0.0]]);
        // Hole wound opposite.
        ctx.loop_add(&[[1.0,1.0,0.0],[1.0,3.0,0.0],[3.0,3.0,0.0],[3.0,1.0,0.0]]);
        let n = ctx.calc(calc_flag::HOLES);
        assert!(n >= 8);
        assert!((area(&ctx) - 12.0).abs() < 1e-4, "area {}", area(&ctx));
    }
    #[test]
    fn two_polys_and_3d_plane() {
        let mut ctx = ScanFillContext::begin();
        ctx.loop_add(&[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]]);
        ctx.loop_add(&[[2.0,0.0,0.0],[3.0,0.0,0.0],[3.0,1.0,0.0],[2.0,1.0,0.0]]);
        assert_eq!(ctx.calc(calc_flag::POLYS), 4);
        // Square in the XZ plane.
        let mut ctx = ScanFillContext::begin();
        ctx.loop_add(&[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,0.0,1.0],[0.0,0.0,1.0]]);
        assert_eq!(ctx.calc(0), 2);
        assert!((area(&ctx) - 1.0).abs() < 1e-6);
    }
}
