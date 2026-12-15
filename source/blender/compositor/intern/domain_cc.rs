//! Compositor domain and transformation realization.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/domain.cc";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 { pub m: [[f32; 3]; 3] }
impl Mat3 {
    pub fn identity() -> Self { Self { m: [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]] } }
    pub fn from_location(location: [f32; 2]) -> Self {
        Self { m: [[1.0,0.0,location[0]],[0.0,1.0,location[1]],[0.0,0.0,1.0]] }
    }
    pub fn location(&self) -> [f32; 2] { [self.m[0][2], self.m[1][2]] }
    pub fn mul(&self, other: &Mat3) -> Mat3 {
        let mut out = [[0.0; 3]; 3];
        for r in 0..3 { for c in 0..3 {
            out[r][c] = (0..3).map(|k| self.m[r][k] * other.m[k][c]).sum();
        } }
        Mat3 { m: out }
    }
    pub fn transform_point(&self, p: [f32; 2]) -> [f32; 2] {
        [self.m[0][0]*p[0] + self.m[0][1]*p[1] + self.m[0][2],
         self.m[1][0]*p[0] + self.m[1][1]*p[1] + self.m[1][2]]
    }
    pub fn linear_is_identity(&self, epsilon: f32) -> bool {
        (self.m[0][0]-1.0).abs() <= epsilon && self.m[0][1].abs() <= epsilon
            && self.m[1][0].abs() <= epsilon && (self.m[1][1]-1.0).abs() <= epsilon
    }
    pub fn is_equal(&self, other: &Mat3, epsilon: f32) -> bool {
        (0..3).all(|r| (0..3).all(|c| (self.m[r][c] - other.m[r][c]).abs() <= epsilon))
    }
    pub fn translated(&self, translation: [f32; 2]) -> Mat3 {
        Mat3::from_location(translation).mul(self)
    }
    pub fn without_translation(&self) -> Mat3 {
        let mut m = *self; m.m[0][2] = 0.0; m.m[1][2] = 0.0; m
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain {
    pub data_size: [i32; 2], pub display_size: [i32; 2], pub data_offset: [i32; 2],
    pub transformation: Mat3,
}
impl Domain {
    pub fn new(size: [i32; 2]) -> Self {
        Self { data_size: size, display_size: size, data_offset: [0, 0],
               transformation: Mat3::identity() }
    }
    pub fn with_transformation(size: [i32; 2], transformation: Mat3) -> Self {
        Self { transformation, ..Self::new(size) }
    }
    pub fn identity() -> Self { Self::new([1, 1]) }
    pub fn transform(&mut self, input: &Mat3) {
        self.transformation = input.mul(&self.transformation);
    }
    pub fn transposed(&self) -> Domain {
        Domain { data_size: [self.data_size[1], self.data_size[0]],
                 display_size: [self.display_size[1], self.display_size[0]],
                 data_offset: [self.data_offset[1], self.data_offset[0]],
                 transformation: self.transformation }
    }
    pub fn is_equal(a: &Domain, b: &Domain, epsilon: f32) -> bool {
        a.data_size == b.data_size && a.display_size == b.display_size
            && a.data_offset == b.data_offset
            && a.transformation.is_equal(&b.transformation, epsilon)
    }
    pub fn realize_transformation(&self) -> Domain {
        self.realize_transformation_with(true)
    }
    pub fn realize_transformation_with(&self, realize_translation: bool) -> Domain {
        let translation = Mat3::from_location(self.transformation.location());
        if self.transformation.linear_is_identity(1e-5) {
            let mut realized = *self;
            realized.transformation = if realize_translation { Mat3::identity() }
                                      else { translation };
            return realized;
        }
        let linear = self.transformation.without_translation();
        let center = [-(self.display_size[0] as f32) / 2.0,
                      -(self.display_size[1] as f32) / 2.0];
        let centered = linear.translated(center);
        let transform_bounds = |min: [f32; 2], max: [f32; 2]| -> ([i32; 2], [i32; 2]) {
            let corners = [min, [max[0], min[1]], [min[0], max[1]], max];
            let mut lo = [f32::INFINITY; 2]; let mut hi = [f32::NEG_INFINITY; 2];
            for corner in corners {
                let p = centered.transform_point(corner);
                // Undo the centering offset for window coordinates.
                let p = [p[0] - center[0], p[1] - center[1]];
                lo = [lo[0].min(p[0]), lo[1].min(p[1])];
                hi = [hi[0].max(p[0]), hi[1].max(p[1])];
            }
            ([lo[0].floor() as i32, lo[1].floor() as i32],
             [hi[0].ceil() as i32, hi[1].ceil() as i32])
        };
        let display = transform_bounds([0.0, 0.0],
            [self.display_size[0] as f32, self.display_size[1] as f32]);
        let data = transform_bounds(
            [self.data_offset[0] as f32, self.data_offset[1] as f32],
            [(self.data_offset[0] + self.data_size[0]) as f32,
             (self.data_offset[1] + self.data_size[1]) as f32]);
        let mut realized = *self;
        realized.display_size = [(display.1[0] - display.0[0]).max(1),
                                 (display.1[1] - display.0[1]).max(1)];
        realized.data_size = [(data.1[0] - data.0[0]).max(1),
                              (data.1[1] - data.0[1]).max(1)];
        realized.data_offset = [data.0[0] - display.0[0], data.0[1] - display.0[1]];
        realized.transformation = if realize_translation { Mat3::identity() }
                                  else { translation };
        realized
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Nearest, Bilinear, Bicubic, Anisotropic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extension { Extend, Clip, Repeat }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtendMode { Extend, Clip, Repeat }
pub fn interpolation_to_string(interpolation: Interpolation) -> &'static str {
    match interpolation { Interpolation::Nearest => "Nearest",
        Interpolation::Bilinear => "Bilinear", Interpolation::Bicubic => "Bicubic",
        Interpolation::Anisotropic => "Anisotropic" }
}
pub fn extension_to_string(extension: Extension) -> &'static str {
    match extension { Extension::Extend => "Extend", Extension::Clip => "Clip",
                      Extension::Repeat => "Repeat" }
}
pub fn map_extension_mode_to_extend_mode(extension: Extension) -> ExtendMode {
    match extension { Extension::Extend => ExtendMode::Extend,
                      Extension::Clip => ExtendMode::Clip,
                      Extension::Repeat => ExtendMode::Repeat }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn transpose_and_identity() {
        let d = Domain::new([4, 2]);
        assert_eq!(d.transposed().data_size, [2, 4]);
        assert!(Domain::is_equal(&Domain::identity(), &Domain::new([1, 1]), 1e-6));
    }
    #[test] fn realize_scale() {
        let mut d = Domain::new([10, 10]);
        d.transform(&Mat3 { m: [[2.0,0.0,0.0],[0.0,2.0,0.0],[0.0,0.0,1.0]] });
        let realized = d.realize_transformation();
        assert_eq!(realized.display_size, [20, 20]);
        assert_eq!(realized.transformation, Mat3::identity());
    }
}
