//! Shading pipeline inventory: background/world/shadow/prepass/forward/deferred/volume/probe/capture pipelines, utility LUT texture layout and material routing.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_pipeline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 991;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Utility texture constants (defines header, mirrored).
pub mod utility {
    pub const TEX_SIZE: usize = 64;
    pub const SHEEN_TEX_SIZE: usize = 32;
    pub const BSDF_LAYER_COUNT: usize = 16;
    pub const BLUE_NOISE_LAYER: usize = 0;
    pub const SSS_TRANSMITTANCE_PROFILE_LAYER: usize = 1;
    pub const LTC_MAT_GGX_LAYER: usize = 2;
    pub const OREN_NAYAR_LAYER: usize = 3;
    pub const LTC_MAT_OREN_NAYAR_LAYER: usize = 4;
    pub const LTC_SHEEN_LAYER: usize = 5;
    pub const BRDF_LAYER: usize = 6;
    /// Last layer base, so layer count derives from it.
    pub const BSDF_LAYER: usize = 7;
    pub const DISK_INTEGRAL_LAYER: usize = SSS_TRANSMITTANCE_PROFILE_LAYER;
    pub const DISK_INTEGRAL_COMP: usize = 3;
    pub const LAYER_COUNT: usize = BSDF_LAYER + BSDF_LAYER_COUNT;
    pub const FORMAT: &str = "SFLOAT_16_16_16_16";
    /// UV scale/bias mapping [0,1] to texel centres.
    pub const UV_SCALE: f32 = (TEX_SIZE as f32 - 1.0) / TEX_SIZE as f32;
    pub const UV_BIAS: f32 = 0.5 / TEX_SIZE as f32;
}

/// How one utility-texture layer is filled from the LUT tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtilityLayerDesc {
    pub layer: usize,
    pub source: &'static str,
    pub fill: &'static str,
}
pub const UTILITY_LAYERS: &[UtilityLayerDesc] = &[
    UtilityLayerDesc { layer: utility::BLUE_NOISE_LAYER,
        source: "blue_noise", fill: "memcpy whole layer" },
    UtilityLayerDesc { layer: utility::SSS_TRANSMITTANCE_PROFILE_LAYER,
        source: "burley_sss_profile + random_walk_sss_profile + ltc_disk_integral",
        fill: "r=burley[x] repeated per row, g=random_walk[x], b=0, a=disk[y][x]" },
    UtilityLayerDesc { layer: utility::LTC_MAT_GGX_LAYER,
        source: "ltc_mat_ggx", fill: "memcpy whole layer" },
    UtilityLayerDesc { layer: utility::OREN_NAYAR_LAYER,
        source: "oren_nayar", fill: "rg channels, rest untouched" },
    UtilityLayerDesc { layer: utility::LTC_MAT_OREN_NAYAR_LAYER,
        source: "ltc_mat_oren_nayar", fill: "memcpy whole layer" },
    UtilityLayerDesc { layer: utility::LTC_SHEEN_LAYER,
        source: "ltc_sheen", fill: "32x32 rgb into top-left of 64x64 layer" },
    UtilityLayerDesc { layer: utility::BRDF_LAYER,
        source: "brdf_ggx", fill: "rgb, a=0" },
    UtilityLayerDesc { layer: utility::BSDF_LAYER,
        source: "bsdf_ggx[i] + btdf_ggx[i] for i in 0..16",
        fill: "16 layers: rgb=bsdf, a=btdf" },
];

/// Build the full utility texture data (layer-major RGBA) from flat
/// LUT table slices. Missing/short tables read as zero.
pub fn build_utility_texture(
    blue_noise: &[f32], burley: &[f32], random_walk: &[f32],
    disk_integral: &[f32], ltc_mat_ggx: &[f32], oren_nayar: &[f32],
    ltc_mat_oren_nayar: &[f32], ltc_sheen: &[f32], brdf_ggx: &[f32],
    bsdf_ggx: &[f32], btdf_ggx: &[f32],
) -> Vec<[f32; 4]> {
    let n = utility::TEX_SIZE;
    let mut data = vec![[0.0f32; 4]; utility::LAYER_COUNT * n * n];
    let get = |table: &[f32], i: usize| table.get(i).copied().unwrap_or(0.0);
    let mut layer = |data: &mut Vec<[f32; 4]>, l: usize, y: usize, x: usize,
                     v: [f32; 4]| {
        data[(l * n + y) * n + x] = v;
    };
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            layer(&mut data, utility::BLUE_NOISE_LAYER, y, x,
                  [get(blue_noise, i * 4), get(blue_noise, i * 4 + 1),
                   get(blue_noise, i * 4 + 2), get(blue_noise, i * 4 + 3)]);
            layer(&mut data, utility::SSS_TRANSMITTANCE_PROFILE_LAYER, y, x,
                  [get(burley, x), get(random_walk, x), 0.0,
                   get(disk_integral, i)]);
            layer(&mut data, utility::LTC_MAT_GGX_LAYER, y, x,
                  [get(ltc_mat_ggx, i * 4), get(ltc_mat_ggx, i * 4 + 1),
                   get(ltc_mat_ggx, i * 4 + 2), get(ltc_mat_ggx, i * 4 + 3)]);
            layer(&mut data, utility::OREN_NAYAR_LAYER, y, x,
                  [get(oren_nayar, i * 2), get(oren_nayar, i * 2 + 1),
                   0.0, 0.0]);
            layer(&mut data, utility::LTC_MAT_OREN_NAYAR_LAYER, y, x,
                  [get(ltc_mat_oren_nayar, i * 4),
                   get(ltc_mat_oren_nayar, i * 4 + 1),
                   get(ltc_mat_oren_nayar, i * 4 + 2),
                   get(ltc_mat_oren_nayar, i * 4 + 3)]);
            layer(&mut data, utility::BRDF_LAYER, y, x,
                  [get(brdf_ggx, i * 3), get(brdf_ggx, i * 3 + 1),
                   get(brdf_ggx, i * 3 + 2), 0.0]);
            for slice in 0..utility::BSDF_LAYER_COUNT {
                let bi = (slice * n * n + i) * 3;
                layer(&mut data, utility::BSDF_LAYER + slice, y, x,
                      [get(bsdf_ggx, bi), get(bsdf_ggx, bi + 1),
                       get(bsdf_ggx, bi + 2),
                       get(btdf_ggx, slice * n * n + i)]);
            }
        }
    }
    for y in 0..utility::SHEEN_TEX_SIZE {
        for x in 0..utility::SHEEN_TEX_SIZE {
            let i = (y * utility::SHEEN_TEX_SIZE + x) * 3;
            layer(&mut data, utility::LTC_SHEEN_LAYER, y, x,
                  [get(ltc_sheen, i), get(ltc_sheen, i + 1),
                   get(ltc_sheen, i + 2), 0.0]);
        }
    }
    data
}

/// Closure bits (subset needed for layer accounting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClosureBits(pub u32);
impl ClosureBits {
    pub const NONE: Self = Self(0);
    pub const DIFFUSE: Self = Self(1 << 0);
    pub const SSS: Self = Self(1 << 1);
    pub const REFLECTION: Self = Self(1 << 2);
    pub const REFRACTION: Self = Self(1 << 3);
    pub const TRANSLUCENT: Self = Self(1 << 4);
    pub const TRANSPARENCY: Self = Self(1 << 8);
    pub const SHADER_TO_RGBA: Self = Self(1 << 13);
    pub const CLEARCOAT: Self = Self(1 << 14);
    pub const TRANSMISSION: Self = Self((1 << 1) | (1 << 3) | (1 << 4));
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn intersects(self, o: Self) -> bool { self.0 & o.0 != 0 }
}
impl std::ops::BitOr for ClosureBits {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
/// G-buffer bins (same rule as the material header).
pub fn gbuffer_bin_count(bits: ClosureBits) -> u32 {
    let mut slots = 0u32;
    if bits.contains(ClosureBits::DIFFUSE) {
        slots |= if bits.contains(ClosureBits::TRANSLUCENT)
            && !bits.contains(ClosureBits::CLEARCOAT) { 1 << 2 } else { 1 };
    }
    if bits.intersects(ClosureBits::SSS | ClosureBits::REFRACTION
        | ClosureBits::TRANSLUCENT) { slots |= 1; }
    if bits.contains(ClosureBits::REFLECTION) { slots |= 1 << 1; }
    if bits.contains(ClosureBits::CLEARCOAT) { slots |= 1 << 2; }
    slots.count_ones()
}

/// One pipeline class: name, owned passes, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PipelineDesc {
    pub class: &'static str,
    pub passes: &'static [&'static str],
    pub role: &'static str,
}
pub const PIPELINES: &[PipelineDesc] = &[
    PipelineDesc { class: "BackgroundPipeline",
        passes: &["World.Background.Clear", "World.Background"],
        role: "world background values" },
    PipelineDesc { class: "WorldPipeline", passes: &["World.Probe"],
        role: "one cubemap face of the world reflection probe" },
    PipelineDesc { class: "WorldVolumePipeline", passes: &["World.Volume"],
        role: "world volume properties" },
    PipelineDesc { class: "ShadowPipeline", passes: &["Shadow.Surface"],
        role: "shadow-map surface rendering, sidedness sub-passes" },
    PipelineDesc { class: "Prepass", passes: &["Prepass",
        "Prepass.HideFromRaycast"],
        role: "depth/motion/id prepass shared by forward and deferred" },
    PipelineDesc { class: "ForwardPipeline",
        passes: &["Shading", "Forward.Transparent", "Forward.Resolve"],
        role: "alpha-blended and closure-to-RGBA materials" },
    PipelineDesc { class: "DeferredLayer",
        passes: &["Clear AOVs", "Shading", "EvalLights", "Combine"],
        role: "one deferred layer: g-buffer, light eval, combine" },
    PipelineDesc { class: "DeferredPipeline", passes: &["debug_gbuffer"],
        role: "opaque + refraction + volumetric deferred layers" },
    PipelineDesc { class: "VolumeLayer", passes: &["Volume.Layer"],
        role: "non-overlapping volume objects, occupancy + material" },
    PipelineDesc { class: "VolumePipeline", passes: &[],
        role: "stack of volume layers" },
    PipelineDesc { class: "DeferredProbePipeline",
        passes: &["EvalLights"], role: "deferred probe capture" },
    PipelineDesc { class: "PlanarProbePipeline", passes: &["EvalLights"],
        role: "deferred planar-probe capture" },
    PipelineDesc { class: "CapturePipeline", passes: &["Capture.Surface"],
        role: "surfel capture" },
];

/// Prepass sub-pass existence: [hide_from_raycast][double_sided]
/// [moving][write_id]. Hide-from-raycast never writes ids; unsupported
/// motion/raycast-visibility removes its variants.
pub fn prepass_subpass_exists(hide_from_raycast: bool, moving: bool,
                              write_id: bool, supports_motion: bool,
                              supports_raycast_visibility: bool) -> bool {
    !((hide_from_raycast && write_id)
        || (!supports_motion && moving)
        || (!supports_raycast_visibility && !hide_from_raycast))
}
pub const PREPASS_SUBPASS_NAMES:
    [[[&str; 2]; 2]; 2] = [
        [["SingleSided.Static", "SingleSided.Static.ID"],
         ["SingleSided.Moving", "SingleSided.Moving.ID"]],
        [["DoubleSided.Static", "DoubleSided.Static.ID"],
         ["DoubleSided.Moving", "DoubleSided.Moving.ID"]],
    ];

/// Forward opaque sub-pass selection.
pub fn forward_opaque_subpass(has_raycast: bool, double_sided: bool)
    -> &'static str {
    match (has_raycast, double_sided) {
        (false, false) => "NoRaycast.SingleSided",
        (false, true) => "NoRaycast.DoubleSided",
        (true, false) => "Raycast.SingleSided",
        (true, true) => "Raycast.DoubleSided",
    }
}

/// Deferred stencil bits.
pub mod stencil_bits {
    pub const CLOSURE_COUNT_0: u8 = 1 << 0;
    pub const CLOSURE_COUNT_1: u8 = 1 << 1;
    pub const TRANSMISSION: u8 = 1 << 2;
    pub const HEADER_BITS: u8 =
        CLOSURE_COUNT_0 | CLOSURE_COUNT_1 | TRANSMISSION;
    pub const THICKNESS_FROM_SHADOW: u8 = 1 << 3;
    pub const MATERIAL_BITS: u8 = THICKNESS_FROM_SHADOW;
}

/// Deferred layer accounting shared by deferred/probe/planar layers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeferredLayerBase {
    pub closure_bits: ClosureBits,
    pub closure_count: i32,
    pub is_probe: bool,
}
impl DeferredLayerBase {
    pub const MAX_LIGHTING_TILE_COUNT: i32 = 128 * 128;
    /// Header + object-id layer (SSS/light-linking/shadow offset).
    pub fn header_layer_count(&self) -> i32 { 2 }
    /// Two interleaved layers per closure bin.
    pub fn closure_layer_count(&self) -> i32 {
        2 * gbuffer_bin_count(self.closure_bits) as i32
    }
    /// One normal layer per bin plus transmission info layers.
    pub fn normal_layer_count(&self) -> i32 {
        gbuffer_bin_count(self.closure_bits) as i32
            + (self.closure_bits.0 & ClosureBits::TRANSMISSION.0)
                .count_ones() as i32
    }
    pub fn is_empty(&self) -> bool { self.closure_count == 0 }
    pub fn has_transmission(&self) -> bool {
        self.closure_bits.intersects(ClosureBits::TRANSMISSION)
            || (self.closure_bits.contains(ClosureBits::TRANSPARENCY)
                && self.closure_bits.contains(ClosureBits::SHADER_TO_RGBA))
    }
    /// G-buffer sub-pass index [hybrid][raycast][double_sided].
    pub fn gbuffer_subpass_index(hybrid: bool, raycast: bool,
                                 double_sided: bool) -> usize {
        (usize::from(hybrid) << 2) | (usize::from(raycast) << 1)
            | usize::from(double_sided)
    }
}

/// Deferred pipeline layer-count maxima over opaque/refraction layers.
pub fn deferred_layer_counts(opaque: &DeferredLayerBase,
                             refraction: &DeferredLayerBase)
    -> (i32, i32, i32) {
    (opaque.header_layer_count().max(refraction.header_layer_count()),
     opaque.closure_layer_count().max(refraction.closure_layer_count()),
     opaque.normal_layer_count().max(refraction.normal_layer_count()))
}

/// Volume object screen/Z bounds for layer overlap tests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolumeObjectBounds {
    pub screen_bounds: Option<([f32; 2], [f32; 2])>,
    pub z_range: Option<(f32, f32)>,
}
pub fn bounds_intersect(a: Option<([f32; 2], [f32; 2])>,
                        b: Option<([f32; 2], [f32; 2])>) -> bool {
    match (a, b) {
        (Some((amin, amax)), Some((bmin, bmax))) =>
            amin[0] <= bmax[0] && bmin[0] <= amax[0]
                && amin[1] <= bmax[1] && bmin[1] <= amax[1],
        _ => false,
    }
}
pub fn bounds_merge(a: Option<([f32; 2], [f32; 2])>,
                    b: Option<([f32; 2], [f32; 2])>)
    -> Option<([f32; 2], [f32; 2])> {
    match (a, b) {
        (Some((amin, amax)), Some((bmin, bmax))) => Some((
            [amin[0].min(bmin[0]), amin[1].min(bmin[1])],
            [amax[0].max(bmax[0]), amax[1].max(bmax[1])])),
        (Some(v), None) | (None, Some(v)) => Some(v),
        (None, None) => None,
    }
}

#[derive(Clone, Debug, Default)]
pub struct VolumeLayer {
    pub use_hit_list: bool,
    pub is_empty: bool,
    pub finalized: bool,
    pub has_scatter: bool,
    pub has_absorption: bool,
    pub object_bounds: Vec<Option<([f32; 2], [f32; 2])>>,
    pub combined_screen_bounds: Option<([f32; 2], [f32; 2])>,
}
impl VolumeLayer {
    pub fn new() -> Self { Self { is_empty: true, ..Self::default() } }
    pub fn bounds_overlaps(&self, bounds: &VolumeObjectBounds) -> bool {
        if bounds_intersect(bounds.screen_bounds,
                            self.combined_screen_bounds) {
            return true;
        }
        self.object_bounds.iter().any(|other| {
            bounds_intersect(bounds.screen_bounds, *other)
        })
    }
    pub fn add_object_bound(&mut self, bounds: &VolumeObjectBounds) {
        self.object_bounds.push(bounds.screen_bounds);
        self.combined_screen_bounds =
            bounds_merge(self.combined_screen_bounds, bounds.screen_bounds);
    }
}

/// Material pipeline kinds for routing (mirror of shared header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MaterialPipeline {
    Deferred = 0, Forward = 1, PrepassDeferred = 2,
    PrepassDeferredVelocity = 3, PrepassForward = 4,
    PrepassForwardVelocity = 5, PrepassOverlap = 6, PrepassPlanar = 7,
    VolumeOccupancy = 8, VolumeMaterial = 9, Shadow = 10, Capture = 11,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialProbe { None, Reflection, Planar }

/// Where `PipelineModule::material_add` routes a material, or why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialRoute {
    ProbePrepass, ProbeMaterial, PlanarPrepass, PlanarMaterial,
    DeferredPrepass { has_motion: bool },
    ForwardPrepass { has_motion: bool },
    DeferredMaterial, ForwardMaterial, ShadowMaterial, CaptureMaterial,
    /// Overlap/volume pipelines register directly, not via the module.
    RegisterDirectly,
    Unreachable,
}
pub fn material_route(pipeline: MaterialPipeline, probe: MaterialProbe)
    -> MaterialRoute {
    use MaterialPipeline as P;
    match probe {
        MaterialProbe::Reflection => return match pipeline {
            P::PrepassDeferred => MaterialRoute::ProbePrepass,
            P::Deferred => MaterialRoute::ProbeMaterial,
            _ => MaterialRoute::Unreachable,
        },
        MaterialProbe::Planar => return match pipeline {
            P::PrepassPlanar => MaterialRoute::PlanarPrepass,
            P::Deferred => MaterialRoute::PlanarMaterial,
            _ => MaterialRoute::Unreachable,
        },
        MaterialProbe::None => {}
    }
    match pipeline {
        P::PrepassDeferred =>
            MaterialRoute::DeferredPrepass { has_motion: false },
        P::PrepassDeferredVelocity =>
            MaterialRoute::DeferredPrepass { has_motion: true },
        P::PrepassForward =>
            MaterialRoute::ForwardPrepass { has_motion: false },
        P::PrepassForwardVelocity =>
            MaterialRoute::ForwardPrepass { has_motion: true },
        P::PrepassOverlap | P::VolumeOccupancy | P::VolumeMaterial =>
            MaterialRoute::RegisterDirectly,
        P::Deferred => MaterialRoute::DeferredMaterial,
        P::Forward => MaterialRoute::ForwardMaterial,
        P::Shadow => MaterialRoute::ShadowMaterial,
        P::Capture => MaterialRoute::CaptureMaterial,
        P::PrepassPlanar => MaterialRoute::Unreachable,
    }
}

/// Module begin/end sync order.
pub const BEGIN_SYNC_ORDER: &[&str] = &[
    "probe", "planar", "deferred", "forward", "shadow", "volume",
    "capture",
];
pub const END_SYNC_ORDER: &[&str] =
    &["probe", "planar", "deferred", "forward"];
/// Ray type set at begin-sync (camera rays, raycast allowed).
pub const BEGIN_SYNC_RAY_TYPE: &str = "RAY_TYPE_CAMERA";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utility_and_routing() {
        assert_eq!(utility::LAYER_COUNT, 23);
        let data = build_utility_texture(
            &[], &[0.5], &[], &[], &[], &[], &[], &[], &[], &[], &[]);
        assert_eq!(data.len(), 23 * 64 * 64);
        // Burley profile repeats on every row.
        let idx = (utility::SSS_TRANSMITTANCE_PROFILE_LAYER * 64 + 10) * 64;
        assert_eq!(data[idx][0], 0.5);
        assert_eq!(material_route(MaterialPipeline::PrepassOverlap,
                                  MaterialProbe::None),
                   MaterialRoute::RegisterDirectly);
        assert_eq!(material_route(MaterialPipeline::Deferred,
                                  MaterialProbe::Planar),
                   MaterialRoute::PlanarMaterial);
        let mut layer = DeferredLayerBase::default();
        layer.closure_bits = ClosureBits::DIFFUSE | ClosureBits::REFLECTION;
        assert_eq!(layer.closure_layer_count(), 4);
        assert_eq!(layer.header_layer_count(), 2);
        assert!(!prepass_subpass_exists(true, false, true, true, true));
    }
}
