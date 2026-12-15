//! Volume attribute (grid) loading in shaders.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_attributes_volume_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 50;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Attribute value as loaded in the shader: always widened to four
/// components, with missing components filled by the defaults below.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttrValue { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl AttrValue {
    pub fn from_float(v: f32) -> Self { Self { x: v, y: 0.0, z: 0.0, w: 1.0 } }
    pub fn from_float2(v: [f32; 2]) -> Self { Self { x: v[0], y: v[1], z: 0.0, w: 1.0 } }
    pub fn from_float3(v: Vec3) -> Self { Self { x: v.x, y: v.y, z: v.z, w: 1.0 } }
    pub fn from_float4(v: [f32; 4]) -> Self { Self { x: v[0], y: v[1], z: v[2], w: v[3] } }
    pub fn as_float(self) -> f32 { self.x }
    pub fn as_float2(self) -> [f32; 2] { [self.x, self.y] }
    pub fn as_float3(self) -> Vec3 { Vec3::new(self.x, self.y, self.z) }
    pub fn as_color(self) -> Vec3 { self.as_float3().clamp(0.0, 1.0) }
}

/// Storage type an attribute was authored with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Float, Float2, Float3, Float4, Color, ByteColor, Int, Bool }
impl AttrType {
    pub fn component_count(self) -> usize {
        match self {
            Self::Float | Self::Int | Self::Bool => 1,
            Self::Float2 => 2,
            Self::Float3 => 3,
            Self::Float4 | Self::Color | Self::ByteColor => 4,
        }
    }
}

/// One attribute binding in the generated shader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttrBinding {
    pub name: String,
    pub attr_type: AttrType,
    pub slot: i32,
}

/// Attribute table for one geometry: name lookup with the fallback
/// behaviour shaders rely on (missing attribute = default value,
/// never an error, so one material works on many objects).
#[derive(Clone, Debug, Default)]
pub struct AttributeTable {
    pub bindings: Vec<AttrBinding>,
    pub values: Vec<(String, AttrValue)>,
}
impl AttributeTable {
    pub fn bind(&mut self, name: &str, attr_type: AttrType) -> i32 {
        if let Some(b) = self.bindings.iter().find(|b| b.name == name) {
            return b.slot;
        }
        let slot = self.bindings.len() as i32;
        self.bindings.push(AttrBinding { name: name.to_string(), attr_type, slot });
        slot
    }
    pub fn set(&mut self, name: &str, value: AttrValue) {
        if let Some(v) = self.values.iter_mut().find(|(n, _)| n == name) {
            v.1 = value;
        } else {
            self.values.push((name.to_string(), value));
        }
    }
    fn load(&self, name: &str) -> Option<AttrValue> {
        self.values.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }
    pub fn attr_load_float(&self, name: &str) -> f32 {
        self.load(name).map(|v| v.as_float()).unwrap_or(0.0)
    }
    pub fn attr_load_float2(&self, name: &str) -> [f32; 2] {
        self.load(name).map(|v| v.as_float2()).unwrap_or([0.0, 0.0])
    }
    pub fn attr_load_float3(&self, name: &str) -> Vec3 {
        self.load(name).map(|v| v.as_float3()).unwrap_or(Vec3::ZERO)
    }
    pub fn attr_load_float4(&self, name: &str) -> AttrValue {
        self.load(name).unwrap_or(AttrValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 })
    }
    pub fn attr_load_color(&self, name: &str) -> Vec3 {
        // Missing colour attributes read as black, matching the
        // convention that an unpainted layer contributes nothing.
        self.load(name).map(|v| v.as_color()).unwrap_or(Vec3::ZERO)
    }
    pub fn attr_load_uv(&self, name: &str) -> [f32; 2] { self.attr_load_float2(name) }
    /// Original (undeformed) coordinates; identity fallback is the
    /// zero vector, which node setups treat as "no orco".
    pub fn attr_load_orco(&self) -> Vec3 { self.attr_load_float3("orco") }
    /// Tangent attribute, normalised; zero when absent so callers can
    /// fall back to a computed tangent frame.
    pub fn attr_load_tangent(&self, name: &str) -> Vec3 {
        self.attr_load_float3(name).normalized()
    }
    pub fn has(&self, name: &str) -> bool { self.load(name).is_some() }
}

/// Volume grids are named fields (density, temperature, colour...).
/// Density is the one every volume shader needs; absent density
/// means empty space.
pub const DENSITY_NAME: &str = "density";
impl AttributeTable {
    pub fn density(&self) -> f32 { self.attr_load_float(DENSITY_NAME).max(0.0) }
    pub fn is_empty_space(&self) -> bool { self.density() <= 0.0 }
    /// Flame colour from a temperature grid, black when absent.
    pub fn temperature(&self) -> f32 { self.attr_load_float("temperature").max(0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn density_defaults_to_empty() {
        let mut t = AttributeTable::default();
        assert!(t.is_empty_space());
        t.set(DENSITY_NAME, AttrValue::from_float(0.7));
        assert!(!t.is_empty_space());
        assert_eq!(t.temperature(), 0.0);
    }
}
