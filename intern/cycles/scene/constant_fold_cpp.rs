//! Rust mirror of upstream `intern/cycles/scene/constant_fold.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/constant_fold.cpp";
pub const ORIGINAL_LINES: u32 = 595;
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

fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
/// Constant folding over a stand-in node: inputs are inspected, the result is a
/// `FoldAction` the graph owner applies (set constants / relink / disconnect).
#[derive(Clone, Debug, PartialEq)]
pub struct ConstantFolder {
    pub node: ShaderNode, pub output: ShaderOutput, pub scene: Option<usize>,
    pub log: Vec<String>,
}
impl ConstantFolder {
    pub fn new(node: ShaderNode, output: ShaderOutput, scene: Option<usize>) -> Self {
        Self { node, output, scene, log: Vec::new() }
    }
    fn inp(&self, name: &str) -> Option<&ShaderInput> {
        self.node.inputs.iter().find(|i| i.name == name)
    }
    pub fn all_inputs_constant(&self) -> bool {
        self.node.inputs.iter().all(|i| i.link.is_none())
    }
    pub fn make_constant_f(&self, v: f32) -> FoldAction { FoldAction::MakeConstantFloat(v) }
    pub fn make_constant_3(&self, v: Float3) -> FoldAction { FoldAction::MakeConstantFloat3(v) }
    pub fn make_constant_i(&self, v: i32) -> FoldAction { FoldAction::MakeConstantInt(v) }
    pub fn make_constant_clamp_f(&self, v: f32, clamp: bool) -> FoldAction {
        self.make_constant_f(if clamp { saturate(v) } else { v })
    }
    pub fn make_constant_clamp_3(&self, v: Float3, clamp: bool) -> FoldAction {
        self.make_constant_3(if clamp {
            Float3::new(saturate(v.x), saturate(v.y), saturate(v.z))
        } else { v })
    }
    pub fn make_zero(&self) -> FoldAction {
        if self.output.socket_type == SocketType::Float { self.make_constant_f(0.0) }
        else if self.output.socket_type.is_float3() { self.make_constant_3(Float3::default()) }
        else { FoldAction::None }
    }
    pub fn make_one(&self) -> FoldAction {
        if self.output.socket_type == SocketType::Float { self.make_constant_f(1.0) }
        else if self.output.socket_type.is_float3() { self.make_constant_3(Float3::splat(1.0)) }
        else { FoldAction::None }
    }
    pub fn bypass(&self, new_output: usize) -> FoldAction { FoldAction::Bypass(new_output) }
    pub fn discard(&self) -> FoldAction { FoldAction::Discard }
    pub fn bypass_or_discard(&self, input: &ShaderInput) -> FoldAction {
        match input.link { Some(l) => self.bypass(l), None => self.discard() }
    }
    pub fn try_bypass_or_make_constant(&self, input: &ShaderInput, clamp: bool) -> Option<FoldAction> {
        if input.socket_type != self.output.socket_type { return None; }
        match input.link {
            None => {
                if input.socket_type == SocketType::Float {
                    Some(self.make_constant_clamp_f(input.float_value, clamp))
                } else if input.socket_type.is_float3() {
                    Some(self.make_constant_clamp_3(input.float3_value, clamp))
                } else { None }
            }
            Some(l) if !clamp => Some(self.bypass(l)),
            Some(_) => Some(FoldAction::DisconnectOthers),
        }
    }
    pub fn is_zero(&self, input: &ShaderInput) -> bool {
        input.link.is_none() && ((input.socket_type == SocketType::Float && input.float_value == 0.0)
            || (input.socket_type.is_float3() && input.float3_value == Float3::default()))
    }
    pub fn is_one(&self, input: &ShaderInput) -> bool {
        input.link.is_none() && ((input.socket_type == SocketType::Float && input.float_value == 1.0)
            || (input.socket_type.is_float3() && input.float3_value == Float3::splat(1.0)))
    }
    fn fold_mix_like(&self, ty: NodeMix, clamp: bool, fac_name: &str,
                     a_name: &str, b_name: &str, clamp_factor: bool) -> FoldAction {
        let (Some(fac), Some(a), Some(b)) = (self.inp(fac_name), self.inp(a_name), self.inp(b_name))
        else { return FoldAction::None };
        let fac_v = if clamp_factor { saturate(fac.float_value) } else { fac.float_value };
        let fac_zero = fac.link.is_none() && fac_v == 0.0;
        let fac_one = fac.link.is_none() && fac_v == 1.0;
        if fac_zero && !matches!(ty, NodeMix::Light | NodeMix::Dodge | NodeMix::Burn) {
            if let Some(act) = self.try_bypass_or_make_constant(a, clamp) { return act; }
        }
        let same_link = a.link.is_some() && a.link == b.link;
        let same_const = a.link.is_none() && b.link.is_none()
            && a.float3_value == b.float3_value && a.float_value == b.float_value;
        match ty {
            NodeMix::Blend => {
                if same_link || same_const {
                    if let Some(act) = self.try_bypass_or_make_constant(a, clamp) { return act; }
                }
                if fac_one {
                    if let Some(act) = self.try_bypass_or_make_constant(b, clamp) { return act; }
                }
            }
            NodeMix::Add => {
                if self.is_zero(a) && fac_one {
                    if let Some(act) = self.try_bypass_or_make_constant(b, clamp) { return act; }
                } else if self.is_zero(b) {
                    if let Some(act) = self.try_bypass_or_make_constant(a, clamp) { return act; }
                }
            }
            NodeMix::Sub => {
                if self.is_zero(b) {
                    if let Some(act) = self.try_bypass_or_make_constant(a, clamp) { return act; }
                } else if same_link && fac_one { return self.make_zero(); }
            }
            NodeMix::Mul => {
                if self.is_one(a) && fac_one {
                    if let Some(act) = self.try_bypass_or_make_constant(b, clamp) { return act; }
                } else if self.is_one(b) {
                    if let Some(act) = self.try_bypass_or_make_constant(a, clamp) { return act; }
                } else if self.is_zero(a) || (self.is_zero(b) && fac_one) {
                    return self.make_zero();
                }
            }
            NodeMix::Div => {
                if self.is_one(b) {
                    if let Some(act) = self.try_bypass_or_make_constant(a, clamp) { return act; }
                } else if self.is_zero(a) { return self.make_zero(); }
            }
            _ => {}
        }
        FoldAction::None
    }
    pub fn fold_mix(&self, ty: NodeMix, clamp: bool) -> FoldAction {
        self.fold_mix_like(ty, clamp, "Fac", "Color1", "Color2", true)
    }
    pub fn fold_mix_color(&self, ty: NodeMix, clamp_factor: bool, clamp: bool) -> FoldAction {
        self.fold_mix_like(ty, clamp, "Factor", "A", "B", clamp_factor)
    }
    pub fn fold_mix_float(&self, clamp_factor: bool, clamp: bool) -> FoldAction {
        self.fold_mix_like(NodeMix::Blend, clamp, "Factor", "A", "B", clamp_factor)
    }
    pub fn fold_math(&self, ty: NodeMathType) -> FoldAction {
        let (Some(a), Some(b)) = (self.inp("Value1"), self.inp("Value2"))
        else { return FoldAction::None };
        let by = |i: &ShaderInput| self.try_bypass_or_make_constant(i, false).unwrap_or(FoldAction::None);
        match ty {
            NodeMathType::Add => if self.is_zero(a) { by(b) } else if self.is_zero(b) { by(a) } else { FoldAction::None },
            NodeMathType::Subtract => if self.is_zero(b) { by(a) } else { FoldAction::None },
            NodeMathType::Multiply => {
                if self.is_one(a) { by(b) } else if self.is_one(b) { by(a) }
                else if self.is_zero(a) || self.is_zero(b) { self.make_zero() } else { FoldAction::None }
            }
            NodeMathType::Divide => {
                if self.is_one(b) { by(a) } else if self.is_zero(a) { self.make_zero() } else { FoldAction::None }
            }
            NodeMathType::Power => {
                if self.is_one(a) || self.is_zero(b) { self.make_one() }
                else if self.is_one(b) { by(a) } else { FoldAction::None }
            }
            _ => FoldAction::None,
        }
    }
    pub fn fold_vector_math(&self, ty: NodeVectorMathType) -> FoldAction {
        let (Some(a), Some(b)) = (self.inp("Vector1"), self.inp("Vector2"))
        else { return FoldAction::None };
        let scale = self.inp("Scale");
        let by = |i: &ShaderInput| self.try_bypass_or_make_constant(i, false).unwrap_or(FoldAction::None);
        match ty {
            NodeVectorMathType::Add => if self.is_zero(a) { by(b) } else if self.is_zero(b) { by(a) } else { FoldAction::None },
            NodeVectorMathType::Subtract => if self.is_zero(b) { by(a) } else { FoldAction::None },
            NodeVectorMathType::Multiply => {
                if self.is_zero(a) || self.is_zero(b) { self.make_zero() }
                else if self.is_one(a) { by(b) } else if self.is_one(b) { by(a) } else { FoldAction::None }
            }
            NodeVectorMathType::Divide => {
                if self.is_zero(a) || self.is_zero(b) { self.make_zero() }
                else if self.is_one(b) { by(a) } else { FoldAction::None }
            }
            NodeVectorMathType::DotProduct | NodeVectorMathType::CrossProduct => {
                if self.is_zero(a) || self.is_zero(b) { self.make_zero() } else { FoldAction::None }
            }
            NodeVectorMathType::Length | NodeVectorMathType::Absolute => {
                if self.is_zero(a) { self.make_zero() } else { FoldAction::None }
            }
            NodeVectorMathType::Scale => {
                if self.is_zero(a) || scale.map(|s| self.is_zero(s)).unwrap_or(false) { self.make_zero() }
                else if scale.map(|s| self.is_one(s)).unwrap_or(false) { by(a) } else { FoldAction::None }
            }
            _ => FoldAction::None,
        }
    }
    pub fn fold_mapping(&self, ty: NodeMappingType) -> FoldAction {
        let (Some(vector), Some(location), Some(rotation), Some(scale)) =
            (self.inp("Vector"), self.inp("Location"), self.inp("Rotation"), self.inp("Scale"))
        else { return FoldAction::None };
        if self.is_zero(scale) { return self.make_zero(); }
        if (self.is_zero(location) || ty == NodeMappingType::Vector)
            && self.is_zero(rotation) && self.is_one(scale) {
            return self.try_bypass_or_make_constant(vector, false).unwrap_or(FoldAction::None);
        }
        FoldAction::None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn folder(inputs: Vec<ShaderInput>, out: SocketType) -> ConstantFolder {
        ConstantFolder::new(ShaderNode { name: "n".into(), inputs, outputs: vec![] },
            ShaderOutput { name: "o".into(), socket_type: out, links: vec![] }, None)
    }
    fn f(name: &str, v: f32) -> ShaderInput {
        ShaderInput { float_value: v, ..ShaderInput::new(name, SocketType::Float) }
    }
    #[test] fn math_and_mix() {
        let cf = folder(vec![f("Value1", 0.0), f("Value2", 2.0)], SocketType::Float);
        assert!(cf.all_inputs_constant());
        assert_eq!(cf.fold_math(NodeMathType::Add), FoldAction::MakeConstantFloat(2.0));
        assert_eq!(cf.fold_math(NodeMathType::Multiply), FoldAction::MakeConstantFloat(0.0));
        let cf = folder(vec![f("Factor", 0.0),
                             ShaderInput::linked("A", SocketType::Float, 9), f("B", 1.0)],
                        SocketType::Float);
        assert_eq!(cf.fold_mix_float(true, false), FoldAction::Bypass(9));
        assert_eq!(cf.make_constant_clamp_f(2.0, true), FoldAction::MakeConstantFloat(1.0));
    }
}
