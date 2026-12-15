//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_polyfill_2d_test.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! All 29 gtest cases ported with the same polygon inputs, flags and
//! validity checks (simple / topology / winding / area / no-zero-area),
//! each run over the 4 sign flips and re-checked after beautify, as
//! upstream (`USE_COMBINATIONS_ALL` + `USE_BEAUTIFY`).
//! Minimal local subject (marked): ear-clipping triangulation
//! (non-zero-area ears preferred, vertex-in-ear and diagonal-crossing
//! rejection, most-convex fallback) plus Delaunay-style edge-flip
//! beautify, computed in f64 from the f32 inputs.
//! Note: upstream `test_polyfill_template_main` builds reversed/cycled
//! copies but passes the original polygon to the flip-sign helper;
//! that behaviour is reproduced faithfully (marked at the call site).
//! `polyfill_to_obj` is a no-op upstream without USE_OBJ_PREVIEW.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_polyfill_2d_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 791;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    const POLYFILL2D_TEST_IS_DEGENERATE: u32 = 1 << 0;
    const POLYFILL2D_TEST_NO_ZERO_AREA_TRIS: u32 = 1 << 1;
    const POLYFILL2D_TEST_NOP: u32 = 0;
    const TRI_ERROR_VALUE: u32 = u32::MAX;

    type V2 = [f64; 2];
    fn cross(a: V2, b: V2, c: V2) -> f64 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }
    fn signed_area(poly: &[V2]) -> f64 {
        let n = poly.len();
        (0..n).map(|i| {
            let a = poly[i];
            let b = poly[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        }).sum::<f64>() / 2.0
    }
    fn area_poly_v2(poly: &[V2]) -> f64 { signed_area(poly).abs() }
    fn area_tri_v2(a: V2, b: V2, c: V2) -> f64 { cross(a, b, c).abs() / 2.0 }

    // ---- minimal local subject: polyfill + beautify (marked) ----
    fn point_in_tri(pt: V2, a: V2, b: V2, c: V2, orient: f64) -> bool {
        cross(a, b, pt) * orient > 1e-12
            && cross(b, c, pt) * orient > 1e-12
            && cross(c, a, pt) * orient > 1e-12
    }
    fn on_segment(pt: V2, a: V2, c: V2) -> bool {
        cross(a, c, pt).abs() <= 1e-12
            && pt[0] >= a[0].min(c[0]) - 1e-12 && pt[0] <= a[0].max(c[0]) + 1e-12
            && pt[1] >= a[1].min(c[1]) - 1e-12 && pt[1] <= a[1].max(c[1]) + 1e-12
    }
    fn polyfill_calc(poly: &[V2]) -> Vec<[u32; 3]> {
        let n = poly.len();
        let mut idx: Vec<usize> = (0..n).collect();
        let orient = if signed_area(poly) >= 0.0 { 1.0 } else { -1.0 };
        let mut tris = Vec::new();
        while idx.len() > 3 {
            let m = idx.len();
            let mut found = None;
            for nonzero_only in [true, false] {
                for ii in 0..m {
                    let (ia, ib, ic) = (idx[(ii + m - 1) % m], idx[ii], idx[(ii + 1) % m]);
                    let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
                    let cr = cross(a, b, c) * orient;
                    if cr < -1e-12 { continue; }
                    if nonzero_only && cr <= 1e-12 { continue; }
                    let mut ok = true;
                    for &j in &idx {
                        if j == ia || j == ib || j == ic { continue; }
                        let pt = poly[j];
                        if pt == a || pt == b || pt == c { continue; }
                        if point_in_tri(pt, a, b, c, orient) || on_segment(pt, a, c) {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        // Diagonal a-c must not properly cross a polygon edge.
                        for jj in 0..m {
                            let (e1, e2) = (idx[jj], idx[(jj + 1) % m]);
                            if e1 == ia || e1 == ic || e2 == ia || e2 == ic { continue; }
                            let (p, q) = (poly[e1], poly[e2]);
                            let (d1, d2) = (cross(a, c, p), cross(a, c, q));
                            let (d3, d4) = (cross(p, q, a), cross(p, q, c));
                            if d1.abs() > 1e-12 && d2.abs() > 1e-12
                                && (d1 > 0.0) != (d2 > 0.0)
                                && d3.abs() > 1e-12 && d4.abs() > 1e-12
                                && (d3 > 0.0) != (d4 > 0.0)
                            {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok { found = Some(ii); break; }
                }
                if found.is_some() { break; }
            }
            let ii = found.unwrap_or_else(|| {
                (0..m).max_by(|&x, &y| {
                    let cx = cross(poly[idx[(x + m - 1) % m]], poly[idx[x]],
                                   poly[idx[(x + 1) % m]]) * orient;
                    let cy = cross(poly[idx[(y + m - 1) % m]], poly[idx[y]],
                                   poly[idx[(y + 1) % m]]) * orient;
                    cx.partial_cmp(&cy).unwrap()
                }).unwrap()
            });
            tris.push([idx[(ii + m - 1) % m] as u32, idx[ii] as u32,
                       idx[(ii + 1) % m] as u32]);
            idx.remove(ii);
        }
        tris.push([idx[0] as u32, idx[1] as u32, idx[2] as u32]);
        tris
    }
    fn polyfill_beautify(poly: &[V2], tris: &mut [[u32; 3]]) {
        let orient = if signed_area(poly) >= 0.0 { 1.0 } else { -1.0 };
        let circum_contains = |a: V2, b: V2, c: V2, d: V2| -> bool {
            let (ax, ay) = (a[0] - d[0], a[1] - d[1]);
            let (bx, by) = (b[0] - d[0], b[1] - d[1]);
            let (cx, cy) = (c[0] - d[0], c[1] - d[1]);
            let det = (ax * ax + ay * ay) * (bx * cy - cx * by)
                - (bx * bx + by * by) * (ax * cy - cx * ay)
                + (cx * cx + cy * cy) * (ax * by - bx * ay);
            det * cross(a, b, c) > 1e-12
        };
        for _ in 0..100 {
            let mut edge_map: HashMap<(u32, u32), Vec<(usize, u32)>> = HashMap::new();
            for (ti, t) in tris.iter().enumerate() {
                for j in 0..3 {
                    let e = (t[j].min(t[(j + 1) % 3]), t[j].max(t[(j + 1) % 3]));
                    edge_map.entry(e).or_default().push((ti, t[(j + 2) % 3]));
                }
            }
            let mut flipped = false;
            for (e, lst) in &edge_map {
                if lst.len() != 2 { continue; }
                let ((t1, o1), (t2, o2)) = (lst[0], lst[1]);
                let (a, b) = (poly[e.0 as usize], poly[e.1 as usize]);
                let convex_quad = cross(poly[o1 as usize], poly[o2 as usize], a)
                        * cross(poly[o1 as usize], poly[o2 as usize], b) < -1e-12
                    && cross(a, b, poly[o1 as usize])
                        * cross(a, b, poly[o2 as usize]) < -1e-12;
                if !convex_quad { continue; }
                let tri = tris[t1];
                if circum_contains(poly[tri[0] as usize], poly[tri[1] as usize],
                                   poly[tri[2] as usize], poly[o2 as usize]) {
                    let mk = |x: u32, y: u32, z: u32| -> [u32; 3] {
                        if cross(poly[x as usize], poly[y as usize], poly[z as usize])
                            * orient >= 0.0 { [x, y, z] } else { [x, z, y] }
                    };
                    tris[t1] = mk(o1, o2, e.0);
                    tris[t2] = mk(o2, o1, e.1);
                    flipped = true;
                    break;
                }
            }
            if !flipped { break; }
        }
    }

    // ---- validity checks (mirrors upstream helpers) ----
    fn test_polyfill_simple(poly_num: usize, tris: &[[u32; 3]]) {
        let mut used_num = vec![0i32; poly_num];
        for tri in tris {
            for &v in tri {
                assert_ne!(TRI_ERROR_VALUE, v);
                used_num[v as usize] += 1;
            }
            assert_ne!(tri[0], tri[1]);
            assert_ne!(tri[1], tri[2]);
            assert_ne!(tri[2], tri[0]);
        }
        for used in used_num { assert_ne!(0, used); }
    }
    fn test_polyfill_topology(poly_num: usize, tris: &[[u32; 3]]) {
        let mut edgehash: HashMap<(u32, u32), i32> = HashMap::new();
        for tri in tris {
            for j in 0..3 {
                let (v1, v2) = (tri[j], tri[(j + 1) % 3]);
                let key = (v1.min(v2), v1.max(v2)); // OrderedEdge
                *edgehash.entry(key).or_insert(0) += 1;
            }
        }
        assert_eq!(edgehash.len(), poly_num + (poly_num - 3));
        for i in 0..poly_num {
            let (v1, v2) = (i as u32, ((i + 1) % poly_num) as u32);
            let key = (v1.min(v2), v1.max(v2));
            assert!(edgehash.contains_key(&key));
            assert_eq!(edgehash[&key], 1);
        }
        for &value in edgehash.values() { assert!(value == 1 || value == 2); }
    }
    fn test_polyfill_winding(poly: &[V2], tris: &[[u32; 3]]) {
        let mut count = [0u32; 2];
        for tri in tris {
            let winding_test = cross(poly[tri[0] as usize], poly[tri[1] as usize],
                                     poly[tri[2] as usize]);
            if winding_test.abs() > f32::EPSILON as f64 {
                count[(winding_test < 0.0) as usize] += 1;
            }
        }
        assert!(count[0] == 0 || count[1] == 0);
    }
    fn test_polyfill_area(poly: &[V2], tris: &[[u32; 3]]) {
        let area_total = area_poly_v2(poly);
        let eps_abs = 0.00001f64;
        let eps = if area_total > 1.0 { area_total * eps_abs } else { eps_abs };
        let area_total_tris: f64 = tris.iter().map(|tri| {
            area_tri_v2(poly[tri[0] as usize], poly[tri[1] as usize],
                        poly[tri[2] as usize])
        }).sum();
        assert!((area_total - area_total_tris).abs() <= eps,
                "{area_total} vs {area_total_tris}");
    }
    fn test_polyfill_area_tri_nonzero(poly: &[V2], tris: &[[u32; 3]]) {
        let total = tris.iter().filter(|tri| {
            area_tri_v2(poly[tri[0] as usize], poly[tri[1] as usize],
                        poly[tri[2] as usize]) < 1e-6
        }).count();
        assert_eq!(total, 0);
    }
    fn test_polyfill_template_check(test_flag: u32, poly: &[V2], tris: &[[u32; 3]]) {
        test_polyfill_simple(poly.len(), tris);
        test_polyfill_topology(poly.len(), tris);
        if test_flag & POLYFILL2D_TEST_IS_DEGENERATE == 0 {
            test_polyfill_winding(poly, tris);
            test_polyfill_area(poly, tris);
            if test_flag & POLYFILL2D_TEST_NO_ZERO_AREA_TRIS != 0 {
                test_polyfill_area_tri_nonzero(poly, tris);
            }
        }
        // polyfill_to_obj: no-op without USE_OBJ_PREVIEW upstream.
    }
    fn test_polyfill_template(test_flag: u32, poly: &[V2]) {
        let mut tris = vec![[TRI_ERROR_VALUE; 3]; poly.len() - 2];
        tris.copy_from_slice(&polyfill_calc(poly));
        test_polyfill_template_check(test_flag, poly, &tris);
        polyfill_beautify(poly, &mut tris);
        test_polyfill_template_check(test_flag, poly, &tris);
    }
    fn test_polyfill_template_flip_sign(test_flag: u32, poly: &[V2]) {
        for flip_x in 0..2 {
            for flip_y in 0..2 {
                let sign_x = if flip_x != 0 { -1.0 } else { 1.0 };
                let sign_y = if flip_y != 0 { -1.0 } else { 1.0 };
                let poly_copy: Vec<V2> = poly.iter()
                    .map(|p| [p[0] * sign_x, p[1] * sign_y]).collect();
                test_polyfill_template(test_flag, &poly_copy);
            }
        }
    }
    fn test_polyfill_template_main(test_flag: u32, poly: &[V2]) {
        // USE_COMBINATIONS_ALL upstream: builds reversed/cycled copies
        // but passes the original `poly` to the flip-sign helper
        // (upstream quirk, reproduced faithfully).
        let mut poly_copy: Vec<V2> = poly.to_vec();
        for poly_reverse in 0..2 {
            if poly_reverse != 0 { poly_copy.reverse(); }
            for _poly_cycle in 0..poly.len() {
                test_polyfill_template_flip_sign(test_flag, poly);
                poly_copy.rotate_left(1);
            }
        }
    }
    fn run(poly: &[[f32; 2]], test_flag: u32) {
        let poly64: Vec<V2> = poly.iter().map(|p| [p[0] as f64, p[1] as f64]).collect();
        test_polyfill_template_main(test_flag, &poly64);
    }

    #[test]
    fn polyfill2d_triangle_ccw() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [0.0, 1.0], [1.0, 0.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_square_ccw() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_square_cw() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_starfleet() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [0.6, 0.4], [1.0, 0.0], [0.5, 1.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_starfleet_degenerate() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [0.6, 0.4], [0.6, 0.4], [1.0, 0.0], [0.5, 1.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_3_colinear() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_4_colinear() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_unordered_colinear() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 1.0], [2.0, 0.0], [3.0, 1.0], [4.0, 0.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_plus_shape() {
        let poly: &[[f32; 2]] = &[[1.0, 0.0], [2.0, 0.0], [2.0, 1.0], [3.0, 1.0], [3.0, 2.0], [2.0, 2.0], [2.0, 3.0], [1.0, 3.0], [1.0, 2.0], [0.0, 2.0], [0.0, 1.0], [1.0, 1.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_star_shape() {
        let poly: &[[f32; 2]] = &[[4.0, 0.0], [5.0, 3.0], [8.0, 4.0], [5.0, 5.0], [4.0, 8.0], [3.0, 5.0], [0.0, 4.0], [3.0, 3.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_u_shape() {
        let poly: &[[f32; 2]] = &[[1.0, 0.0], [2.0, 0.0], [3.0, 1.0], [3.0, 3.0], [2.0, 3.0], [2.0, 1.0], [1.0, 1.0], [1.0, 3.0], [0.0, 3.0], [0.0, 1.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_spiral() {
        let poly: &[[f32; 2]] = &[[1.0, 0.0], [4.0, 0.0], [5.0, 1.0], [5.0, 4.0], [4.0, 5.0], [1.0, 5.0], [0.0, 4.0], [0.0, 3.0], [1.0, 2.0], [2.0, 2.0], [3.0, 3.0], [1.0, 3.0], [1.0, 4.0], [4.0, 4.0], [4.0, 1.0], [0.0, 1.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_test_flip_code() {
        let poly: &[[f32; 2]] = &[[0.0, 6.0], [0.0, 0.0], [3.0, 0.0], [4.0, 1.0], [6.0, 1.0], [8.0, 0.0], [12.0, 0.0], [13.0, 2.0], [8.0, 2.0], [8.0, 4.0], [11.0, 4.0], [11.0, 6.0], [6.0, 6.0], [4.0, 3.0], [2.0, 6.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_self_intersect() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 1.0], [2.0, -1.0], [3.0, 1.0], [4.0, 0.0]];
        run(poly, POLYFILL2D_TEST_IS_DEGENERATE);
    }
    #[test]
    fn polyfill2d_self_touch() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [2.0, 4.0], [2.0, 3.0], [3.0, 3.0], [3.0, 1.0], [1.0, 1.0], [1.0, 3.0], [2.0, 3.0], [2.0, 4.0], [0.0, 4.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_self_overlap() {
        let poly: &[[f32; 2]] = &[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [1.0, 4.0], [1.0, 3.0], [3.0, 3.0], [3.0, 1.0], [1.0, 1.0], [1.0, 3.0], [3.0, 3.0], [3.0, 4.0], [0.0, 4.0]];
        run(poly, POLYFILL2D_TEST_IS_DEGENERATE);
    }
    #[test]
    fn polyfill2d_test_dav_data() {
        let poly: &[[f32; 2]] = &[[190.0, 480.0], [140.0, 180.0], [310.0, 100.0], [330.0, 390.0], [290.0, 390.0], [280.0, 260.0], [220.0, 260.0], [220.0, 430.0], [370.0, 430.0], [350.0, 30.0], [50.0, 30.0], [160.0, 560.0], [730.0, 510.0], [710.0, 20.0], [410.0, 30.0], [470.0, 440.0], [640.0, 410.0], [630.0, 140.0], [590.0, 140.0], [580.0, 360.0], [510.0, 370.0], [510.0, 60.0], [650.0, 70.0], [660.0, 450.0], [190.0, 480.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue815() {
        let poly: &[[f32; 2]] = &[[-2.0, 0.0], [-2.0, 0.5], [0.0, 1.0], [0.5, 2.875], [1.0, 0.5], [1.5, 1.0], [2.0, 1.0], [2.0, 0.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue207_1() {
        let poly: &[[f32; 2]] = &[[72.42465, 197.07095], [78.485535, 189.92776], [86.12059, 180.92929], [99.68253, 164.94557], [105.24325, 165.79604], [107.21862, 166.09814], [112.41958, 162.78253], [113.73238, 161.94562], [123.29477, 167.93805], [126.70667, 170.07617], [73.22717, 199.51062]];
        run(poly, POLYFILL2D_TEST_IS_DEGENERATE);
    }
    #[test]
    fn polyfill2d_issue207_11() {
        let poly: &[[f32; 2]] = &[[2400.0, 480.0], [2400.0, 176.0], [1920.0, 480.0], [1920.0459, 484.22314], [1920.1797, 487.91016], [1920.3955, 491.0874], [1920.6875, 493.78125], [1921.0498, 496.01807], [1921.4766, 497.82422], [1921.9619, 499.22607], [1922.5, 500.25], [1923.085, 500.92236], [1923.7109, 501.26953], [1924.3721, 501.31787], [1925.0625, 501.09375], [1925.7764, 500.62354], [1926.5078, 499.9336], [1927.251, 499.0503], [1928.0, 498.0], [1928.749, 496.80908], [1929.4922, 495.5039], [1930.2236, 494.11084], [1930.9375, 492.65625], [1931.6279, 491.1665], [1932.2891, 489.66797], [1932.915, 488.187], [1933.5, 486.75], [1934.0381, 485.3833], [1934.5234, 484.11328], [1934.9502, 482.9663], [1935.3125, 481.96875], [1935.6045, 481.14697], [1935.8203, 480.52734], [1935.9541, 480.13623], [1936.0, 480.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue1407() {
        let poly: &[[f32; 2]] = &[[3.914329, 1.9008259], [4.414321, 1.903619], [4.8973203, 1.9063174], [5.4979978, 1.9096732]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue1407_pt() {
        let poly: &[[f32; 2]] = &[[3.914329, 1.9008259], [4.414321, 1.903619], [4.8973203, 1.9063174], [5.4979978, 1.9096732], [4.0, 4.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue_t40777_colinear() {
        let poly: &[[f32; 2]] = &[[0.7, 0.37], [0.7, 0.0], [0.76, 0.0], [0.76, 0.4], [0.83, 0.4], [0.83, 0.0], [0.88, 0.0], [0.88, 0.4], [0.94, 0.4], [0.94, 0.0], [1.0, 0.0], [1.0, 0.4], [0.03, 0.62], [0.03, 0.89], [0.59, 0.89], [0.03, 1.0], [0.0, 1.0], [0.0, 0.0], [0.03, 0.0], [0.03, 0.37]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue_t41986_axis_align() {
        let poly: &[[f32; 2]] = &[[-0.25, -0.07], [-0.25, 0.27], [-1.19, 0.14], [-0.06, 0.73], [0.17, 1.25], [-0.25, 1.07], [-0.38, 1.02], [-0.25, 0.94], [-0.4, 0.9], [-0.41, 0.86], [-0.34, 0.83], [-0.25, 0.82], [-0.66, 0.73], [-0.56, 1.09], [-0.25, 1.1], [0.0, 1.31], [-0.03, 1.47], [-0.25, 1.53], [0.12, 1.62], [0.36, 1.07], [0.12, 0.67], [0.29, 0.57], [0.44, 0.45], [0.57, 0.29], [0.66, 0.12], [0.68, 0.06], [0.57, -0.36], [-0.25, -0.37], [0.49, -0.74], [-0.59, -1.21], [-0.25, -0.15], [-0.46, -0.52], [-1.08, -0.83], [-1.45, -0.33], [-1.25, -0.04]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue_t52834_axis_align_co_linear() {
        let poly: &[[f32; 2]] = &[[40.0, 0.0], [36.0, 0.0], [36.0, 5.0], [35.0, 5.0], [35.0, 0.0], [30.0, 0.0], [30.0, 5.0], [29.0, 5.0], [29.0, 0.0], [24.0, 0.0], [24.0, 3.0], [23.0, 4.0], [23.0, 0.0], [18.0, 0.0], [18.0, 5.0], [17.0, 5.0], [17.0, 0.0], [12.0, 0.0], [12.0, 5.0], [11.0, 5.0], [11.0, 0.0], [6.0, 0.0], [6.0, 5.0], [5.0, 5.0], [5.0, 0.0], [0.0, 0.0], [0.0, 5.0], [-1.0, 5.0], [-1.0, 0.0], [-6.0, 0.0], [-9.0, -3.0], [-6.0, -3.0], [-6.0, -2.0], [-1.0, -2.0], [0.0, -2.0], [5.0, -2.0], [6.0, -2.0], [11.0, -2.0], [12.0, -2.0], [17.0, -2.0], [18.0, -2.0], [23.0, -2.0], [24.0, -2.0], [29.0, -2.0], [30.0, -2.0], [35.0, -2.0], [36.0, -2.0], [40.0, -2.0]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue_t67109_axis_align_co_linear_a() {
        let poly: &[[f32; 2]] = &[[3.2060661, -11.438997], [2.8720665, -5.796999], [-2.8659325, -5.796999], [-2.8659325, -8.307999], [-3.2549324, -11.438997], [-2.8659325, -5.4869995], [2.8720665, -5.4869995], [2.8720665, -2.9759989], [2.8720665, -2.6659985], [2.8720665, -0.15499878]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue_t67109_axis_align_co_linear_b() {
        let poly: &[[f32; 2]] = &[[32.41416, -12.122593], [28.094929, -8.477332], [24.141455, -12.636018], [25.96133, -14.366093], [27.96254, -16.805279], [23.916779, -12.422427], [27.870255, -8.263744], [26.050375, -6.533667], [25.825695, -6.320076], [24.00582, -4.5899982]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue_t67109_axis_align_co_linear_c() {
        let poly: &[[f32; 2]] = &[[-67.10034, 43.677097], [-63.253956, 61.399143], [-80.98382, 66.36057], [-83.15499, 58.601795], [-87.06422, 49.263668], [-80.71576, 67.31843], [-62.985912, 62.35701], [-60.81475, 70.11576], [-60.546703, 71.07365], [-58.37554, 78.83239]];
        run(poly, POLYFILL2D_TEST_NOP);
    }
    #[test]
    fn polyfill2d_issue103913_axis_align_co_linear_no_zero_area_tri() {
        let poly: &[[f32; 2]] = &[[-10.0, 0.0], [-10.0, 2.0], [-8.0, 2.0], [-6.0, 2.0], [-4.0, 2.0], [-2.0, 2.0], [-2.0, 4.0], [-2.0, 6.0], [-2.0, 8.0], [-2.0, 10.0], [0.0, 10.0], [2.0, 10.0], [2.0, 8.0], [2.0, 6.0], [2.0, 4.0], [2.0, 2.0], [4.0, 2.0], [6.0, 2.0], [8.0, 2.0], [10.0, 2.0], [10.0, 0.0], [10.0, -2.0], [8.0, -2.0], [6.0, -2.0], [4.0, -2.0], [2.0, -2.0], [2.0, -4.0], [2.0, -6.0], [2.0, -8.0], [2.0, -10.0], [0.0, -10.0], [-2.0, -10.0], [-2.0, -8.0], [-2.0, -6.0], [-2.0, -4.0], [-2.0, -2.0], [-4.0, -2.0], [-6.0, -2.0], [-8.0, -2.0], [-10.0, -2.0]];
        run(poly, POLYFILL2D_TEST_NO_ZERO_AREA_TRIS);
    }
}
