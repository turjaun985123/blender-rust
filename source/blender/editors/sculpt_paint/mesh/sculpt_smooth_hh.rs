//! Neighbor averaging / surface smooth / relax declarations (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_smooth.hh";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written";

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttrDomain { #[default] Point, Corner }
/// Generic neighbor data the smooth kernels operate on.
pub trait SmoothData: Copy + Default {
    fn add_scaled(&mut self, other: Self, factor: f32);
}
impl SmoothData for f32 {
    fn add_scaled(&mut self, other: Self, factor: f32) { *self += other * factor; }
}
impl SmoothData for Float3 {
    fn add_scaled(&mut self, other: Self, factor: f32) {
        for a in 0..3 { self[a] += other[a] * factor; }
    }
}
impl SmoothData for Float4 {
    fn add_scaled(&mut self, other: Self, factor: f32) {
        for a in 0..4 { self[a] += other[a] * factor; }
    }
}
/// Average of `src` over each element's neighbors; isolated elements keep
/// their own value in the check-loose variant, zero otherwise.
pub fn neighbor_data_average_mesh<T: SmoothData>(src: &[T],
    vert_neighbors: &[Vec<usize>], dst: &mut [T]) {
    for (i, d) in dst.iter_mut().enumerate() {
        *d = T::default();
        if let Some(ns) = vert_neighbors.get(i) {
            if !ns.is_empty() {
                let f = 1.0 / ns.len() as f32;
                for &n in ns { if let Some(v) = src.get(n) { d.add_scaled(*v, f); } }
            }
        }
    }
}
pub fn neighbor_data_average_mesh_check_loose<T: SmoothData>(src: &[T], verts: &[usize],
    vert_neighbors: &[Vec<usize>], dst: &mut [T]) {
    for (i, &v) in verts.iter().enumerate() {
        let Some(d) = dst.get_mut(i) else { continue };
        match vert_neighbors.get(v) {
            Some(ns) if !ns.is_empty() => {
                *d = T::default();
                let f = 1.0 / ns.len() as f32;
                for &n in ns { if let Some(val) = src.get(n) { d.add_scaled(*val, f); } }
            }
            _ => { if let Some(val) = src.get(v) { *d = *val; } }
        }
    }
}
/// Grid/bmesh averaging share the neighbor-average shape over gathered data.
pub fn average_data_grids<T: SmoothData>(src: &[T], neighbors: &[Vec<usize>], dst: &mut [T]) {
    neighbor_data_average_mesh(src, neighbors, dst);
}
pub fn average_data_bmesh<T: SmoothData>(src: &[T], neighbors: &[Vec<usize>], dst: &mut [T]) {
    neighbor_data_average_mesh(src, neighbors, dst);
}
pub fn neighbor_position_average_bmesh(positions: &[Float3],
    neighbors: &[Vec<usize>], new_positions: &mut [Float3]) {
    neighbor_data_average_mesh(positions, neighbors, new_positions);
}
/// Interior variant: boundary verts only average boundary neighbors, and
/// zero-factor verts are left untouched when factors are given.
pub fn neighbor_position_average_interior(positions: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: Option<&[f32]>,
    new_positions: &mut [Float3]) {
    for (i, out) in new_positions.iter_mut().enumerate() {
        if let Some(f) = factors { if f.get(i).copied().unwrap_or(0.0) == 0.0 { continue; } }
        let is_boundary = boundary.get(i).copied().unwrap_or(false);
        let mut sum = [0.0f32; 3];
        let mut count = 0usize;
        if let Some(ns) = neighbors.get(i) {
            for &n in ns {
                if is_boundary && !boundary.get(n).copied().unwrap_or(false) { continue; }
                if let Some(p) = positions.get(n) {
                    for a in 0..3 { sum[a] += p[a]; }
                    count += 1;
                }
            }
        }
        if count > 0 {
            let f = 1.0 / count as f32;
            *out = [sum[0]*f, sum[1]*f, sum[2]*f];
        }
    }
}
pub fn neighbor_position_average_interior_grids(positions: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: Option<&[f32]>,
    new_positions: &mut [Float3]) {
    neighbor_position_average_interior(positions, neighbors, boundary, factors, new_positions);
}
pub fn neighbor_position_average_interior_bmesh(positions: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: Option<&[f32]>,
    new_positions: &mut [Float3]) {
    neighbor_position_average_interior(positions, neighbors, boundary, factors, new_positions);
}
/// Orthogonality-weighted average converging toward quad-like structure.
/// Any boundary edge returns the center unchanged; volume is preserved by
/// removing the normal component of the offset.
pub fn bmesh_four_neighbor_average(direction: Float3, center: Float3, normal: Float3,
    neighbor_positions: &[Float3], edge_is_boundary: &[bool]) -> Float3 {
    if edge_is_boundary.iter().any(|b| *b) { return center; }
    let mut avg = [0.0f32; 3];
    let mut tot = 0.0f32;
    for p in neighbor_positions {
        let mut vec = [p[0]-center[0], p[1]-center[1], p[2]-center[2]];
        let d = vec[0]*normal[0] + vec[1]*normal[1] + vec[2]*normal[2];
        for a in 0..3 { vec[a] -= normal[a] * d; }
        let l = (vec[0]*vec[0] + vec[1]*vec[1] + vec[2]*vec[2]).sqrt();
        if l > 0.0 { for a in 0..3 { vec[a] /= l; } }
        let fac0 = vec[0]*direction[0] + vec[1]*direction[1] + vec[2]*direction[2];
        let fac = (fac0 * fac0 - 0.5).powi(2);
        for a in 0..3 { avg[a] += p[a] * fac; }
        tot += fac;
    }
    if tot > 0.0 {
        for a in 0..3 { avg[a] /= tot; }
        let mut offset = [avg[0]-center[0], avg[1]-center[1], avg[2]-center[2]];
        let d = offset[0]*normal[0] + offset[1]*normal[1] + offset[2]*normal[2];
        for a in 0..3 { offset[a] -= normal[a] * d; avg[a] = center[a] + offset[a]; }
        avg
    } else { [0.0; 3] }
}
pub fn neighbor_color_average(colors: &[Float4], neighbors: &[Vec<usize>],
                              smooth_colors: &mut [Float4]) {
    neighbor_data_average_mesh(colors, neighbors, smooth_colors);
}
/// Average scalar data across vertex neighbors, `iterations` times.
pub fn blur_geometry_data_array(iterations: i32, neighbors: &[Vec<usize>], data: &mut [f32]) {
    let mut next = vec![0.0f32; data.len()];
    for _ in 0..iterations.max(0) {
        neighbor_data_average_mesh(data, neighbors, &mut next);
        data.copy_from_slice(&next);
    }
}
pub fn surface_smooth_laplacian_step(positions: &[Float3], orig_positions: &[Float3],
    average_positions: &[Float3], alpha: f32, laplacian_disp: &mut [Float3],
    translations: &mut [Float3]) {
    for i in 0..average_positions.len() {
        let (Some(&pos), Some(&orig)) = (positions.get(i), orig_positions.get(i)) else { continue };
        let avg = average_positions[i];
        let mut d = [0.0f32; 3];
        for a in 0..3 { d[a] = orig[a] * alpha + pos[a] * (1.0 - alpha); }
        if let Some(l) = laplacian_disp.get_mut(i) {
            *l = [avg[0]-d[0], avg[1]-d[1], avg[2]-d[2]];
        }
        if let Some(t) = translations.get_mut(i) {
            *t = [avg[0]-pos[0], avg[1]-pos[1], avg[2]-pos[2]];
        }
    }
}
pub fn surface_smooth_displace_step(laplacian_disp: &[Float3],
    average_laplacian_disp: &[Float3], beta: f32, translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let (Some(&disp), Some(&avg)) =
            (laplacian_disp.get(i), average_laplacian_disp.get(i)) else { continue };
        for a in 0..3 { t[a] = -(avg[a] * (1.0 - beta) + disp[a] * beta); }
    }
}
/// Relax translations toward neighbor average projected on the tangent plane;
/// shared shape of the faces/grids/bmesh variants.
pub fn calc_relaxed_translations(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: &[f32],
    translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let factor = factors.get(i).copied().unwrap_or(0.0);
        let (Some(&pos), Some(&normal)) = (positions.get(i), normals.get(i)) else {
            *t = [0.0; 3]; continue;
        };
        if factor == 0.0 { *t = [0.0; 3]; continue; }
        let is_boundary = boundary.get(i).copied().unwrap_or(false);
        let mut sum = [0.0f32; 3];
        let mut count = 0usize;
        if let Some(ns) = neighbors.get(i) {
            for &n in ns {
                if is_boundary && !boundary.get(n).copied().unwrap_or(false) { continue; }
                if let Some(p) = positions.get(n) {
                    for a in 0..3 { sum[a] += p[a]; }
                    count += 1;
                }
            }
        }
        if count == 0 { *t = [0.0; 3]; continue; }
        let f = 1.0 / count as f32;
        let smoothed = [sum[0]*f, sum[1]*f, sum[2]*f];
        let mut delta = [smoothed[0]-pos[0], smoothed[1]-pos[1], smoothed[2]-pos[2]];
        let d = delta[0]*normal[0] + delta[1]*normal[1] + delta[2]*normal[2];
        for a in 0..3 { delta[a] = (delta[a] - normal[a] * d) * factor; }
        *t = delta;
    }
}
pub fn calc_relaxed_translations_faces(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: &[f32],
    translations: &mut [Float3]) {
    calc_relaxed_translations(positions, normals, neighbors, boundary, factors, translations);
}
pub fn calc_relaxed_translations_grids(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: &[f32],
    translations: &mut [Float3]) {
    calc_relaxed_translations(positions, normals, neighbors, boundary, factors, translations);
}
pub fn calc_relaxed_translations_bmesh(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: &[f32],
    translations: &mut [Float3]) {
    calc_relaxed_translations(positions, normals, neighbors, boundary, factors, translations);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn averages_and_blur() {
        let nb = vec![vec![1], vec![0, 2], vec![1]];
        let mut dst = [0.0f32; 3];
        neighbor_data_average_mesh(&[0.0, 2.0, 4.0], &nb, &mut dst);
        assert_eq!(dst, [2.0, 2.0, 2.0]);
        let mut data = vec![0.0, 2.0, 4.0];
        blur_geometry_data_array(1, &nb, &mut data);
        assert_eq!(data, vec![2.0, 2.0, 2.0]);
        let mut loose = [9.0f32; 1];
        neighbor_data_average_mesh_check_loose(&[3.0], &[0], &[vec![]], &mut loose);
        assert_eq!(loose, [3.0]);
    }
    #[test] fn surface_smooth_steps() {
        let pos = [[0.0;3]]; let orig = [[2.0,0.0,0.0]]; let avg = [[1.0,0.0,0.0]];
        let (mut lap, mut tr) = ([[0.0;3]], [[0.0;3]]);
        surface_smooth_laplacian_step(&pos,&orig,&avg,0.5,&mut lap,&mut tr);
        assert_eq!(lap, [[0.0;3]]); assert_eq!(tr, [[1.0,0.0,0.0]]);
        surface_smooth_displace_step(&[[2.0,0.0,0.0]],&[[0.0;3]],0.5,&mut tr);
        assert_eq!(tr, [[-1.0,0.0,0.0]]);
    }
}
