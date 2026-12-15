//! Rust mirror of upstream `intern/cycles/scene/hair.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/hair.h";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";

//! Hair geometry declaration surface: curve records and socket arrays.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self { x: self.x+(o.x-self.x)*t, y: self.y+(o.y-self.y)*t,
               z: self.z+(o.z-self.z)*t, w: self.w+(o.w-self.w)*t }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox { fn default() -> Self { Self::empty() } }
impl BoundBox {
    pub fn empty() -> Self {
        Self { min: Float3::new(f32::MAX, f32::MAX, f32::MAX),
               max: Float3::new(f32::MIN, f32::MIN, f32::MIN) }
    }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y), self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y), self.max.z.max(p.z));
    }
    pub fn grow_sphere(&mut self, c: Float3, r: f32) {
        self.grow_point(c.add(Float3::new(-r, -r, -r)));
        self.grow_point(c.add(Float3::new(r, r, r)));
    }
    pub fn grow(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); }
    }
}
/// Kernel curve shape (`CurveShapeType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CurveShapeType { #[default] Ribbon = 0, Thick = 1, ThickLinear = 2 }
pub const CURVE_NUM_SHAPE_TYPES: i32 = 3;
pub const PRIMITIVE_CURVE_THICK: u32 = 1 << 1;
pub const PRIMITIVE_CURVE_RIBBON: u32 = 1 << 2;
pub const PRIMITIVE_CURVE_THICK_LINEAR: u32 = PRIMITIVE_CURVE_THICK | PRIMITIVE_CURVE_RIBBON;
pub const PRIMITIVE_MOTION: u32 = 1 << 7;
/// Packed kernel curve segment record (stand-in for `KernelCurveSegment`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelCurveSegment { pub k0: i32, pub k1: i32, pub shader: i32, pub curve_id: i32 }
/// One hair curve: a run of keys (`Hair::Curve`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Curve { pub first_key: i32, pub num_keys: i32 }
impl Curve {
    pub fn num_segments(&self) -> i32 { self.num_keys - 1 }
}
pub const HAIR_NODE_TYPE: &str = "hair";
/// Socket table: (name, UI name, kind).
pub const HAIR_SOCKETS: &[(&str, &str, &str)] = &[
    ("curve_first_key", "Curve First Key", "int_array"),
    ("curve_shader", "Curve Shader", "int_array"),
];
/// `Hair` geometry node record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hair {
    pub name: String,
    pub curve_first_key: Vec<i32>,
    pub curve_shader: Vec<i32>,
    /// Position attribute (stand-in for ATTR_STD_POSITION).
    pub keys: Vec<Float3>,
    pub radius: Vec<f32>,
    pub curve_segment_offset: usize,
    pub curve_shape: CurveShapeType,
    pub bounds: BoundBox,
    pub motion_steps: usize,
    pub use_motion_blur: bool,
    pub shadow_transparency_dirty: bool,
}
impl Hair {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { HAIR_NODE_TYPE }
    pub fn num_keys(&self) -> usize { self.keys.len() }
    pub fn num_curves(&self) -> usize { self.curve_first_key.len() }
    pub fn num_segments(&self) -> usize {
        self.num_keys().saturating_sub(self.curve_first_key.len())
    }
    pub fn is_traceable(&self) -> bool { self.num_segments() > 0 }
    pub fn get_curve(&self, i: usize) -> Curve {
        let first = self.curve_first_key[i];
        let next = if i + 1 < self.curve_first_key.len() {
            self.curve_first_key[i + 1]
        } else { self.num_keys() as i32 };
        Curve { first_key: first, num_keys: next - first }
    }
    pub fn primitive_type(&self) -> u32 {
        let base = match self.curve_shape {
            CurveShapeType::Ribbon => PRIMITIVE_CURVE_RIBBON,
            CurveShapeType::Thick => PRIMITIVE_CURVE_THICK,
            CurveShapeType::ThickLinear => PRIMITIVE_CURVE_THICK_LINEAR,
        };
        if self.use_motion_blur && self.motion_steps > 1 { base | PRIMITIVE_MOTION } else { base }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn curve_math() {
        let mut h = Hair::new();
        h.curve_first_key = vec![0, 3];
        h.keys = vec![Float3::default(); 7];
        assert_eq!(h.get_curve(1), Curve { first_key: 3, num_keys: 4 });
        assert_eq!(h.num_segments(), 5);
        assert!(h.is_traceable());
        assert_eq!(h.primitive_type(), PRIMITIVE_CURVE_RIBBON);
    }
    #[test] fn bounds() {
        let mut b = BoundBox::empty();
        assert!(b.is_empty());
        b.grow_sphere(Float3::new(1.0, 0.0, 0.0), 0.5);
        assert_eq!(b.min.x, 0.5); assert_eq!(b.max.x, 1.5);
    }
}
