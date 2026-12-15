//! MovingObstacle interface (MantaFlow `movingobs.h`, generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
//! Bodies live in movingobs.cpp's port.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/movingobs.h";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written-partial: Python _W_* wrappers not ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
}
pub mod cell_type {
    pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2; pub const EMPTY: i32 = 4;
}
/// Basic shape an obstacle is composed of (upstream `Shape` subclasses:
/// sphere/box/cylinder/cone; centre is what moveLinear animates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Sphere { center: Vec3, radius: Real },
    Box { center: Vec3, half_extents: Vec3 },
    Cylinder { center: Vec3, radius: Real, half_height: Real },
}
impl Shape {
    pub fn center(&self) -> Vec3 {
        match *self { Shape::Sphere { center, .. } => center,
                      Shape::Box { center, .. } => center,
                      Shape::Cylinder { center, .. } => center }
    }
    pub fn set_center(&mut self, c: Vec3) {
        match self { Shape::Sphere { center, .. } => *center = c,
                     Shape::Box { center, .. } => *center = c,
                     Shape::Cylinder { center, .. } => *center = c }
    }
    /// Signed distance, negative inside (cell units).
    pub fn signed_distance(&self, p: Vec3) -> Real {
        match *self {
            Shape::Sphere { center, radius } => {
                let d = Vec3::new(p.x-center.x, p.y-center.y, p.z-center.z);
                (d.x*d.x + d.y*d.y + d.z*d.z).sqrt() - radius
            }
            Shape::Box { center, half_extents } => {
                let q = Vec3::new((p.x-center.x).abs() - half_extents.x,
                                  (p.y-center.y).abs() - half_extents.y,
                                  (p.z-center.z).abs() - half_extents.z);
                let outside = Vec3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0));
                (outside.x*outside.x + outside.y*outside.y
                    + outside.z*outside.z).sqrt()
                    + q.x.max(q.y).max(q.z).min(0.0)
            }
            Shape::Cylinder { center, radius, half_height } => {
                let dx = p.x - center.x; let dz = p.z - center.z;
                let radial = (dx*dx + dz*dz).sqrt() - radius;
                let axial = (p.y - center.y).abs() - half_height;
                let ox = radial.max(0.0); let oy = axial.max(0.0);
                (ox*ox + oy*oy).sqrt() + radial.max(axial).min(0.0)
            }
        }
    }
    pub fn contains(&self, p: Vec3) -> bool { self.signed_distance(p) < 0.0 }
}
/// Arguments of upstream `moveLinear` (smooth defaults to true).
#[derive(Clone, Copy, Debug)]
pub struct MoveLinear {
    pub t: Real, pub t0: Real, pub t1: Real,
    pub p0: Vec3, pub p1: Vec3, pub smooth: bool,
}
/// Upstream `MovingObstacle`: shapes plus a unique flag bit (mID) marking
/// its cells in the FlagGrid; ids start at bit 10, five obstacles max.
#[derive(Clone, Debug)]
pub struct MovingObstacle {
    pub shapes: Vec<Shape>, pub empty_type: i32, pub id: i32,
}
impl MovingObstacle {
    pub const FIRST_ID_BIT: u32 = 10;
    pub const MAX_OBSTACLES: u32 = 5;
    pub fn new(empty_type: i32, index: u32) -> Option<Self> {
        if index >= Self::MAX_OBSTACLES { return None; }
        Some(Self { shapes: Vec::new(), empty_type,
                    id: 1 << (Self::FIRST_ID_BIT + index) })
    }
    pub fn add(&mut self, shape: Shape) { self.shapes.push(shape); }
    pub fn contains(&self, p: Vec3) -> bool {
        self.shapes.iter().any(|s| s.contains(p))
    }
    pub fn signed_distance(&self, p: Vec3) -> Real {
        self.shapes.iter().map(|s| s.signed_distance(p))
            .fold(Real::MAX, Real::min)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn obstacle_basics() {
        let mut o = MovingObstacle::new(cell_type::EMPTY, 0).unwrap();
        assert_eq!(o.id, 1 << 10);
        assert!(MovingObstacle::new(cell_type::EMPTY, 5).is_none());
        o.add(Shape::Sphere { center: Vec3::new(2.0, 2.0, 0.0), radius: 1.5 });
        assert!(o.contains(Vec3::new(2.0, 2.0, 0.0)));
        assert!(!o.contains(Vec3::new(5.0, 2.0, 0.0)));
        o.shapes[0].set_center(Vec3::new(5.0, 2.0, 0.0));
        assert!(o.contains(Vec3::new(5.0, 2.0, 0.0)));
    } }
