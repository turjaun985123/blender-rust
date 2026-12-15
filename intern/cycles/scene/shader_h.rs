//! Rust mirror of upstream `intern/cycles/scene/shader.h`.
//!
//! Shader node declaration (sockets, compiled-info flags, emission
//! estimate, attribute requests, OSL cache) and shader-manager base
//! surface with update flags and colour-transform state.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/shader.h";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "shader";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn is_zero(self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShadingSystem { Osl = 0, Svm = 1 }
impl Default for ShadingSystem { fn default() -> Self { Self::Svm } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeSampling {
    Distance = 0, Equiangular = 1, MultipleImportance = 2, Num = 3,
}
impl Default for VolumeSampling {
    fn default() -> Self { Self::MultipleImportance }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeInterpolation { Linear = 0, Cubic = 1, Num = 2 }
impl Default for VolumeInterpolation {
    fn default() -> Self { Self::Linear }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DisplacementMethod { Bump = 0, True = 1, Both = 2, Num = 3 }
impl Default for DisplacementMethod {
    fn default() -> Self { Self::Bump }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EmissionSampling {
    None = 0, Auto = 1, Front = 2, Back = 3, FrontBack = 4, Num = 5,
}
impl Default for EmissionSampling {
    fn default() -> Self { Self::Auto }
}

/// Socket table: (name, UI name, kind, default description).
pub const SOCKETS: &[(&str, &str, &str, &str)] = &[
    ("emission_sampling_method", "Emission Sampling Method", "enum", "auto"),
    ("use_transparent_shadow", "Use Transparent Shadow", "bool", "true"),
    ("use_bump_map_correction", "Bump Map Correction", "bool", "true"),
    ("volume_sampling_method", "Volume Sampling Method", "enum", "multiple_importance"),
    ("volume_interpolation_method", "Volume Interpolation Method", "enum", "linear"),
    ("volume_step_rate", "Volume Step Rate", "float", "1"),
    ("displacement_method", "Displacement Method", "enum", "bump"),
    ("pass_id", "Pass ID", "int", "0"),
];
pub const EMISSION_SAMPLING_ENUM: &[(&str, EmissionSampling)] = &[
    ("none", EmissionSampling::None), ("auto", EmissionSampling::Auto),
    ("front", EmissionSampling::Front), ("back", EmissionSampling::Back),
    ("front_back", EmissionSampling::FrontBack),
];
pub const VOLUME_SAMPLING_ENUM: &[(&str, VolumeSampling)] = &[
    ("distance", VolumeSampling::Distance),
    ("equiangular", VolumeSampling::Equiangular),
    ("multiple_importance", VolumeSampling::MultipleImportance),
];
pub const VOLUME_INTERPOLATION_ENUM: &[(&str, VolumeInterpolation)] = &[
    ("linear", VolumeInterpolation::Linear),
    ("cubic", VolumeInterpolation::Cubic),
];
pub const DISPLACEMENT_METHOD_ENUM: &[(&str, DisplacementMethod)] = &[
    ("bump", DisplacementMethod::Bump), ("true", DisplacementMethod::True),
    ("both", DisplacementMethod::Both),
];

/// Attribute request set stand-in (standard ids + named attributes).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributeRequestSet {
    pub standard: Vec<i32>,
    pub named: Vec<String>,
}
impl AttributeRequestSet {
    pub fn add_standard(&mut self, std: i32) {
        if !self.standard.contains(&std) { self.standard.push(std); }
    }
    pub fn add_named(&mut self, name: &str) {
        if !self.named.iter().any(|n| n == name) {
            self.named.push(name.to_string());
        }
    }
    pub fn clear(&mut self) {
        self.standard.clear();
        self.named.clear();
    }
    pub fn modified(&self, other: &Self) -> bool { self != other }
}

/// Compiled OSL group handles per device (ids; 0 = none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OslCache {
    pub surface: u64,
    pub bump: u64,
    pub displacement: u64,
    pub volume: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shader {
    pub name: String,
    pub has_graph: bool,
    pub pass_id: i32,
    pub emission_sampling_method: EmissionSampling,
    pub use_transparent_shadow: bool,
    pub use_bump_map_correction: bool,
    pub volume_sampling_method: VolumeSampling,
    pub volume_interpolation_method: VolumeInterpolation,
    pub volume_step_rate: f32,
    pub displacement_method: DisplacementMethod,
    pub prev_volume_step_rate: f32,
    pub prev_has_surface_shadow_transparency: bool,
    pub need_update_uvs: bool,
    pub need_update_attribute: bool,
    pub need_update_displacement: bool,
    pub need_update_shadow_transparency: bool,
    pub shadow_transparency_needs_realloc: bool,
    pub has_volume_connected: bool,
    pub has_surface: bool,
    pub has_surface_transparent: bool,
    pub has_surface_raytrace: bool,
    pub has_volume: bool,
    pub has_displacement: bool,
    pub has_surface_bssrdf: bool,
    pub has_bump_from_surface: bool,
    pub has_bump_from_displacement: bool,
    pub has_bssrdf_bump: bool,
    pub has_surface_spatial_varying: bool,
    pub has_volume_spatial_varying: bool,
    pub has_volume_attribute_dependency: bool,
    pub has_light_path_node: bool,
    pub has_aov_output_node: bool,
    pub has_time_dependency: bool,
    pub has_dispersion: bool,
    pub emission_estimate: Float3,
    pub emission_sampling: EmissionSampling,
    pub emission_is_constant: bool,
    pub attributes: AttributeRequestSet,
    pub global_attributes: AttributeRequestSet,
    pub id: u32,
    pub reference_count: usize,
    pub modified: bool,
    pub osl_cache: Vec<(u64, OslCache)>,
}
impl Default for Shader {
    fn default() -> Self {
        Self {
            name: String::new(), has_graph: false, pass_id: 0,
            emission_sampling_method: EmissionSampling::Auto,
            use_transparent_shadow: true, use_bump_map_correction: true,
            volume_sampling_method: VolumeSampling::MultipleImportance,
            volume_interpolation_method: VolumeInterpolation::Linear,
            volume_step_rate: 1.0,
            displacement_method: DisplacementMethod::Bump,
            prev_volume_step_rate: 0.0,
            prev_has_surface_shadow_transparency: false,
            need_update_uvs: true, need_update_attribute: true,
            need_update_displacement: true,
            need_update_shadow_transparency: true,
            shadow_transparency_needs_realloc: true,
            has_volume_connected: false, has_surface: false,
            has_surface_transparent: false, has_surface_raytrace: false,
            has_volume: false, has_displacement: false,
            has_surface_bssrdf: false, has_bump_from_surface: false,
            has_bump_from_displacement: false, has_bssrdf_bump: false,
            has_surface_spatial_varying: false,
            has_volume_spatial_varying: false,
            has_volume_attribute_dependency: false,
            has_light_path_node: false, has_aov_output_node: false,
            has_time_dependency: false, has_dispersion: false,
            emission_estimate: Float3::default(),
            emission_sampling: EmissionSampling::None,
            emission_is_constant: true,
            attributes: AttributeRequestSet::default(),
            global_attributes: AttributeRequestSet::default(),
            id: u32::MAX, reference_count: 0, modified: false,
            osl_cache: Vec::new(),
        }
    }
}
impl Shader {
    pub fn new() -> Self { Self::default() }
    pub fn has_surface_link(&self) -> bool {
        self.has_surface || self.has_displacement
    }
    pub fn need_update_geometry(&self) -> bool {
        self.need_update_uvs || self.need_update_attribute
            || self.need_update_displacement
    }
    pub fn has_surface_shadow_transparency(&self) -> bool {
        self.use_transparent_shadow && self.has_surface_transparent
    }
}

pub mod manager_flags {
    pub const SHADER_ADDED: u32 = 1 << 0;
    pub const SHADER_MODIFIED: u32 = 1 << 2;
    pub const UPDATE_ALL: u32 = !0u32;
    pub const UPDATE_NONE: u32 = 0;
}

/// Shader-manager base state (SVM/OSL managers derive upstream).
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderManager {
    pub update_flags: u32,
    pub use_osl: bool,
    pub unique_attribute_id: Vec<(String, u64)>,
    pub bsdf_table_offsets: Vec<(usize, usize)>,
    pub thin_film_table_offset: i64,
    pub xyz_to_r: Float3,
    pub xyz_to_g: Float3,
    pub xyz_to_b: Float3,
    pub rgb_to_y: Float3,
    pub white_xyz: Float3,
    pub rec709_to_r: Float3,
    pub rec709_to_g: Float3,
    pub rec709_to_b: Float3,
    pub scene_linear_interop_id: String,
    pub thin_film_table: Vec<f32>,
}
impl Default for ShaderManager {
    fn default() -> Self {
        Self {
            update_flags: manager_flags::UPDATE_ALL, use_osl: false,
            unique_attribute_id: Vec::new(), bsdf_table_offsets: Vec::new(),
            thin_film_table_offset: -1,
            xyz_to_r: Float3::default(), xyz_to_g: Float3::default(),
            xyz_to_b: Float3::default(), rgb_to_y: Float3::default(),
            white_xyz: Float3::default(), rec709_to_r: Float3::default(),
            rec709_to_g: Float3::default(), rec709_to_b: Float3::default(),
            scene_linear_interop_id: String::new(), thin_film_table: Vec::new(),
        }
    }
}
impl ShaderManager {
    pub fn new() -> Self { Self::default() }
    pub fn need_update(&self) -> bool {
        self.update_flags != manager_flags::UPDATE_NONE
    }
    pub fn tag_update(&mut self, _flag: u32) {
        // Upstream updates everything for now.
        self.update_flags = manager_flags::UPDATE_ALL;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enum_values() {
        assert_eq!(ShadingSystem::Osl as i32, 0);
        assert_eq!(ShadingSystem::Svm as i32, 1);
        assert_eq!(VolumeSampling::MultipleImportance as i32, 2);
        assert_eq!(VolumeInterpolation::Cubic as i32, 1);
        assert_eq!(DisplacementMethod::Both as i32, 2);
        assert_eq!(EmissionSampling::FrontBack as i32, 4);
    }
    #[test]
    fn shader_defaults() {
        let s = Shader::new();
        assert_eq!(s.id, u32::MAX);
        assert!(s.use_transparent_shadow && s.use_bump_map_correction);
        assert_eq!(s.volume_step_rate, 1.0);
        assert!(s.need_update_geometry());
        assert!(!s.has_surface_link());
        assert_eq!(s.emission_sampling, EmissionSampling::None);
        assert!(s.emission_is_constant);
    }
    #[test]
    fn manager_flags() {
        assert_eq!(manager_flags::SHADER_ADDED, 1);
        assert_eq!(manager_flags::SHADER_MODIFIED, 4);
        let mut m = ShaderManager::new();
        assert!(m.need_update());
        m.update_flags = manager_flags::UPDATE_NONE;
        m.tag_update(manager_flags::SHADER_ADDED);
        assert!(m.need_update());
    }
}
