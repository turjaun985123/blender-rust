//! Scan-fill triangulation (upstream `BLI_scanfill.hh`; ear-clip + hole bridging).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_scanfill.hh";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: REMOVE_DOUBLES merging omitted; arena is Vec-backed";
pub struct MemArena;
pub fn bli_scanfill_begin_arena(ctx: &mut ScanFillContext, _a: &mut MemArena) { bli_scanfill_begin(ctx); }
pub fn bli_scanfill_end_arena(ctx: &mut ScanFillContext, _a: &mut MemArena) { bli_scanfill_end(ctx); }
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
#[cfg(test)]
mod tests {
    use super::*;
    fn square_with_hole() -> ScanFillContext {
        let mut ctx = ScanFillContext::default();
        bli_scanfill_begin(&mut ctx);
        let outer = [[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[0.0,4.0,0.0]];
        let hole = [[1.0,1.0,0.0],[1.0,3.0,0.0],[3.0,3.0,0.0],[3.0,1.0,0.0]];
        for ring in [outer, hole] {
            let ids: Vec<usize> = ring.iter().map(|&c| bli_scanfill_vert_add(&mut ctx, c)).collect();
            for i in 0..4 { bli_scanfill_edge_add(&mut ctx, ids[i], ids[(i+1)%4]); }
        }
        ctx
    }
    #[test] fn fill_hole() {
        let mut ctx = square_with_hole();
        let n = bli_scanfill_calc(&mut ctx, BLI_SCANFILL_CALC_HOLES);
        assert!(n >= 6, "faces={n}");
        let mut ctx2 = square_with_hole();
        assert_eq!(bli_scanfill_calc(&mut ctx2, 0), 4); // two separate quads
    }
}
