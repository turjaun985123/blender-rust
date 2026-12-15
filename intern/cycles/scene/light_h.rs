//! Rust mirror of upstream `intern/cycles/scene/light.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light.h";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written";

//! Light node declarations and light manager record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn one() -> Self { Self { x: 1.0, y: 1.0, z: 1.0 } }
    pub fn is_zero(&self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum LightType {
    #[default] Point = 0, Sun = 1, Background = 2, Area = 3, Spot = 4,
    Triangle = 5 }
pub const LIGHT_TYPE_ENUM: &[(&str, i32)] = &[("point", 0), ("sun", 1),
    ("background", 2), ("area", 3), ("spot", 4)];
pub const PRIMITIVE_LAMP: u32 = 1 << 5;
/// Shared `Light` socket fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub light_type: LightType, pub strength: Float3,
    pub cast_shadow: bool, pub use_mis: bool, pub use_caustics: bool,
    pub is_enabled: bool, pub max_bounces: i32, pub normalize: bool,
    pub shader_id: Option<i32>,
}
impl Default for Light {
    fn default() -> Self {
        Self { light_type: LightType::Point, strength: Float3::one(),
            cast_shadow: true, use_mis: false, use_caustics: false,
            is_enabled: true, max_bounces: 1024, normalize: true,
            shader_id: None }
    }
}
impl Light {
    pub fn is_spot_light(&self) -> bool { self.light_type == LightType::Spot }
    pub fn is_point_light(&self) -> bool { self.light_type == LightType::Point }
    pub fn is_area_light(&self) -> bool { self.light_type == LightType::Area }
    pub fn is_sun_light(&self) -> bool { self.light_type == LightType::Sun }
    pub fn is_background_light(&self) -> bool {
        self.light_type == LightType::Background }
    pub fn is_distant_light(&self) -> bool {
        self.is_sun_light() || self.is_background_light() }
    pub fn primitive_type(&self) -> u32 { PRIMITIVE_LAMP }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight { pub light: Light, pub radius: f32, pub is_sphere: bool }
impl Default for PointLight {
    fn default() -> Self {
        Self { light: Light::default(), radius: 0.0, is_sphere: true } }
}
impl PointLight {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { "point_light" }
    pub fn is_traceable(&self) -> bool { self.radius > 0.0 }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotLight { pub point: PointLight, pub angle: f32, pub smooth: f32 }
impl Default for SpotLight {
    fn default() -> Self {
        let mut point = PointLight::default();
        point.light.light_type = LightType::Spot;
        Self { point, angle: std::f32::consts::FRAC_PI_4, smooth: 0.0 } }
}
impl SpotLight {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { "spot_light" }
    pub fn is_traceable(&self) -> bool { self.point.is_traceable() }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaLight {
    pub light: Light, pub sizeu: f32, pub sizev: f32,
    pub ellipse: bool, pub spread: f32, pub is_portal: bool,
}
impl Default for AreaLight {
    fn default() -> Self {
        let mut light = Light::default(); light.light_type = LightType::Area;
        Self { light, sizeu: 1.0, sizev: 1.0, ellipse: false,
               spread: std::f32::consts::PI, is_portal: false } }
}
impl AreaLight {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { "area_light" }
    pub fn is_traceable(&self) -> bool { self.sizeu * self.sizev > 0.0 }
    pub fn is_portal_light(&self) -> bool { self.is_portal }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunLight { pub light: Light, pub angle: f32 }
impl Default for SunLight {
    fn default() -> Self {
        let mut light = Light::default(); light.light_type = LightType::Sun;
        Self { light, angle: 0.0 } }
}
impl SunLight {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { "sun_light" }
    pub fn is_traceable(&self) -> bool { false }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackgroundLight {
    pub light: Light, pub map_resolution: i32, pub average_radiance: f32 }
impl Default for BackgroundLight {
    fn default() -> Self {
        let mut light = Light::default();
        light.light_type = LightType::Background;
        Self { light, map_resolution: 0, average_radiance: 0.0 } }
}
impl BackgroundLight {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { "background_light" }
    pub fn is_traceable(&self) -> bool { false }
}
pub const MESH_NEED_REBUILD: u32 = 1 << 0;
pub const EMISSIVE_MESH_MODIFIED: u32 = 1 << 1;
pub const LIGHT_MODIFIED: u32 = 1 << 2;
pub const LIGHT_ADDED: u32 = 1 << 3;
pub const LIGHT_REMOVED: u32 = 1 << 4;
pub const OBJECT_MANAGER: u32 = 1 << 5;
pub const SHADER_COMPILED: u32 = 1 << 6;
pub const SHADER_MODIFIED: u32 = 1 << 7;
pub const UPDATE_ALL: u32 = u32::MAX;
pub const UPDATE_NONE: u32 = 0;
/// IES slot record (`LightManager::IESSlot`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IesSlot { pub content: String, pub hash: u32, pub users: i32 }
/// `LightManager` record.
#[derive(Clone, Debug, PartialEq)]
pub struct LightManager {
    pub need_update_background: bool,
    pub ies_slots: Vec<Option<IesSlot>>,
    pub last_background_enabled: bool,
    pub last_background_resolution: i32,
    pub update_flags: u32,
}
impl Default for LightManager {
    fn default() -> Self {
        Self { need_update_background: true, ies_slots: Vec::new(),
            last_background_enabled: false, last_background_resolution: 0,
            update_flags: UPDATE_ALL } }
}
impl LightManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self, flag: u32) { self.update_flags |= flag; }
    pub fn need_update(&self) -> bool { self.update_flags != UPDATE_NONE }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        assert_eq!(Light::default().max_bounces, 1024);
        assert!((SpotLight::default().angle
            - std::f32::consts::FRAC_PI_4).abs() < 1e-7);
        assert!(AreaLight::default().is_traceable());
        assert!(!SunLight::default().is_traceable());
        assert!(LightManager::new().need_update());
    }
}
