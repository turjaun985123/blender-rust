//! Rust mirror of upstream `intern/cycles/scene/shader.cpp`.
//!
//! Shader socket defaults, emission estimation over a stand-in node
//! tree, tag/update bookkeeping, manager device packing plans, default
//! shaders, kernel-feature gathering, colour transforms and thin-film
//! table computation. BSDF lookup table contents live in
//! `shader.tables` upstream and are represented by name/offset here.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/shader.cpp";
pub const ORIGINAL_LINES: u32 = 1075;
pub const STATUS: &str = "written-partial";
// Omissions: SVM/OSL compilation (manager specific update is a plan),
// shader.tables BSDF table data (names/offsets only), ColorSpaceManager
// OCIO lookups (matrices supplied by caller), murmur3 exact values
// (FNV-1a stand-in, manifest format preserved), device copies.

use std::collections::BTreeSet;

pub const NODE_TYPE_NAME: &str = "shader";
pub const THIN_FILM_TABLE_SIZE: usize = 512;
pub const TABLE_OFFSET_INVALID: i64 = -1;
pub const ATTR_STD_NUM: u64 = 40;
pub const ATTR_STD_POSITION_UNDISPLACED: i32 = 14;
pub const ATTR_STD_NORMAL_UNDISPLACED: i32 = 15;
pub const SHADER_SMOOTH_NORMAL: i32 = 1 << 31;
pub const SHADER_CAST_SHADOW: i32 = 1 << 30;
pub const SHADER_USE_MIS: i32 = 1 << 28;
pub const SHADER_EXCLUDE_ANY: i32 =
    (1 << 27) | (1 << 26) | (1 << 25) | (1 << 24) | (1 << 23) | (1 << 22);
pub const SHADER_MASK: i32 =
    !(SHADER_SMOOTH_NORMAL | SHADER_CAST_SHADOW | SHADER_USE_MIS | SHADER_EXCLUDE_ANY);

pub mod feature {
    pub const NODE_BSDF: u64 = 1 << 0;
    pub const NODE_EMISSION: u64 = 1 << 1;
    pub const NODE_VOLUME: u64 = 1 << 2;
    pub const NODE_BUMP: u64 = 1 << 3;
    pub const NODE_BUMP_STATE: u64 = 1 << 4;
    pub const SUBSURFACE: u64 = 1 << 17;
    pub const VOLUME: u64 = 1 << 18;
    pub const TRANSPARENT: u64 = 1 << 19;
    pub const OSL_SHADING: u64 = 1 << 26;
}
pub mod sd_flag {
    pub const REQUIRES_WAVELENGTH: u32 = 1 << 12;
    pub const HAS_LIGHT_PATH_NODE: u32 = 1 << 13;
    pub const HAS_BUMP_FROM_SURFACE: u32 = 1 << 14;
    pub const USE_BUMP_MAP_CORRECTION: u32 = 1 << 15;
    pub const MIS_FRONT: u32 = 1 << 16;
    pub const HAS_TRANSPARENT_SHADOW: u32 = 1 << 17;
    pub const HAS_VOLUME: u32 = 1 << 18;
    pub const HAS_ONLY_VOLUME: u32 = 1 << 19;
    pub const HETEROGENEOUS_VOLUME: u32 = 1 << 20;
    pub const HAS_BSSRDF_BUMP: u32 = 1 << 21;
    pub const VOLUME_EQUIANGULAR: u32 = 1 << 22;
    pub const VOLUME_MIS: u32 = 1 << 23;
    pub const VOLUME_CUBIC: u32 = 1 << 24;
    pub const HAS_BUMP_FROM_DISPLACEMENT: u32 = 1 << 25;
    pub const HAS_DISPLACEMENT: u32 = 1 << 26;
    pub const HAS_CONSTANT_EMISSION: u32 = 1 << 27;
    pub const NEED_VOLUME_ATTRIBUTES: u32 = 1 << 28;
    pub const HAS_EMISSION: u32 = 1 << 29;
    pub const HAS_RAYTRACE: u32 = 1 << 30;
    pub const MIS_BACK: u32 = 1 << 31;
}
pub mod manager_flags {
    pub const SHADER_ADDED: u32 = 1 << 0;
    pub const SHADER_MODIFIED: u32 = 1 << 2;
    pub const UPDATE_ALL: u32 = !0u32;
    pub const UPDATE_NONE: u32 = 0;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn is_zero(self) -> bool { self == Self::ZERO }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn mul(self, o: Self) -> Self {
        Self::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn max_abs(self) -> f32 {
        self.x.abs().max(self.y.abs()).max(self.z.abs())
    }
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EmissionSampling {
    None = 0, Auto = 1, Front = 2, Back = 3, FrontBack = 4, Num = 5,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeSampling {
    Distance = 0, Equiangular = 1, MultipleImportance = 2, Num = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VolumeInterpolation { Linear = 0, Cubic = 1, Num = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DisplacementMethod { Bump = 0, True = 1, Both = 2, Num = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShadingSystem { Osl = 0, Svm = 1 }

pub const SOCKETS: &[(&str, &str, &str)] = &[
    ("emission_sampling_method", "Emission Sampling Method", "auto"),
    ("use_transparent_shadow", "Use Transparent Shadow", "true"),
    ("use_bump_map_correction", "Bump Map Correction", "true"),
    ("volume_sampling_method", "Volume Sampling Method", "multiple_importance"),
    ("volume_interpolation_method", "Volume Interpolation Method", "linear"),
    ("volume_step_rate", "Volume Step Rate", "1"),
    ("displacement_method", "Displacement Method", "bump"),
    ("pass_id", "Pass ID", "0"),
];

/// Stand-in shader-graph node for emission estimation / feature scans.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphNode {
    pub kind: String,
    pub special_type: i32,
    pub color: Float3,
    pub color_linked: bool,
    pub strength: f32,
    pub strength_linked: Option<Box<GraphNode>>,
    pub fac: f32,
    pub fac_linked: bool,
    pub closure1: Option<Box<GraphNode>>,
    pub closure2: Option<Box<GraphNode>>,
    pub closure_inputs: Vec<GraphNode>,
    pub has_surface_emission: bool,
    pub has_surface_transparent: bool,
    pub has_surface_bssrdf: bool,
    pub output_is_closure: bool,
    pub from_auto_conversion: bool,
    pub feature: u64,
    pub closure_is_volume: bool,
    pub attributes: Vec<i32>,
    pub global_attributes: Vec<i32>,
    pub has_linked_aov_input: bool,
}
impl Default for GraphNode {
    fn default() -> Self {
        Self {
            kind: String::new(), special_type: 0, color: Float3::ONE,
            color_linked: false, strength: 1.0, strength_linked: None,
            fac: 0.5, fac_linked: false, closure1: None, closure2: None,
            closure_inputs: Vec::new(), has_surface_emission: false,
            has_surface_transparent: false, has_surface_bssrdf: false,
            output_is_closure: true, from_auto_conversion: false,
            feature: 0, closure_is_volume: false, attributes: Vec::new(),
            global_attributes: Vec::new(), has_linked_aov_input: false,
        }
    }
}
pub const SPECIAL_OUTPUT_AOV: i32 = 10;
pub const SPECIAL_LIGHT_PATH: i32 = 11;
pub const SPECIAL_SCENE_TIME: i32 = 12;
pub const SPECIAL_CLOSURE: i32 = 6;

/// Recursive emission estimate; sets `is_constant` false when the value
/// cannot be proven constant. Mirrors the upstream node-kind dispatch.
pub fn output_estimate_emission(node: Option<&GraphNode>,
                                is_constant: &mut bool) -> Float3 {
    let Some(node) = node else { return Float3::ZERO };
    match node.kind.as_str() {
        "emission" | "background" | "principled_bsdf" | "openpbr_bsdf" => {
            if node.kind == "principled_bsdf" || node.kind == "openpbr_bsdf" {
                *is_constant = false;
            }
            let mut estimate = Float3::ONE;
            if node.color_linked {
                *is_constant = false;
            } else {
                estimate = estimate.mul(node.color);
            }
            if let Some(linked) = &node.strength_linked {
                *is_constant = false;
                estimate = estimate.mul(
                    output_estimate_emission(Some(linked), is_constant));
            } else {
                estimate = estimate.scale(node.strength);
            }
            estimate
        }
        "light_falloff" | "ies_light" => {
            *is_constant = false;
            match &node.strength_linked {
                Some(linked) => output_estimate_emission(Some(linked), is_constant),
                None => Float3::new(node.strength, node.strength, node.strength),
            }
        }
        "add_closure" => {
            let e1 = output_estimate_emission(node.closure1.as_deref(), is_constant);
            let e2 = output_estimate_emission(node.closure2.as_deref(), is_constant);
            e1.add(e2)
        }
        "mix_closure" => {
            let e1 = output_estimate_emission(node.closure1.as_deref(), is_constant);
            let e2 = output_estimate_emission(node.closure2.as_deref(), is_constant);
            if node.fac_linked {
                *is_constant = false;
                e1.add(e2)
            } else {
                e1.scale(1.0 - node.fac).add(e2.scale(node.fac))
            }
        }
        _ => {
            if node.output_is_closure {
                let mut estimate = if node.has_surface_emission {
                    *is_constant = false;
                    Float3::ONE
                } else {
                    Float3::ZERO
                };
                for input in &node.closure_inputs {
                    estimate = estimate.add(
                        output_estimate_emission(Some(input), is_constant));
                }
                estimate
            } else {
                *is_constant = false;
                Float3::ONE
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributeRequestSet {
    pub standard: Vec<i32>,
    pub named: Vec<String>,
}
impl AttributeRequestSet {
    pub fn add_standard(&mut self, std: i32) {
        if !self.standard.contains(&std) { self.standard.push(std); }
    }
    pub fn clear(&mut self) {
        self.standard.clear();
        self.named.clear();
    }
    pub fn modified(&self, other: &Self) -> bool { self != other }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shader {
    pub name: String,
    pub pass_id: i32,
    pub emission_sampling_method: EmissionSampling,
    pub use_transparent_shadow: bool,
    pub use_bump_map_correction: bool,
    pub volume_sampling_method: VolumeSampling,
    pub volume_interpolation_method: VolumeInterpolation,
    pub volume_step_rate: f32,
    pub displacement_method: DisplacementMethod,
    pub displacement_method_modified: bool,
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
    pub graph_nodes: Vec<GraphNode>,
    pub surface_linked: bool,
    pub volume_linked: bool,
    pub displacement_linked: bool,
    pub displacement_hash: String,
    pub proxy_nodes_removed: bool,
}
impl Default for Shader {
    fn default() -> Self {
        Self {
            name: String::new(), pass_id: 0,
            emission_sampling_method: EmissionSampling::Auto,
            use_transparent_shadow: true, use_bump_map_correction: true,
            volume_sampling_method: VolumeSampling::MultipleImportance,
            volume_interpolation_method: VolumeInterpolation::Linear,
            volume_step_rate: 1.0, displacement_method: DisplacementMethod::Bump,
            displacement_method_modified: false, prev_volume_step_rate: 0.0,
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
            emission_estimate: Float3::ZERO,
            emission_sampling: EmissionSampling::None,
            emission_is_constant: true,
            attributes: AttributeRequestSet::default(),
            global_attributes: AttributeRequestSet::default(),
            id: u32::MAX, reference_count: 0, modified: false,
            graph_nodes: Vec::new(), surface_linked: false,
            volume_linked: false, displacement_linked: false,
            displacement_hash: String::new(), proxy_nodes_removed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagUpdateNotes {
    pub light_shader_modified: bool,
    pub light_need_update_background: bool,
    pub geometry_shader_displacement_modified: bool,
    pub geometry_shader_attribute_modified: bool,
    pub geometry_need_flags_update: bool,
    pub object_need_flags_update: bool,
    pub volume_need_update_step_size: bool,
    pub procedural_tag_update: bool,
    pub added_transparent_for_aov: bool,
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
        if !self.use_transparent_shadow { return false; }
        self.graph_nodes.iter().any(|n| n.has_surface_transparent)
    }

    /// `surface_root` is the node feeding the Surface output, if any.
    pub fn estimate_emission(&mut self, surface_root: Option<&GraphNode>) {
        self.emission_is_constant = true;
        if self.graph_nodes.iter()
            .any(|n| n.special_type == SPECIAL_OUTPUT_AOV) {
            self.emission_is_constant = false;
        }
        let mut is_constant = self.emission_is_constant;
        self.emission_estimate =
            output_estimate_emission(surface_root, &mut is_constant);
        self.emission_is_constant = is_constant;
        if self.emission_estimate.is_zero() {
            self.emission_sampling = EmissionSampling::None;
        } else if self.emission_sampling_method == EmissionSampling::Auto {
            let mut scale = 1.0f32;
            if let Some(root) = surface_root {
                if root.kind == "emission" && root.from_auto_conversion {
                    scale = 0.1;
                }
            }
            self.emission_sampling =
                if self.emission_estimate.scale(scale).max_abs() > 0.5 {
                    EmissionSampling::FrontBack
                } else {
                    EmissionSampling::None
                };
        } else {
            self.emission_sampling = self.emission_sampling_method;
        }
    }

    /// Assign a new graph: proxy removal and displacement-hash compare
    /// happen before assignment upstream; volume-connected is recorded
    /// before optimisation can remove the volume subtree.
    pub fn set_graph(&mut self, nodes: Vec<GraphNode>, surface_linked: bool,
                     volume_linked: bool, displacement_linked: bool,
                     new_displacement_hash: &str) {
        self.proxy_nodes_removed = true;
        if self.displacement_method != DisplacementMethod::Bump
            && self.displacement_hash != new_displacement_hash {
            self.need_update_displacement = true;
        }
        self.graph_nodes = nodes;
        self.surface_linked = surface_linked;
        self.volume_linked = volume_linked;
        self.displacement_linked = displacement_linked;
        self.displacement_hash = new_displacement_hash.to_string();
        self.has_volume_connected = volume_linked
            || self.graph_nodes.iter().any(|n| n.kind == "implicit_volume");
    }

    pub fn tag_update(&mut self, is_background_shader: bool,
                      has_background_light: bool) -> TagUpdateNotes {
        let mut notes = TagUpdateNotes::default();
        self.modified = true;
        if self.emission_sampling != EmissionSampling::None {
            notes.light_shader_modified = true;
        }
        if is_background_shader {
            notes.light_need_update_background = true;
            if has_background_light { notes.light_shader_modified = true; }
        }
        self.has_surface = self.has_surface || self.surface_linked;
        self.has_displacement = self.has_displacement || self.displacement_linked;
        if !self.has_surface && !self.has_volume_connected {
            // AOV output needs a surface shader to run: add transparent.
            let needs = self.graph_nodes.iter().any(|n| {
                n.special_type == SPECIAL_OUTPUT_AOV && n.has_linked_aov_input
            });
            if needs {
                self.has_surface = true;
                self.surface_linked = true;
                notes.added_transparent_for_aov = true;
            }
        }
        let prev_attributes = self.attributes.clone();
        let prev_global = self.global_attributes.clone();
        self.attributes.clear();
        self.global_attributes.clear();
        for node in &self.graph_nodes {
            for std in &node.attributes { self.attributes.add_standard(*std); }
            for std in &node.global_attributes {
                self.global_attributes.add_standard(*std);
            }
        }
        if self.has_displacement {
            if self.displacement_method == DisplacementMethod::Both {
                self.attributes.add_standard(ATTR_STD_POSITION_UNDISPLACED);
                self.attributes.add_standard(ATTR_STD_NORMAL_UNDISPLACED);
            }
            if self.displacement_method_modified {
                self.need_update_displacement = true;
                notes.geometry_shader_displacement_modified = true;
                notes.object_need_flags_update = true;
            }
        }
        if self.attributes.modified(&prev_attributes)
            || self.global_attributes.modified(&prev_global) {
            self.need_update_attribute = true;
            notes.geometry_shader_attribute_modified = true;
            notes.procedural_tag_update = true;
        }
        if self.prev_has_surface_shadow_transparency
            != self.has_surface_shadow_transparency() {
            self.prev_has_surface_shadow_transparency =
                !self.prev_has_surface_shadow_transparency;
            self.shadow_transparency_needs_realloc = true;
        }
        self.need_update_shadow_transparency =
            self.prev_has_surface_shadow_transparency;
        if self.volume_step_rate != self.prev_volume_step_rate {
            notes.geometry_need_flags_update = true;
            notes.object_need_flags_update = true;
            notes.volume_need_update_step_size = true;
            self.prev_volume_step_rate = self.volume_step_rate;
        }
        notes
    }

    /// Returns true when a previously unused shader needs recompiling.
    pub fn tag_used(&mut self) -> bool {
        if self.reference_count == 0 {
            self.modified = true;
            return true;
        }
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelShader {
    pub flags: u32,
    pub pass_id: i32,
    pub constant_emission: [f32; 3],
    pub cryptomatte_id: f32,
}

pub fn hash_string(s: &str) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in s.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
pub fn hash_to_float(hash: u32) -> f32 {
    (hash & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}

/// 3x3 matrix as rows, for colour transforms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 { pub rows: [Float3; 3] }
impl Mat3 {
    pub const IDENTITY: Self = Self { rows: [
        Float3 { x: 1.0, y: 0.0, z: 0.0 },
        Float3 { x: 0.0, y: 1.0, z: 0.0 },
        Float3 { x: 0.0, y: 0.0, z: 1.0 }] };
    pub fn apply(&self, v: Float3) -> Float3 {
        Float3::new(self.rows[0].dot(v), self.rows[1].dot(v), self.rows[2].dot(v))
    }
    pub fn inverse(&self) -> Self {
        let (a, b, c) = (self.rows[0], self.rows[1], self.rows[2]);
        let det = a.x * (b.y * c.z - b.z * c.y)
            - a.y * (b.x * c.z - b.z * c.x)
            + a.z * (b.x * c.y - b.y * c.x);
        if det == 0.0 { return Self::IDENTITY; }
        let inv = 1.0 / det;
        Self { rows: [
            Float3::new((b.y * c.z - b.z * c.y) * inv,
                        (a.z * c.y - a.y * c.z) * inv,
                        (a.y * b.z - a.z * b.y) * inv),
            Float3::new((b.z * c.x - b.x * c.z) * inv,
                        (a.x * c.z - a.z * c.x) * inv,
                        (a.z * b.x - a.x * b.z) * inv),
            Float3::new((b.x * c.y - b.y * c.x) * inv,
                        (a.y * c.x - a.x * c.y) * inv,
                        (a.x * b.y - a.y * b.x) * inv),
        ] }
    }
    pub fn mul(&self, o: &Mat3) -> Self {
        let col = |j: usize| Float3::new(
            [o.rows[0].x, o.rows[0].y, o.rows[0].z][j],
            [o.rows[1].x, o.rows[1].y, o.rows[1].z][j],
            [o.rows[2].x, o.rows[2].y, o.rows[2].z][j]);
        Self { rows: [
            Float3::new(self.rows[0].dot(col(0)), self.rows[0].dot(col(1)),
                        self.rows[0].dot(col(2))),
            Float3::new(self.rows[1].dot(col(0)), self.rows[1].dot(col(1)),
                        self.rows[1].dot(col(2))),
            Float3::new(self.rows[2].dot(col(0)), self.rows[2].dot(col(1)),
                        self.rows[2].dot(col(2))),
        ] }
    }
}

pub const BSDF_TABLE_NAMES: &[&str] = &[
    "table_ggx_E", "table_ggx_Eavg", "table_ggx_glass_E",
    "table_ggx_glass_Eavg", "table_ggx_glass_inv_E",
    "table_ggx_glass_inv_Eavg", "table_sheen_ltc",
    "table_ggx_gen_schlick_ior_s", "table_ggx_gen_schlick_s",
];

#[derive(Clone, Debug, PartialEq)]
pub struct ShaderManager {
    pub update_flags: u32,
    pub use_osl: bool,
    pub unique_attribute_id: Vec<(String, u64)>,
    pub bsdf_tables: Vec<(String, usize)>,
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
    pub next_table_offset: usize,
}
impl Default for ShaderManager {
    fn default() -> Self {
        Self {
            update_flags: manager_flags::UPDATE_ALL, use_osl: false,
            unique_attribute_id: Vec::new(), bsdf_tables: Vec::new(),
            thin_film_table_offset: TABLE_OFFSET_INVALID,
            xyz_to_r: Float3::ZERO, xyz_to_g: Float3::ZERO,
            xyz_to_b: Float3::ZERO, rgb_to_y: Float3::ZERO,
            white_xyz: Float3::ZERO, rec709_to_r: Float3::ZERO,
            rec709_to_g: Float3::ZERO, rec709_to_b: Float3::ZERO,
            scene_linear_interop_id: String::new(), thin_film_table: Vec::new(),
            next_table_offset: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreUpdateNotes {
    pub has_volumes: bool,
    pub use_volumes_changed: bool,
    pub geometry_need_flags_update: bool,
    pub object_need_flags_update: bool,
    pub volume_need_update_step_size: bool,
    pub volume_tagged_shaders: Vec<usize>,
}

impl ShaderManager {
    pub fn new() -> Self { Self::default() }
    /// Manager creation: OSL only when requested and available.
    pub fn create(shadingsystem: ShadingSystem, has_osl: bool) -> Self {
        let mut mgr = Self::default();
        mgr.use_osl = has_osl && shadingsystem == ShadingSystem::Osl;
        mgr
    }
    pub fn need_update(&self) -> bool {
        self.update_flags != manager_flags::UPDATE_NONE
    }
    pub fn tag_update(&mut self, _flag: u32) {
        self.update_flags = manager_flags::UPDATE_ALL;
    }
    pub fn get_attribute_id_named(&mut self, name: &str) -> u64 {
        if let Some((_, id)) = self.unique_attribute_id.iter()
            .find(|(n, _)| n == name) {
            return *id;
        }
        let id = ATTR_STD_NUM + self.unique_attribute_id.len() as u64;
        self.unique_attribute_id.push((name.to_string(), id));
        id
    }
    pub fn get_attribute_id_standard(&self, std: i32) -> u64 { std as u64 }
    pub fn get_shader_id(&self, shader: &Shader, smooth: bool) -> i32 {
        let mut id = shader.id as i32;
        if smooth { id |= SHADER_SMOOTH_NORMAL; }
        id |= SHADER_CAST_SHADOW;
        id
    }

    /// Pre-update: assign ids, finalise modified graphs (flags reset and
    /// re-detected), track volume presence. `finalize` is represented by
    /// the graph facts already on each shader.
    pub fn device_update_pre(&mut self, shaders: &mut [Shader],
                             current_use_volumes: bool) -> PreUpdateNotes {
        let mut notes = PreUpdateNotes::default();
        if !self.need_update() { return notes; }
        for (i, shader) in shaders.iter_mut().enumerate() {
            shader.id = i as u32;
        }
        let mut has_volumes = false;
        for (i, shader) in shaders.iter_mut().enumerate() {
            if shader.modified {
                shader.has_bump_from_displacement =
                    shader.displacement_method != DisplacementMethod::True
                        && shader.surface_linked && shader.displacement_linked;
                shader.has_bssrdf_bump = shader.has_bump_from_displacement;
                shader.has_surface = shader.surface_linked;
                shader.has_surface_transparent = false;
                shader.has_surface_raytrace = false;
                shader.has_surface_bssrdf = false;
                shader.has_surface_spatial_varying = false;
                let prev_has_volume = shader.has_volume;
                shader.has_volume = shader.volume_linked;
                if shader.has_volume != prev_has_volume {
                    notes.geometry_need_flags_update = true;
                    notes.object_need_flags_update = true;
                    notes.volume_need_update_step_size = true;
                }
                if shader.has_volume || prev_has_volume {
                    notes.volume_tagged_shaders.push(i);
                }
                shader.has_volume_spatial_varying = false;
                shader.has_volume_attribute_dependency = false;
                shader.has_displacement = shader.displacement_linked;
                shader.has_bump_from_surface = false;
                shader.has_dispersion = false;
                shader.has_light_path_node = shader.graph_nodes.iter()
                    .any(|n| n.special_type == SPECIAL_LIGHT_PATH);
                shader.has_aov_output_node = shader.graph_nodes.iter()
                    .any(|n| n.special_type == SPECIAL_OUTPUT_AOV);
                shader.has_time_dependency = shader.graph_nodes.iter()
                    .any(|n| n.special_type == SPECIAL_SCENE_TIME);
            }
            if shader.reference_count > 0 {
                has_volumes |= shader.has_volume;
            }
        }
        notes.has_volumes = has_volumes;
        notes.use_volumes_changed = current_use_volumes != has_volumes;
        notes
    }

    /// Common device packing: kernel shader records + table offsets.
    pub fn device_update_common(&mut self, shaders: &[Shader])
        -> (Vec<KernelShader>, bool) {
        let mut records = Vec::with_capacity(shaders.len());
        let mut has_transparent_shadow = false;
        for shader in shaders {
            let mut flag = 0u32;
            match shader.emission_sampling {
                EmissionSampling::Front => flag |= sd_flag::MIS_FRONT,
                EmissionSampling::Back => flag |= sd_flag::MIS_BACK,
                EmissionSampling::FrontBack => {
                    flag |= sd_flag::MIS_FRONT | sd_flag::MIS_BACK;
                }
                _ => {}
            }
            if !shader.emission_estimate.is_zero() {
                flag |= sd_flag::HAS_EMISSION;
            }
            if shader.has_surface_transparent && shader.use_transparent_shadow {
                flag |= sd_flag::HAS_TRANSPARENT_SHADOW;
            }
            if shader.has_surface_raytrace { flag |= sd_flag::HAS_RAYTRACE; }
            if shader.has_volume {
                flag |= sd_flag::HAS_VOLUME | sd_flag::HAS_TRANSPARENT_SHADOW;
            }
            if shader.has_volume_connected && !shader.has_surface {
                flag |= sd_flag::HAS_ONLY_VOLUME;
            }
            if shader.has_volume && shader.has_volume_spatial_varying {
                flag |= sd_flag::HETEROGENEOUS_VOLUME;
            }
            if shader.has_volume_attribute_dependency {
                flag |= sd_flag::NEED_VOLUME_ATTRIBUTES;
            }
            if shader.has_bssrdf_bump { flag |= sd_flag::HAS_BSSRDF_BUMP; }
            if shader.volume_sampling_method == VolumeSampling::Equiangular {
                flag |= sd_flag::VOLUME_EQUIANGULAR;
            }
            if shader.volume_sampling_method
                == VolumeSampling::MultipleImportance {
                flag |= sd_flag::VOLUME_MIS;
            }
            if shader.volume_interpolation_method == VolumeInterpolation::Cubic {
                flag |= sd_flag::VOLUME_CUBIC;
            }
            if shader.has_bump_from_displacement {
                flag |= sd_flag::HAS_BUMP_FROM_DISPLACEMENT;
            }
            if shader.has_bump_from_surface {
                flag |= sd_flag::HAS_BUMP_FROM_SURFACE;
            }
            if shader.displacement_method != DisplacementMethod::Bump {
                flag |= sd_flag::HAS_DISPLACEMENT;
            }
            if shader.use_bump_map_correction {
                flag |= sd_flag::USE_BUMP_MAP_CORRECTION;
            }
            if shader.emission_is_constant {
                flag |= sd_flag::HAS_CONSTANT_EMISSION;
            }
            if shader.has_light_path_node {
                flag |= sd_flag::HAS_LIGHT_PATH_NODE;
            }
            if shader.has_dispersion { flag |= sd_flag::REQUIRES_WAVELENGTH; }
            has_transparent_shadow |=
                flag & sd_flag::HAS_TRANSPARENT_SHADOW != 0;
            records.push(KernelShader {
                flags: flag,
                pass_id: shader.pass_id,
                constant_emission: [
                    shader.emission_estimate.x, shader.emission_estimate.y,
                    shader.emission_estimate.z],
                cryptomatte_id: hash_to_float(hash_string(&shader.name)),
            });
        }
        for name in BSDF_TABLE_NAMES {
            self.ensure_bsdf_table(name);
        }
        if self.thin_film_table_offset == TABLE_OFFSET_INVALID {
            self.thin_film_table_offset = self.next_table_offset as i64;
            self.next_table_offset += self.thin_film_table.len();
        }
        (records, has_transparent_shadow)
    }

    pub fn device_free_common(&mut self) {
        self.bsdf_tables.clear();
        self.thin_film_table_offset = TABLE_OFFSET_INVALID;
    }

    pub fn ensure_bsdf_table(&mut self, name: &str) -> usize {
        if let Some((_, offset)) = self.bsdf_tables.iter()
            .find(|(n, _)| n == name) {
            return *offset;
        }
        let offset = self.next_table_offset;
        self.next_table_offset += 1;
        self.bsdf_tables.push((name.to_string(), offset));
        offset
    }

    pub fn get_graph_kernel_features(&self, shader: &Shader) -> u64 {
        let mut features = 0u64;
        for node in &shader.graph_nodes {
            features |= node.feature;
            if node.special_type == SPECIAL_CLOSURE && node.closure_is_volume {
                features |= feature::NODE_VOLUME;
            }
            if node.has_surface_bssrdf { features |= feature::SUBSURFACE; }
            if node.has_surface_transparent {
                features |= feature::TRANSPARENT;
            }
        }
        features
    }
    pub fn get_kernel_features(&self, shaders: &[Shader]) -> u64 {
        let mut features = feature::NODE_BSDF | feature::NODE_EMISSION;
        for shader in shaders {
            if shader.reference_count == 0 { continue; }
            features |= self.get_graph_kernel_features(shader);
            if shader.displacement_linked {
                features |= feature::NODE_BUMP;
                if shader.displacement_method == DisplacementMethod::Both {
                    features |= feature::NODE_BUMP_STATE;
                }
            }
            if shader.has_volume_connected { features |= feature::VOLUME; }
        }
        if self.use_osl { features |= feature::OSL_SHADING; }
        features
    }

    pub fn linear_rgb_to_gray(&self, c: Float3) -> f32 { c.dot(self.rgb_to_y) }
    pub fn rec709_to_scene_linear(&self, c: Float3) -> Float3 {
        // to_local: columns are the basis rows stored per channel.
        Float3::new(
            self.rec709_to_r.x * c.x + self.rec709_to_g.x * c.y
                + self.rec709_to_b.x * c.z,
            self.rec709_to_r.y * c.x + self.rec709_to_g.y * c.y
                + self.rec709_to_b.y * c.z,
            self.rec709_to_r.z * c.x + self.rec709_to_g.z * c.y
                + self.rec709_to_b.z * c.z)
    }
    pub fn is_rec709(&self) -> bool {
        self.scene_linear_interop_id == "lin_rec709_scene"
    }

    pub fn get_cryptomatte_materials(&self, shaders: &[Shader]) -> String {
        let mut seen = BTreeSet::new();
        let mut manifest = String::from("{");
        for shader in shaders {
            if !seen.insert(shader.name.clone()) { continue; }
            manifest.push_str(&format!(
                "\"{}\":\"{:08x}\",", shader.name, hash_string(&shader.name)));
        }
        manifest.pop();
        manifest.push('}');
        manifest
    }

    /// Thin-film LUT from precomputed XYZ CMF Fourier rows (6 per entry:
    /// real XYZ, imag XYZ), converted to RGB and DC-normalised.
    pub fn compute_thin_film_table(&mut self, xyz_to_rgb: &Mat3,
                                   cmf_rows: &[[f32; 6]]) {
        let size = THIN_FILM_TABLE_SIZE;
        self.thin_film_table = vec![0.0; 6 * size];
        let mut normalization = Float3::ONE;
        for i in 0..size.min(cmf_rows.len()) {
            let row = cmf_rows[i];
            let xyz_real = Float3::new(row[0], row[1], row[2]);
            let xyz_imag = Float3::new(row[3], row[4], row[5]);
            let rgb_real = xyz_to_rgb.apply(xyz_real);
            let rgb_imag = xyz_to_rgb.apply(xyz_imag);
            if i == 0 {
                normalization = Float3::new(
                    1.0 / rgb_real.x, 1.0 / rgb_real.y, 1.0 / rgb_real.z);
            }
            self.thin_film_table[i] = rgb_real.x * normalization.x;
            self.thin_film_table[i + size] = rgb_real.y * normalization.y;
            self.thin_film_table[i + 2 * size] = rgb_real.z * normalization.z;
            self.thin_film_table[i + 3 * size] = rgb_imag.x * normalization.x;
            self.thin_film_table[i + 4 * size] = rgb_imag.y * normalization.y;
            self.thin_film_table[i + 5 * size] = rgb_imag.z * normalization.z;
        }
    }

    pub fn init_xyz_transforms(&mut self, xyz_to_rgb: Mat3,
                               xyz_to_rec709: Mat3, interop_id: &str,
                               cmf_rows: &[[f32; 6]]) {
        self.scene_linear_interop_id = interop_id.to_string();
        if interop_id == "lin_rec709_scene" {
            self.rec709_to_r = Float3::new(1.0, 0.0, 0.0);
            self.rec709_to_g = Float3::new(0.0, 1.0, 0.0);
            self.rec709_to_b = Float3::new(0.0, 0.0, 1.0);
        } else {
            let rec709_to_rgb = xyz_to_rgb.mul(&xyz_to_rec709.inverse());
            self.rec709_to_r = rec709_to_rgb.rows[0];
            self.rec709_to_g = rec709_to_rgb.rows[1];
            self.rec709_to_b = rec709_to_rgb.rows[2];
        }
        self.xyz_to_r = xyz_to_rgb.rows[0];
        self.xyz_to_g = xyz_to_rgb.rows[1];
        self.xyz_to_b = xyz_to_rgb.rows[2];
        let rgb_to_xyz = xyz_to_rgb.inverse();
        self.rgb_to_y = rgb_to_xyz.rows[1];
        self.white_xyz = rgb_to_xyz.apply(Float3::ONE);
        self.compute_thin_film_table(&xyz_to_rgb, cmf_rows);
    }
}

/// Default shader descriptions created by `add_default`, in order.
/// (name, referenced, graph summary)
pub const DEFAULT_SHADERS: &[(&str, bool, &str)] = &[
    ("default_surface", true, "principled_bsdf -> Surface"),
    ("default_volume", false, "principled_volume -> Volume"),
    ("default_light", true, "emission(color=0.8 grey, strength=0) -> Surface"),
    ("default_background", true, "empty graph"),
    ("default_empty", true, "empty graph"),
    ("default_gsplat", true,
     "attribute(radiance).Color -> emission(strength=1) -> Surface"),
];

pub fn add_default() -> Vec<Shader> {
    DEFAULT_SHADERS.iter().map(|(name, referenced, _)| {
        let mut shader = Shader::new();
        shader.name = name.to_string();
        shader.reference_count = usize::from(*referenced);
        shader.modified = true;
        match *name {
            "default_surface" | "default_light" | "default_gsplat" => {
                shader.surface_linked = true;
            }
            "default_volume" => {
                shader.volume_linked = true;
                shader.has_volume_connected = true;
            }
            _ => {}
        }
        shader
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn emission_node(color: Float3, strength: f32) -> GraphNode {
        GraphNode { kind: "emission".into(), color, strength,
                    ..Default::default() }
    }
    #[test]
    fn emission_estimate_and_auto_sampling() {
        let mut shader = Shader::new();
        let root = emission_node(Float3::ONE, 2.0);
        shader.graph_nodes = vec![root.clone()];
        shader.estimate_emission(Some(&root));
        assert_eq!(shader.emission_estimate, Float3::new(2.0, 2.0, 2.0));
        assert!(shader.emission_is_constant);
        assert_eq!(shader.emission_sampling, EmissionSampling::FrontBack);
        // Weak emission: auto disables MIS sampling.
        let weak = emission_node(Float3::ONE, 0.4);
        shader.estimate_emission(Some(&weak));
        assert_eq!(shader.emission_sampling, EmissionSampling::None);
        // Auto-conversion emission is scaled by 0.1 for the threshold.
        let mut auto = emission_node(Float3::ONE, 2.0);
        auto.from_auto_conversion = true;
        shader.estimate_emission(Some(&auto));
        assert_eq!(shader.emission_sampling, EmissionSampling::None);
        // Zero emission never samples.
        let zero = emission_node(Float3::ZERO, 1.0);
        shader.estimate_emission(Some(&zero));
        assert_eq!(shader.emission_sampling, EmissionSampling::None);
    }
    #[test]
    fn mix_and_add_closure_estimates() {
        let mut mix = GraphNode { kind: "mix_closure".into(), fac: 0.25,
                                  ..Default::default() };
        mix.closure1 = Some(Box::new(emission_node(Float3::ONE, 1.0)));
        mix.closure2 = Some(Box::new(emission_node(Float3::ONE, 3.0)));
        let mut constant = true;
        let estimate = output_estimate_emission(Some(&mix), &mut constant);
        assert_eq!(estimate.x, 1.5);
        assert!(constant);
    }
    #[test]
    fn shader_id_flags() {
        let mgr = ShaderManager::new();
        let mut shader = Shader::new();
        shader.id = 5;
        assert_eq!(mgr.get_shader_id(&shader, false), 5 | SHADER_CAST_SHADOW);
        assert_eq!(mgr.get_shader_id(&shader, true) & SHADER_MASK, 5);
    }
    #[test]
    fn attribute_ids() {
        let mut mgr = ShaderManager::new();
        assert_eq!(mgr.get_attribute_id_named("foo"), ATTR_STD_NUM);
        assert_eq!(mgr.get_attribute_id_named("bar"), ATTR_STD_NUM + 1);
        assert_eq!(mgr.get_attribute_id_named("foo"), ATTR_STD_NUM);
        assert_eq!(mgr.get_attribute_id_standard(7), 7);
    }
    #[test]
    fn defaults_and_features() {
        let shaders = add_default();
        assert_eq!(shaders.len(), 6);
        assert_eq!(shaders[1].name, "default_volume");
        assert_eq!(shaders[1].reference_count, 0);
        let mgr = ShaderManager::create(ShadingSystem::Osl, true);
        let features = mgr.get_kernel_features(&shaders);
        assert!(features & feature::NODE_BSDF != 0);
        assert!(features & feature::OSL_SHADING != 0);
        // Unreferenced default_volume does not add volume feature.
        assert_eq!(features & feature::VOLUME, 0);
    }
    #[test]
    fn common_packing_flags() {
        let mut mgr = ShaderManager::new();
        let mut shader = Shader::new();
        shader.name = "mat".into();
        shader.emission_sampling = EmissionSampling::FrontBack;
        shader.emission_estimate = Float3::ONE;
        shader.has_volume = true;
        let (records, transparent) = mgr.device_update_common(&[shader]);
        assert!(transparent);
        assert!(records[0].flags & sd_flag::MIS_FRONT != 0);
        assert!(records[0].flags & sd_flag::MIS_BACK != 0);
        assert!(records[0].flags & sd_flag::HAS_VOLUME != 0);
        assert_eq!(mgr.bsdf_tables.len(), BSDF_TABLE_NAMES.len());
    }
    #[test]
    fn thin_film_table_dc_normalised() {
        let mut mgr = ShaderManager::new();
        let mut rows = vec![[0.0f32; 6]; THIN_FILM_TABLE_SIZE];
        rows[0] = [2.0, 4.0, 1.0, 0.0, 0.0, 0.0];
        rows[1] = [1.0, 1.0, 1.0, 0.5, 0.5, 0.5];
        mgr.compute_thin_film_table(&Mat3::IDENTITY, &rows);
        assert_eq!(mgr.thin_film_table.len(), 6 * THIN_FILM_TABLE_SIZE);
        assert_eq!(mgr.thin_film_table[0], 1.0);
        assert_eq!(mgr.thin_film_table[THIN_FILM_TABLE_SIZE], 1.0);
        assert_eq!(mgr.thin_film_table[1], 0.5);
    }
    #[test]
    fn tag_update_attribute_change() {
        let mut shader = Shader::new();
        let mut node = GraphNode::default();
        node.attributes = vec![5];
        shader.graph_nodes = vec![node];
        shader.surface_linked = true;
        let notes = shader.tag_update(false, false);
        assert!(notes.geometry_shader_attribute_modified);
        assert!(shader.has_surface);
    }
}
