//! Merging near-duplicate UV values at shared vertices before a modifier
//! result is applied, so seams differing only by float noise collapse to
//! one exact value.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_merge_customdata.cc";
pub const ORIGINAL_LINES: usize = 143;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvCompare {
    Close = 0,
    Equal = 1,
    Apart = 2,
}

/// Relative float comparison: matching when within `diff_abs` absolutely
/// or within `diff_ulp` representable steps. NaN never matches.
pub fn compare_ff_relative(a: f32, b: f32, diff_abs: f32, diff_ulp: i32) -> bool {
    if a == b {
        return true;
    }
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    if (a - b).abs() <= diff_abs {
        return true;
    }
    fn ordered(v: f32) -> i64 {
        let bits = v.to_bits() as i32;
        if bits < 0 {
            i32::MIN as i64 - bits as i64
        } else {
            bits as i64
        }
    }
    (ordered(a) - ordered(b)).abs() <= diff_ulp as i64
}

/// Classify two UVs with deliberately tiny thresholds (1e-12 absolute,
/// 12 ULP) so intentionally split UVs stay split.
pub fn compare_v2_classify(uv_a: [f32; 2], uv_b: [f32; 2]) -> UvCompare {
    if uv_a == uv_b {
        return UvCompare::Equal;
    }
    if compare_ff_relative(uv_a[0], uv_b[0], 1e-12, 12)
        && compare_ff_relative(uv_a[1], uv_b[1], 1e-12, 12)
    {
        UvCompare::Close
    } else {
        UvCompare::Apart
    }
}

/// Snap close UVs together for one vertex, in every layer. Corners equal
/// (or snapped equal) to an earlier corner leave further comparisons.
pub fn merge_uvs_for_vertex(loops_for_vert: &[i32], uv_map_layers: &mut [&mut [[f32; 2]]]) {
    if loops_for_vert.len() <= 1 {
        return;
    }
    let mut pending: Vec<i32> = Vec::with_capacity(loops_for_vert.len());
    for layer in uv_map_layers.iter_mut() {
        pending.clear();
        pending.extend_from_slice(loops_for_vert);
        while pending.len() > 1 {
            let src = layer[pending[0] as usize];
            let mut i = 1usize;
            let mut last = pending.len() - 1;
            while i <= last {
                let dst = pending[i] as usize;
                match compare_v2_classify(src, layer[dst]) {
                    UvCompare::Close => {
                        layer[dst] = src;
                        pending[i] = pending[last];
                        last -= 1;
                    }
                    UvCompare::Equal => {
                        pending[i] = pending[last];
                        last -= 1;
                    }
                    UvCompare::Apart => i += 1,
                }
            }
            pending[0] = pending[last];
            pending.truncate(last);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GroupedSpan {
    pub offsets: Vec<i32>,
    pub indices: Vec<i32>,
}

impl GroupedSpan {
    pub fn group(&self, i: usize) -> &[i32] {
        &self.indices[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
}

pub fn vert_to_corner_map(corner_verts: &[i32], verts_num: usize) -> GroupedSpan {
    let mut offsets = vec![0i32; verts_num + 1];
    for &v in corner_verts {
        if v >= 0 && (v as usize) < verts_num {
            offsets[v as usize + 1] += 1;
        }
    }
    for i in 0..verts_num {
        offsets[i + 1] += offsets[i];
    }
    let mut indices = vec![0i32; offsets[verts_num] as usize];
    let mut cursor = offsets.clone();
    for (corner, &v) in corner_verts.iter().enumerate() {
        if v >= 0 && (v as usize) < verts_num {
            indices[cursor[v as usize] as usize] = corner as i32;
            cursor[v as usize] += 1;
        }
    }
    GroupedSpan { offsets, indices }
}

/// Entry point: merge close UVs in every corner-domain float2 layer.
/// Layers shorter than the corner count (single-value storage upstream)
/// are ignored.
pub fn mesh_merge_customdata_for_apply_modifier(
    corner_verts: &[i32],
    verts_num: usize,
    uv_layers: &mut [&mut [[f32; 2]]],
) {
    if corner_verts.is_empty() {
        return;
    }
    let usable: Vec<usize> = uv_layers
        .iter()
        .enumerate()
        .filter(|(_, layer)| layer.len() >= corner_verts.len())
        .map(|(i, _)| i)
        .collect();
    if usable.is_empty() {
        return;
    }
    let map = vert_to_corner_map(corner_verts, verts_num);
    for vert in 0..verts_num {
        let loops: Vec<i32> = map.group(vert).to_vec();
        if loops.len() <= 1 {
            continue;
        }
        for &li in &usable {
            let layer: &mut [[f32; 2]] = &mut uv_layers[li];
            let mut single: [&mut [[f32; 2]]; 1] = [layer];
            merge_uvs_for_vertex(&loops, &mut single);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_equal_close_apart() {
        assert_eq!(compare_v2_classify([0.5, 0.25], [0.5, 0.25]), UvCompare::Equal);
        let nudged = f32::from_bits(0.5f32.to_bits() + 3);
        assert_eq!(compare_v2_classify([0.5, 0.0], [nudged, 0.0]), UvCompare::Close);
        assert_eq!(compare_v2_classify([0.0, 0.0], [0.1, 0.0]), UvCompare::Apart);
        assert_eq!(compare_v2_classify([f32::NAN, 0.0], [0.0, 0.0]), UvCompare::Apart);
    }

    #[test]
    fn merge_snaps_close_uvs_per_vertex() {
        let corner_verts = [0, 0, 1];
        let nudged = f32::from_bits(0.5f32.to_bits() + 2);
        let mut layer = vec![[0.5, 0.5], [nudged, 0.5], [0.9, 0.1]];
        let mut layers: [&mut [[f32; 2]]; 1] = [&mut layer];
        mesh_merge_customdata_for_apply_modifier(&corner_verts, 2, &mut layers);
        assert_eq!(layer[0], layer[1]);
        assert_eq!(layer[2], [0.9, 0.1]);
    }
}
