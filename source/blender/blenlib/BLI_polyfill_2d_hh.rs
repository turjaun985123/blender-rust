// Polygon triangulation declaration (upstream `BLI_polyfill_2d.hh`; ear-clipping impl).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_polyfill_2d.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";
pub const BLI_POLYFILL_ARENA_SIZE: usize = 1 << 14;
/// Arena stand-in: allocation is Vec-based, arena argument is a no-op token.
pub struct MemArena;
pub fn bli_polyfill_calc_arena(coords: &[[f32;2]], coords_sign: i32, _arena: &mut MemArena) -> Vec<[u32;3]> { bli_polyfill_calc(coords, coords_sign) }
pub type Float2 = [f32; 2];
fn cross(a: Float2, b: Float2, c: Float2) -> f32 { (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]) }
fn signed_area2(coords: &[Float2]) -> f32 {
    coords.iter().zip(coords.iter().cycle().skip(1)).map(|(a, b)| a[0]*b[1] - b[0]*a[1]).sum()
}
fn point_in_tri(p: Float2, a: Float2, b: Float2, c: Float2, sign: f32, inclusive: bool) -> bool {
    // A vertex lying exactly on the ear's diagonal (a-c) must block the ear:
    // clipping it would emit a triangle overlapping the rest of the polygon
    // (e.g. the chevron test polygon, whose reflex vertex lies on the first
    // ear's diagonal, triangulated to area 5 instead of 3). The strict form
    // is only a fallback for degenerate rings where every ear is blocked
    // solely by boundary vertices.
    let inside = |v: f32| if inclusive { v >= 0.0 } else { v > 0.0 };
    inside(cross(a, b, p) * sign) && inside(cross(b, c, p) * sign) && inside(cross(c, a, p) * sign)
}
/// Ear-clipping triangulation of a simple polygon. `coords_sign` > 0 forces
/// CCW interpretation, < 0 CW, 0 auto-detects (upstream convention).
/// Returns `coords.len() - 2` triangles for valid input, fewer if degenerate.
pub fn bli_polyfill_calc(coords: &[Float2], coords_sign: i32) -> Vec<[u32; 3]> {
    let n = coords.len();
    if n < 3 { return Vec::new(); }
    let sign = if coords_sign != 0 { coords_sign.signum() as f32 }
               else if signed_area2(coords) >= 0.0 { 1.0 } else { -1.0 };
    let mut ring: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0usize;
    while ring.len() > 3 {
        guard += 1;
        if guard > n * n + 16 { break; } // degenerate/self-intersecting guard
        let m = ring.len();
        let mut clipped = false;
        // Boundary-inclusive blocking first; strict only if no ear qualifies.
        for inclusive in [true, false] {
            for i in 0..m {
                let (ia, ib, ic) = (ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]);
                let (a, b, c) = (coords[ia], coords[ib], coords[ic]);
                if cross(a, b, c) * sign <= 0.0 { continue; } // reflex/degenerate
                let blocked = ring.iter().any(|&j| j != ia && j != ib && j != ic
                    && point_in_tri(coords[j], a, b, c, sign, inclusive));
                if !blocked {
                    tris.push([ia as u32, ib as u32, ic as u32]);
                    ring.remove(i);
                    clipped = true;
                    break;
                }
            }
            if clipped { break; }
        }
        if !clipped { break; }
    }
    if ring.len() == 3 { tris.push([ring[0] as u32, ring[1] as u32, ring[2] as u32]); }
    tris
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn concave() {
        // Arrow/chevron concave polygon.
        let p = [[0.0,0.0],[2.0,0.0],[2.0,2.0],[1.0,1.0],[0.0,2.0]];
        let t = bli_polyfill_calc(&p, 0);
        assert_eq!(t.len(), 3);
        let area: f32 = t.iter().map(|tri| {
            let (a,b,c) = (p[tri[0] as usize], p[tri[1] as usize], p[tri[2] as usize]);
            cross(a,b,c).abs() / 2.0 }).sum();
        assert!((area - 3.0).abs() < 1e-5, "area={area}");
        assert_eq!(bli_polyfill_calc(&p[..3], 1).len(), 1);
        assert!(bli_polyfill_calc(&p[..2], 0).is_empty());
    }
}
