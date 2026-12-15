//! Sampling mesh surface data at barycentric locations: attribute
//! interpolation on point/corner/face domains, random surface points in
//! a sphere or projected through a view, and nearest-corner lookup.
//! Ray casts and nearest searches are brute force over corner triangles
//! in this self-contained version (upstream uses a BVH tree).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_sample.cc";
pub const ORIGINAL_LINES: usize = 476;
pub const STATUS: &str = "written-partial: GeometrySet/mf field-function wrappers (NearestCornerFromPositionFn, BaryWeightSampleFn signatures, hashing, field evaluation) modeled as plain structs over owned mesh data; BVH replaced by brute-force triangle search";

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        scale(v, 1.0 / len)
    }
}
fn dist_sq(a: Vec3, b: Vec3) -> f32 {
    dot(sub(a, b), sub(a, b))
}

/// Values that can be barycentrically mixed.
pub trait Mixable: Copy {
    fn mix3(weights: Vec3, a: Self, b: Self, c: Self) -> Self;
}
impl Mixable for f32 {
    fn mix3(w: Vec3, a: Self, b: Self, c: Self) -> Self {
        w[0] * a + w[1] * b + w[2] * c
    }
}
impl Mixable for [f32; 2] {
    fn mix3(w: Vec3, a: Self, b: Self, c: Self) -> Self {
        [
            w[0] * a[0] + w[1] * b[0] + w[2] * c[0],
            w[0] * a[1] + w[1] * b[1] + w[2] * c[1],
        ]
    }
}
impl Mixable for Vec3 {
    fn mix3(w: Vec3, a: Self, b: Self, c: Self) -> Self {
        add(add(scale(a, w[0]), scale(b, w[1])), scale(c, w[2]))
    }
}
impl Mixable for [f32; 4] {
    fn mix3(w: Vec3, a: Self, b: Self, c: Self) -> Self {
        let mut out = [0.0; 4];
        for i in 0..4 {
            out[i] = w[0] * a[i] + w[1] * b[i] + w[2] * c[i];
        }
        out
    }
}
impl Mixable for bool {
    fn mix3(w: Vec3, a: Self, b: Self, c: Self) -> Self {
        // Boolean attributes take the dominant corner's value.
        if w[0] >= w[1] && w[0] >= w[2] {
            a
        } else if w[1] >= w[2] {
            b
        } else {
            c
        }
    }
}
impl Mixable for i32 {
    fn mix3(w: Vec3, a: Self, b: Self, c: Self) -> Self {
        if w[0] >= w[1] && w[0] >= w[2] {
            a
        } else if w[1] >= w[2] {
            b
        } else {
            c
        }
    }
}

/// Deterministic RNG (xorshift64*) standing in for the upstream
/// RandomNumberGenerator interface used here.
#[derive(Clone, Debug)]
pub struct RandomNumberGenerator {
    state: u64,
}

impl RandomNumberGenerator {
    pub fn new(seed: u64) -> Self {
        RandomNumberGenerator {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn get_float(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Round to an integer, keeping the fractional part as probability.
    pub fn round_probabilistic(&mut self, value: f32) -> i32 {
        let floor = value.floor();
        if self.get_float() < value - floor {
            floor as i32 + 1
        } else {
            floor as i32
        }
    }
    pub fn get_barycentric_coordinates(&mut self) -> Vec3 {
        let r1 = self.get_float().sqrt();
        let r2 = self.get_float();
        [1.0 - r1, r1 * (1.0 - r2), r1 * r2]
    }
}

/// Local mesh view used by the sampling entry points.
#[derive(Clone, Debug, Default)]
pub struct SampleMesh {
    pub positions: Vec<Vec3>,
    pub corner_verts: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    pub tri_faces: Vec<i32>,
}

impl SampleMesh {
    pub fn tri_positions(&self, tri: [i32; 3]) -> [Vec3; 3] {
        [
            self.positions[self.corner_verts[tri[0] as usize] as usize],
            self.positions[self.corner_verts[tri[1] as usize] as usize],
            self.positions[self.corner_verts[tri[2] as usize] as usize],
        ]
    }
}

pub fn sample_point_attribute<T: Mixable>(
    corner_verts: &[i32],
    corner_tris: &[[i32; 3]],
    tri_indices: &[i32],
    bary_coords: &[Vec3],
    src: &[T],
    mask: &[usize],
    dst: &mut [T],
) {
    for &i in mask {
        let tri = corner_tris[tri_indices[i] as usize];
        dst[i] = T::mix3(
            bary_coords[i],
            src[corner_verts[tri[0] as usize] as usize],
            src[corner_verts[tri[1] as usize] as usize],
            src[corner_verts[tri[2] as usize] as usize],
        );
    }
}

pub fn sample_point_normals(
    corner_verts: &[i32],
    corner_tris: &[[i32; 3]],
    tri_indices: &[i32],
    bary_coords: &[Vec3],
    src: &[Vec3],
    mask: &[usize],
    dst: &mut [Vec3],
) {
    sample_point_attribute(corner_verts, corner_tris, tri_indices, bary_coords, src, mask, dst);
    for &i in mask {
        dst[i] = normalize(dst[i]);
    }
}

pub fn sample_corner_attribute_with_bary_coords<T: Mixable>(
    bary: Vec3,
    tri: [i32; 3],
    src: &[T],
) -> T {
    T::mix3(
        bary,
        src[tri[0] as usize],
        src[tri[1] as usize],
        src[tri[2] as usize],
    )
}

pub fn sample_corner_attribute<T: Mixable>(
    corner_tris: &[[i32; 3]],
    tri_indices: &[i32],
    bary_coords: &[Vec3],
    src: &[T],
    mask: &[usize],
    dst: &mut [T],
) {
    for &i in mask {
        dst[i] = sample_corner_attribute_with_bary_coords(
            bary_coords[i],
            corner_tris[tri_indices[i] as usize],
            src,
        );
    }
}

pub fn sample_corner_normals(
    corner_tris: &[[i32; 3]],
    tri_indices: &[i32],
    bary_coords: &[Vec3],
    src: &[Vec3],
    mask: &[usize],
    dst: &mut [Vec3],
) {
    sample_corner_attribute(corner_tris, tri_indices, bary_coords, src, mask, dst);
    for &i in mask {
        dst[i] = normalize(dst[i]);
    }
}

pub fn sample_face_attribute<T: Copy>(
    tri_faces: &[i32],
    tri_indices: &[i32],
    src: &[T],
    mask: &[usize],
    dst: &mut [T],
) {
    for &i in mask {
        dst[i] = src[tri_faces[tri_indices[i] as usize] as usize];
    }
}

/// Nearest corner of the sampled triangle to each sample position.
/// With `check_indices`, a -1 triangle index yields -1.
pub fn sample_nearest_corner(
    positions: &[Vec3],
    corner_verts: &[i32],
    corner_tris: &[[i32; 3]],
    tri_indices: &[i32],
    sample_positions: &[Vec3],
    mask: &[usize],
    check_indices: bool,
    nearest_corner: &mut [i32],
) {
    for &i in mask {
        if check_indices && tri_indices[i] == -1 {
            nearest_corner[i] = -1;
            continue;
        }
        let tri = corner_tris[tri_indices[i] as usize];
        let mut best = 0usize;
        let mut best_dist = f32::MAX;
        for (k, &corner) in tri.iter().enumerate() {
            let d = dist_sq(
                sample_positions[i],
                positions[corner_verts[corner as usize] as usize],
            );
            if d < best_dist {
                best_dist = d;
                best = k;
            }
        }
        nearest_corner[i] = tri[best];
    }
}

/// Barycentric weights of a point projected onto a triangle.
pub fn interp_weights_tri(v0: Vec3, v1: Vec3, v2: Vec3, p: Vec3) -> Vec3 {
    let e0 = sub(v1, v0);
    let e1 = sub(v2, v0);
    let e2 = sub(p, v0);
    let d00 = dot(e0, e0);
    let d01 = dot(e0, e1);
    let d11 = dot(e1, e1);
    let d20 = dot(e2, e0);
    let d21 = dot(e2, e1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-20 {
        return [1.0, 0.0, 0.0];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

pub fn compute_bary_coord_in_triangle(
    positions: &[Vec3],
    corner_verts: &[i32],
    tri: [i32; 3],
    position: Vec3,
) -> Vec3 {
    interp_weights_tri(
        positions[corner_verts[tri[0] as usize] as usize],
        positions[corner_verts[tri[1] as usize] as usize],
        positions[corner_verts[tri[2] as usize] as usize],
        position,
    )
}

fn area_tri(v0: Vec3, v1: Vec3, v2: Vec3) -> f32 {
    let cr = cross(sub(v1, v0), sub(v2, v0));
    0.5 * dot(cr, cr).sqrt()
}

fn point_in_tri_prism(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> bool {
    let bary = interp_weights_tri(v0, v1, v2, p);
    bary[0] >= -1e-6 && bary[1] >= -1e-6 && bary[2] >= -1e-6
}

/// Random points on the given triangles within a sphere around
/// `sample_pos`, at roughly `approximate_density` points per unit area.
/// Appends to the output vectors; returns how many were added.
#[allow(clippy::too_many_arguments)]
pub fn sample_surface_points_spherical(
    rng: &mut RandomNumberGenerator,
    mesh: &SampleMesh,
    tris_to_sample: &[i32],
    sample_pos: Vec3,
    sample_radius: f32,
    approximate_density: f32,
    bary_coords: &mut Vec<Vec3>,
    tri_indices: &mut Vec<i32>,
    positions_out: &mut Vec<Vec3>,
) -> usize {
    let radius_sq = sample_radius * sample_radius;
    let area_threshold = std::f32::consts::PI * radius_sq;
    let old_num = bary_coords.len();
    for &tri_index in tris_to_sample {
        let [v0, v1, v2] = mesh.tri_positions(mesh.corner_tris[tri_index as usize]);
        let tri_area = area_tri(v0, v1, v2);
        if tri_area < area_threshold {
            let amount = rng.round_probabilistic(approximate_density * tri_area);
            for _ in 0..amount.max(0) {
                let bary = rng.get_barycentric_coordinates();
                let point = Vec3::mix3(bary, v0, v1, v2);
                if dist_sq(point, sample_pos) > radius_sq {
                    continue;
                }
                bary_coords.push(bary);
                tri_indices.push(tri_index);
                positions_out.push(point);
            }
        } else {
            let normal = normalize(cross(sub(v1, v0), sub(v2, v0)));
            // Project the sample center onto the triangle plane.
            let proj = sub(sample_pos, scale(normal, dot(sub(sample_pos, v0), normal)));
            let proj_dist_sq = dist_sq(proj, sample_pos);
            let factor_sq = 1.0 - (proj_dist_sq / radius_sq).min(1.0);
            let radius_proj_sq = radius_sq * factor_sq;
            let radius_proj = radius_proj_sq.sqrt();
            let circle_area = std::f32::consts::PI * radius_proj_sq;
            let amount = rng.round_probabilistic(approximate_density * circle_area);
            let axis1 = scale(normalize(sub(v1, v0)), radius_proj);
            let axis2 = scale(
                normalize(cross(axis1, cross(axis1, sub(v2, v0)))),
                radius_proj,
            );
            for _ in 0..amount.max(0) {
                let r = rng.get_float().sqrt();
                let angle = rng.get_float() * 2.0 * std::f32::consts::PI;
                let point = add(
                    proj,
                    add(scale(axis1, r * angle.cos()), scale(axis2, r * angle.sin())),
                );
                if !point_in_tri_prism(point, v0, v1, v2) {
                    continue;
                }
                bary_coords.push(interp_weights_tri(v0, v1, v2, point));
                tri_indices.push(tri_index);
                positions_out.push(point);
            }
        }
    }
    bary_coords.len() - old_num
}

/// Ray/triangle intersection (Möller–Trumbore). Returns (distance, bary).
pub fn ray_tri_intersect(
    origin: Vec3,
    direction: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
) -> Option<(f32, Vec3)> {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let pvec = cross(direction, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = sub(origin, v0);
    let u = dot(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, e1);
    let v = dot(direction, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, qvec) * inv_det;
    if t < 0.0 {
        return None;
    }
    Some((t, [1.0 - u - v, u, v]))
}

/// Random projected samples: jitter points in a disc in region space,
/// turn each into a ray via the callback, keep the closest hit.
#[allow(clippy::too_many_arguments)]
pub fn sample_surface_points_projected<F>(
    rng: &mut RandomNumberGenerator,
    mesh: &SampleMesh,
    sample_pos_re: [f32; 2],
    sample_radius_re: f32,
    region_position_to_ray: F,
    front_face_only: bool,
    tries_num: usize,
    max_points: usize,
    bary_coords: &mut Vec<Vec3>,
    tri_indices: &mut Vec<i32>,
    positions_out: &mut Vec<Vec3>,
) -> usize
where
    F: Fn([f32; 2]) -> (Vec3, Vec3),
{
    let mut point_count = 0usize;
    for _ in 0..tries_num {
        if point_count == max_points {
            break;
        }
        let r = sample_radius_re * rng.get_float().sqrt();
        let angle = rng.get_float() * 2.0 * std::f32::consts::PI;
        let pos_re = [
            sample_pos_re[0] + r * angle.cos(),
            sample_pos_re[1] + r * angle.sin(),
        ];
        let (ray_start, ray_end) = region_position_to_ray(pos_re);
        let direction = normalize(sub(ray_end, ray_start));
        let mut best: Option<(f32, i32, Vec3)> = None;
        for (tri_i, &tri) in mesh.corner_tris.iter().enumerate() {
            let [v0, v1, v2] = mesh.tri_positions(tri);
            if let Some((dist, _)) = ray_tri_intersect(ray_start, direction, v0, v1, v2) {
                if best.map(|(d, _, _)| dist < d).unwrap_or(true) {
                    let normal = normalize(cross(sub(v1, v0), sub(v2, v0)));
                    best = Some((dist, tri_i as i32, normal));
                }
            }
        }
        let Some((dist, tri_index, normal)) = best else {
            continue;
        };
        if front_face_only && dot(direction, normal) >= 0.0 {
            continue;
        }
        let pos = add(ray_start, scale(direction, dist));
        let bary = compute_bary_coord_in_triangle(
            &mesh.positions,
            &mesh.corner_verts,
            mesh.corner_tris[tri_index as usize],
            pos,
        );
        positions_out.push(pos);
        bary_coords.push(bary);
        tri_indices.push(tri_index);
        point_count += 1;
    }
    point_count
}

/* Field-function stand-ins ------------------------------------------ */

#[derive(Clone, Debug, Default)]
pub struct NearestCornerFromPositionFn {
    pub mesh: SampleMesh,
}

impl NearestCornerFromPositionFn {
    pub fn new(mesh: SampleMesh) -> Self {
        NearestCornerFromPositionFn { mesh }
    }
    pub fn call(
        &self,
        mask: &[usize],
        sample_positions: &[Vec3],
        triangle_indices: &[i32],
        nearest_corner: &mut [i32],
    ) {
        sample_nearest_corner(
            &self.mesh.positions,
            &self.mesh.corner_verts,
            &self.mesh.corner_tris,
            triangle_indices,
            sample_positions,
            mask,
            true,
            nearest_corner,
        );
    }
    /// Identity hash: upstream hashes the source mesh pointer.
    pub fn hash_unique(&self) -> u64 {
        self.mesh.positions.as_ptr() as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

/// Samples a source attribute by triangle index + barycentric weights.
/// Invalid (negative) triangle indices produce the default value.
#[derive(Clone, Debug)]
pub struct BaryWeightSampleFn<T: Mixable + Default> {
    pub mesh: SampleMesh,
    pub domain: AttrDomain,
    pub source_data: Vec<T>,
}

impl<T: Mixable + Default> BaryWeightSampleFn<T> {
    /// Edge-domain sources fall back to corner domain, as upstream.
    pub fn prepare(domain: AttrDomain, mesh: SampleMesh, source_data: Vec<T>) -> Self {
        let domain = if domain == AttrDomain::Edge {
            AttrDomain::Corner
        } else {
            domain
        };
        BaryWeightSampleFn { mesh, domain, source_data }
    }

    pub fn call(
        &self,
        mask: &[usize],
        triangle_indices: &[i32],
        bary_weights: &[Vec3],
        dst: &mut [T],
    ) {
        let valid: Vec<usize> = mask
            .iter()
            .copied()
            .filter(|&i| triangle_indices[i] >= 0)
            .collect();
        match self.domain {
            AttrDomain::Point => sample_point_attribute(
                &self.mesh.corner_verts,
                &self.mesh.corner_tris,
                triangle_indices,
                bary_weights,
                &self.source_data,
                &valid,
                dst,
            ),
            AttrDomain::Face => sample_face_attribute(
                &self.mesh.tri_faces,
                triangle_indices,
                &self.source_data,
                &valid,
                dst,
            ),
            _ => sample_corner_attribute(
                &self.mesh.corner_tris,
                triangle_indices,
                bary_weights,
                &self.source_data,
                &valid,
                dst,
            ),
        }
        for &i in mask {
            if triangle_indices[i] < 0 {
                dst[i] = T::default();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_mesh() -> SampleMesh {
        SampleMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            corner_verts: vec![0, 1, 2],
            corner_tris: vec![[0, 1, 2]],
            tri_faces: vec![0],
        }
    }

    #[test]
    fn barycentric_sampling_domains() {
        let mesh = tri_mesh();
        let bary = vec![[0.5, 0.25, 0.25]];
        let tris = vec![0];
        let mut dst = vec![0.0f32];
        sample_point_attribute(
            &mesh.corner_verts,
            &mesh.corner_tris,
            &tris,
            &bary,
            &[0.0, 4.0, 8.0],
            &[0],
            &mut dst,
        );
        assert_eq!(dst[0], 3.0);
        let mut face_dst = vec![0i32];
        sample_face_attribute(&mesh.tri_faces, &tris, &[7], &[0], &mut face_dst);
        assert_eq!(face_dst[0], 7);
        let coord = compute_bary_coord_in_triangle(
            &mesh.positions,
            &mesh.corner_verts,
            [0, 1, 2],
            [0.25, 0.25, 0.0],
        );
        assert!((coord[0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn nearest_corner_and_invalid() {
        let mesh = tri_mesh();
        let f = NearestCornerFromPositionFn::new(mesh);
        let mut out = vec![0; 2];
        f.call(&[0, 1], &[[0.9, 0.05, 0.0], [0.0, 0.0, 0.0]], &[0, -1], &mut out);
        assert_eq!(out, vec![1, -1]);
    }

    #[test]
    fn spherical_and_projected_sampling() {
        let mesh = tri_mesh();
        let mut rng = RandomNumberGenerator::new(42);
        let (mut bary, mut tris, mut pos) = (Vec::new(), Vec::new(), Vec::new());
        let added = sample_surface_points_spherical(
            &mut rng,
            &mesh,
            &[0],
            [0.25, 0.25, 0.0],
            10.0,
            20.0,
            &mut bary,
            &mut tris,
            &mut pos,
        );
        assert!(added > 0);
        assert_eq!(bary.len(), pos.len());

        let (mut bary, mut tris, mut pos) = (Vec::new(), Vec::new(), Vec::new());
        let count = sample_surface_points_projected(
            &mut rng,
            &mesh,
            [0.25, 0.25],
            0.1,
            |p| ([p[0], p[1], 1.0], [p[0], p[1], -1.0]),
            true,
            32,
            8,
            &mut bary,
            &mut tris,
            &mut pos,
        );
        assert!(count > 0 && count <= 8);
        assert!(pos.iter().all(|p| p[2].abs() < 1e-5));
    }
}
