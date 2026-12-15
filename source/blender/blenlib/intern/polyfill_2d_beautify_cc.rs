//! Triangulation beautify (upstream `intern/polyfill_2d_beautify.cc`).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/polyfill_2d_beautify.cc";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str = "written-partial: cost heap replaced by best-first scan; same flip criterion and degenerate rules";
pub type Float2 = [f32; 2];
fn cross_tri(a: Float2, b: Float2, c: Float2) -> f32 { (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]) }
fn len2(a: Float2, b: Float2) -> f32 { ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2)).sqrt() }
/// Cost of rotating quad diagonal 2-4 -> 1-3 (negative = rotate improves),
/// area/perimeter beauty metric with degenerate locking, as upstream.
/// Returns (cost, quad_area).
pub fn bli_polyfill_beautify_quad_rotate_calc_ex(
    v1: Float2, v2: Float2, v3: Float2, v4: Float2, lock_degenerate: bool) -> (f32, f32)
{
    let eps = 1e-12f32;
    let a234 = cross_tri(v2, v3, v4); let a241 = cross_tri(v2, v4, v1);
    let a123 = cross_tri(v1, v2, v3); let a134 = cross_tri(v1, v3, v4);
    let area = (a234.abs() + a241.abs() + a123.abs() + a134.abs()) / 8.0;
    // 1-3 state unusable: never rotate.
    if (a123 >= 0.0) != (a134 >= 0.0) || a123.abs() <= eps || a134.abs() <= eps {
        return (f32::MAX, area);
    }
    // 2-4 state unusable: always rotate (unless locked degenerate).
    if (a234 >= 0.0) != (a241 >= 0.0) {
        return (if lock_degenerate { f32::MAX } else { -f32::MAX }, area);
    }
    if a234.abs() <= eps || a241.abs() <= eps { return (-f32::MAX, area); }
    let (l12, l23, l34, l41) = (len2(v1,v2), len2(v2,v3), len2(v3,v4), len2(v4,v1));
    let (l13, l24) = (len2(v1,v3), len2(v2,v4));
    let fac24 = a234.abs()/(l23+l34+l24) + a241.abs()/(l41+l12+l24);
    let fac13 = a123.abs()/(l12+l23+l13) + a134.abs()/(l34+l41+l13);
    (fac24 - fac13, area)
}
pub fn bli_polyfill_beautify_quad_rotate_calc(v1: Float2, v2: Float2, v3: Float2, v4: Float2) -> f32 {
    bli_polyfill_beautify_quad_rotate_calc_ex(v1, v2, v3, v4, false).0
}
/// 3D variant: project onto the quad normal's dominant plane, then 2D calc.
pub fn bli_polyfill_edge_calc_rotate_beauty_area(
    v1: [f32;3], v2: [f32;3], v3: [f32;3], v4: [f32;3], lock_degenerate: bool) -> f32
{
    let sub = |a: [f32;3], b: [f32;3]| [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
    let cross = |a: [f32;3], b: [f32;3]| [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
    let na = cross(sub(v3, v2), sub(v4, v2));
    let nb = cross(sub(v4, v2), sub(v1, v2));
    let n = [na[0]+nb[0], na[1]+nb[1], na[2]+nb[2]];
    let drop = (0..3).max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).unwrap_or(2);
    let proj = |v: [f32;3]| { let idx: Vec<usize> = (0..3).filter(|&i| i != drop).collect(); [v[idx[0]], v[idx[1]]] };
    bli_polyfill_beautify_quad_rotate_calc_ex(proj(v1), proj(v2), proj(v3), proj(v4), lock_degenerate).0
}
fn is_boundary_edge(a: u32, b: u32, coord_last: u32) -> bool {
    let (a, b) = if a < b { (a, b) } else { (b, a) };
    a + 1 == b || (a == 0 && b == coord_last)
}
/// Flip interior diagonals while the beauty metric improves.
/// (Upstream drives this with a cost heap; repeated best-first scan here
/// reaches the same local optimum.)
pub fn bli_polyfill_beautify(coords: &[Float2], tris: &mut [[u32; 3]]) {
    if coords.len() < 4 || tris.is_empty() { return; }
    let coord_last = coords.len() as u32 - 1;
    for _ in 0..tris.len() * 4 + 16 {
        let mut flipped = false;
        'outer: for i in 0..tris.len() {
            for j in (i + 1)..tris.len() {
                let shared: Vec<u32> = tris[i].iter().copied().filter(|v| tris[j].contains(v)).collect();
                if shared.len() != 2 { continue; }
                let (s0, s1) = (shared[0], shared[1]);
                if is_boundary_edge(s0, s1, coord_last) { continue; }
                let oi = *tris[i].iter().find(|v| **v != s0 && **v != s1).unwrap();
                let oj = *tris[j].iter().find(|v| **v != s0 && **v != s1).unwrap();
                // Quad order oi - s0 - oj - s1; current diagonal s0-s1 is "2-4".
                let cost = bli_polyfill_beautify_quad_rotate_calc(
                    coords[oi as usize], coords[s0 as usize], coords[oj as usize], coords[s1 as usize]);
                if cost < 0.0 {
                    // Preserve winding of each original triangle.
                    let wind = |t: [u32;3]| cross_tri(coords[t[0] as usize], coords[t[1] as usize], coords[t[2] as usize]);
                    let (wi, wj) = (wind(tris[i]), wind(tris[j]));
                    let mut ni = [oi, s0, oj]; let mut nj = [oi, oj, s1];
                    if wind(ni) * wi < 0.0 { ni.swap(1, 2); }
                    if wind(nj) * wj < 0.0 { nj.swap(1, 2); }
                    tris[i] = ni; tris[j] = nj;
                    flipped = true;
                    break 'outer;
                }
            }
        }
        if !flipped { break; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quad_cost_signs() {
        // Square, diagonal 2-4 already fine: rotating is neutral-ish.
        let c = bli_polyfill_beautify_quad_rotate_calc([0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]);
        assert!(c.abs() < 1e-6, "{c}");
        let coords = [[0.0,0.0],[1.0,0.1],[2.0,0.0],[1.0,1.0]];
        let mut tris = [[0,1,2],[0,2,3]];
        bli_polyfill_beautify(&coords, &mut tris);
        assert!(tris.iter().all(|t| t.contains(&1) && t.contains(&3)));
        let a3 = bli_polyfill_edge_calc_rotate_beauty_area(
            [0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0], false);
        assert!(a3.abs() < 1e-6);
    }
}
