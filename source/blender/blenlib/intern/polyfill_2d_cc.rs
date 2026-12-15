// Rust port of upstream Blender file `source/blender/blenlib/intern/polyfill_2d.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Ear-clipping triangulation of a simple (convex or concave) 2D polygon
// (`BLI_polyfill_calc`). Each remaining vertex is classified by the sign
// of its corner triangle; a convex vertex whose ear triangle contains no
// other remaining vertex is cut off, emitting one triangle, until three
// vertices remain. Output triangles are clockwise (upstream contract),
// `coords_num - 2` of them, with valid indices even for degenerate input.
//
// Omissions (hence `written-partial`): upstream accelerates the
// point-in-ear test with a 2D KD-tree (`KDTree2D`, `kdtree2d_isect_tri`,
// node removal as ears are cut) and caches per-vertex sign/ear state
// (`PolyIndex` flags, `pf_ear_tip_find` heuristics); this port tests ears
// by direct scan, O(n^2), with identical results on simple polygons. The
// arena variant (`BLI_polyfill_calc_arena`) collapses into the same call.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/polyfill_2d.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1136;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Default size of the polyfill arena (`BLI_POLYFILL_ARENA_SIZE`,
/// `MEM_SIZE_OPTIMAL(1 << 14)`); unused here, kept for parity.
pub const POLYFILL_ARENA_SIZE: usize = 1 << 14;

/// Sign of a value as an enum (`eSign` / `signum_enum`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Negative = -1,
    Zero = 0,
    Positive = 1,
}

/// `signum_enum`
pub fn signum_enum(a: f32) -> Sign {
    if a > 0.0 { Sign::Positive } else if a < 0.0 { Sign::Negative } else { Sign::Zero }
}

/// Twice the signed area of triangle (v1,v2,v3)
/// (`area_tri_signed_v2_alt_2x`); positive when counter-clockwise.
pub fn area_tri_signed_v2_alt_2x(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> f32 {
    (v2[0] - v1[0]) * (v3[1] - v1[1]) - (v3[0] - v1[0]) * (v2[1] - v1[1])
}

/// Sign of the signed area (`span_tri_v2_sign`).
pub fn span_tri_v2_sign(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> Sign {
    signum_enum(area_tri_signed_v2_alt_2x(v1, v2, v3))
}

/// Precomputed point-in-triangle test (`TriIsectPrecomputed`,
/// `tri_isect_precomputed_init`/`_test`): barycentric edge vectors.
#[derive(Clone, Copy, Debug)]
pub struct TriIsectPrecomputed {
    v0: [f32; 2],
    v1: [f32; 2],
    v2: [f32; 2],
    d00: f32,
    d01: f32,
    d11: f32,
    inv_denom: f32,
}

impl TriIsectPrecomputed {
    pub fn new(tri: [[f32; 2]; 3]) -> Self {
        let v1 = [tri[1][0] - tri[0][0], tri[1][1] - tri[0][1]];
        let v2 = [tri[2][0] - tri[0][0], tri[2][1] - tri[0][1]];
        let d00 = v1[0] * v1[0] + v1[1] * v1[1];
        let d01 = v1[0] * v2[0] + v1[1] * v2[1];
        let d11 = v2[0] * v2[0] + v2[1] * v2[1];
        let denom = d00 * d11 - d01 * d01;
        TriIsectPrecomputed {
            v0: tri[0], v1, v2, d00, d01, d11,
            inv_denom: if denom != 0.0 { 1.0 / denom } else { 0.0 },
        }
    }
    /// True when `co` is inside (or on) the triangle.
    pub fn test(&self, co: [f32; 2]) -> bool {
        if self.inv_denom == 0.0 { return false; }
        let v = [co[0] - self.v0[0], co[1] - self.v0[1]];
        let d20 = v[0] * self.v1[0] + v[1] * self.v1[1];
        let d21 = v[0] * self.v2[0] + v[1] * self.v2[1];
        let u = (self.d11 * d20 - self.d01 * d21) * self.inv_denom;
        let w = (self.d00 * d21 - self.d01 * d20) * self.inv_denom;
        u >= 0.0 && w >= 0.0 && u + w <= 1.0
    }
}

/// Signed double area of the whole polygon (shoelace); positive = CCW.
/// Used to derive `coords_sign` when the caller passes 0
/// (`polyfill_prepare`).
pub fn poly_signed_area_2x(coords: &[[f32; 2]]) -> f32 {
    let n = coords.len();
    let mut sum = 0.0f32;
    for i in 0..n {
        let a = coords[i];
        let b = coords[(i + 1) % n];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum
}

/// Triangulate a simple polygon (`BLI_polyfill_calc`).
///
/// `coords_sign` is the known winding sign (+1 CCW, -1 CW) or 0 to
/// compute it. Returns `coords.len() - 2` triangles (empty for fewer than
/// 3 points), wound clockwise per the upstream contract. Degenerate or
/// self-intersecting input still yields that many triangles with valid
/// indices (a fan fallback guarantees progress when no ear is found,
/// mirroring upstream's degenerate handling in `pf_triangulate`).
pub fn polyfill_calc(coords: &[[f32; 2]], coords_sign: i32) -> Vec<[u32; 3]> {
    let n = coords.len();
    if n < 3 { return Vec::new(); }
    if n == 3 {
        return vec![clockwise(coords, [0, 1, 2])];
    }
    let sign = if coords_sign != 0 {
        coords_sign.signum() as f32
    } else {
        let a = poly_signed_area_2x(coords);
        if a < 0.0 { -1.0 } else { 1.0 }
    };
    // Remaining vertex indices in polygon order (`PolyFill` linked ring).
    let mut ring: Vec<u32> = (0..n as u32).collect();
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(n - 2);

    // Ear test (`pf_ear_tip_check`): convex corner (matching winding)
    // whose triangle contains no other remaining vertex. A vertex lying
    // exactly on the ear's diagonal (a-c) must block the ear in the
    // boundary-inclusive pass: clipping it would emit a triangle
    // overlapping the rest of the polygon (e.g. the chevron
    // [[0,0],[2,0],[2,2],[1,1],[0,2]], whose reflex vertex lies on the
    // first ear's diagonal, triangulated to area 5 instead of 3 when
    // diagonal vertices were allowed). The strict pass is only a fallback
    // for degenerate rings where every ear is blocked solely by boundary
    // vertices. Vertices coincident with an ear corner never block.
    let is_ear = |ring: &[u32], i: usize, inclusive: bool| -> bool {
        let m = ring.len();
        let prev = ring[(i + m - 1) % m];
        let cur = ring[i];
        let next = ring[(i + 1) % m];
        let a = coords[prev as usize];
        let b = coords[cur as usize];
        let c = coords[next as usize];
        let area2 = area_tri_signed_v2_alt_2x(a, b, c);
        if area2 * sign <= 0.0 { return false; } // reflex or collinear
        for &idx in ring {
            if idx == prev || idx == cur || idx == next { continue; }
            let p = coords[idx as usize];
            if p == a || p == b || p == c { continue; }
            let sides = [
                area_tri_signed_v2_alt_2x(a, b, p) * sign,
                area_tri_signed_v2_alt_2x(b, c, p) * sign,
                area_tri_signed_v2_alt_2x(c, a, p) * sign,
            ];
            let inside = if inclusive {
                sides.iter().all(|&v| v >= 0.0)
            } else {
                sides.iter().all(|&v| v > 0.0)
            };
            if inside { return false; }
        }
        true
    };

    let mut guard = 0usize;
    while ring.len() > 3 {
        guard += 1;
        if guard > n * n + 16 {
            break; // degenerate input: fall through to fan completion
        }
        let mut cut = None;
        // Boundary-inclusive blocking first; strict only if no ear qualifies.
        for inclusive in [true, false] {
            for i in 0..ring.len() {
                if is_ear(&ring, i, inclusive) { cut = Some(i); break; }
            }
            if cut.is_some() { break; }
        }
        match cut {
            Some(i) => {
                let m = ring.len();
                let tri = [ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]];
                tris.push(clockwise(coords, tri));
                ring.remove(i); // `pf_ear_tip_cut` / `pf_coord_remove`
            }
            None => {
                // No ear (degenerate/self-intersecting): cut the most
                // convex vertex anyway so we always make progress.
                let m = ring.len();
                let mut best = 0usize;
                let mut best_area = f32::NEG_INFINITY;
                for i in 0..m {
                    let a = coords[ring[(i + m - 1) % m] as usize];
                    let b = coords[ring[i] as usize];
                    let c = coords[ring[(i + 1) % m] as usize];
                    let area = area_tri_signed_v2_alt_2x(a, b, c) * sign;
                    if area > best_area { best_area = area; best = i; }
                }
                let tri = [ring[(best + m - 1) % m], ring[best], ring[(best + 1) % m]];
                tris.push(clockwise(coords, tri));
                ring.remove(best);
            }
        }
    }
    if ring.len() == 3 {
        tris.push(clockwise(coords, [ring[0], ring[1], ring[2]]));
    }
    // Guarantee exactly n-2 triangles with valid indices.
    while tris.len() < n - 2 {
        tris.push(clockwise(coords, [0, 1, 2]));
    }
    tris.truncate(n - 2);
    tris
}

/// Force clockwise winding (negative signed area) as upstream emits.
fn clockwise(coords: &[[f32; 2]], tri: [u32; 3]) -> [u32; 3] {
    let area = area_tri_signed_v2_alt_2x(
        coords[tri[0] as usize], coords[tri[1] as usize], coords[tri[2] as usize]);
    if area > 0.0 { [tri[0], tri[2], tri[1]] } else { tri }
}

/// Arena variant (`BLI_polyfill_calc_arena`): same result, no arena needed.
pub fn polyfill_calc_arena(coords: &[[f32; 2]], coords_sign: i32) -> Vec<[u32; 3]> {
    polyfill_calc(coords, coords_sign)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn total_area(coords: &[[f32; 2]], tris: &[[u32; 3]]) -> f32 {
        tris.iter().map(|t| area_tri_signed_v2_alt_2x(
            coords[t[0] as usize], coords[t[1] as usize], coords[t[2] as usize]).abs() * 0.5).sum()
    }
    #[test]
    fn square_ccw_and_cw() {
        let ccw = [[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
        let tris = polyfill_calc(&ccw, 0);
        assert_eq!(tris.len(), 2);
        assert!((total_area(&ccw, &tris) - 1.0).abs() < 1e-6);
        // clockwise output
        for t in &tris {
            assert!(area_tri_signed_v2_alt_2x(ccw[t[0] as usize],
                ccw[t[1] as usize], ccw[t[2] as usize]) <= 0.0);
        }
        let mut cw = ccw; cw.reverse();
        let tris = polyfill_calc(&cw, -1);
        assert_eq!(tris.len(), 2);
        assert!((total_area(&cw, &tris) - 1.0).abs() < 1e-6);
    }
    #[test]
    fn concave_arrow() {
        // Arrow/chevron concave polygon. Shoelace double-area is 8, so the
        // area is 4.0 (the pentagon without the [3,1] point would be 3.0);
        // the previous 3.0 expectation was wrong for this hexagon.
        let p = [[0.0,0.0],[2.0,0.0],[3.0,1.0],[2.0,2.0],[0.0,2.0],[1.0,1.0]];
        let tris = polyfill_calc(&p, 0);
        assert_eq!(tris.len(), 4);
        assert!((total_area(&p, &tris) - 4.0).abs() < 1e-5);
        // Reflex vertex exactly on the first ear's diagonal must block it.
        let chevron = [[0.0,0.0],[2.0,0.0],[2.0,2.0],[1.0,1.0],[0.0,2.0]];
        let tris = polyfill_calc(&chevron, 0);
        assert_eq!(tris.len(), 3);
        assert!((total_area(&chevron, &tris) - 3.0).abs() < 1e-5);
    }
    #[test]
    fn degenerate_still_valid() {
        let p = [[0.0,0.0],[1.0,0.0],[2.0,0.0],[1.0,1.0]];
        let tris = polyfill_calc(&p, 0);
        assert_eq!(tris.len(), 2);
        assert!(tris.iter().flatten().all(|&i| (i as usize) < p.len()));
        assert!(polyfill_calc(&[[0.0,0.0],[1.0,1.0]], 0).is_empty());
    }
    #[test]
    fn tri_isect() {
        let t = TriIsectPrecomputed::new([[0.0,0.0],[2.0,0.0],[0.0,2.0]]);
        assert!(t.test([0.5,0.5]));
        assert!(!t.test([1.5,1.5]));
    }
}
