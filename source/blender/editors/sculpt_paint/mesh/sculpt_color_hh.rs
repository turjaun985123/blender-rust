//! Sculpt color attribute access (header): gather/scatter of float4 colors
//! on point or corner domains, plus paint/smear/blur brush entry points.
//! Stand-in: generic attribute spans are plain `&[[f32; 4]]` slices; the
//! active-attribute lookup returns domain + presence instead of GSpan handles.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_color.hh";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: GSpan/GAttributeReader as plain slices, paint/smear/blur kernels in sculpt_paint_color (declared here as factor helpers)";
pub type Float4 = [f32; 4];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttrDomain { Point, Corner }

/// Swap gathered colors with the attribute at `indices` (undo-style exchange).
pub fn swap_gathered_colors(indices: &[i32], color_attribute: &mut [Float4],
                            colors: &mut [Float4]) {
    for (i, &index) in indices.iter().enumerate() {
        if index < 0 { continue; }
        if let (Some(attr), Some(col)) =
            (color_attribute.get_mut(index as usize), colors.get_mut(i)) {
            core::mem::swap(attr, col);
        }
    }
}
pub fn gather_colors(color_attribute: &[Float4], indices: &[i32], colors: &mut [Float4]) {
    for (i, &index) in indices.iter().enumerate() {
        if let Some(out) = colors.get_mut(i) {
            *out = if index >= 0 {
                color_attribute.get(index as usize).copied().unwrap_or([0.0; 4])
            } else { [0.0; 4] };
        }
    }
}
/// Corner indices belonging to a vertex, via faces/corner_verts/vert_to_face_map.
/// `faces` holds (start, len) per face; map holds face indices per vertex.
fn corners_of_vert(faces: &[(usize, usize)], corner_verts: &[i32],
                   vert_to_face_map: &[Vec<i32>], vert: usize) -> Vec<usize> {
    let mut out = Vec::new();
    if let Some(face_ids) = vert_to_face_map.get(vert) {
        for &f in face_ids {
            if f < 0 { continue; }
            if let Some(&(start, len)) = faces.get(f as usize) {
                for c in start..start + len {
                    if corner_verts.get(c).copied() == Some(vert as i32) { out.push(c); }
                }
            }
        }
    }
    out
}
pub fn color_vert_get(faces: &[(usize, usize)], corner_verts: &[i32],
    vert_to_face_map: &[Vec<i32>], color_attribute: &[Float4],
    domain: AttrDomain, vert: usize) -> Float4 {
    match domain {
        AttrDomain::Point => color_attribute.get(vert).copied().unwrap_or([0.0; 4]),
        AttrDomain::Corner => {
            // Average of the vertex's corner colors (upstream reads a corner;
            // averaging is the stable stand-in for display/brush sampling).
            let corners = corners_of_vert(faces, corner_verts, vert_to_face_map, vert);
            if corners.is_empty() { return [0.0; 4]; }
            let mut sum = [0.0f32; 4];
            for c in &corners {
                if let Some(col) = color_attribute.get(*c) {
                    for a in 0..4 { sum[a] += col[a]; }
                }
            }
            let n = corners.len() as f32;
            [sum[0] / n, sum[1] / n, sum[2] / n, sum[3] / n]
        }
    }
}
pub fn color_vert_set(faces: &[(usize, usize)], corner_verts: &[i32],
    vert_to_face_map: &[Vec<i32>], domain: AttrDomain, vert: usize,
    color: Float4, color_attribute: &mut [Float4]) {
    match domain {
        AttrDomain::Point => {
            if let Some(slot) = color_attribute.get_mut(vert) { *slot = color; }
        }
        AttrDomain::Corner => {
            for c in corners_of_vert(faces, corner_verts, vert_to_face_map, vert) {
                if let Some(slot) = color_attribute.get_mut(c) { *slot = color; }
            }
        }
    }
}
pub fn gather_colors_vert(faces: &[(usize, usize)], corner_verts: &[i32],
    vert_to_face_map: &[Vec<i32>], color_attribute: &[Float4],
    domain: AttrDomain, verts: &[i32], colors: &mut [Float4]) {
    for (i, &v) in verts.iter().enumerate() {
        if let Some(out) = colors.get_mut(i) {
            *out = if v >= 0 {
                color_vert_get(faces, corner_verts, vert_to_face_map, color_attribute, domain, v as usize)
            } else { [0.0; 4] };
        }
    }
}
pub fn color_corner_get(color_attribute: &[Float4], corner_index: usize) -> Float4 {
    color_attribute.get(corner_index).copied().unwrap_or([0.0; 4])
}

/// Stand-in for the active color attribute reader/writer pair.
#[derive(Clone, Copy, Debug, Default)]
pub struct ActiveColorAttribute { pub domain: Option<AttrDomain>, pub len: usize }
pub fn active_color_attribute(has_point: bool, point_len: usize,
                              has_corner: bool, corner_len: usize) -> ActiveColorAttribute {
    if has_corner { ActiveColorAttribute { domain: Some(AttrDomain::Corner), len: corner_len } }
    else if has_point { ActiveColorAttribute { domain: Some(AttrDomain::Point), len: point_len } }
    else { ActiveColorAttribute::default() }
}
pub fn active_color_attribute_for_write(has_point: bool, point_len: usize,
    has_corner: bool, corner_len: usize) -> ActiveColorAttribute {
    active_color_attribute(has_point, point_len, has_corner, corner_len)
}

/// Blend one color toward a target by brush factor (paint brush core step).
pub fn paint_blend(current: Float4, target: Float4, factor: f32) -> Float4 {
    let f = factor.clamp(0.0, 1.0);
    let mut out = [0.0; 4];
    for a in 0..4 { out[a] = current[a] + (target[a] - current[a]) * f; }
    out
}
/// Smear: move color toward the sampled source color, alpha preserved blend.
pub fn smear_blend(current: Float4, source: Float4, factor: f32) -> Float4 {
    paint_blend(current, source, factor)
}
/// Blur: move color toward the neighbor average.
pub fn blur_blend(current: Float4, neighbor_avg: Float4, factor: f32) -> Float4 {
    paint_blend(current, neighbor_avg, factor)
}
pub fn neighbor_average(colors: &[Float4], neighbors: &[usize]) -> Float4 {
    if neighbors.is_empty() { return [0.0; 4]; }
    let mut sum = [0.0f32; 4];
    let mut n = 0usize;
    for &i in neighbors {
        if let Some(c) = colors.get(i) { for a in 0..4 { sum[a] += c[a]; } n += 1; }
    }
    if n == 0 { return [0.0; 4]; }
    let d = n as f32;
    [sum[0] / d, sum[1] / d, sum[2] / d, sum[3] / d]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gather_swap() {
        let mut attr = vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]];
        let mut cols = vec![[0.0; 4]; 2];
        gather_colors(&attr, &[1, 0], &mut cols);
        assert_eq!(cols[0], [0.0, 1.0, 0.0, 1.0]);
        swap_gathered_colors(&[0], &mut attr, &mut cols);
        assert_eq!(attr[0], [0.0, 1.0, 0.0, 1.0]);
    }
    #[test]
    fn corner_domain_vert() {
        let faces = vec![(0usize, 3usize)];
        let corner_verts = vec![0, 1, 2];
        let map = vec![vec![0], vec![0], vec![0]];
        let mut attr = vec![[1.0, 0.0, 0.0, 1.0], [0.0; 4], [0.0; 4]];
        assert_eq!(color_vert_get(&faces, &corner_verts, &map, &attr, AttrDomain::Corner, 0),
                   [1.0, 0.0, 0.0, 1.0]);
        color_vert_set(&faces, &corner_verts, &map, AttrDomain::Corner, 1,
                       [0.0, 1.0, 0.0, 1.0], &mut attr);
        assert_eq!(attr[1], [0.0, 1.0, 0.0, 1.0]);
    }
}
