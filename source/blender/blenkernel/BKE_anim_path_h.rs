//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_anim_path.h` (commit 7d892b4e).
//! Curve-path (follow-path) evaluation over a cached polyline.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_anim_path.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: path cache is a plain polyline with accumulated lengths; upstream CurveCache/displist population (BKE_displist_make_curveTypes) is outside this header";

/// Cached curve path: points with accumulated arc length per point.
#[derive(Clone, Debug, Default)]
pub struct CurveCache {
    pub points: Vec<[f32; 3]>,
    pub anim_path_accum_length: Vec<f32>,
    pub radii: Vec<f32>,
    pub weights: Vec<f32>,
}
impl CurveCache {
    /// Populate accumulated lengths (the work of `BKE_anim_path_calc_data`).
    pub fn calc_accum_length(&mut self) {
        self.anim_path_accum_length.clear();
        let mut acc = 0.0f32;
        for i in 0..self.points.len() {
            if i > 0 {
                let d = [
                    self.points[i][0] - self.points[i - 1][0],
                    self.points[i][1] - self.points[i - 1][1],
                    self.points[i][2] - self.points[i - 1][2],
                ];
                acc += (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            }
            self.anim_path_accum_length.push(acc);
        }
    }
}

/// Minimal object stand-in carrying the runtime curve cache.
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub curve_cache: Option<CurveCache>,
}

pub fn bke_anim_path_get_array_size(curve_cache: &CurveCache) -> i32 {
    curve_cache.points.len() as i32
}
pub fn bke_anim_path_get_length(curve_cache: &CurveCache) -> f32 {
    curve_cache.anim_path_accum_length.last().copied().unwrap_or(0.0)
}
/// Populate `ob.curve_cache.anim_path_accum_length`. Normally already
/// done by displist creation; do not call manually unless needed.
pub fn bke_anim_path_calc_data(ob: &mut Object) {
    if let Some(cache) = &mut ob.curve_cache { cache.calc_accum_length(); }
}

/// Deformation implied by the curve path at normalized time `ctime`
/// in `<0-1>`. On success fills position (w = 1), direction, identity
/// rotation quaternion (upstream derives it from the curve frame,
/// which needs the full displist), radius and weight.
pub fn bke_where_on_path(
    ob: &Object,
    ctime: f32,
    r_vec: &mut [f32; 4],
    r_dir: &mut [f32; 3],
    r_quat: &mut [f32; 4],
    r_radius: &mut f32,
    r_weight: &mut f32,
) -> bool {
    let Some(cache) = &ob.curve_cache else { return false };
    if cache.points.len() < 2 || cache.anim_path_accum_length.len() != cache.points.len() {
        return false;
    }
    let total = bke_anim_path_get_length(cache);
    if total <= 0.0 { return false; }
    let target = ctime.clamp(0.0, 1.0) * total;
    let seg = cache.anim_path_accum_length.windows(2)
        .position(|w| target >= w[0] && target <= w[1])
        .unwrap_or(cache.points.len() - 2);
    let (a, b) = (cache.points[seg], cache.points[seg + 1]);
    let seg_len = cache.anim_path_accum_length[seg + 1] - cache.anim_path_accum_length[seg];
    let t = if seg_len > 0.0 { (target - cache.anim_path_accum_length[seg]) / seg_len } else { 0.0 };
    for i in 0..3 {
        r_vec[i] = a[i] + (b[i] - a[i]) * t;
        r_dir[i] = if seg_len > 0.0 { (b[i] - a[i]) / seg_len } else { 0.0 };
    }
    r_vec[3] = 1.0;
    *r_quat = [1.0, 0.0, 0.0, 0.0];
    let lerp = |v: &[f32]| if v.len() == cache.points.len() {
        v[seg] + (v[seg + 1] - v[seg]) * t
    } else { 0.0 };
    *r_radius = lerp(&cache.radii);
    *r_weight = lerp(&cache.weights);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_path() {
        let mut ob = Object { curve_cache: Some(CurveCache {
            points: vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 4.0, 0.0]],
            ..Default::default()
        }) };
        bke_anim_path_calc_data(&mut ob);
        let cache = ob.curve_cache.as_ref().unwrap();
        assert_eq!(bke_anim_path_get_array_size(cache), 3);
        assert!((bke_anim_path_get_length(cache) - 7.0).abs() < 1e-6);
        let (mut v, mut d, mut q, mut r, mut w) = ([0.0; 4], [0.0; 3], [0.0; 4], 0.0, 0.0);
        assert!(bke_where_on_path(&ob, 0.5, &mut v, &mut d, &mut q, &mut r, &mut w));
        assert!((v[0] - 3.0).abs() < 1e-6 && (v[1] - 0.5).abs() < 1e-6);
        assert!(!bke_where_on_path(&Object::default(), 0.0, &mut v, &mut d, &mut q, &mut r, &mut w));
    }
}
