//! Neighbor averaging, HC surface smooth, relax translations, data blur.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_smooth.cc";
pub const ORIGINAL_LINES: u32 = 863;
pub const STATUS: &str = "written-partial: SubdivCCG grid topology, BMesh iteration, PBVH node dispatch";

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhType { #[default] Mesh, Grids, BMesh }
pub trait SmoothData: Copy + Default { fn add_scaled(&mut self, other: Self, factor: f32); }
impl SmoothData for f32 { fn add_scaled(&mut self, o: Self, f: f32) { *self += o * f; } }
impl SmoothData for Float3 {
    fn add_scaled(&mut self, o: Self, f: f32) { for a in 0..3 { self[a] += o[a] * f; } }
}
impl SmoothData for Float4 {
    fn add_scaled(&mut self, o: Self, f: f32) { for a in 0..4 { self[a] += o[a] * f; } }
}
fn mix_indices<T: SmoothData>(src: &[T], indices: &[usize]) -> T {
    let mut out = T::default();
    if indices.is_empty() { return out; }
    let f = 1.0 / indices.len() as f32;
    for &i in indices { if let Some(v) = src.get(i) { out.add_scaled(*v, f); } }
    out
}
pub fn neighbor_data_average_mesh<T: SmoothData>(src: &[T],
    vert_neighbors: &[Vec<usize>], dst: &mut [T]) {
    for (i, d) in dst.iter_mut().enumerate() {
        *d = vert_neighbors.get(i).map(|ns| mix_indices(src, ns)).unwrap_or_default();
    }
}
pub fn neighbor_data_average_mesh_check_loose<T: SmoothData>(src: &[T], verts: &[usize],
    vert_neighbors: &[Vec<usize>], dst: &mut [T]) {
    for (i, d) in dst.iter_mut().enumerate() {
        match vert_neighbors.get(i) {
            Some(ns) if !ns.is_empty() => *d = mix_indices(src, ns),
            _ => { if let Some(&v) = verts.get(i) {
                       if let Some(val) = src.get(v) { *d = *val; } } }
        }
    }
}
pub fn average_positions(positions: &[Float3], coords: &[usize]) -> Float3 {
    mix_indices(positions, coords)
}
/// Interior grid/bmesh average: boundary elements only take boundary
/// neighbors; with factors, zero-factor elements are skipped.
pub fn neighbor_position_average_interior(positions: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], factors: Option<&[f32]>,
    new_positions: &mut [Float3]) {
    for (i, out) in new_positions.iter_mut().enumerate() {
        if let Some(f) = factors {
            if f.get(i).copied().unwrap_or(0.0) == 0.0 { continue; }
        }
        let is_boundary = boundary.get(i).copied().unwrap_or(false);
        let filtered: Vec<usize> = neighbors.get(i).map(|ns| ns.iter().copied()
            .filter(|&n| !is_boundary || boundary.get(n).copied().unwrap_or(false))
            .collect()).unwrap_or_default();
        if !filtered.is_empty() { *out = average_positions(positions, &filtered); }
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
pub fn neighbor_position_average_bmesh(positions: &[Float3],
    neighbors: &[Vec<usize>], new_positions: &mut [Float3]) {
    neighbor_data_average_mesh(positions, neighbors, new_positions);
}
pub fn average_data_grids<T: SmoothData>(src: &[T], neighbors: &[Vec<usize>], dst: &mut [T]) {
    neighbor_data_average_mesh(src, neighbors, dst);
}
pub fn average_data_bmesh<T: SmoothData>(src: &[T], neighbors: &[Vec<usize>], dst: &mut [T]) {
    neighbor_data_average_mesh(src, neighbors, dst);
}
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
pub fn neighbor_color_average(colors: &[Float4], vert_neighbors: &[Vec<usize>],
                              smooth_colors: &mut [Float4]) {
    for (i, out) in smooth_colors.iter_mut().enumerate() {
        let ns = vert_neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        *out = if ns.is_empty() { [0.0; 4] } else { mix_indices(colors, ns) };
    }
}
/// HC smooth (Improved Laplacian Smoothing of Noisy Surface Meshes), step 1.
pub fn surface_smooth_laplacian_step(positions: &[Float3], orig_positions: &[Float3],
    average_positions: &[Float3], alpha: f32, laplacian_disp: &mut [Float3],
    translations: &mut [Float3]) {
    for i in 0..average_positions.len() {
        let (Some(&pos), Some(&orig)) = (positions.get(i), orig_positions.get(i)) else { continue };
        let avg = average_positions[i];
        if let Some(l) = laplacian_disp.get_mut(i) {
            for a in 0..3 { l[a] = avg[a] - (orig[a]*alpha + pos[a]*(1.0-alpha)); }
        }
        if let Some(t) = translations.get_mut(i) {
            for a in 0..3 { t[a] = avg[a] - pos[a]; }
        }
    }
}
pub fn surface_smooth_displace_step(laplacian_disp: &[Float3],
    average_laplacian_disp: &[Float3], beta: f32, translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        let (Some(&disp), Some(&avg)) =
            (laplacian_disp.get(i), average_laplacian_disp.get(i)) else { continue };
        for a in 0..3 { t[a] = -(avg[a]*(1.0-beta) + disp[a]*beta); }
    }
}
pub fn translation_to_plane(current: Float3, normal: Float3, smoothed: Float3) -> Float3 {
    let delta = [smoothed[0]-current[0], smoothed[1]-current[1], smoothed[2]-current[2]];
    let d = delta[0]*normal[0] + delta[1]*normal[1] + delta[2]*normal[2];
    [delta[0]-normal[0]*d, delta[1]-normal[1]*d, delta[2]-normal[2]*d]
}
pub fn calc_boundary_normal_corner(current: Float3, positions: &[Float3],
                                   neighbors: &[usize]) -> Float3 {
    let mut normal = [0.0f32; 3];
    for &n in neighbors {
        if let Some(p) = positions.get(n) {
            let to = [p[0]-current[0], p[1]-current[1], p[2]-current[2]];
            let l = (to[0]*to[0] + to[1]*to[1] + to[2]*to[2]).sqrt();
            if l > 0.0 { for a in 0..3 { normal[a] += to[a] / l; } }
        }
    }
    let l = (normal[0]*normal[0] + normal[1]*normal[1] + normal[2]*normal[2]).sqrt();
    if l > 0.0 { [normal[0]/l, normal[1]/l, normal[2]/l] } else { [0.0; 3] }
}
/// Relax kernel shared by faces/grids/bmesh: tangent-plane translation to the
/// neighbor average. Boundary verts only use boundary neighbors (2-neighbor
/// boundary corners use the corner normal); face-set filtering drops verts
/// without a unique face set.
#[allow(clippy::too_many_arguments)]
pub fn calc_relaxed_translations(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], boundary_edges: &[(usize, usize)],
    unique_face_set: &[bool], filter_boundary_face_sets: bool,
    verts: &[usize], factors: &[f32], translations: &mut [Float3]) {
    for (i, t) in translations.iter_mut().enumerate() {
        *t = [0.0; 3];
        let factor = factors.get(i).copied().unwrap_or(0.0);
        let Some(&vert) = verts.get(i) else { continue };
        if factor == 0.0 { continue; }
        let (Some(&pos), Some(&normal)) = (positions.get(vert), normals.get(vert)) else { continue };
        if filter_boundary_face_sets
            && !unique_face_set.get(vert).copied().unwrap_or(true) { continue; }
        let is_boundary = boundary.get(vert).copied().unwrap_or(false);
        let mut ns: Vec<usize> = neighbors.get(vert).cloned().unwrap_or_default();
        if is_boundary {
            ns.retain(|&n| boundary.get(n).copied().unwrap_or(false)
                && !boundary_edges.iter().any(|&(a, b)|
                    (a == n && b == vert) || (a == vert && b == n)));
        }
        if ns.is_empty() { continue; }
        let smoothed = average_positions(positions, &ns);
        let plane_normal = if is_boundary && ns.len() == 2 {
            calc_boundary_normal_corner(pos, positions, &ns)
        } else { normal };
        let translation = translation_to_plane(pos, plane_normal, smoothed);
        *t = [translation[0]*factor, translation[1]*factor, translation[2]*factor];
    }
}
pub fn calc_relaxed_translations_faces(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], boundary_edges: &[(usize, usize)],
    unique_face_set: &[bool], filter_boundary_face_sets: bool,
    verts: &[usize], factors: &[f32], translations: &mut [Float3]) {
    calc_relaxed_translations(positions, normals, neighbors, boundary, boundary_edges,
        unique_face_set, filter_boundary_face_sets, verts, factors, translations);
}
pub fn calc_relaxed_translations_grids(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], unique_face_set: &[bool],
    filter_boundary_face_sets: bool, factors: &[f32], translations: &mut [Float3]) {
    let verts: Vec<usize> = (0..translations.len()).collect();
    calc_relaxed_translations(positions, normals, neighbors, boundary, &[],
        unique_face_set, filter_boundary_face_sets, &verts, factors, translations);
}
pub fn calc_relaxed_translations_bmesh(positions: &[Float3], normals: &[Float3],
    neighbors: &[Vec<usize>], boundary: &[bool], unique_face_set: &[bool],
    filter_boundary_face_sets: bool, factors: &[f32], translations: &mut [Float3]) {
    let verts: Vec<usize> = (0..translations.len()).collect();
    calc_relaxed_translations(positions, normals, neighbors, boundary, &[],
        unique_face_set, filter_boundary_face_sets, &verts, factors, translations);
}
/// Blur scalar geometry data across neighbors; dispatch by PBVH type is
/// represented by the neighbor lists gathered for each representation.
pub fn blur_geometry_data_array(kind: PbvhType, iterations: i32,
    neighbors: &[Vec<usize>], data: &mut [f32]) {
    let mut next = vec![0.0f32; data.len()];
    for _ in 0..iterations.max(0) {
        match kind {
            PbvhType::Mesh => neighbor_data_average_mesh(data, neighbors, &mut next),
            PbvhType::Grids => average_data_grids(data, neighbors, &mut next),
            PbvhType::BMesh => average_data_bmesh(data, neighbors, &mut next),
        }
        data.copy_from_slice(&next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn relax_and_boundary_corner() {
        let pos = [[0.0,0.0,0.0],[1.0,0.0,1.0],[-1.0,0.0,1.0]];
        let normals = [[0.0,0.0,1.0]; 3];
        let nb = vec![vec![1,2],vec![0],vec![0]];
        let mut tr = [[9.0;3]];
        calc_relaxed_translations_faces(&pos,&normals,&nb,&[false;3],&[],&[true;3],
                                        false,&[0],&[1.0],&mut tr);
        assert_eq!(tr, [[0.0;3]]);
        let n = calc_boundary_normal_corner(pos[0], &pos, &[1,2]);
        assert!(n[2] > 0.0 && n[0].abs() < 1e-6);
    }
    #[test] fn blur_and_four_neighbor() {
        let nb = vec![vec![1],vec![0,2],vec![1]];
        let mut data = vec![0.0,3.0,0.0];
        blur_geometry_data_array(PbvhType::Mesh, 1, &nb, &mut data);
        assert_eq!(data, vec![3.0,0.0,3.0]);
        assert_eq!(bmesh_four_neighbor_average([1.0,0.0,0.0],[0.0;3],[0.0,0.0,1.0],
            &[[1.0,0.0,0.0]],&[true]), [0.0;3]);
        assert_eq!(bmesh_four_neighbor_average([1.0,0.0,0.0],[0.0;3],[0.0,0.0,1.0],
            &[],&[]), [0.0;3]);
    }
}
