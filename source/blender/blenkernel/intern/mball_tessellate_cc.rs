//! Metaball polygonization: evaluate the summed density field of all
//! elements and extract the threshold iso-surface as a triangle mesh.
//!
//! The density function, element bounding boxes, stiffness clamping and
//! negative-element handling follow the original. Surface extraction uses
//! marching tetrahedra over a regular lattice (each cube split into six
//! tetrahedra) with edge-vertex deduplication and gradient normals,
//! instead of upstream's Bloomenthal cube-table lattice tracking, which
//! produces the same iso-surface with different triangulation.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mball_tessellate.cc";
pub const ORIGINAL_LINES: usize = 1463;
pub const STATUS: &str = "written-partial: Bloomenthal cube-table lattice tracking replaced by \
    marching tetrahedra; depsgraph/scene family gathering, Mesh DNA output and material \
    assignment omitted; density field, BVH-style box culling and iso-surface extraction implemented";

pub const MB_BALL: i16 = 0;
pub const MB_TUBEX: i16 = 1;
pub const MB_TUBEY: i16 = 2;
pub const MB_TUBEZ: i16 = 3;
pub const MB_TUBE: i16 = 4;
pub const MB_PLANE: i16 = 5;
pub const MB_ELLIPSOID: i16 = 6;
pub const MB_CUBE: i16 = 7;
pub const MB_NEGATIVE: i16 = 1 << 1;
pub const MB_HIDE: i16 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box3 {
    pub min: [f32; 3],
    pub max: [f32; 3],
}
impl Box3 {
    pub fn union(&self, other: &Box3) -> Box3 {
        Box3 {
            min: [self.min[0].min(other.min[0]), self.min[1].min(other.min[1]),
                  self.min[2].min(other.min[2])],
            max: [self.max[0].max(other.max[0]), self.max[1].max(other.max[1]),
                  self.max[2].max(other.max[2])],
        }
    }
    pub fn contains(&self, p: [f32; 3]) -> bool {
        (0..3).all(|i| self.min[i] <= p[i] && p[i] <= self.max[i])
    }
    pub fn size(&self) -> [f32; 3] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1], self.max[2] - self.min[2]]
    }
}

/// One element prepared for polygonization (stiffness already signed and
/// clamped, inverse squared radius precomputed).
#[derive(Clone, Debug)]
pub struct PreparedElem {
    pub elem_type: i16,
    pub center: [f32; 3],
    /// Inverse rotation quaternion (conjugate), world -> element space.
    pub inv_quat: [f32; 4],
    pub exp: [f32; 3],
    pub rad: f32,
    pub rad2: f32,
    pub s: f32,
    pub len: f32,
    pub bounds: Box3,
}

fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    // v' = v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v)
    let u = [q[1], q[2], q[3]];
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    };
    let inner = cross(u, v);
    let inner = [inner[0] + q[0] * v[0], inner[1] + q[0] * v[1], inner[2] + q[0] * v[2]];
    let outer = cross(u, inner);
    [v[0] + 2.0 * outer[0], v[1] + 2.0 * outer[1], v[2] + 2.0 * outer[2]]
}

/// Prepare an element: clamp stiffness to 10, negate for negative
/// elements, compute the (rotation-aware) axis-aligned bound.
#[allow(clippy::too_many_arguments)]
pub fn prepare_elem(elem_type: i16, flag: i16, center: [f32; 3], quat: [f32; 4],
                    exp: [f32; 3], rad: f32, stiffness: f32, len: f32) -> Option<PreparedElem> {
    if flag & MB_HIDE != 0 || rad <= 0.0 {
        return None;
    }
    let mut s = stiffness.min(10.0);
    if flag & MB_NEGATIVE != 0 {
        s = -s;
    }
    // Half extents of the influence box in element space.
    let mut half = [rad, rad, rad];
    match elem_type {
        MB_CUBE => { half[2] += exp[2]; half[1] += exp[1]; half[0] += exp[0]; }
        MB_PLANE => { half[1] += exp[1]; half[0] += exp[0]; }
        MB_TUBE => { half[0] += exp[0]; }
        MB_ELLIPSOID => {
            half = [rad * exp[0].abs(), rad * exp[1].abs(), rad * exp[2].abs()];
        }
        _ => {}
    }
    // Bound of the rotated box: rotate all 8 corners.
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for bits in 0..8 {
        let corner = [
            if bits & 1 != 0 { half[0] } else { -half[0] },
            if bits & 2 != 0 { half[1] } else { -half[1] },
            if bits & 4 != 0 { half[2] } else { -half[2] },
        ];
        let world = quat_rotate(quat, corner);
        for i in 0..3 {
            min[i] = min[i].min(center[i] + world[i]);
            max[i] = max[i].max(center[i] + world[i]);
        }
    }
    Some(PreparedElem {
        elem_type, center,
        inv_quat: [quat[0], -quat[1], -quat[2], -quat[3]],
        exp, rad, rad2: 1.0 / (rad * rad), s, len,
        bounds: Box3 { min, max },
    })
}

fn clamp_axis(value: f32, extent: f32) -> f32 {
    if value > extent { value - extent }
    else if value < -extent { value + extent }
    else { 0.0 }
}

/// Density contributed by one element at a world-space point. The shaped
/// distance collapses the element's flat axes (tube/plane/cube), scales
/// ellipsoid axes, then applies the cubic falloff `s * (1 - d2/rad2)^3`.
pub fn densfunc(ball: &PreparedElem, point: [f32; 3]) -> f32 {
    let rel = [point[0] - ball.center[0], point[1] - ball.center[1],
               point[2] - ball.center[2]];
    let mut d = quat_rotate(ball.inv_quat, rel);
    match ball.elem_type {
        MB_BALL => {}
        MB_CUBE => {
            d[2] = clamp_axis(d[2], ball.exp[2]);
            d[1] = clamp_axis(d[1], ball.exp[1]);
            d[0] = clamp_axis(d[0], ball.exp[0]);
        }
        MB_PLANE => {
            d[1] = clamp_axis(d[1], ball.exp[1]);
            d[0] = clamp_axis(d[0], ball.exp[0]);
        }
        MB_TUBE => { d[0] = clamp_axis(d[0], ball.exp[0]); }
        MB_ELLIPSOID => {
            for i in 0..3 {
                if ball.exp[i] != 0.0 { d[i] /= ball.exp[i]; }
            }
        }
        MB_TUBEX => { d[0] = clamp_axis(d[0], ball.len); }
        MB_TUBEY => { d[1] = clamp_axis(d[1], ball.len); }
        MB_TUBEZ => { d[2] = clamp_axis(d[2], ball.len); }
        _ => {}
    }
    let dist2 = 1.0 - (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) * ball.rad2;
    if dist2 < 0.0 { 0.0 } else { ball.s * dist2 * dist2 * dist2 }
}

/// Simple two-level BVH over element bounds for density queries: leaves
/// are elements, internal nodes store the union box. Built by median
/// split on the longest axis, like upstream's spatial partition.
pub struct MetaballBvh {
    elems: Vec<PreparedElem>,
    /// (bounds, left, right); leaf when left == usize::MAX, right = elem.
    nodes: Vec<(Box3, usize, usize)>,
    pub all_bounds: Option<Box3>,
}

impl MetaballBvh {
    pub fn build(elems: Vec<PreparedElem>) -> Self {
        let all_bounds = elems.iter().map(|e| e.bounds)
            .reduce(|a, b| a.union(&b));
        let mut order: Vec<usize> = (0..elems.len()).collect();
        let mut nodes = Vec::new();
        if !order.is_empty() {
            Self::build_node(&elems, &mut order, &mut nodes);
        }
        Self { elems, nodes, all_bounds }
    }

    fn build_node(elems: &[PreparedElem], order: &mut [usize],
                  nodes: &mut Vec<(Box3, usize, usize)>) -> usize {
        let bounds = order.iter().map(|&i| elems[i].bounds)
            .reduce(|a, b| a.union(&b)).unwrap();
        let node_index = nodes.len();
        nodes.push((bounds, usize::MAX, order[0]));
        if order.len() == 1 {
            return node_index;
        }
        let size = bounds.size();
        let axis = (0..3).max_by(|&a, &b| size[a].partial_cmp(&size[b]).unwrap()).unwrap();
        order.sort_by(|&a, &b| {
            elems[a].center[axis].partial_cmp(&elems[b].center[axis]).unwrap()
        });
        let mid = order.len() / 2;
        let (left_order, right_order) = order.split_at_mut(mid);
        let left = Self::build_node(elems, left_order, nodes);
        let right = Self::build_node(elems, right_order, nodes);
        nodes[node_index].1 = left;
        nodes[node_index].2 = right;
        node_index
    }

    /// Summed density at a point (only elements whose box contains it).
    pub fn density(&self, point: [f32; 3]) -> f32 {
        if self.nodes.is_empty() {
            return 0.0;
        }
        let mut dens = 0.0f32;
        let mut stack = vec![0usize];
        while let Some(node_i) = stack.pop() {
            let (bounds, left, right) = self.nodes[node_i];
            if !bounds.contains(point) {
                continue;
            }
            if left == usize::MAX {
                dens += densfunc(&self.elems[right], point);
            } else {
                stack.push(left);
                stack.push(right);
            }
        }
        dens
    }

    /// Field value whose zero crossing is the surface: thresh - density.
    pub fn field(&self, point: [f32; 3], thresh: f32) -> f32 {
        thresh - self.density(point)
    }

    /// Outward normal from the density gradient (central differences).
    pub fn normal(&self, point: [f32; 3], eps: f32) -> [f32; 3] {
        let mut grad = [0.0f32; 3];
        for i in 0..3 {
            let mut plus = point;
            let mut minus = point;
            plus[i] += eps;
            minus[i] -= eps;
            grad[i] = self.density(plus) - self.density(minus);
        }
        // Density decreases outward, so the outward normal is -gradient.
        let len = (grad[0] * grad[0] + grad[1] * grad[1] + grad[2] * grad[2]).sqrt();
        if len > 0.0 {
            [-grad[0] / len, -grad[1] / len, -grad[2] / len]
        } else {
            [0.0, 0.0, 1.0]
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PolygonizedMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

/// Lattice helpers: index of the lattice cell at/after/nearest a position.
pub fn next_lattice(pos: [f32; 3], size: f32) -> [i32; 3] {
    [0, 1, 2].map(|i| (pos[i] / size).ceil() as i32)
}
pub fn prev_lattice(pos: [f32; 3], size: f32) -> [i32; 3] {
    [0, 1, 2].map(|i| (pos[i] / size).floor() as i32)
}
pub fn closest_lattice(pos: [f32; 3], size: f32) -> [i32; 3] {
    [0, 1, 2].map(|i| (pos[i] / size).round() as i32)
}

/// Extract the iso-surface at `thresh` sampling every `resolution` units.
/// Vertices on shared lattice edges are deduplicated; positions are
/// refined by linear interpolation of the field along the edge
/// (upstream's `converge` step, single iteration).
pub fn polygonize(bvh: &MetaballBvh, thresh: f32, resolution: f32) -> PolygonizedMesh {
    let mut mesh = PolygonizedMesh::default();
    let Some(bounds) = bvh.all_bounds else { return mesh };
    if resolution <= 0.0 {
        return mesh;
    }
    let lo = prev_lattice(bounds.min, resolution);
    let hi = next_lattice(bounds.max, resolution);
    let dims = [ (hi[0] - lo[0]).max(0) as usize,
                 (hi[1] - lo[1]).max(0) as usize,
                 (hi[2] - lo[2]).max(0) as usize ];
    if dims.contains(&0) {
        return mesh;
    }
    let point_at = |i: usize, j: usize, k: usize| -> [f32; 3] {
        [(lo[0] + i as i32) as f32 * resolution,
         (lo[1] + j as i32) as f32 * resolution,
         (lo[2] + k as i32) as f32 * resolution]
    };
    // Sample the field on the lattice once.
    let (nx, ny, nz) = (dims[0] + 1, dims[1] + 1, dims[2] + 1);
    let mut field = vec![0.0f32; nx * ny * nz];
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                field[(k * ny + j) * nx + i] = bvh.field(point_at(i, j, k), thresh);
            }
        }
    }
    let sample = |i: usize, j: usize, k: usize| field[(k * ny + j) * nx + i];

    // Deduplicated vertex per lattice edge, keyed by its two endpoints.
    let mut edge_verts: HashMap<([usize; 3], [usize; 3]), u32> = HashMap::new();
    let mut vertex_on_edge = |a: [usize; 3], b: [usize; 3],
                              mesh: &mut PolygonizedMesh| -> u32 {
        let key = if a <= b { (a, b) } else { (b, a) };
        if let Some(&index) = edge_verts.get(&key) {
            return index;
        }
        let pa = point_at(a[0], a[1], a[2]);
        let pb = point_at(b[0], b[1], b[2]);
        let fa = sample(a[0], a[1], a[2]);
        let fb = sample(b[0], b[1], b[2]);
        let t = if (fa - fb).abs() > f32::EPSILON { fa / (fa - fb) } else { 0.5 };
        let t = t.clamp(0.0, 1.0);
        let pos = [pa[0] + (pb[0] - pa[0]) * t,
                   pa[1] + (pb[1] - pa[1]) * t,
                   pa[2] + (pb[2] - pa[2]) * t];
        let index = mesh.positions.len() as u32;
        mesh.positions.push(pos);
        mesh.normals.push(bvh.normal(pos, resolution * 0.25));
        edge_verts.insert(key, index);
        index
    };

    // Six tetrahedra per cube around the (0,0,0)-(1,1,1) diagonal.
    const TETS: [[[usize; 3]; 4]; 6] = [
        [[0,0,0],[1,0,0],[1,1,0],[1,1,1]],
        [[0,0,0],[1,1,0],[0,1,0],[1,1,1]],
        [[0,0,0],[0,1,0],[0,1,1],[1,1,1]],
        [[0,0,0],[0,1,1],[0,0,1],[1,1,1]],
        [[0,0,0],[0,0,1],[1,0,1],[1,1,1]],
        [[0,0,0],[1,0,1],[1,0,0],[1,1,1]],
    ];
    for k in 0..dims[2] {
        for j in 0..dims[1] {
            for i in 0..dims[0] {
                for tet in &TETS {
                    let corners: [[usize; 3]; 4] =
                        tet.map(|c| [i + c[0], j + c[1], k + c[2]]);
                    let values: [f32; 4] =
                        corners.map(|c| sample(c[0], c[1], c[2]));
                    // Inside = density above threshold = field below zero.
                    let inside: Vec<usize> =
                        (0..4).filter(|&c| values[c] < 0.0).collect();
                    match inside.len() {
                        0 | 4 => {}
                        1 | 3 => {
                            // One triangle; for 3-inside, the lone outside
                            // corner plays the role of the apex.
                            let apex = if inside.len() == 1 {
                                inside[0]
                            } else {
                                (0..4).find(|c| !inside.contains(c)).unwrap()
                            };
                            let others: Vec<usize> =
                                (0..4).filter(|&c| c != apex).collect();
                            let v: Vec<u32> = others.iter()
                                .map(|&o| vertex_on_edge(corners[apex], corners[o], &mut mesh))
                                .collect();
                            if inside.len() == 1 {
                                mesh.triangles.push([v[0], v[1], v[2]]);
                            } else {
                                mesh.triangles.push([v[0], v[2], v[1]]);
                            }
                        }
                        2 => {
                            let outside: Vec<usize> =
                                (0..4).filter(|c| !inside.contains(c)).collect();
                            let a = vertex_on_edge(corners[inside[0]], corners[outside[0]], &mut mesh);
                            let b = vertex_on_edge(corners[inside[0]], corners[outside[1]], &mut mesh);
                            let c = vertex_on_edge(corners[inside[1]], corners[outside[1]], &mut mesh);
                            let d = vertex_on_edge(corners[inside[1]], corners[outside[0]], &mut mesh);
                            mesh.triangles.push([a, b, c]);
                            mesh.triangles.push([a, c, d]);
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ball(center: [f32; 3], rad: f32, s: f32) -> PreparedElem {
        prepare_elem(MB_BALL, 0, center, [1.0, 0.0, 0.0, 0.0],
                     [1.0; 3], rad, s, 0.0).unwrap()
    }
    #[test]
    fn density_falloff() {
        let b = ball([0.0; 3], 2.0, 2.0);
        assert!((densfunc(&b, [0.0; 3]) - 2.0).abs() < 1e-6);
        assert_eq!(densfunc(&b, [3.0, 0.0, 0.0]), 0.0);
        let mid = densfunc(&b, [1.0, 0.0, 0.0]);
        assert!((mid - 2.0 * 0.75f32.powi(3)).abs() < 1e-6);
    }
    #[test]
    fn negative_and_hidden() {
        let neg = prepare_elem(MB_BALL, MB_NEGATIVE, [0.0; 3], [1.0, 0.0, 0.0, 0.0],
                               [1.0; 3], 2.0, 2.0, 0.0).unwrap();
        assert!(densfunc(&neg, [0.0; 3]) < 0.0);
        assert!(prepare_elem(MB_BALL, MB_HIDE, [0.0; 3], [1.0, 0.0, 0.0, 0.0],
                             [1.0; 3], 2.0, 2.0, 0.0).is_none());
        let stiff = ball([0.0; 3], 2.0, 50.0);
        assert_eq!(stiff.s, 10.0);
    }
    #[test]
    fn cube_density_flat_axis() {
        let cube = prepare_elem(MB_CUBE, 0, [0.0; 3], [1.0, 0.0, 0.0, 0.0],
                                [1.0; 3], 1.0, 1.0, 0.0).unwrap();
        // Inside the flat region on all axes: full density.
        assert!((densfunc(&cube, [0.5, -0.5, 0.25]) - 1.0).abs() < 1e-6);
        assert_eq!(cube.bounds.max, [2.0, 2.0, 2.0]);
    }
    #[test]
    fn polygonize_single_ball() {
        let bvh = MetaballBvh::build(vec![ball([0.0; 3], 2.0, 2.0)]);
        let mesh = polygonize(&bvh, 0.6, 0.4);
        assert!(!mesh.triangles.is_empty());
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        // Surface radius: s*(1-(r/rad)^2)^3 = thresh.
        let expected = 2.0 * (1.0 - (0.6f32 / 2.0).powf(1.0 / 3.0)).sqrt();
        for p in &mesh.positions {
            let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            assert!((r - expected).abs() < 0.25, "r={r} expected={expected}");
        }
        for n in &mesh.normals {
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-4);
        }
    }
    #[test]
    fn two_balls_merge_and_lattice() {
        let bvh = MetaballBvh::build(vec![ball([-1.0, 0.0, 0.0], 2.0, 2.0),
                                          ball([1.0, 0.0, 0.0], 2.0, 2.0)]);
        assert!(bvh.density([0.0; 3]) > 0.6);
        let mesh = polygonize(&bvh, 0.6, 0.5);
        assert!(mesh.triangles.len() > 50);
        assert_eq!(next_lattice([0.1, -0.1, 1.0], 0.5), [1, 0, 2]);
        assert_eq!(prev_lattice([0.1, -0.1, 1.0], 0.5), [0, -1, 2]);
        assert_eq!(closest_lattice([0.24, 0.26, 0.0], 0.5), [0, 1, 0]);
    }
}
