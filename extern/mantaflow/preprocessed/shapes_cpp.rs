//! Rust port of `extern/mantaflow/preprocessed/shapes.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL. Analytic shapes
//! (Box, Sphere, Cylinder, Slope, NullShape) with inside tests, signed
//! distance levelsets, grid application and mesh collision.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/shapes.cpp";
pub const ORIGINAL_LINES: u32 = 1010;
pub const STATUS: &str =
    "written-partial: generateMesh bodies (box quads, subdivided-octahedron sphere, \
     cylinder/slope meshes) reduced to node/triangle generation for box and sphere only; \
     Python Pb wrappers unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: Real) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> Real { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: Vec3) -> Real { dot(a, a).sqrt() }
fn normalized(a: Vec3) -> Vec3 {
    let n = norm(a);
    if n > 0.0 { scale(a, 1.0 / n) } else { a }
}

/// Shape::GridType.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GridType { None = 0, Box = 1, Sphere = 2, Cylinder = 3, Slope = 4 }

/// Dense 3D scalar grid.
#[derive(Clone, Debug)]
pub struct Grid3d { pub size: [usize; 3], pub data: Vec<Real> }
impl Grid3d {
    pub fn new(size: [usize; 3]) -> Self {
        Self { size, data: vec![0.0; size[0] * size[1] * size[2]] }
    }
    pub fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.size[0] * (y + self.size[1] * z)
    }
}

/// Minimal mesh: node positions + triangle indices.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub nodes: Vec<Vec3>,
    pub tris: Vec<[usize; 3]>,
    /// Per-node collision flag set by `collide_mesh`.
    pub node_collide: Vec<bool>,
}

/// A MantaFlow shape. Mirrors the C++ class hierarchy as an enum.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Null,
    Box { p0: Vec3, p1: Vec3 },
    Sphere { center: Vec3, radius: Real, scale: Vec3 },
    /// `z` is the (unnormalized) axis vector; its length is the half-height
    /// along the normalized axis (mZDir / mZ in C++).
    Cylinder { center: Vec3, radius: Real, z: Vec3 },
    /// Half-space: inside where `normal·pos - origin <= 0` after the
    /// angle-derived normal/factor of the C++ Slope.
    Slope { normal: Vec3, origin: Real },
}

impl Shape {
    pub fn grid_type(&self) -> GridType {
        match self {
            Shape::Null => GridType::None,
            Shape::Box { .. } => GridType::Box,
            Shape::Sphere { .. } => GridType::Sphere,
            Shape::Cylinder { .. } => GridType::Cylinder,
            Shape::Slope { .. } => GridType::Slope,
        }
    }

    /// Box from center+size (mP0 = center-size, mP1 = center+size).
    pub fn box_center_size(center: Vec3, size: Vec3) -> Self {
        Shape::Box { p0: sub(center, size), p1: add(center, size) }
    }

    /// Slope from angles (radians, as in C++: rotation of the up vector).
    pub fn slope(angle_xy: Real, angle_yz: Real, origin: Real) -> Self {
        let n = [angle_xy.sin() * angle_yz.cos(), angle_yz.sin(),
                 angle_xy.cos() * angle_yz.cos()];
        Shape::Slope { normal: normalized(n), origin }
    }

    pub fn center(&self) -> Vec3 {
        match *self {
            Shape::Box { p0, p1 } => scale(add(p0, p1), 0.5),
            Shape::Sphere { center, .. } | Shape::Cylinder { center, .. } => center,
            _ => [0.0; 3],
        }
    }

    pub fn extent(&self) -> Vec3 {
        match *self {
            Shape::Box { p0, p1 } => sub(p1, p0),
            Shape::Sphere { radius, .. } => [2.0 * radius; 3],
            Shape::Cylinder { radius, z, .. } => {
                [2.0 * (dot(z, z) + radius * radius).sqrt(); 3]
            }
            _ => [0.0; 3],
        }
    }

    /// Port of the `isInside` overrides.
    pub fn is_inside(&self, pos: Vec3) -> bool {
        match *self {
            Shape::Null => false,
            Shape::Box { p0, p1 } => {
                pos[0] >= p0[0] && pos[1] >= p0[1] && pos[2] >= p0[2]
                    && pos[0] <= p1[0] && pos[1] <= p1[1] && pos[2] <= p1[2]
            }
            Shape::Sphere { center, radius, scale: s } => {
                let d = sub(pos, center);
                let q = [d[0] / s[0], d[1] / s[1], d[2] / s[2]];
                dot(q, q) <= radius * radius
            }
            Shape::Cylinder { center, radius, z } => {
                let axis = normalized(z);
                let d = sub(pos, center);
                let along = dot(d, axis);
                if along.abs() > norm(z) {
                    return false;
                }
                let radial = sub(d, scale(axis, along));
                dot(radial, radial) < radius * radius
            }
            Shape::Slope { normal, origin } => dot(normal, pos) - origin <= 0.0,
        }
    }

    /// Signed distance (negative inside), the per-shape *SDF kernels.
    pub fn sdf(&self, pos: Vec3) -> Real {
        match *self {
            Shape::Null => Real::INFINITY,
            Shape::Box { p0, p1 } => {
                let c = scale(add(p0, p1), 0.5);
                let half = scale(sub(p1, p0), 0.5);
                let d = sub(pos, c);
                let q = [d[0].abs() - half[0], d[1].abs() - half[1], d[2].abs() - half[2]];
                let outside = norm([q[0].max(0.0), q[1].max(0.0), q[2].max(0.0)]);
                outside + q[0].max(q[1]).max(q[2]).min(0.0)
            }
            Shape::Sphere { center, radius, scale: s } => {
                // Exact for uniform scale; scaled-space distance otherwise.
                let d = sub(pos, center);
                let q = [d[0] / s[0], d[1] / s[1], d[2] / s[2]];
                (norm(q) - radius) * s[0].min(s[1]).min(s[2])
            }
            Shape::Cylinder { center, radius, z } => {
                let axis = normalized(z);
                let d = sub(pos, center);
                let along = dot(d, axis).abs() - norm(z);
                let radial = norm(sub(d, scale(axis, dot(d, axis)))) - radius;
                let outside = (along.max(0.0).powi(2) + radial.max(0.0).powi(2)).sqrt();
                outside + along.max(radial).min(0.0)
            }
            Shape::Slope { normal, origin } => dot(normal, pos) - origin,
        }
    }

    /// Port of `generateLevelset` / `computeLevelset`: fill phi with SDF.
    pub fn generate_levelset(&self, phi: &mut Grid3d) {
        for z in 0..phi.size[2] {
            for y in 0..phi.size[1] {
                for x in 0..phi.size[0] {
                    let i = phi.idx(x, y, z);
                    phi.data[i] = self.sdf([x as Real, y as Real, z as Real]);
                }
            }
        }
    }

    /// Port of `applyToGrid` (Real grid): set `value` inside the shape,
    /// skipping cells where `respect_flags` is non-zero when given.
    pub fn apply_to_grid(&self, grid: &mut Grid3d, value: Real, respect_flags: Option<&Grid3d>) {
        for z in 0..grid.size[2] {
            for y in 0..grid.size[1] {
                for x in 0..grid.size[0] {
                    let i = grid.idx(x, y, z);
                    if respect_flags.map_or(false, |f| f.data[i] != 0.0) {
                        continue;
                    }
                    if self.is_inside([x as Real, y as Real, z as Real]) {
                        grid.data[i] = value;
                    }
                }
            }
        }
    }

    /// Port of `applyToGridSmooth`: blend toward `value` with a smoothstep
    /// of the levelset over width `sigma`, shifted by `shift`.
    pub fn apply_to_grid_smooth(
        &self, grid: &mut Grid3d, sigma: Real, shift: Real, value: Real,
        respect_flags: Option<&Grid3d>,
    ) {
        for z in 0..grid.size[2] {
            for y in 0..grid.size[1] {
                for x in 0..grid.size[0] {
                    let i = grid.idx(x, y, z);
                    if respect_flags.map_or(false, |f| f.data[i] != 0.0) {
                        continue;
                    }
                    let phi = self.sdf([x as Real, y as Real, z as Real]) - shift;
                    let t = (0.5 - phi / sigma.max(1e-6)).clamp(0.0, 1.0);
                    let w = t * t * (3.0 - 2.0 * t);
                    grid.data[i] = grid.data[i] * (1.0 - w) + value * w;
                }
            }
        }
    }

    /// Port of `collideMesh`: flag nodes inside the shape (margin 0.2) and
    /// push them out along the SDF gradient. Returns nodes moved.
    pub fn collide_mesh(&self, mesh: &mut Mesh) -> usize {
        let margin = 0.2;
        mesh.node_collide = vec![false; mesh.nodes.len()];
        let mut moved = 0;
        for i in 0..mesh.nodes.len() {
            let p = mesh.nodes[i];
            let phi = self.sdf(p);
            if phi < margin {
                mesh.node_collide[i] = true;
                // Numerical gradient of the SDF.
                let e = 0.01;
                let mut g = [0.0; 3];
                for a in 0..3 {
                    let mut pp = p; pp[a] += e;
                    let mut pm = p; pm[a] -= e;
                    g[a] = (self.sdf(pp) - self.sdf(pm)) / (2.0 * e);
                }
                mesh.nodes[i] = add(p, scale(normalized(g), margin - phi));
                moved += 1;
            }
        }
        moved
    }

    /// Port of Box/Sphere `generateMesh` (see STATUS for the rest).
    pub fn generate_mesh(&self, mesh: &mut Mesh) {
        match *self {
            Shape::Box { p0, p1 } => {
                let base = mesh.nodes.len();
                for i in 0..8 {
                    mesh.nodes.push([
                        if i & 1 != 0 { p1[0] } else { p0[0] },
                        if i & 2 != 0 { p1[1] } else { p0[1] },
                        if i & 4 != 0 { p1[2] } else { p0[2] },
                    ]);
                }
                // Same quad table as the original, split into triangles.
                let quads = [[0,4,6,2],[3,7,5,1],[0,1,5,4],[6,7,3,2],[0,2,3,1],[5,7,6,4]];
                for q in quads {
                    mesh.tris.push([base + q[0], base + q[1], base + q[2]]);
                    mesh.tris.push([base + q[0], base + q[2], base + q[3]]);
                }
            }
            Shape::Sphere { center, radius, scale: s } => {
                // Lat/long sphere (original: subdivided octahedron).
                let (rings, segs) = (12usize, 24usize);
                let base = mesh.nodes.len();
                for r in 0..=rings {
                    let theta = std::f32::consts::PI * r as Real / rings as Real;
                    for sg in 0..segs {
                        let phi = 2.0 * std::f32::consts::PI * sg as Real / segs as Real;
                        let dir = [theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin()];
                        mesh.nodes.push(add(center, [
                            dir[0] * radius * s[0], dir[1] * radius * s[1],
                            dir[2] * radius * s[2]]));
                    }
                }
                for r in 0..rings {
                    for sg in 0..segs {
                        let a = base + r * segs + sg;
                        let b = base + r * segs + (sg + 1) % segs;
                        let c = base + (r + 1) * segs + sg;
                        let d = base + (r + 1) * segs + (sg + 1) % segs;
                        mesh.tris.push([a, c, b]);
                        mesh.tris.push([b, c, d]);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inside_and_sdf() {
        let b = Shape::box_center_size([5.0; 3], [2.0; 3]);
        assert!(b.is_inside([5.0; 3]) && !b.is_inside([0.0; 3]));
        assert!(b.sdf([5.0; 3]) < 0.0 && b.sdf([10.0, 5.0, 5.0]) > 0.0);
        let s = Shape::Sphere { center: [0.0; 3], radius: 2.0, scale: [1.0; 3] };
        assert!((s.sdf([3.0, 0.0, 0.0]) - 1.0).abs() < 1e-6);
        let c = Shape::Cylinder { center: [0.0; 3], radius: 1.0, z: [0.0, 0.0, 2.0] };
        assert!(c.is_inside([0.5, 0.0, 1.0]) && !c.is_inside([0.0, 0.0, 3.0]));
        assert!(!Shape::Null.is_inside([0.0; 3]));
    }
    #[test]
    fn levelset_and_mesh() {
        let s = Shape::Sphere { center: [4.0; 3], radius: 2.0, scale: [1.0; 3] };
        let mut phi = Grid3d::new([9, 9, 9]);
        s.generate_levelset(&mut phi);
        assert!(phi.data[phi.idx(4, 4, 4)] < 0.0);
        let mut mesh = Mesh::default();
        Shape::box_center_size([0.0; 3], [1.0; 3]).generate_mesh(&mut mesh);
        assert_eq!(mesh.nodes.len(), 8);
        assert_eq!(mesh.tris.len(), 12);
    }
}
