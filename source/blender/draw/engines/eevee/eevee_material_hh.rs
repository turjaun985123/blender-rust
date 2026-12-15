//! Material identity: shader UUID packing, closure bits, g-buffer bin counting, material/shader cache keys and the module state.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_material.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 442;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Pipeline kind (mirror of the shared header, kept local so this file
/// is self-contained).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialPipeline {
    Deferred = 0, Forward = 1, PrepassDeferred = 2,
    PrepassDeferredVelocity = 3, PrepassForward = 4,
    PrepassForwardVelocity = 5, PrepassOverlap = 6, PrepassPlanar = 7,
    VolumeOccupancy = 8, VolumeMaterial = 9, Shadow = 10, Capture = 11,
}
impl MaterialPipeline {
    pub const ALL: [Self; 12] = [
        Self::Deferred, Self::Forward, Self::PrepassDeferred,
        Self::PrepassDeferredVelocity, Self::PrepassForward,
        Self::PrepassForwardVelocity, Self::PrepassOverlap,
        Self::PrepassPlanar, Self::VolumeOccupancy, Self::VolumeMaterial,
        Self::Shadow, Self::Capture,
    ];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    pub fn is_volume(self) -> bool {
        matches!(self, Self::VolumeOccupancy | Self::VolumeMaterial)
    }
    pub fn is_forward_family(self) -> bool {
        matches!(self, Self::Forward | Self::PrepassForward
            | Self::PrepassForwardVelocity | Self::PrepassOverlap)
    }
}

/// Geometry kind (mirror of the shared header).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialGeometry {
    Mesh = 0, Pointcloud = 1, Curves = 2, Gsplat = 3, Volume = 4, World = 5,
}
impl MaterialGeometry {
    pub const ALL: [Self; 6] = [Self::Mesh, Self::Pointcloud, Self::Curves,
        Self::Gsplat, Self::Volume, Self::World];
    pub fn from_u32(v: u32) -> Option<Self> { Self::ALL.get(v as usize).copied() }
    pub fn has_surface(self) -> bool { (self as u32) < (Self::Volume as u32) }
}
pub fn geometry_type_has_surface(g: MaterialGeometry) -> bool { g.has_surface() }

/// DNA displacement methods (stand-in values).
pub mod displacement_method {
    pub const BUMP: i32 = 0;
    pub const DISPLACE: i32 = 1;
    pub const BOTH: i32 = 2;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MaterialDisplacement { Bump = 0, VertexWithBump = 1 }
/// Pure displacement is unsupported and falls back to vertex + bump.
pub fn to_displacement_type(method: i32) -> MaterialDisplacement {
    match method {
        displacement_method::DISPLACE | displacement_method::BOTH =>
            MaterialDisplacement::VertexWithBump,
        _ => MaterialDisplacement::Bump,
    }
}

/// DNA thickness modes (stand-in values).
pub mod thickness_mode { pub const SPHERE: i32 = 0; pub const SLAB: i32 = 1; }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MaterialThickness { Sphere = 0, Slab = 1 }
pub fn to_thickness_type(mode: i32) -> MaterialThickness {
    if mode == thickness_mode::SLAB { MaterialThickness::Slab }
    else { MaterialThickness::Sphere }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MaterialProbe { None = 0, Reflection = 1, Planar = 2 }

/// Material blend flag: transparent shadows (DNA stand-in bit).
pub const BLEND_TRANSPARENT_SHADOW: u8 = 1 << 5;

/// Pack pipeline/geometry/displacement/thickness/transparent-shadow into
/// the shader UUID: geometry 4b | pipeline 4b | displacement 1b |
/// thickness 1b | transparent shadows 1b.
pub fn shader_uuid_from_material_type(
    pipeline: MaterialPipeline, geometry: MaterialGeometry,
    displacement: MaterialDisplacement, thickness: MaterialThickness,
    blend_flags: u8,
) -> u64 {
    let transparent_shadows = u64::from(blend_flags & BLEND_TRANSPARENT_SHADOW != 0);
    (geometry as u64)
        | ((pipeline as u64) << 4)
        | ((displacement as u64) << 8)
        | ((thickness as u64) << 9)
        | (transparent_shadows << 10)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialTypeParts {
    pub pipeline: Option<MaterialPipeline>,
    pub geometry: Option<MaterialGeometry>,
    pub displacement: MaterialDisplacement,
    pub thickness: MaterialThickness,
    pub transparent_shadows: bool,
}
pub fn material_type_from_shader_uuid(uuid: u64) -> MaterialTypeParts {
    MaterialTypeParts {
        geometry: MaterialGeometry::from_u32((uuid & 0xF) as u32),
        pipeline: MaterialPipeline::from_u32(((uuid >> 4) & 0xF) as u32),
        displacement: if (uuid >> 8) & 1 == 1 {
            MaterialDisplacement::VertexWithBump } else { MaterialDisplacement::Bump },
        thickness: if (uuid >> 9) & 1 == 1 {
            MaterialThickness::Slab } else { MaterialThickness::Sphere },
        transparent_shadows: (uuid >> 10) & 1 == 1,
    }
}

/// Closure presence bits reported by a compiled GPU material.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ClosureBits(pub u32);
impl ClosureBits {
    pub const NONE: Self = Self(0);
    pub const DIFFUSE: Self = Self(1 << 0);
    pub const SSS: Self = Self(1 << 1);
    pub const REFLECTION: Self = Self(1 << 2);
    pub const REFRACTION: Self = Self(1 << 3);
    pub const TRANSLUCENT: Self = Self(1 << 4);
    pub const TRANSPARENCY: Self = Self(1 << 8);
    pub const EMISSION: Self = Self(1 << 9);
    pub const HOLDOUT: Self = Self(1 << 10);
    pub const VOLUME: Self = Self(1 << 11);
    pub const AMBIENT_OCCLUSION: Self = Self(1 << 12);
    pub const SHADER_TO_RGBA: Self = Self(1 << 13);
    pub const CLEARCOAT: Self = Self(1 << 14);
    pub const TRANSMISSION: Self = Self((1 << 1) | (1 << 3) | (1 << 4));
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
    pub fn count(self) -> u32 { self.0.count_ones() }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl std::ops::BitOr for ClosureBits {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitOrAssign for ClosureBits {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

/// GPU material flags (stand-in bit positions mirroring the flag set).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuMaterialFlags(pub u32);
impl GpuMaterialFlags {
    pub const DIFFUSE: u32 = 1 << 0;
    pub const TRANSPARENT: u32 = 1 << 1;
    pub const TRANSLUCENT: u32 = 1 << 2;
    pub const EMISSION: u32 = 1 << 3;
    pub const GLOSSY: u32 = 1 << 4;
    pub const COAT: u32 = 1 << 5;
    pub const SUBSURFACE: u32 = 1 << 6;
    pub const REFRACT: u32 = 1 << 7;
    pub const HOLDOUT: u32 = 1 << 8;
    pub const AO: u32 = 1 << 9;
    pub const SHADER_TO_RGBA: u32 = 1 << 10;
    pub const RAYCAST: u32 = 1 << 11;
    pub const LIGHTING: u32 = 1 << 12;
    pub const VOLUME_SCATTER: u32 = 1 << 13;
    pub const VOLUME_ABSORPTION: u32 = 1 << 14;
    pub fn has(self, flag: u32) -> bool { self.0 & flag != 0 }
}

pub fn shader_closure_bits_from_flags(flags: GpuMaterialFlags) -> ClosureBits {
    let mut bits = ClosureBits::NONE;
    let table = [
        (GpuMaterialFlags::DIFFUSE, ClosureBits::DIFFUSE),
        (GpuMaterialFlags::TRANSPARENT, ClosureBits::TRANSPARENCY),
        (GpuMaterialFlags::TRANSLUCENT, ClosureBits::TRANSLUCENT),
        (GpuMaterialFlags::EMISSION, ClosureBits::EMISSION),
        (GpuMaterialFlags::GLOSSY, ClosureBits::REFLECTION),
        (GpuMaterialFlags::COAT, ClosureBits::CLEARCOAT),
        (GpuMaterialFlags::SUBSURFACE, ClosureBits::SSS),
        (GpuMaterialFlags::REFRACT, ClosureBits::REFRACTION),
        (GpuMaterialFlags::HOLDOUT, ClosureBits::HOLDOUT),
        (GpuMaterialFlags::AO, ClosureBits::AMBIENT_OCCLUSION),
        (GpuMaterialFlags::SHADER_TO_RGBA, ClosureBits::SHADER_TO_RGBA),
    ];
    for (flag, bit) in table { if flags.has(flag) { bits |= bit; } }
    bits
}

/// G-buffer closure bins required: diffuse/sss/refraction/translucent
/// share bin 0 (diffuse+translucent without clearcoat gets bin 2 to
/// avoid noise), reflection bin 1, clearcoat bin 2.
pub fn to_gbuffer_bin_count(bits: ClosureBits) -> u32 {
    let mut slots = 0u32;
    if bits.contains(ClosureBits::DIFFUSE) {
        if bits.contains(ClosureBits::TRANSLUCENT)
            && !bits.contains(ClosureBits::CLEARCOAT) {
            slots |= 1 << 2;
        } else {
            slots |= 1 << 0;
        }
    }
    if bits.intersects(ClosureBits::SSS | ClosureBits::REFRACTION
        | ClosureBits::TRANSLUCENT) {
        slots |= 1 << 0;
    }
    if bits.contains(ClosureBits::REFLECTION) { slots |= 1 << 1; }
    if bits.contains(ClosureBits::CLEARCOAT) { slots |= 1 << 2; }
    slots.count_ones()
}

/// Object types relevant to geometry selection (stand-ins).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind { Mesh, Curves, Volume, Pointcloud, GsplatPointcloud, Other }
pub fn to_material_geometry(kind: ObjectKind) -> MaterialGeometry {
    match kind {
        ObjectKind::Curves => MaterialGeometry::Curves,
        ObjectKind::Volume => MaterialGeometry::Volume,
        ObjectKind::Pointcloud => MaterialGeometry::Pointcloud,
        ObjectKind::GsplatPointcloud => MaterialGeometry::Gsplat,
        _ => MaterialGeometry::Mesh,
    }
}

/// Visibility flags folded into the material key (stand-in bits).
pub mod visibility {
    pub const HIDE_CAMERA: u16 = 1 << 0;
    pub const HIDE_SHADOW: u16 = 1 << 1;
    pub const HIDE_PROBE_CUBEMAP: u16 = 1 << 2;
    pub const HIDE_PROBE_PLANAR: u16 = 1 << 3;
    pub const HIDE_RAYCAST: u16 = 1 << 4;
    pub const HIDE_PROBE_VOLUME: u16 = 1 << 5;
}

/// Hash-map key identifying one synced material variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialKey { pub material_id: u64, pub options: u64 }
impl MaterialKey {
    pub fn new(material_id: u64, geometry: MaterialGeometry,
               pipeline: MaterialPipeline, displacement_method: i32,
               thickness_mode: i32, blend_flags: u8,
               visibility_flags: u16) -> Self {
        let mut options = shader_uuid_from_material_type(
            pipeline, geometry, to_displacement_type(displacement_method),
            to_thickness_type(thickness_mode), blend_flags);
        for flag in [visibility::HIDE_CAMERA, visibility::HIDE_SHADOW,
                     visibility::HIDE_PROBE_CUBEMAP,
                     visibility::HIDE_PROBE_PLANAR, visibility::HIDE_RAYCAST] {
            options = (options << 1) | u64::from(visibility_flags & flag == 0);
        }
        Self { material_id, options }
    }
    pub fn hash(&self) -> u64 { self.material_id.wrapping_add(self.options) }
}

/// Key for the sub-pass sharing one compiled shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderKey { pub shader_id: u64, pub options: u64 }
impl ShaderKey {
    pub fn new(shader_id: u64, flags: GpuMaterialFlags, blend_flags: u8,
               probe: MaterialProbe, hide_from_raycast: bool) -> Self {
        let mut options = u64::from(shader_closure_bits_from_flags(flags).0);
        options = (options << 8) | u64::from(blend_flags);
        options = (options << 2) | u64::from(probe as u32);
        options = (options << 1) | u64::from(hide_from_raycast);
        Self { shader_id, options }
    }
    pub fn hash(&self) -> u64 { self.shader_id.wrapping_add(self.options) }
}

/// One pipeline slot of a synced material: compiled material + sub-pass
/// identifiers (0 = none; per-object pipelines leave the sub-pass unset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaterialPass { pub gpu_material: u64, pub sub_pass: u64 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Material {
    pub is_alpha_blend_transparent: bool,
    pub has_transparent_shadows: bool,
    pub has_surface: bool,
    pub has_volume: bool,
    pub shadow: MaterialPass,
    pub shading: MaterialPass,
    pub prepass: MaterialPass,
    pub capture: MaterialPass,
    pub lightprobe_sphere_prepass: MaterialPass,
    pub lightprobe_sphere_shading: MaterialPass,
    pub planar_probe_prepass: MaterialPass,
    pub planar_probe_shading: MaterialPass,
    pub overlap_masking: MaterialPass,
    pub volume_occupancy: MaterialPass,
    pub volume_material: MaterialPass,
}

#[derive(Clone, Debug, Default)]
pub struct MaterialArray {
    pub materials: Vec<Material>,
    pub gpu_materials: Vec<u64>,
}

/// Module state: built-in materials, caches and queued-compile counters.
/// Material handles are stand-in ids (0 = none).
#[derive(Clone, Debug, Default)]
pub struct MaterialModule {
    pub diffuse_mat: u64,
    pub metallic_mat: u64,
    pub default_surface: u64,
    pub default_volume: u64,
    pub default_gsplat: u64,
    pub fallback_surface: u64,
    pub fallback_volume: u64,
    pub fallback_gsplat: u64,
    pub material_override: u64,
    pub error_mat: u64,
    pub queued_shaders_count: i64,
    pub queued_textures_count: i64,
    pub queued_optimize_shaders_count: i64,
    pub material_time_changed: bool,
    pub material_frame: f32,
    pub material_time: f32,
    pub gpu_pass_last_update: u64,
    pub gpu_pass_next_update: u64,
    pub material_map: std::collections::HashMap<MaterialKey, Material>,
    pub shader_map: std::collections::HashMap<ShaderKey, u64>,
    pub material_array: MaterialArray,
}
impl MaterialModule {
    pub fn new() -> Self {
        Self { material_time_changed: true, ..Self::default() }
    }
    /// Whether default-material shaders are all compiled.
    pub fn default_materials_ready(statuses: &[bool]) -> bool {
        statuses.iter().all(|ready| *ready)
    }
    /// The four default-surface variants requested at load time.
    pub fn default_material_requests() -> [(MaterialPipeline, MaterialGeometry); 4] {
        [(MaterialPipeline::PrepassDeferred, MaterialGeometry::Mesh),
         (MaterialPipeline::PrepassDeferredVelocity, MaterialGeometry::Mesh),
         (MaterialPipeline::Deferred, MaterialGeometry::Mesh),
         (MaterialPipeline::Shadow, MaterialGeometry::Mesh)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uuid_round_trip() {
        let uuid = shader_uuid_from_material_type(
            MaterialPipeline::Shadow, MaterialGeometry::Curves,
            MaterialDisplacement::VertexWithBump, MaterialThickness::Slab,
            BLEND_TRANSPARENT_SHADOW);
        let parts = material_type_from_shader_uuid(uuid);
        assert_eq!(parts.pipeline, Some(MaterialPipeline::Shadow));
        assert_eq!(parts.geometry, Some(MaterialGeometry::Curves));
        assert_eq!(parts.thickness, MaterialThickness::Slab);
        assert!(parts.transparent_shadows);
    }
    #[test]
    fn bin_counting() {
        assert_eq!(to_gbuffer_bin_count(ClosureBits::NONE), 0);
        assert_eq!(to_gbuffer_bin_count(ClosureBits::DIFFUSE), 1);
        assert_eq!(to_gbuffer_bin_count(
            ClosureBits::DIFFUSE | ClosureBits::TRANSLUCENT), 2);
        assert_eq!(to_gbuffer_bin_count(
            ClosureBits::DIFFUSE | ClosureBits::TRANSLUCENT
            | ClosureBits::CLEARCOAT), 2);
        assert_eq!(to_gbuffer_bin_count(
            ClosureBits::DIFFUSE | ClosureBits::REFLECTION
            | ClosureBits::CLEARCOAT), 3);
        let bits = shader_closure_bits_from_flags(
            GpuMaterialFlags(GpuMaterialFlags::GLOSSY | GpuMaterialFlags::COAT));
        assert_eq!(bits, ClosureBits::REFLECTION | ClosureBits::CLEARCOAT);
    }
}
