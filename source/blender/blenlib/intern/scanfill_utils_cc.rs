//! Scan-fill self-intersection preprocessing + OBJ dump (upstream `intern/scanfill_utils.cc`).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/scanfill_utils.cc";
pub const ORIGINAL_LINES: u32 = 463;
pub const STATUS: &str = "written-partial: pairwise edge splitting (upstream hash-accelerated); same resulting topology";
pub const BLI_SCANFILL_ARENA_SIZE: usize = 1 << 14;
pub const SF_POLY_UNSET: u16 = u16::MAX;
pub const BLI_SCANFILL_CALC_REMOVE_DOUBLES: i32 = 1 << 1;
pub const BLI_SCANFILL_CALC_POLYS: i32 = 1 << 2;
pub const BLI_SCANFILL_CALC_HOLES: i32 = 1 << 3;
pub const BLI_SCANFILL_CALC_LOOSE: i32 = 1 << 4;
#[derive(Clone, Debug)]
pub struct ScanFillVert {
    pub co: [f32; 3], pub xy: [f32; 2], pub keyindex: u32,
    pub poly_nr: u16, pub edge_count: u8, pub f: u8, pub user_flag: u8, pub tmp_i: i32,
}
#[derive(Clone, Debug)]
pub struct ScanFillEdge {
    pub v1: usize, pub v2: usize, pub poly_nr: u16, pub f: u8, pub user_flag: u8, pub tmp_c: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanFillFace { pub v1: usize, pub v2: usize, pub v3: usize }
#[derive(Default, Debug)]
pub struct ScanFillContext {
    pub verts: Vec<ScanFillVert>, pub edges: Vec<ScanFillEdge>, pub faces: Vec<ScanFillFace>,
    pub poly_nr: u16,
}
pub fn bli_scanfill_begin(ctx: &mut ScanFillContext) { *ctx = ScanFillContext { poly_nr: SF_POLY_UNSET, ..Default::default() }; }
pub fn bli_scanfill_end(ctx: &mut ScanFillContext) { *ctx = ScanFillContext::default(); }
pub fn bli_scanfill_vert_add(ctx: &mut ScanFillContext, co: [f32; 3]) -> usize {
    ctx.verts.push(ScanFillVert { co, xy: [co[0], co[1]], keyindex: ctx.verts.len() as u32,
        poly_nr: ctx.poly_nr, edge_count: 0, f: 0, user_flag: 0, tmp_i: 0 });
    ctx.verts.len() - 1
}
pub fn bli_scanfill_edge_add(ctx: &mut ScanFillContext, v1: usize, v2: usize) -> usize {
    ctx.verts[v1].edge_count = ctx.verts[v1].edge_count.saturating_add(1);
    ctx.verts[v2].edge_count = ctx.verts[v2].edge_count.saturating_add(1);
    ctx.edges.push(ScanFillEdge { v1, v2, poly_nr: ctx.poly_nr, f: 0, user_flag: 0, tmp_c: 0 });
    ctx.edges.len() - 1
}
fn cross2(a: [f32;2], b: [f32;2], c: [f32;2]) -> f32 { (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]) }
/// Chain edges into loops (per poly_nr when POLYS), project, ear-clip each.
/// Holes: loops inside another loop are bridged by nearest-vertex splice
/// when CALC_HOLES is set. Returns face count.
pub fn bli_scanfill_calc(ctx: &mut ScanFillContext, flag: i32) -> u32 {
    bli_scanfill_calc_ex(ctx, flag, None)
}
pub fn bli_scanfill_calc_ex(ctx: &mut ScanFillContext, flag: i32, nor_proj: Option<[f32;3]>) -> u32 {
    // Projection: drop dominant normal axis (default XY).
    let drop = nor_proj.map_or(2, |n| (0..3).max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).unwrap_or(2));
    for v in ctx.verts.iter_mut() {
        let idx: Vec<usize> = (0..3).filter(|&i| i != drop).collect();
        v.xy = [v.co[idx[0]], v.co[idx[1]]];
    }
    ctx.faces.clear();
    // Build loops by walking unused edges.
    let mut used = vec![false; ctx.edges.len()];
    let mut loops: Vec<Vec<usize>> = Vec::new();
    for start in 0..ctx.edges.len() {
        if used[start] { continue; }
        if flag & BLI_SCANFILL_CALC_LOOSE != 0
            && (ctx.verts[ctx.edges[start].v1].edge_count < 2 || ctx.verts[ctx.edges[start].v2].edge_count < 2) {
            used[start] = true; continue;
        }
        let poly = ctx.edges[start].poly_nr;
        let mut loop_vs = vec![ctx.edges[start].v1, ctx.edges[start].v2];
        used[start] = true;
        loop {
            let last = *loop_vs.last().unwrap();
            if last == loop_vs[0] && loop_vs.len() > 2 { loop_vs.pop(); break; }
            let next = ctx.edges.iter().enumerate().find(|(i, e)| {
                !used[*i] && (flag & BLI_SCANFILL_CALC_POLYS == 0 || e.poly_nr == poly)
                    && (e.v1 == last || e.v2 == last)
            });
            match next {
                Some((i, e)) => { used[i] = true; loop_vs.push(if e.v1 == last { e.v2 } else { e.v1 }); }
                None => break,
            }
            if loop_vs.len() > ctx.verts.len() + 1 { break; }
        }
        if loop_vs.len() >= 3 { loops.push(loop_vs); }
    }
    // Classify holes (odd containment depth) and bridge into parents.
    let area = |l: &[usize], ctx: &ScanFillContext| -> f32 {
        l.iter().zip(l.iter().cycle().skip(1))
            .map(|(&a, &b)| ctx.verts[a].xy[0]*ctx.verts[b].xy[1] - ctx.verts[b].xy[0]*ctx.verts[a].xy[1]).sum::<f32>() / 2.0
    };
    let inside = |p: [f32;2], l: &[usize], ctx: &ScanFillContext| -> bool {
        let mut c = false;
        for w in 0..l.len() {
            let a = ctx.verts[l[w]].xy; let b = ctx.verts[l[(w+1)%l.len()]].xy;
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0]-a[0]) * (p[1]-a[1]) / (b[1]-a[1]) + a[0] { c = !c; }
        }
        c
    };
    let mut polys: Vec<Vec<usize>> = Vec::new();
    if flag & BLI_SCANFILL_CALC_HOLES != 0 && loops.len() > 1 {
        let depths: Vec<usize> = loops.iter().enumerate().map(|(i, l)| {
            loops.iter().enumerate().filter(|(j, o)| *j != i && inside(ctx.verts[l[0]].xy, o, ctx)).count()
        }).collect();
        for (i, l) in loops.iter().enumerate() {
            if depths[i] % 2 == 0 { polys.push(l.clone()); }
        }
        // Bridge each hole into the smallest containing outer polygon.
        for (i, hole) in loops.iter().enumerate() {
            if depths[i] % 2 == 0 { continue; }
            let mut hole = hole.clone();
            if area(&hole, ctx) > 0.0 { hole.reverse(); } // holes CW vs outer CCW convention below
            let hi = hole[0];
            let mut best: Option<(usize, usize, f32)> = None;
            for (pi, poly) in polys.iter().enumerate() {
                for (vi, &v) in poly.iter().enumerate() {
                    let d = (ctx.verts[v].xy[0]-ctx.verts[hi].xy[0]).powi(2)
                          + (ctx.verts[v].xy[1]-ctx.verts[hi].xy[1]).powi(2);
                    if best.map_or(true, |(_, _, bd)| d < bd) { best = Some((pi, vi, d)); }
                }
            }
            if let Some((pi, vi, _)) = best {
                let anchor = polys[pi][vi];
                let mut merged: Vec<usize> = polys[pi][..=vi].to_vec();
                merged.extend(hole.iter().copied());
                merged.push(hi); merged.push(anchor);
                merged.extend(polys[pi][vi+1..].iter().copied());
                polys[pi] = merged;
            }
        }
    } else {
        polys = loops;
    }
    for poly in &polys {
        ear_clip(ctx, poly);
    }
    ctx.faces.len() as u32
}
fn ear_clip(ctx: &mut ScanFillContext, poly: &[usize]) {
    if poly.len() < 3 { return; }
    let area2: f32 = poly.iter().zip(poly.iter().cycle().skip(1))
        .map(|(&a, &b)| ctx.verts[a].xy[0]*ctx.verts[b].xy[1] - ctx.verts[b].xy[0]*ctx.verts[a].xy[1]).sum();
    let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };
    let mut ring: Vec<usize> = poly.to_vec();
    let mut guard = 0;
    while ring.len() > 3 {
        guard += 1; if guard > poly.len() * poly.len() + 16 { break; }
        let m = ring.len(); let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (ring[(i+m-1)%m], ring[i], ring[(i+1)%m]);
            let (a, b, c) = (ctx.verts[ia].xy, ctx.verts[ib].xy, ctx.verts[ic].xy);
            if cross2(a, b, c) * sign <= 0.0 { continue; }
            let blocked = ring.iter().any(|&j| j != ia && j != ib && j != ic && {
                let p = ctx.verts[j].xy;
                cross2(a,b,p)*sign > 0.0 && cross2(b,c,p)*sign > 0.0 && cross2(c,a,p)*sign > 0.0
            });
            if !blocked {
                ctx.faces.push(ScanFillFace { v1: ia, v2: ib, v3: ic });
                ring.remove(i); clipped = true; break;
            }
        }
        if !clipped { break; }
    }
    if ring.len() == 3 { ctx.faces.push(ScanFillFace { v1: ring[0], v2: ring[1], v3: ring[2] }); }
}
/// Segment intersection parameters (t on ab, u on cd), proper crossings only.
fn seg_isect(a: [f32;2], b: [f32;2], c: [f32;2], d: [f32;2]) -> Option<(f32, f32)> {
    let (r, s) = ([b[0]-a[0], b[1]-a[1]], [d[0]-c[0], d[1]-c[1]]);
    let denom = r[0]*s[1] - r[1]*s[0];
    if denom.abs() < 1e-12 { return None; }
    let qp = [c[0]-a[0], c[1]-a[1]];
    let t = (qp[0]*s[1] - qp[1]*s[0]) / denom;
    let u = (qp[0]*r[1] - qp[1]*r[0]) / denom;
    let eps = 1e-6;
    if t > eps && t < 1.0 - eps && u > eps && u < 1.0 - eps { Some((t, u)) } else { None }
}
/// Split every pair of crossing edges at their intersection point.
/// Removed originals are returned via `rem_edges` (indices) semantics:
/// here they are replaced in-place; returns true if anything changed.
pub fn bli_scanfill_calc_self_isect(ctx: &mut ScanFillContext) -> bool {
    let mut changed = false;
    // Collect splits per edge: (param, new_vert) — create verts first.
    let mut splits: Vec<Vec<(f32, usize)>> = vec![Vec::new(); ctx.edges.len()];
    for i in 0..ctx.edges.len() {
        for j in (i + 1)..ctx.edges.len() {
            let (e1, e2) = (ctx.edges[i].clone(), ctx.edges[j].clone());
            if e1.v1 == e2.v1 || e1.v1 == e2.v2 || e1.v2 == e2.v1 || e1.v2 == e2.v2 { continue; }
            let (a, b) = (ctx.verts[e1.v1].xy, ctx.verts[e1.v2].xy);
            let (c, d) = (ctx.verts[e2.v1].xy, ctx.verts[e2.v2].xy);
            if let Some((t, u)) = seg_isect(a, b, c, d) {
                let p = [a[0] + (b[0]-a[0])*t, a[1] + (b[1]-a[1])*t];
                let z = ctx.verts[e1.v1].co[2] + (ctx.verts[e1.v2].co[2] - ctx.verts[e1.v1].co[2]) * t;
                let nv = bli_scanfill_vert_add(ctx, [p[0], p[1], z]);
                ctx.verts[nv].poly_nr = e1.poly_nr;
                splits[i].push((t, nv));
                splits[j].push((u, nv));
                changed = true;
            }
        }
    }
    if !changed { return false; }
    let old = std::mem::take(&mut ctx.edges);
    for (i, e) in old.iter().enumerate() {
        if splits[i].is_empty() { ctx.edges.push(e.clone()); continue; }
        let mut pts = splits[i].clone();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut prev = e.v1;
        for &(_, nv) in &pts {
            ctx.edges.push(ScanFillEdge { v1: prev, v2: nv, ..e.clone() });
            prev = nv;
        }
        ctx.edges.push(ScanFillEdge { v1: prev, v2: e.v2, ..e.clone() });
    }
    for v in ctx.verts.iter_mut() { v.edge_count = 0; }
    for e in &ctx.edges {
        ctx.verts[e.v1].edge_count = ctx.verts[e.v1].edge_count.saturating_add(1);
        ctx.verts[e.v2].edge_count = ctx.verts[e.v2].edge_count.saturating_add(1);
    }
    true
}
/// Wavefront OBJ dump of verts/edges/faces (upstream debug helper).
pub fn bli_scanfill_obj_dump(ctx: &ScanFillContext) -> String {
    let mut s = String::from("# scanfill dump\n");
    for v in &ctx.verts { s += &format!("v {} {} {}\n", v.co[0], v.co[1], v.co[2]); }
    for e in &ctx.edges { s += &format!("l {} {}\n", e.v1 + 1, e.v2 + 1); }
    for f in &ctx.faces { s += &format!("f {} {} {}\n", f.v1 + 1, f.v2 + 1, f.v3 + 1); }
    s
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bowtie_split() {
        let mut ctx = ScanFillContext::default();
        bli_scanfill_begin(&mut ctx);
        let ids: Vec<usize> = [[0.0,0.0,0.0],[2.0,2.0,0.0],[2.0,0.0,0.0],[0.0,2.0,0.0]]
            .iter().map(|&c| bli_scanfill_vert_add(&mut ctx, c)).collect();
        for i in 0..4 { bli_scanfill_edge_add(&mut ctx, ids[i], ids[(i+1)%4]); }
        assert!(bli_scanfill_calc_self_isect(&mut ctx));
        assert_eq!(ctx.verts.len(), 5);
        assert_eq!(ctx.edges.len(), 6);
        assert!(bli_scanfill_obj_dump(&ctx).contains("v 1 1 0"));
        assert!(!bli_scanfill_calc_self_isect(&mut ctx)); // now clean
    }
}
