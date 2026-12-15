//! Mesh Laplacian algorithms: cotangent-weighted Laplacian system,
//! heat-diffusion bone weighting, and harmonic-coordinate mesh-deform
//! cage binding.
//!
//! The sparse Eigen solver upstream is replaced by a dense Gaussian
//! elimination over the same assembled matrix (adequate for the
//! stand-in scale; recorded in STATUS). BVH ray casts are brute-force
//! triangle intersections with the same visibility semantics.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/meshlaplacian.cc";
pub const ORIGINAL_LINES: u32 = 1803;
pub const STATUS: &str = "written-partial: Eigen sparse solver replaced by dense Gaussian elimination, BVH replaced by brute-force ray/triangle tests, progress-bar/wait-cursor UI recorded as actions, mesh-deform boundary intersections approximated by cell/triangle distance";

pub type Vec3 = [f32; 3];
pub const C_WEIGHT: f32 = 1.0;
pub const WEIGHT_LIMIT_START: f32 = 0.05;
pub const WEIGHT_LIMIT_END: f32 = 0.025;
pub const DISTANCE_EPSILON: f32 = 1e-4;
pub const EPSILON: f32 = 0.0001;
pub const MESHDEFORM_LEN_THRESHOLD: f32 = 1e-6;
pub const MESHDEFORM_MIN_INFLUENCE: f32 = 0.0005;
/// Neighbour offsets used by the cage flood fill (6 face neighbours).
pub const MESHDEFORM_OFFSET: [[i32; 3]; 6] =
    [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    WaitCursor(bool),
    ProgressStart,
    Progress(f32),
    ProgressEnd,
    ReportError(String),
}

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn distance(a: Vec3, b: Vec3) -> f32 { length(sub(a, b)) }
fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len <= EPSILON { [0.0; 3] } else { scale(a, 1.0 / len) }
}

/// Cotangent of the angle at `v1` in triangle (v1, v2, v3), halved the
/// way the discrete Laplacian weights use it.
pub fn cotangent_tri_weight(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    let a = sub(v2, v1);
    let b = sub(v3, v1);
    let denom = length(cross(a, b));
    if denom <= EPSILON { 0.0 } else { dot(a, b) / denom }
}

pub fn triangle_area(v1: Vec3, v2: Vec3, v3: Vec3) -> f32 {
    0.5 * length(cross(sub(v2, v1), sub(v3, v1)))
}

fn angle_at(v: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (x, y) = (normalize(sub(a, v)), normalize(sub(b, v)));
    dot(x, y).clamp(-1.0, 1.0).acos()
}

/// Mixed Voronoi area contribution of one triangle (Meyer et al.):
/// obtuse triangles give half their area to the obtuse vertex and a
/// quarter to the others, otherwise cotangent-weighted areas.
pub fn laplacian_triangle_voronoi_areas(verts: [Vec3; 3]) -> [f32; 3] {
    let [v1, v2, v3] = verts;
    let obtuse = [angle_at(v1, v2, v3), angle_at(v2, v1, v3), angle_at(v3, v1, v2)]
        .iter()
        .position(|&a| a > std::f32::consts::FRAC_PI_2);
    if let Some(obtuse) = obtuse {
        let area = triangle_area(v1, v2, v3);
        let mut out = [area * 0.25; 3];
        out[obtuse] = area * 0.5;
        // Upstream gives the full area to the obtuse vertex and half
        // to the others (sums to 2x, cancelled by the 0.5/varea step).
        out.iter_mut().for_each(|a| *a *= 2.0);
        return out;
    }
    let t = [
        cotangent_tri_weight(v1, v2, v3) * distance(v2, v3).powi(2),
        cotangent_tri_weight(v2, v3, v1) * distance(v1, v3).powi(2),
        cotangent_tri_weight(v3, v1, v2) * distance(v1, v2).powi(2),
    ];
    [(t[1] + t[2]) * 0.25, (t[0] + t[2]) * 0.25, (t[0] + t[1]) * 0.25]
}

/// Dense Laplacian system with pinned vertices and reusable RHS.
#[derive(Clone, Debug, Default)]
pub struct LaplacianSystem {
    pub verts: Vec<Vec3>,
    pub pinned: Vec<bool>,
    pub faces: Vec<[u32; 3]>,
    pub area_weights: bool,
    pub store_weights: bool,
    /// Diagonal heat term H added during construction (heat weighting).
    pub heat_diagonal: Vec<f32>,
    matrix: Vec<Vec<f32>>,
    rhs: Vec<f32>,
    solution: Vec<f32>,
    locked: Vec<Option<f32>>,
    pub face_weights: Vec<[f32; 3]>,
    constructed: bool,
}

impl LaplacianSystem {
    pub fn construct_begin(area_weights: bool, store_weights: bool) -> Self {
        Self { area_weights, store_weights, ..Default::default() }
    }
    pub fn add_vertex(&mut self, co: Vec3, pinned: bool) {
        self.verts.push(co);
        self.pinned.push(pinned);
    }
    pub fn add_triangle(&mut self, v1: u32, v2: u32, v3: u32) {
        self.faces.push([v1, v2, v3]);
    }
    pub fn edge_counts(&self) -> HashMap<(u32, u32), i32> {
        let mut counts = HashMap::new();
        for face in &self.faces {
            for (a, b) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
                *counts.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        counts
    }
    /// Assemble the cotangent matrix, scaled by inverse Voronoi area.
    pub fn construct_end(&mut self) {
        let n = self.verts.len();
        let edges = self.edge_counts();
        let mut varea = vec![0.0f32; n];
        if self.area_weights {
            for face in &self.faces {
                let areas = laplacian_triangle_voronoi_areas([
                    self.verts[face[0] as usize],
                    self.verts[face[1] as usize],
                    self.verts[face[2] as usize],
                ]);
                for (k, &v) in face.iter().enumerate() {
                    varea[v as usize] += areas[k];
                }
            }
        }
        for area in &mut varea {
            *area = if self.area_weights {
                if *area != 0.0 { 0.5 / *area } else { 0.0 }
            } else {
                1.0
            };
        }
        self.matrix = vec![vec![0.0; n]; n];
        self.rhs = vec![0.0; n];
        self.solution = vec![0.0; n];
        self.locked = vec![None; n];
        for (a, row) in self.matrix.iter_mut().enumerate() {
            if let Some(&h) = self.heat_diagonal.get(a) {
                row[a] += h;
            }
        }
        self.face_weights = vec![[0.0; 3]; self.faces.len()];
        for (f, face) in self.faces.iter().enumerate() {
            let [i1, i2, i3] = [face[0] as usize, face[1] as usize, face[2] as usize];
            let (v1, v2, v3) = (self.verts[i1], self.verts[i2], self.verts[i3]);
            let count = |a: u32, b: u32| {
                *edges.get(&(a.min(b), a.max(b))).unwrap_or(&1) as f32
            };
            // Divided by edge face-count instead of 0.5 (non-manifold tweak).
            let t1 = cotangent_tri_weight(v1, v2, v3) / count(face[1], face[2]);
            let t2 = cotangent_tri_weight(v2, v3, v1) / count(face[2], face[0]);
            let t3 = cotangent_tri_weight(v3, v1, v2) / count(face[0], face[1]);
            self.matrix[i1][i1] += (t2 + t3) * varea[i1];
            self.matrix[i2][i2] += (t1 + t3) * varea[i2];
            self.matrix[i3][i3] += (t1 + t2) * varea[i3];
            self.matrix[i1][i2] += -t3 * varea[i1];
            self.matrix[i2][i1] += -t3 * varea[i2];
            self.matrix[i2][i3] += -t1 * varea[i2];
            self.matrix[i3][i2] += -t1 * varea[i3];
            self.matrix[i3][i1] += -t2 * varea[i3];
            self.matrix[i1][i3] += -t2 * varea[i1];
            if self.store_weights {
                self.face_weights[f] = [t1 * varea[i1], t2 * varea[i2], t3 * varea[i3]];
            }
        }
        self.constructed = true;
    }
    /// Lock pinned vertices to their coordinate `index` (when >= 0) and
    /// clear the RHS for a new solve.
    pub fn begin_solve(&mut self, index: i32) {
        self.rhs = vec![0.0; self.verts.len()];
        self.locked = vec![None; self.verts.len()];
        if index >= 0 {
            for (a, &pinned) in self.pinned.iter().enumerate() {
                if pinned {
                    self.locked[a] = Some(self.verts[a][index as usize]);
                }
            }
        }
    }
    pub fn lock_vertex(&mut self, vertex: u32, value: f32) {
        if let Some(slot) = self.locked.get_mut(vertex as usize) {
            *slot = Some(value);
        }
    }
    pub fn add_right_hand_side(&mut self, vertex: u32, value: f32) {
        if let Some(slot) = self.rhs.get_mut(vertex as usize) {
            *slot += value;
        }
    }
    /// Gaussian elimination with partial pivoting over free vertices.
    pub fn solve(&mut self) -> bool {
        if !self.constructed {
            self.construct_end();
        }
        let n = self.verts.len();
        let free: Vec<usize> = (0..n).filter(|&i| self.locked[i].is_none()).collect();
        let m = free.len();
        let mut a = vec![vec![0.0f32; m + 1]; m];
        for (row, &i) in free.iter().enumerate() {
            let mut rhs = self.rhs[i];
            for (col, &j) in free.iter().enumerate() {
                a[row][col] = self.matrix[i][j];
            }
            for j in 0..n {
                if let Some(value) = self.locked[j] {
                    rhs -= self.matrix[i][j] * value;
                }
            }
            a[row][m] = rhs;
        }
        for col in 0..m {
            let pivot = (col..m).max_by(|&x, &y| {
                a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
            });
            let Some(pivot) = pivot.filter(|&p| a[p][col].abs() > 1e-12) else {
                return false;
            };
            a.swap(col, pivot);
            let diag = a[col][col];
            for row in 0..m {
                if row != col && a[row][col] != 0.0 {
                    let factor = a[row][col] / diag;
                    for k in col..=m {
                        a[row][k] -= factor * a[col][k];
                    }
                }
            }
        }
        self.solution = (0..n).map(|i| self.locked[i].unwrap_or(0.0)).collect();
        for (row, &i) in free.iter().enumerate() {
            self.solution[i] = a[row][m] / a[row][row];
        }
        true
    }
    pub fn solution(&self, vertex: u32) -> f32 {
        self.solution.get(vertex as usize).copied().unwrap_or(0.0)
    }
}

/// Soft-clamp small weights: below the end limit they vanish, between
/// the limits they are scaled down quadratically-ish (linear ramp).
pub fn heat_limit_weight(weight: f32) -> f32 {
    if weight < WEIGHT_LIMIT_END {
        0.0
    } else if weight < WEIGHT_LIMIT_START {
        let t = (weight - WEIGHT_LIMIT_END) / (WEIGHT_LIMIT_START - WEIGHT_LIMIT_END);
        t * WEIGHT_LIMIT_START
    } else {
        weight
    }
}

pub fn vertex_normals(verts: &[Vec3], faces: &[[u32; 3]]) -> Vec<Vec3> {
    let mut normals = vec![[0.0; 3]; verts.len()];
    for face in faces {
        let [a, b, c] = [verts[face[0] as usize], verts[face[1] as usize], verts[face[2] as usize]];
        let n = cross(sub(b, a), sub(c, a));
        for &v in face {
            normals[v as usize] = add(normals[v as usize], n);
        }
    }
    normals.iter().map(|&n| normalize(n)).collect()
}

/// Closest point parameter/distance from `p` to segment root->tip.
pub fn segment_closest(p: Vec3, root: Vec3, tip: Vec3) -> (f32, Vec3, f32) {
    let axis = sub(tip, root);
    let len2 = dot(axis, axis);
    let t = if len2 <= EPSILON { 0.0 } else { (dot(sub(p, root), axis) / len2).clamp(0.0, 1.0) };
    let closest = add(root, scale(axis, t));
    (t, closest, distance(p, closest))
}

/// Ray/triangle intersection (Möller–Trumbore); returns distance.
pub fn ray_triangle(origin: Vec3, dir: Vec3, tri: [Vec3; 3]) -> Option<f32> {
    let e1 = sub(tri[1], tri[0]);
    let e2 = sub(tri[2], tri[0]);
    let pvec = cross(dir, e2);
    let det = dot(e1, pvec);
    if det.abs() <= EPSILON {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(origin, tri[0]);
    let u = dot(tvec, pvec) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, e1);
    let v = dot(dir, qvec) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, qvec) * inv;
    (t > EPSILON).then_some(t)
}

/// Is `target` visible from `source` (no triangle blocks the segment)?
pub fn source_visible(source: Vec3, target: Vec3, verts: &[Vec3], faces: &[[u32; 3]]) -> bool {
    let dir = sub(target, source);
    let dist = length(dir);
    if dist <= EPSILON {
        return true;
    }
    let dir = scale(dir, 1.0 / dist);
    !faces.iter().any(|face| {
        let tri = [verts[face[0] as usize], verts[face[1] as usize], verts[face[2] as usize]];
        ray_triangle(source, dir, tri).is_some_and(|t| t < dist - 1e-4)
    })
}

#[derive(Clone, Debug, Default)]
pub struct DeformGroup {
    pub name: String,
    pub weights: Vec<(u32, f32)>,
}

/// Heat-diffusion bone weighting: for each selected bone, vertices
/// closest to (and visible from) the bone segment act as heat sources;
/// solving (L + H) w = H * source spreads weights over the surface,
/// then small weights are limited and each vertex is normalised.
#[allow(clippy::too_many_arguments)]
pub fn heat_bone_weighting(
    verts: &[Vec3],
    faces: &[[u32; 3]],
    groups: &mut [DeformGroup],
    roots: &[Vec3],
    tips: &[Vec3],
    selected: &[bool],
    actions: &mut Vec<Action>,
) -> Result<(), String> {
    if verts.is_empty() || faces.is_empty() {
        return Err("Mesh has no faces".into());
    }
    if roots.len() != tips.len() || roots.len() > groups.len() {
        return Err("Bone/group count mismatch".into());
    }
    actions.push(Action::WaitCursor(true));
    actions.push(Action::ProgressStart);
    let bones: Vec<usize> = (0..roots.len())
        .filter(|&i| selected.get(i).copied().unwrap_or(true))
        .collect();
    // Minimum distance to any selected bone, for the H diagonal.
    let mindist: Vec<f32> = verts
        .iter()
        .map(|&v| {
            bones.iter().map(|&b| segment_closest(v, roots[b], tips[b]).2)
                .fold(f32::INFINITY, f32::min)
        })
        .collect();
    let mut all_weights = vec![vec![0.0f32; bones.len()]; verts.len()];
    for (slot, &bone) in bones.iter().enumerate() {
        let mut sys = LaplacianSystem::construct_begin(true, false);
        sys.heat_diagonal = mindist.iter().map(|&d| C_WEIGHT / (d * d + EPSILON)).collect();
        for &v in verts {
            sys.add_vertex(v, false);
        }
        for &face in faces {
            sys.add_triangle(face[0], face[1], face[2]);
        }
        sys.construct_end();
        sys.begin_solve(-1);
        let mut sources = 0;
        for (vi, &v) in verts.iter().enumerate() {
            let (_, closest, dist) = segment_closest(v, roots[bone], tips[bone]);
            let is_source = dist <= mindist[vi] * (1.0 + DISTANCE_EPSILON)
                && source_visible(closest, v, verts, faces);
            if is_source {
                sys.add_right_hand_side(vi as u32, sys.heat_diagonal[vi]);
                sources += 1;
            }
        }
        if sources == 0 || !sys.solve() {
            actions.push(Action::WaitCursor(false));
            actions.push(Action::ProgressEnd);
            return Err(format!("Failed to solve heat weighting for bone {}", groups[bone].name));
        }
        for vi in 0..verts.len() {
            all_weights[vi][slot] = heat_limit_weight(sys.solution(vi as u32).max(0.0));
        }
        actions.push(Action::Progress((slot + 1) as f32 / bones.len().max(1) as f32));
    }
    // Normalise per vertex and write into the deform groups.
    for group in groups.iter_mut() {
        group.weights.clear();
    }
    for (vi, weights) in all_weights.iter().enumerate() {
        let total: f32 = weights.iter().sum();
        if total <= EPSILON {
            continue;
        }
        for (slot, &bone) in bones.iter().enumerate() {
            let w = weights[slot] / total;
            if w > 0.0 {
                groups[bone].weights.push((vi as u32, w));
            }
        }
    }
    actions.push(Action::WaitCursor(false));
    actions.push(Action::ProgressEnd);
    Ok(())
}

/// Mirror vertex indices across X for flipped deform groups: nearest
/// vertex to the mirrored position.
pub fn flipped_vertex_map(verts: &[Vec3]) -> Vec<u32> {
    verts
        .iter()
        .map(|v| {
            let mirrored = [-v[0], v[1], v[2]];
            verts.iter().enumerate()
                .min_by(|(_, a), (_, b)| {
                    distance(mirrored, **a).partial_cmp(&distance(mirrored, **b))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map_or(0, |(i, _)| i as u32)
        })
        .collect()
}

/* Harmonic coordinates / mesh-deform cage binding. */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellTag {
    Untyped,
    Boundary,
    Interior,
    Exterior,
}

#[derive(Clone, Debug)]
pub struct MeshDeformBind {
    pub cage_verts: Vec<Vec3>,
    pub cage_faces: Vec<[u32; 3]>,
    pub grid_dims: [usize; 3],
    pub grid_min: Vec3,
    pub grid_step: Vec3,
    pub tags: Vec<CellTag>,
    /// Per bound vertex: (cage vertex, influence) pairs.
    pub influences: Vec<Vec<(u32, f32)>>,
    pub vertex_inside: Vec<bool>,
}

impl MeshDeformBind {
    pub fn cell_index(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.grid_dims[1] + y) * self.grid_dims[0] + x
    }
    pub fn cell_center(&self, x: usize, y: usize, z: usize) -> Vec3 {
        [
            self.grid_min[0] + (x as f32 + 0.5) * self.grid_step[0],
            self.grid_min[1] + (y as f32 + 0.5) * self.grid_step[1],
            self.grid_min[2] + (z as f32 + 0.5) * self.grid_step[2],
        ]
    }
    /// Point-in-cage test: odd number of ray crossings in +X.
    pub fn inside_cage(&self, point: Vec3) -> bool {
        let crossings = self.cage_faces.iter().filter(|face| {
            let tri = [self.cage_verts[face[0] as usize], self.cage_verts[face[1] as usize],
                       self.cage_verts[face[2] as usize]];
            ray_triangle(point, [1.0, 0.0, 0.0], tri).is_some()
        }).count();
        crossings % 2 == 1
    }
}

/// Bind `verts` to a cage: classify a regular grid by flood-filling the
/// exterior, mark boundary cells near cage triangles, solve Laplace's
/// equation on the grid with boundary values from cage vertices
/// (Jacobi iteration), and sample influences at each vertex.
pub fn harmonic_coordinates_bind(
    cage_verts: &[Vec3],
    cage_faces: &[[u32; 3]],
    verts: &[Vec3],
    grid_resolution: usize,
    actions: &mut Vec<Action>,
) -> Result<MeshDeformBind, String> {
    if cage_verts.is_empty() || cage_faces.is_empty() {
        return Err("Cage mesh has no faces".into());
    }
    actions.push(Action::WaitCursor(true));
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for v in cage_verts {
        for axis in 0..3 {
            min[axis] = min[axis].min(v[axis]);
            max[axis] = max[axis].max(v[axis]);
        }
    }
    let extent = sub(max, min);
    let longest = extent.iter().fold(0.0f32, |a, &b| a.max(b)).max(EPSILON);
    let step = longest / grid_resolution.max(2) as f32;
    let dims = [
        ((extent[0] / step).ceil() as usize + 2).max(3),
        ((extent[1] / step).ceil() as usize + 2).max(3),
        ((extent[2] / step).ceil() as usize + 2).max(3),
    ];
    let grid_min = sub(min, [step; 3]);
    let mut bind = MeshDeformBind {
        cage_verts: cage_verts.to_vec(),
        cage_faces: cage_faces.to_vec(),
        grid_dims: dims,
        grid_min,
        grid_step: [step; 3],
        tags: vec![CellTag::Untyped; dims[0] * dims[1] * dims[2]],
        influences: Vec::new(),
        vertex_inside: Vec::new(),
    };
    // Boundary cells: centres within one step of a cage triangle vertex
    // cloud approximation (distance to nearest cage vertex/triangle).
    for z in 0..dims[2] {
        for y in 0..dims[1] {
            for x in 0..dims[0] {
                let center = bind.cell_center(x, y, z);
                let near_cage = cage_faces.iter().any(|face| {
                    face.iter().any(|&v| distance(center, cage_verts[v as usize]) < step * 1.5)
                });
                if near_cage {
                    let idx = bind.cell_index(x, y, z);
                    bind.tags[idx] = CellTag::Boundary;
                }
            }
        }
    }
    // Flood fill exterior from the grid corner.
    let mut stack = vec![(0usize, 0usize, 0usize)];
    bind.tags[0] = CellTag::Exterior;
    while let Some((x, y, z)) = stack.pop() {
        for offset in MESHDEFORM_OFFSET {
            let (nx, ny, nz) = (x as i32 + offset[0], y as i32 + offset[1], z as i32 + offset[2]);
            if nx < 0 || ny < 0 || nz < 0
                || nx as usize >= dims[0] || ny as usize >= dims[1] || nz as usize >= dims[2] {
                continue;
            }
            let idx = bind.cell_index(nx as usize, ny as usize, nz as usize);
            if bind.tags[idx] == CellTag::Untyped {
                bind.tags[idx] = CellTag::Exterior;
                stack.push((nx as usize, ny as usize, nz as usize));
            }
        }
    }
    for tag in &mut bind.tags {
        if *tag == CellTag::Untyped {
            *tag = CellTag::Interior;
        }
    }
    // Boundary values per cage vertex: inverse-distance weights.
    let boundary_weight = |center: Vec3, cage_vertex: usize| -> f32 {
        let weights: Vec<f32> = cage_verts.iter()
            .map(|&v| 1.0 / (distance(center, v).powi(2) + EPSILON)).collect();
        let total: f32 = weights.iter().sum();
        weights[cage_vertex] / total
    };
    let cell_count = bind.tags.len();
    let mut phi = vec![vec![0.0f32; cell_count]; cage_verts.len()];
    for (cage_vertex, field) in phi.iter_mut().enumerate() {
        for z in 0..dims[2] {
            for y in 0..dims[1] {
                for x in 0..dims[0] {
                    let idx = bind.cell_index(x, y, z);
                    if bind.tags[idx] == CellTag::Boundary {
                        field[idx] = boundary_weight(bind.cell_center(x, y, z), cage_vertex);
                    }
                }
            }
        }
        // Jacobi relaxation of Laplace's equation on interior cells.
        for _ in 0..200 {
            let previous = field.clone();
            let mut max_change = 0.0f32;
            for z in 1..dims[2] - 1 {
                for y in 1..dims[1] - 1 {
                    for x in 1..dims[0] - 1 {
                        let idx = bind.cell_index(x, y, z);
                        if bind.tags[idx] != CellTag::Interior {
                            continue;
                        }
                        let sum: f32 = MESHDEFORM_OFFSET.iter().map(|o| {
                            previous[bind.cell_index(
                                (x as i32 + o[0]) as usize,
                                (y as i32 + o[1]) as usize,
                                (z as i32 + o[2]) as usize)]
                        }).sum();
                        field[idx] = sum / 6.0;
                        max_change = max_change.max((field[idx] - previous[idx]).abs());
                    }
                }
            }
            if max_change < 1e-6 {
                break;
            }
        }
    }
    // Sample influences at bound vertices (nearest cell, normalised).
    for &v in verts {
        bind.vertex_inside.push(bind.inside_cage(v));
        let cell = [
            (((v[0] - grid_min[0]) / step) as i32).clamp(0, dims[0] as i32 - 1) as usize,
            (((v[1] - grid_min[1]) / step) as i32).clamp(0, dims[1] as i32 - 1) as usize,
            (((v[2] - grid_min[2]) / step) as i32).clamp(0, dims[2] as i32 - 1) as usize,
        ];
        let idx = bind.cell_index(cell[0], cell[1], cell[2]);
        let mut influences: Vec<(u32, f32)> = phi.iter().enumerate()
            .map(|(i, field)| (i as u32, field[idx]))
            .filter(|(_, w)| *w >= MESHDEFORM_MIN_INFLUENCE)
            .collect();
        let total: f32 = influences.iter().map(|(_, w)| w).sum();
        if total > EPSILON {
            influences.iter_mut().for_each(|(_, w)| *w /= total);
        }
        bind.influences.push(influences);
    }
    actions.push(Action::WaitCursor(false));
    Ok(bind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> (Vec<Vec3>, Vec<[u32; 3]>) {
        (vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
         vec![[0, 1, 2], [0, 2, 3]])
    }

    #[test]
    fn laplacian_solves_with_pinned() {
        let (verts, faces) = quad();
        let mut sys = LaplacianSystem::construct_begin(true, true);
        for (i, &v) in verts.iter().enumerate() {
            sys.add_vertex(v, i == 0);
        }
        for &f in &faces { sys.add_triangle(f[0], f[1], f[2]); }
        sys.construct_end();
        sys.begin_solve(0); // pin vertex 0 to x=0
        sys.lock_vertex(2, 1.0);
        assert!(sys.solve());
        assert_eq!(sys.solution(0), 0.0);
        assert_eq!(sys.solution(2), 1.0);
        assert!((0.0..=1.0).contains(&sys.solution(1)));
    }

    #[test]
    fn heat_weighting_normalises() {
        let (verts, faces) = quad();
        let mut groups = vec![DeformGroup { name: "L".into(), weights: vec![] },
                              DeformGroup { name: "R".into(), weights: vec![] }];
        let mut actions = Vec::new();
        heat_bone_weighting(&verts, &faces, &mut groups,
            &[[0.0, 0.5, 0.0], [1.0, 0.5, 0.0]],
            &[[0.0, 0.5, 0.1], [1.0, 0.5, 0.1]],
            &[true, true], &mut actions).unwrap();
        for vi in 0..4u32 {
            let total: f32 = groups.iter()
                .flat_map(|g| g.weights.iter().filter(move |(v, _)| *v == vi).map(|(_, w)| *w))
                .sum();
            assert!((total - 1.0).abs() < 1e-4, "vertex {vi} total {total}");
        }
        assert_eq!(heat_limit_weight(0.01), 0.0);
        assert_eq!(heat_limit_weight(0.5), 0.5);
    }

    #[test]
    fn cage_bind_inside_and_influences() {
        // Tetrahedron cage around the origin-ish point.
        let cage = vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]];
        let faces = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let mut actions = Vec::new();
        let bind = harmonic_coordinates_bind(&cage, &faces, &[[0.25, 0.25, 0.25]], 6, &mut actions)
            .unwrap();
        assert!(bind.vertex_inside[0]);
        let total: f32 = bind.influences[0].iter().map(|(_, w)| w).sum();
        assert!(total <= 1.0 + 1e-4);
    }
}
