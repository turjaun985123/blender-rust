//! Mesh fairing: solve a Laplacian-power system so affected vertices move
//! to a smooth (position- or tangency-continuous) configuration while
//! unaffected vertices act as fixed boundary conditions. A uniform-weight
//! pre-fair pass runs first, then a Voronoi-area-weighted pass.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_fair.cc";
pub const ORIGINAL_LINES: usize = 380;
pub const STATUS: &str = "written-partial: Eigen sparse linear solver replaced by a dense Gaussian-elimination solver with partial pivoting (same assembled system, O(n^3) instead of sparse); cotangent loop weights remain unimplemented upstream as well";

use std::collections::HashMap;

/// Fairing depth (`eMeshFairingDepth` in BKE_mesh_fair.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFairingDepth {
    Position = 1,
    Tangency = 2,
}

pub trait VertexWeight {
    fn weight_at_index(&self, index: usize) -> f32;
}
pub trait LoopWeight {
    fn weight_at_index(&self, index: usize) -> f32;
}

/// Topology + coordinates the fairing recursion walks. Coordinates are
/// mutated in place with the solved positions.
pub struct FairingContext {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    /// Corners incident to each vertex.
    pub vert_to_corner: Vec<Vec<i32>>,
    /// Face index per corner.
    pub corner_to_face: Vec<i32>,
}

impl FairingContext {
    pub fn new(
        positions: Vec<[f32; 3]>,
        edges: Vec<[i32; 2]>,
        face_offsets: Vec<i32>,
        corner_verts: Vec<i32>,
        corner_edges: Vec<i32>,
    ) -> Self {
        let mut vert_to_corner = vec![Vec::new(); positions.len()];
        for (corner, &vert) in corner_verts.iter().enumerate() {
            if vert >= 0 && (vert as usize) < positions.len() {
                vert_to_corner[vert as usize].push(corner as i32);
            }
        }
        let mut corner_to_face = vec![-1i32; corner_verts.len()];
        for face in 0..face_offsets.len().saturating_sub(1) {
            for corner in face_offsets[face]..face_offsets[face + 1] {
                if corner >= 0 && (corner as usize) < corner_to_face.len() {
                    corner_to_face[corner as usize] = face as i32;
                }
            }
        }
        Self { positions, edges, face_offsets, corner_verts, corner_edges, vert_to_corner, corner_to_face }
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    /// Coordinates of the two face-neighbours of this corner's vertex:
    /// (next, prev) around the face.
    pub fn adjacent_coords_from_loop(&self, corner: usize) -> ([f32; 3], [f32; 3]) {
        let vert = self.corner_verts[corner];
        let face = self.corner_to_face[corner] as usize;
        let start = self.face_offsets[face] as usize;
        let end = self.face_offsets[face + 1] as usize;
        let size = end - start;
        let local = corner - start;
        let next_vert = self.corner_verts[start + (local + 1) % size];
        let prev_vert = self.corner_verts[start + (local + size - 1) % size];
        debug_assert_eq!(self.corner_verts[corner], vert);
        (self.positions[next_vert as usize], self.positions[prev_vert as usize])
    }

    /// The vertex at the other end of this corner's edge.
    pub fn other_vertex_index_from_loop(&self, corner: usize, vert: i32) -> i32 {
        let edge = self.edges[self.corner_edges[corner] as usize];
        if edge[0] == vert { edge[1] } else { edge[0] }
    }

    pub fn fair_verts(
        &mut self,
        affected: &[bool],
        depth: MeshFairingDepth,
        vertex_weight: &dyn VertexWeight,
        loop_weight: &dyn LoopWeight,
    ) {
        self.fair_verts_ex(affected, depth as i32, vertex_weight, loop_weight);
    }

    fn fair_setup(
        &self,
        vert: usize,
        row: usize,
        multiplier: f32,
        depth: i32,
        vert_col: &HashMap<usize, usize>,
        vertex_weight: &dyn VertexWeight,
        loop_weight: &dyn LoopWeight,
        matrix: &mut [Vec<f64>],
        rhs: &mut [[f64; 3]],
    ) {
        if depth == 0 {
            if let Some(&col) = vert_col.get(&vert) {
                matrix[row][col] -= f64::from(multiplier);
            } else {
                for axis in 0..3 {
                    rhs[row][axis] += f64::from(multiplier) * f64::from(self.positions[vert][axis]);
                }
            }
            return;
        }
        let w_i = vertex_weight.weight_at_index(vert);
        let mut w_sum = 0.0f32;
        for &corner in &self.vert_to_corner[vert] {
            let other = self.other_vertex_index_from_loop(corner as usize, vert as i32);
            let w_ij = loop_weight.weight_at_index(corner as usize);
            w_sum += w_ij;
            if other >= 0 {
                self.fair_setup(
                    other as usize, row, w_i * w_ij * multiplier, depth - 1,
                    vert_col, vertex_weight, loop_weight, matrix, rhs,
                );
            }
        }
        self.fair_setup(
            vert, row, -w_i * w_sum * multiplier, depth - 1,
            vert_col, vertex_weight, loop_weight, matrix, rhs,
        );
    }

    fn fair_verts_ex(
        &mut self,
        affected: &[bool],
        order: i32,
        vertex_weight: &dyn VertexWeight,
        loop_weight: &dyn LoopWeight,
    ) {
        let totvert = self.positions.len();
        let mut vert_col: HashMap<usize, usize> = HashMap::new();
        for vert in 0..totvert.min(affected.len()) {
            if affected[vert] {
                let col = vert_col.len();
                vert_col.insert(vert, col);
            }
        }
        let n = vert_col.len();
        if n == 0 || n == totvert {
            return;
        }
        let mut matrix = vec![vec![0.0f64; n]; n];
        let mut rhs = vec![[0.0f64; 3]; n];
        // Deterministic row order by column index.
        let mut ordered: Vec<(usize, usize)> = vert_col.iter().map(|(&v, &c)| (c, v)).collect();
        ordered.sort_unstable();
        for (col, vert) in &ordered {
            self.fair_setup(
                *vert, *col, 1.0, order, &vert_col, vertex_weight, loop_weight,
                &mut matrix, &mut rhs,
            );
        }
        if let Some(solution) = solve_dense(&mut matrix, &mut rhs) {
            for (col, vert) in &ordered {
                for axis in 0..3 {
                    self.positions[*vert][axis] = solution[*col][axis] as f32;
                }
            }
        }
    }
}

/// Gaussian elimination with partial pivoting for three right-hand sides.
fn solve_dense(matrix: &mut [Vec<f64>], rhs: &mut [[f64; 3]]) -> Option<Vec<[f64; 3]>> {
    let n = matrix.len();
    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if matrix[row][col].abs() > matrix[pivot][col].abs() {
                pivot = row;
            }
        }
        if matrix[pivot][col].abs() < 1e-12 {
            return None;
        }
        matrix.swap(col, pivot);
        rhs.swap(col, pivot);
        let diag = matrix[col][col];
        for row in col + 1..n {
            let factor = matrix[row][col] / diag;
            if factor == 0.0 {
                continue;
            }
            for k in col..n {
                matrix[row][k] -= factor * matrix[col][k];
            }
            for axis in 0..3 {
                rhs[row][axis] -= factor * rhs[col][axis];
            }
        }
    }
    let mut solution = vec![[0.0f64; 3]; n];
    for row in (0..n).rev() {
        for axis in 0..3 {
            let mut sum = rhs[row][axis];
            for k in row + 1..n {
                sum -= matrix[row][k] * solution[k][axis];
            }
            solution[row][axis] = sum / matrix[row][row];
        }
    }
    Some(solution)
}

/// Weight = 1 / incident-corner count (huge for isolated verts, upstream).
pub struct UniformVertexWeight {
    weights: Vec<f32>,
}
impl UniformVertexWeight {
    pub fn new(ctx: &FairingContext) -> Self {
        let weights = ctx
            .vert_to_corner
            .iter()
            .map(|corners| {
                if corners.is_empty() { f32::MAX } else { 1.0 / corners.len() as f32 }
            })
            .collect();
        Self { weights }
    }
}
impl VertexWeight for UniformVertexWeight {
    fn weight_at_index(&self, index: usize) -> f32 {
        self.weights[index]
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn tri_area(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let cr = cross(sub(b, a), sub(c, a));
    0.5 * dot(cr, cr).sqrt()
}
fn angle_at(a: [f32; 3], center: [f32; 3], b: [f32; 3]) -> f32 {
    let u = sub(a, center);
    let v = sub(b, center);
    let denom = (dot(u, u) * dot(v, v)).sqrt();
    if denom == 0.0 {
        return 0.0;
    }
    (dot(u, v) / denom).clamp(-1.0, 1.0).acos()
}
fn circumcenter(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let n = cross(ab, ac);
    let n_len_sq = dot(n, n);
    if n_len_sq <= 0.0 {
        return a;
    }
    let d1 = cross(n, ab);
    let d2 = cross(ac, n);
    let scale = 1.0 / (2.0 * n_len_sq);
    let mut out = a;
    for axis in 0..3 {
        out[axis] += (d1[axis] * dot(ac, ac) + d2[axis] * dot(ab, ab)) * scale;
    }
    out
}
fn midpoint(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5]
}

/// Weight = 1 / mixed Voronoi area around the vertex.
pub struct VoronoiVertexWeight {
    weights: Vec<f32>,
}
impl VoronoiVertexWeight {
    pub fn new(ctx: &FairingContext) -> Self {
        let mut weights = Vec::with_capacity(ctx.vertex_count());
        for vert in 0..ctx.vertex_count() {
            let a = ctx.positions[vert];
            let mut area = 0.0f32;
            for &corner in &ctx.vert_to_corner[vert] {
                let (b, c) = ctx.adjacent_coords_from_loop(corner as usize);
                let d = if angle_at(c, a, b) < std::f32::consts::FRAC_PI_2 {
                    circumcenter(a, b, c)
                } else {
                    midpoint(b, c)
                };
                area += tri_area(a, midpoint(a, b), d);
                area += tri_area(a, d, midpoint(a, c));
            }
            weights.push(if area != 0.0 { 1.0 / area } else { 1e12 });
        }
        Self { weights }
    }
}
impl VertexWeight for VoronoiVertexWeight {
    fn weight_at_index(&self, index: usize) -> f32 {
        self.weights[index]
    }
}

pub struct UniformLoopWeight;
impl LoopWeight for UniformLoopWeight {
    fn weight_at_index(&self, _index: usize) -> f32 {
        1.0
    }
}

fn prefair_and_fair_verts(ctx: &mut FairingContext, affected: &[bool], depth: MeshFairingDepth) {
    let uniform = UniformVertexWeight::new(ctx);
    ctx.fair_verts(affected, depth, &uniform, &UniformLoopWeight);
    let voronoi = VoronoiVertexWeight::new(ctx);
    ctx.fair_verts(affected, depth, &voronoi, &UniformLoopWeight);
}

/// Equivalent of `BKE_mesh_prefair_and_fair_verts`. When
/// `deform_positions` is given it is faired instead of `positions` and
/// written back there; topology always comes from the mesh arrays.
pub fn mesh_prefair_and_fair_verts(
    positions: &mut Vec<[f32; 3]>,
    edges: Vec<[i32; 2]>,
    face_offsets: Vec<i32>,
    corner_verts: Vec<i32>,
    corner_edges: Vec<i32>,
    deform_positions: Option<&mut Vec<[f32; 3]>>,
    affected: &[bool],
    depth: MeshFairingDepth,
) {
    let coords = match &deform_positions {
        Some(deform) if !deform.is_empty() => (*deform).clone(),
        _ => positions.clone(),
    };
    let mut ctx = FairingContext::new(coords, edges, face_offsets, corner_verts, corner_edges);
    prefair_and_fair_verts(&mut ctx, affected, depth);
    match deform_positions {
        Some(deform) if !deform.is_empty() => *deform = ctx.positions,
        _ => *positions = ctx.positions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat 3x3 grid, center vertex lifted; fairing should pull it down
    /// toward the plane while boundary verts stay fixed.
    fn grid() -> (Vec<[f32; 3]>, Vec<[i32; 2]>, Vec<i32>, Vec<i32>, Vec<i32>) {
        let mut positions = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                positions.push([x as f32, y as f32, 0.0]);
            }
        }
        positions[4][2] = 1.0;
        // Quads (0,1,4,3) (1,2,5,4) (3,4,7,6) (4,5,8,7); edges derived.
        let quads = [[0, 1, 4, 3], [1, 2, 5, 4], [3, 4, 7, 6], [4, 5, 8, 7]];
        let mut edges: Vec<[i32; 2]> = Vec::new();
        let mut corner_verts = Vec::new();
        let mut corner_edges = Vec::new();
        let mut face_offsets = vec![0];
        for quad in quads {
            for i in 0..4 {
                let a = quad[i];
                let b = quad[(i + 1) % 4];
                let edge = match edges.iter().position(|e| *e == [a, b] || *e == [b, a]) {
                    Some(idx) => idx as i32,
                    None => {
                        edges.push([a, b]);
                        (edges.len() - 1) as i32
                    }
                };
                corner_verts.push(a);
                corner_edges.push(edge);
            }
            face_offsets.push(corner_verts.len() as i32);
        }
        (positions, edges, face_offsets, corner_verts, corner_edges)
    }

    #[test]
    fn center_vertex_fairs_toward_plane() {
        let (mut positions, edges, offsets, cv, ce) = grid();
        let mut affected = vec![false; 9];
        affected[4] = true;
        mesh_prefair_and_fair_verts(
            &mut positions, edges, offsets, cv, ce, None, &affected,
            MeshFairingDepth::Position,
        );
        assert!(positions[4][2].abs() < 0.01, "z={}", positions[4][2]);
        assert_eq!(positions[0], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn all_or_none_affected_is_noop() {
        let (mut positions, edges, offsets, cv, ce) = grid();
        let before = positions.clone();
        mesh_prefair_and_fair_verts(
            &mut positions, edges.clone(), offsets.clone(), cv.clone(), ce.clone(),
            None, &[true; 9], MeshFairingDepth::Tangency,
        );
        assert_eq!(positions, before);
        mesh_prefair_and_fair_verts(
            &mut positions, edges, offsets, cv, ce,
            None, &[false; 9], MeshFairingDepth::Tangency,
        );
        assert_eq!(positions, before);
    }
}
