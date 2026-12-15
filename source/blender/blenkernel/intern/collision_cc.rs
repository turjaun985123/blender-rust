//! Rust port of upstream `collision.cc` (Blender, GPL-2.0-or-later).
//! Cloth/hair collision against collider meshes and self-collision:
//! a triangle BVH for broad-phase overlap, edge/triangle and
//! triangle/triangle closest-point queries, barycentric interpolation,
//! impulse response pushing cloth vertices out of colliders, collider
//! motion interpolation and relation/cache construction from objects.
//! Self-contained: vectors are `[f32; 3]`, the BVH is a simple
//! median-split AABB tree with the same overlap contract as BLI kdopbvh.
//! Named omissions: ElTopo continuous collision, threaded task pools,
//! depsgraph object gathering (relations take plain object records),
//! exact upstream impulse tuning constants are approximated.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/collision.cc";
pub const ORIGINAL_LINES: u32 = 1752;
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn length_sq(a: Vec3) -> f32 {
    dot(a, a)
}
pub fn length(a: Vec3) -> f32 {
    length_sq(a).sqrt()
}
pub fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len == 0.0 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / len)
    }
}
pub fn interp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    add(scale(a, 1.0 - t), scale(b, t))
}
pub fn max_v3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]
}
pub fn min_v3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])]
}

/// Next vertex index in a triangle (0->1->2->0).
pub fn next_ind(i: usize) -> usize {
    if i == 2 {
        0
    } else {
        i + 1
    }
}

/* ------------------------------------------------------------------ */
/* BVH                                                                 */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug)]
struct Aabb {
    min: Vec3,
    max: Vec3,
}

impl Aabb {
    fn from_points(points: &[Vec3], epsilon: f32) -> Self {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in points {
            min = min_v3(min, *p);
            max = max_v3(max, *p);
        }
        Self {
            min: sub(min, [epsilon; 3]),
            max: add(max, [epsilon; 3]),
        }
    }

    fn union(self, other: Self) -> Self {
        Self { min: min_v3(self.min, other.min), max: max_v3(self.max, other.max) }
    }

    fn overlaps(&self, other: &Self) -> bool {
        (0..3).all(|i| self.min[i] <= other.max[i] && other.min[i] <= self.max[i])
    }

    fn centroid(&self) -> Vec3 {
        scale(add(self.min, self.max), 0.5)
    }
}

#[derive(Clone, Debug)]
struct BvhNode {
    bounds: Aabb,
    /// Leaf: triangle indices. Inner: empty, children set.
    triangles: Vec<usize>,
    left: Option<usize>,
    right: Option<usize>,
}

/// Triangle BVH (`BVHTree`): built from vertex positions + triangle
/// indices, updatable in place, queried for overlaps against another
/// tree or itself.
#[derive(Clone, Debug)]
pub struct BvhTree {
    nodes: Vec<BvhNode>,
    tri_bounds: Vec<Aabb>,
    epsilon: f32,
}

impl BvhTree {
    pub fn build(positions: &[Vec3], vert_tris: &[[usize; 3]], epsilon: f32) -> Self {
        let tri_bounds = vert_tris
            .iter()
            .map(|tri| {
                Aabb::from_points(
                    &[positions[tri[0]], positions[tri[1]], positions[tri[2]]],
                    epsilon,
                )
            })
            .collect::<Vec<_>>();
        let mut tree = Self { nodes: Vec::new(), tri_bounds, epsilon };
        if !vert_tris.is_empty() {
            let indices: Vec<usize> = (0..vert_tris.len()).collect();
            tree.build_node(indices);
        }
        tree
    }

    fn build_node(&mut self, mut indices: Vec<usize>) -> usize {
        let bounds = indices
            .iter()
            .map(|&i| self.tri_bounds[i])
            .reduce(Aabb::union)
            .unwrap();
        let node_index = self.nodes.len();
        self.nodes.push(BvhNode { bounds, triangles: Vec::new(), left: None, right: None });
        if indices.len() <= 4 {
            self.nodes[node_index].triangles = indices;
            return node_index;
        }
        // Split at the median centroid along the widest axis.
        let extent = sub(bounds.max, bounds.min);
        let axis = (0..3)
            .max_by(|&a, &b| extent[a].partial_cmp(&extent[b]).unwrap())
            .unwrap();
        indices.sort_by(|&a, &b| {
            self.tri_bounds[a].centroid()[axis]
                .partial_cmp(&self.tri_bounds[b].centroid()[axis])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mid = indices.len() / 2;
        let right_indices = indices.split_off(mid);
        let left = self.build_node(indices);
        let right = self.build_node(right_indices);
        self.nodes[node_index].left = Some(left);
        self.nodes[node_index].right = Some(right);
        node_index
    }

    /// Refit after vertices moved (`bvhtree_update_from_mvert`); moving
    /// positions widen bounds to cover both poses when provided.
    pub fn update(
        &mut self,
        positions: &[Vec3],
        positions_moving: Option<&[Vec3]>,
        vert_tris: &[[usize; 3]],
    ) {
        for (i, tri) in vert_tris.iter().enumerate().take(self.tri_bounds.len()) {
            let mut bounds = Aabb::from_points(
                &[positions[tri[0]], positions[tri[1]], positions[tri[2]]],
                self.epsilon,
            );
            if let Some(moving) = positions_moving {
                bounds = bounds.union(Aabb::from_points(
                    &[moving[tri[0]], moving[tri[1]], moving[tri[2]]],
                    self.epsilon,
                ));
            }
            self.tri_bounds[i] = bounds;
        }
        // Refit bottom-up: nodes were created parent-first, so reverse
        // order visits children before parents.
        for index in (0..self.nodes.len()).rev() {
            let node = &self.nodes[index];
            let bounds = if !node.triangles.is_empty() {
                node.triangles
                    .iter()
                    .map(|&i| self.tri_bounds[i])
                    .reduce(Aabb::union)
                    .unwrap()
            } else {
                let left = self.nodes[node.left.unwrap()].bounds;
                let right = self.nodes[node.right.unwrap()].bounds;
                left.union(right)
            };
            self.nodes[index].bounds = bounds;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Overlapping triangle index pairs between two trees.
    pub fn overlap(&self, other: &BvhTree) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        if self.is_empty() || other.is_empty() {
            return pairs;
        }
        self.overlap_recursive(other, 0, 0, &mut pairs);
        pairs
    }

    fn overlap_recursive(
        &self,
        other: &BvhTree,
        a: usize,
        b: usize,
        pairs: &mut Vec<(usize, usize)>,
    ) {
        let (node_a, node_b) = (&self.nodes[a], &other.nodes[b]);
        if !node_a.bounds.overlaps(&node_b.bounds) {
            return;
        }
        if !node_a.triangles.is_empty() && !node_b.triangles.is_empty() {
            for &ta in &node_a.triangles {
                for &tb in &node_b.triangles {
                    if self.tri_bounds[ta].overlaps(&other.tri_bounds[tb]) {
                        pairs.push((ta, tb));
                    }
                }
            }
            return;
        }
        // Descend the larger node.
        let vol = |n: &BvhNode| {
            let e = sub(n.bounds.max, n.bounds.min);
            e[0] * e[1] * e[2]
        };
        if node_b.triangles.is_empty() && (node_a.triangles.is_empty() && vol(node_b) > vol(node_a) || !node_a.triangles.is_empty()) {
            self.overlap_recursive(other, a, node_b.left.unwrap(), pairs);
            self.overlap_recursive(other, a, node_b.right.unwrap(), pairs);
        } else {
            self.overlap_recursive(other, node_a.left.unwrap(), b, pairs);
            self.overlap_recursive(other, node_a.right.unwrap(), b, pairs);
        }
    }

    /// Overlapping pairs within one tree (self-collision broad phase),
    /// each unordered pair once, excluding identical triangles.
    pub fn overlap_self(&self) -> Vec<(usize, usize)> {
        let mut pairs: Vec<(usize, usize)> = self
            .overlap(self)
            .into_iter()
            .filter(|&(a, b)| a < b)
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }
}

/* ------------------------------------------------------------------ */
/* Closest-point queries                                               */
/* ------------------------------------------------------------------ */

/// Barycentric coordinates of `p` projected on triangle `abc`
/// (`collision_compute_barycentric`).
pub fn compute_barycentric(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    let (v0, v1, v2) = (sub(b, a), sub(c, a), sub(p, a));
    let (d00, d01, d11) = (dot(v0, v0), dot(v0, v1), dot(v1, v1));
    let (d20, d21) = (dot(v2, v0), dot(v2, v1));
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < f32::EPSILON {
        return [1.0, 0.0, 0.0];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

pub fn interpolate_on_triangle(weights: [f32; 3], a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    add(add(scale(a, weights[0]), scale(b, weights[1])), scale(c, weights[2]))
}

/// Closest point on triangle `abc` to `p`, with barycentric weights.
pub fn closest_point_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
    let weights = compute_barycentric(p, a, b, c);
    if weights.iter().all(|&w| w >= 0.0) {
        return (interpolate_on_triangle(weights, a, b, c), weights);
    }
    // Outside: closest point lies on an edge.
    let mut best: Option<(f32, Vec3, [f32; 3])> = None;
    let verts = [a, b, c];
    for i in 0..3 {
        let (e0, e1) = (verts[i], verts[next_ind(i)]);
        let edge = sub(e1, e0);
        let t = if length_sq(edge) > 0.0 {
            (dot(sub(p, e0), edge) / length_sq(edge)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let point = interp(e0, e1, t);
        let dist_sq = length_sq(sub(p, point));
        let mut w = [0.0; 3];
        w[i] = 1.0 - t;
        w[next_ind(i)] = t;
        if best.as_ref().is_none_or(|(d, _, _)| dist_sq < *d) {
            best = Some((dist_sq, point, w));
        }
    }
    let (_, point, w) = best.unwrap();
    (point, w)
}

/// Closest points between segment `p1q1` and triangle `abc`; returns
/// (distance, point on segment, point on triangle, triangle weights).
/// Mirrors `compute_collision_point_edge_tri`.
pub fn collision_point_edge_tri(
    p1: Vec3,
    q1: Vec3,
    a: Vec3,
    b: Vec3,
    c: Vec3,
) -> (f32, Vec3, Vec3, [f32; 3]) {
    // Sample the segment finely, then refine around the best sample;
    // robust for the near-contact cases collision response cares about.
    let mut best_t = 0.0f32;
    let mut best = (f32::INFINITY, p1, a, [1.0, 0.0, 0.0]);
    let evaluate = |t: f32, best: &mut (f32, Vec3, Vec3, [f32; 3]), best_t: &mut f32| {
        let point = interp(p1, q1, t);
        let (tri_point, weights) = closest_point_on_triangle(point, a, b, c);
        let dist = length(sub(point, tri_point));
        if dist < best.0 {
            *best = (dist, point, tri_point, weights);
            *best_t = t;
        }
    };
    for i in 0..=16 {
        evaluate(i as f32 / 16.0, &mut best, &mut best_t);
    }
    let mut step = 1.0 / 16.0;
    for _ in 0..24 {
        step *= 0.5;
        for t in [best_t - step, best_t + step] {
            if (0.0..=1.0).contains(&t) {
                evaluate(t, &mut best, &mut best_t);
            }
        }
    }
    best
}

/// Closest points between two triangles (`compute_collision_point_tri_tri`):
/// the minimum over the six edge/triangle queries.
pub fn collision_point_tri_tri(
    a: [Vec3; 3],
    b: [Vec3; 3],
) -> (f32, Vec3, Vec3, [f32; 3], [f32; 3]) {
    let mut best = (f32::INFINITY, a[0], b[0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    for i in 0..3 {
        let (dist, on_edge, on_tri, w) =
            collision_point_edge_tri(a[i], a[next_ind(i)], b[0], b[1], b[2]);
        if dist < best.0 {
            // Weights of the edge point within triangle a.
            let edge = sub(a[next_ind(i)], a[i]);
            let t = if length_sq(edge) > 0.0 {
                (dot(sub(on_edge, a[i]), edge) / length_sq(edge)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut wa = [0.0; 3];
            wa[i] = 1.0 - t;
            wa[next_ind(i)] = t;
            best = (dist, on_edge, on_tri, wa, w);
        }
        let (dist, on_edge, on_tri, w) =
            collision_point_edge_tri(b[i], b[next_ind(i)], a[0], a[1], a[2]);
        if dist < best.0 {
            let edge = sub(b[next_ind(i)], b[i]);
            let t = if length_sq(edge) > 0.0 {
                (dot(sub(on_edge, b[i]), edge) / length_sq(edge)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut wb = [0.0; 3];
            wb[i] = 1.0 - t;
            wb[next_ind(i)] = t;
            best = (dist, on_tri, on_edge, w, wb);
        }
    }
    best
}

pub fn triangle_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    normalize(cross(sub(b, a), sub(c, a)))
}

/* ------------------------------------------------------------------ */
/* Cloth collision                                                     */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default)]
pub struct ClothVertex {
    pub position: Vec3,
    pub velocity: Vec3,
    pub mass: f32,
}

#[derive(Clone, Debug)]
pub struct Cloth {
    pub vertices: Vec<ClothVertex>,
    pub triangles: Vec<[usize; 3]>,
    pub self_collision: bool,
    pub collision_quality: i32,
    /// Minimum distance kept from colliders.
    pub distance_min: f32,
    pub friction: f32,
}

impl Cloth {
    pub fn positions(&self) -> Vec<Vec3> {
        self.vertices.iter().map(|v| v.position).collect()
    }

    pub fn bvh(&self, epsilon: f32) -> BvhTree {
        BvhTree::build(&self.positions(), &self.triangles, epsilon)
    }
}

#[derive(Clone, Debug)]
pub struct Collider {
    pub positions: Vec<Vec3>,
    pub positions_new: Vec<Vec3>,
    pub triangles: Vec<[usize; 3]>,
    pub is_static: bool,
    pub distance_min: f32,
    pub friction: f32,
    // Interpolated pose for the current sub-step.
    pub current_x: Vec<Vec3>,
    pub current_xnew: Vec<Vec3>,
    pub current_v: Vec<Vec3>,
    pub bvh: Option<BvhTree>,
}

impl Collider {
    pub fn new(positions: Vec<Vec3>, triangles: Vec<[usize; 3]>) -> Self {
        let n = positions.len();
        Self {
            positions_new: positions.clone(),
            current_x: positions.clone(),
            current_xnew: positions.clone(),
            current_v: vec![[0.0; 3]; n],
            positions,
            triangles,
            is_static: false,
            distance_min: 0.0,
            friction: 0.0,
            bvh: None,
        }
    }

    /// Interpolate the collider pose between steps and refit its BVH
    /// (`collision_move_object`).
    pub fn move_object(&mut self, step: f32, prev_step: f32, moving_bvh: bool) {
        if self.is_static {
            self.current_v.iter_mut().for_each(|v| *v = [0.0; 3]);
            return;
        }
        for i in 0..self.positions.len() {
            self.current_x[i] = interp(self.positions[i], self.positions_new[i], prev_step);
            self.current_xnew[i] = interp(self.positions[i], self.positions_new[i], step);
            self.current_v[i] = sub(self.current_xnew[i], self.current_x[i]);
        }
        match &mut self.bvh {
            Some(tree) => tree.update(
                &self.current_xnew.clone(),
                moving_bvh.then(|| self.current_x.clone()).as_deref(),
                &self.triangles.clone(),
            ),
            None => {
                self.bvh = Some(BvhTree::build(
                    &self.current_xnew,
                    &self.triangles,
                    self.distance_min,
                ));
            }
        }
    }

    /// Velocity of the collider surface at a triangle point.
    pub fn velocity_at(&self, tri: usize, weights: [f32; 3]) -> Vec3 {
        let indices = self.triangles[tri];
        interpolate_on_triangle(
            weights,
            self.current_v[indices[0]],
            self.current_v[indices[1]],
            self.current_v[indices[2]],
        )
    }
}

/// Impulse for one cloth vertex against a contact normal: cancels the
/// approaching normal velocity (clamped) and applies friction.
pub fn collision_impulse_vert(
    velocity: Vec3,
    collider_velocity: Vec3,
    normal: Vec3,
    friction: f32,
    clamp_sq: f32,
) -> Vec3 {
    let relative = sub(velocity, collider_velocity);
    let normal_speed = dot(relative, normal);
    let mut impulse = [0.0; 3];
    if normal_speed < 0.0 {
        impulse = add(impulse, scale(normal, -normal_speed));
    }
    // Friction opposes tangential relative motion.
    let tangent = sub(relative, scale(normal, normal_speed));
    impulse = add(impulse, scale(tangent, -friction.clamp(0.0, 1.0)));
    if length_sq(impulse) > clamp_sq && clamp_sq > 0.0 {
        impulse = scale(normalize(impulse), clamp_sq.sqrt());
    }
    impulse
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CollisionStats {
    pub pairs_checked: usize,
    pub contacts: usize,
}

/// Resolve cloth vertices against one collider (`cloth_collision_response_static`
/// + broad phase). Returns contact statistics.
pub fn cloth_collide_with_collider(cloth: &mut Cloth, collider: &Collider) -> CollisionStats {
    let mut stats = CollisionStats::default();
    let Some(collider_bvh) = &collider.bvh else {
        return stats;
    };
    let cloth_bvh = cloth.bvh(cloth.distance_min + collider.distance_min);
    let pairs = cloth_bvh.overlap(collider_bvh);
    stats.pairs_checked = pairs.len();
    let min_dist = cloth.distance_min + collider.distance_min;
    let mut touched: Vec<bool> = vec![false; cloth.vertices.len()];
    for (cloth_tri, collider_tri) in pairs {
        let c_indices = collider.triangles[collider_tri];
        let tri = [
            collider.current_xnew[c_indices[0]],
            collider.current_xnew[c_indices[1]],
            collider.current_xnew[c_indices[2]],
        ];
        let normal = triangle_normal(tri[0], tri[1], tri[2]);
        for &vertex_index in &cloth.triangles[cloth_tri] {
            if touched[vertex_index] {
                continue;
            }
            let vertex = &mut cloth.vertices[vertex_index];
            let (closest, weights) =
                closest_point_on_triangle(vertex.position, tri[0], tri[1], tri[2]);
            let delta = sub(vertex.position, closest);
            let dist = length(delta);
            // Signed side test so vertices behind the surface also push out.
            let signed = dot(delta, normal);
            if dist < min_dist || signed < 0.0 && dist < min_dist * 2.0 {
                let push_dir = if signed >= 0.0 { normal } else { scale(normal, -1.0) };
                let target = add(closest, scale(push_dir, min_dist));
                vertex.position = target;
                let collider_v = collider.velocity_at(collider_tri, weights);
                let impulse = collision_impulse_vert(
                    vertex.velocity,
                    collider_v,
                    push_dir,
                    cloth.friction.max(collider.friction),
                    f32::INFINITY,
                );
                vertex.velocity = add(vertex.velocity, impulse);
                touched[vertex_index] = true;
                stats.contacts += 1;
            }
        }
    }
    stats
}

/// Self-collision response: push apart vertices of non-adjacent cloth
/// triangles that come closer than `distance_min`.
pub fn cloth_self_collide(cloth: &mut Cloth) -> CollisionStats {
    let mut stats = CollisionStats::default();
    if !cloth.self_collision {
        return stats;
    }
    let bvh = cloth.bvh(cloth.distance_min);
    let pairs = bvh.overlap_self();
    stats.pairs_checked = pairs.len();
    let min_dist = cloth.distance_min;
    for (ta, tb) in pairs {
        let (ia, ib) = (cloth.triangles[ta], cloth.triangles[tb]);
        if ia.iter().any(|v| ib.contains(v)) {
            continue; // adjacent triangles share vertices
        }
        let tri_a = [
            cloth.vertices[ia[0]].position,
            cloth.vertices[ia[1]].position,
            cloth.vertices[ia[2]].position,
        ];
        let tri_b = [
            cloth.vertices[ib[0]].position,
            cloth.vertices[ib[1]].position,
            cloth.vertices[ib[2]].position,
        ];
        let (dist, point_a, point_b, wa, wb) = collision_point_tri_tri(tri_a, tri_b);
        if dist >= min_dist {
            continue;
        }
        let direction = if dist > f32::EPSILON {
            scale(sub(point_a, point_b), 1.0 / dist)
        } else {
            triangle_normal(tri_a[0], tri_a[1], tri_a[2])
        };
        let push = scale(direction, (min_dist - dist) / 2.0);
        for i in 0..3 {
            cloth.vertices[ia[i]].position =
                add(cloth.vertices[ia[i]].position, scale(push, wa[i] * 3.0));
            cloth.vertices[ib[i]].position =
                sub(cloth.vertices[ib[i]].position, scale(push, wb[i] * 3.0));
        }
        stats.contacts += 1;
    }
    stats
}

/// Hair points collide like cloth vertices against a collider.
pub fn hair_collide(points: &mut [Vec3], velocities: &mut [Vec3], collider: &Collider, min_dist: f32) -> usize {
    let mut contacts = 0;
    let Some(bvh) = &collider.bvh else { return 0 };
    // Broad phase per point via a degenerate triangle BVH is overkill;
    // test against triangles whose bounds contain the point.
    let _ = bvh;
    for (point, velocity) in points.iter_mut().zip(velocities.iter_mut()) {
        for (tri_index, indices) in collider.triangles.iter().enumerate() {
            let tri = [
                collider.current_xnew[indices[0]],
                collider.current_xnew[indices[1]],
                collider.current_xnew[indices[2]],
            ];
            let (closest, weights) = closest_point_on_triangle(*point, tri[0], tri[1], tri[2]);
            let delta = sub(*point, closest);
            if length(delta) < min_dist {
                let normal = triangle_normal(tri[0], tri[1], tri[2]);
                let dir = if dot(delta, normal) >= 0.0 { normal } else { scale(normal, -1.0) };
                *point = add(closest, scale(dir, min_dist));
                let collider_v = collider.velocity_at(tri_index, weights);
                *velocity = add(
                    *velocity,
                    collision_impulse_vert(*velocity, collider_v, dir, collider.friction, f32::INFINITY),
                );
                contacts += 1;
                break;
            }
        }
    }
    contacts
}

/* ------------------------------------------------------------------ */
/* Relations and collider cache                                        */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug)]
pub struct SceneObject {
    pub id: u64,
    pub has_cloth: bool,
    pub has_collision: bool,
    pub collision_enabled: bool,
    pub in_same_collection_as_cloth: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollisionRelation {
    pub cloth_object: u64,
    pub collider_object: u64,
}

/// Pair every cloth object with every enabled collider
/// (`BKE_collision_relations_create`).
pub fn collision_relations_create(objects: &[SceneObject]) -> Vec<CollisionRelation> {
    let mut relations = Vec::new();
    for cloth in objects.iter().filter(|o| o.has_cloth) {
        for collider in objects
            .iter()
            .filter(|o| o.has_collision && o.collision_enabled && o.id != cloth.id)
        {
            relations.push(CollisionRelation {
                cloth_object: cloth.id,
                collider_object: collider.id,
            });
        }
    }
    relations
}

/// Objects that can collide with anything (`BKE_collision_objects_create`).
pub fn collision_objects_create(objects: &[SceneObject]) -> Vec<u64> {
    objects
        .iter()
        .filter(|o| o.has_collision && o.collision_enabled)
        .map(|o| o.id)
        .collect()
}

#[derive(Clone, Debug)]
pub struct ColliderCacheEntry {
    pub object: u64,
    pub collider: Collider,
}

/// Build the collider cache for all enabled collision objects; the
/// caller supplies each object's mesh.
pub fn collider_cache_create(
    objects: &[SceneObject],
    meshes: &[(u64, Vec<Vec3>, Vec<[usize; 3]>)],
) -> Vec<ColliderCacheEntry> {
    let enabled: Vec<u64> = collision_objects_create(objects);
    meshes
        .iter()
        .filter(|(id, _, _)| enabled.contains(id))
        .map(|(id, positions, triangles)| {
            let mut collider = Collider::new(positions.clone(), triangles.clone());
            collider.move_object(1.0, 0.0, false);
            ColliderCacheEntry { object: *id, collider }
        })
        .collect()
}

/// Full collision step (`cloth_bvh_collision`): object collisions for
/// each collider, then self-collision; returns total contacts.
pub fn cloth_bvh_collision(cloth: &mut Cloth, colliders: &mut [Collider]) -> CollisionStats {
    let mut total = CollisionStats::default();
    for collider in colliders.iter_mut() {
        if collider.bvh.is_none() {
            collider.move_object(1.0, 0.0, false);
        }
        let stats = cloth_collide_with_collider(cloth, collider);
        total.pairs_checked += stats.pairs_checked;
        total.contacts += stats.contacts;
    }
    let self_stats = cloth_self_collide(cloth);
    total.pairs_checked += self_stats.pairs_checked;
    total.contacts += self_stats.contacts;
    total
}

/// Collider surface velocity at a barycentric point, averaged over the
/// step (`collision_get_collider_velocity`).
pub fn collision_get_collider_velocity(
    collider: &Collider,
    tri: usize,
    weights: [f32; 3],
    time_step: f32,
) -> Vec3 {
    let displacement = collider.velocity_at(tri, weights);
    if time_step > 0.0 {
        scale(displacement, 1.0 / time_step)
    } else {
        displacement
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(z: f32) -> (Vec<Vec3>, Vec<[usize; 3]>) {
        (
            vec![[-1.0, -1.0, z], [1.0, -1.0, z], [1.0, 1.0, z], [-1.0, 1.0, z]],
            vec![[0, 1, 2], [0, 2, 3]],
        )
    }

    #[test]
    fn bvh_overlap_and_update() {
        let (pos_a, tris) = quad(0.0);
        let (pos_b, _) = quad(0.1);
        let (pos_far, _) = quad(10.0);
        let a = BvhTree::build(&pos_a, &tris, 0.05);
        let b = BvhTree::build(&pos_b, &tris, 0.05);
        let far = BvhTree::build(&pos_far, &tris, 0.05);
        assert!(!a.overlap(&b).is_empty());
        assert!(a.overlap(&far).is_empty());
        let mut moved = BvhTree::build(&pos_far, &tris, 0.05);
        moved.update(&pos_b, None, &tris);
        assert!(!a.overlap(&moved).is_empty());
        assert_eq!(next_ind(2), 0);
    }

    #[test]
    fn closest_points() {
        let (point, w) = closest_point_on_triangle(
            [0.25, 0.25, 1.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        assert_eq!(point, [0.25, 0.25, 0.0]);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        let (dist, _, _, _) = collision_point_edge_tri(
            [0.25, 0.25, 1.0],
            [0.25, 0.25, 2.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        assert!((dist - 1.0).abs() < 1e-4);
        let tri = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let tri2 = [[0.0, 0.0, 0.5], [1.0, 0.0, 0.5], [0.0, 1.0, 0.5]];
        let (dist, ..) = collision_point_tri_tri(tri, tri2);
        assert!((dist - 0.5).abs() < 1e-4);
    }

    #[test]
    fn cloth_pushed_out_of_collider() {
        let (floor_pos, floor_tris) = quad(0.0);
        let mut collider = Collider::new(floor_pos, floor_tris);
        collider.is_static = true;
        collider.move_object(1.0, 0.0, false);
        collider.bvh = Some(BvhTree::build(&collider.current_xnew, &collider.triangles, 0.01));
        let (cloth_pos, cloth_tris) = quad(0.001);
        let mut cloth = Cloth {
            vertices: cloth_pos
                .iter()
                .map(|&position| ClothVertex { position, velocity: [0.0, 0.0, -1.0], mass: 1.0 })
                .collect(),
            triangles: cloth_tris,
            self_collision: false,
            collision_quality: 1,
            distance_min: 0.01,
            friction: 0.0,
        };
        let stats = cloth_bvh_collision(&mut cloth, std::slice::from_mut(&mut collider));
        assert!(stats.contacts > 0);
        assert!(cloth.vertices.iter().all(|v| v.position[2] >= 0.009));
        assert!(cloth.vertices.iter().all(|v| v.velocity[2] >= -0.001));
    }

    #[test]
    fn collider_motion_and_relations() {
        let (pos, tris) = quad(0.0);
        let mut collider = Collider::new(pos.clone(), tris);
        collider.positions_new = pos.iter().map(|p| add(*p, [0.0, 0.0, 1.0])).collect();
        collider.move_object(1.0, 0.5, true);
        assert!((collider.current_x[0][2] - 0.5).abs() < 1e-6);
        assert!((collider.current_v[0][2] - 0.5).abs() < 1e-6);
        let vel = collision_get_collider_velocity(&collider, 0, [1.0, 0.0, 0.0], 0.5);
        assert!((vel[2] - 1.0).abs() < 1e-6);

        let objects = vec![
            SceneObject { id: 1, has_cloth: true, has_collision: false, collision_enabled: false, in_same_collection_as_cloth: true },
            SceneObject { id: 2, has_cloth: false, has_collision: true, collision_enabled: true, in_same_collection_as_cloth: true },
            SceneObject { id: 3, has_cloth: false, has_collision: true, collision_enabled: false, in_same_collection_as_cloth: true },
        ];
        assert_eq!(collision_relations_create(&objects).len(), 1);
        assert_eq!(collision_objects_create(&objects), vec![2]);
    }
}
