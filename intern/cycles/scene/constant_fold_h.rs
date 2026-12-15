//! Rust mirror of upstream `intern/cycles/scene/constant_fold.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/constant_fold.h";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self { Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l=self.len(); if l>0.0 { self.scale(1.0/l) } else { self } }
    pub fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor()) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SocketType { #[default] Float, Float3, Color, Vector, Point, Normal, Int, Closure }
impl SocketType {
    pub fn is_float3(self) -> bool {
        matches!(self, Self::Float3 | Self::Color | Self::Vector | Self::Point | Self::Normal)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderInput {
    pub name: String, pub socket_type: SocketType, pub link: Option<usize>,
    pub float_value: f32, pub float3_value: Float3, pub constant_folded_in: bool,
}
impl ShaderInput {
    pub fn new(name: &str, socket_type: SocketType) -> Self {
        Self { name: name.to_string(), socket_type, link: None, float_value: 0.0,
               float3_value: Float3::default(), constant_folded_in: false }
    }
    pub fn linked(name: &str, socket_type: SocketType, from: usize) -> Self {
        Self { link: Some(from), ..Self::new(name, socket_type) }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderOutput {
    pub name: String, pub socket_type: SocketType, pub links: Vec<usize>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderNode {
    pub name: String, pub inputs: Vec<ShaderInput>, pub outputs: Vec<ShaderOutput>,
}
impl ShaderNode {
    pub fn input(&self, name: &str) -> Option<usize> {
        self.inputs.iter().position(|i| i.name == name)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderGraph { pub nodes: Vec<ShaderNode>, pub disconnected_outputs: Vec<(usize, usize)> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoldAction {
    None, MakeConstantFloat(f32), MakeConstantFloat3(Float3), MakeConstantInt(i32),
    Bypass(usize), Discard, DisconnectOthers,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum NodeMix { #[default] Blend = 0, Add, Mul, Sub, Screen, Div, Diff, Dark, Light,
    Overlay, Dodge, Burn, Hue, Sat, Val, Col, Soft, Linear, Exclusion, Clamp }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum NodeMathType { #[default] Add = 0, Subtract, Multiply, Divide, Sine, Cosine, Tangent,
    Arcsine, Arccosine, Arctangent, Power, Logarithm, Minimum, Maximum, Round, LessThan,
    GreaterThan, Modulo, Absolute, Arctan2, Floor, Ceil, Fraction, Sqrt, InvSqrt, Sign,
    Exponent, Radians, Degrees, Sinh, Cosh, Tanh, Trunc, Snap, Wrap, Compare, MultiplyAdd,
    Pingpong, SmoothMin, SmoothMax }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum NodeVectorMathType { #[default] Add = 0, Subtract, Multiply, Divide, CrossProduct,
    Project, Reflect, DotProduct, Distance, Length, Scale, Normalize, Snap, Floor, Ceil,
    Modulo, Fraction, Absolute, Minimum, Maximum, Wrap, Sine, Cosine, Tangent, Refract,
    Faceforward, MultiplyAdd, Power, Sign, Round, InteriorVolumeScatter, InteriorVolumeAbsorption }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum NodeMappingType { #[default] Point = 0, Texture, Vector, Normal }

/// Folder bound to one node/output pair (indices into the stand-in graph).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConstantFolder { pub node: usize, pub output: usize, pub scene: Option<usize> }
impl ConstantFolder {
    pub fn new(node: usize, output: usize, scene: Option<usize>) -> Self {
        Self { node, output, scene }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn socket_kinds() {
        assert!(SocketType::Color.is_float3());
        assert!(!SocketType::Float.is_float3());
        assert_eq!(NodeMix::Clamp as u32, 19);
        assert_eq!(NodeMappingType::Normal as u32, 3);
    }
}
