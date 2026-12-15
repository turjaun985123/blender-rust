//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_shared.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 287;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ReflectionProbeLowFreqLight { pub direction: [f32; 3], pub ambient: f32 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum LightProbeShape { #[default] Ellipsoid = 0, Cuboid = 1 }

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SphereProbeUvArea { pub offset: [f32; 2], pub scale: f32, pub layer: f32 }
impl SphereProbeUvArea {
    /// Local octahedral UV [0,1]^2 -> atlas UV.
    pub fn apply(&self, uv: [f32; 2]) -> [f32; 2] {
        [self.offset[0] + uv[0] * self.scale, self.offset[1] + uv[1] * self.scale]
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SphereProbePixelArea { pub offset: [i32; 2], pub extent: i32, pub layer: i32 }
impl SphereProbePixelArea {
    pub fn area_px(&self) -> i64 { self.extent as i64 * self.extent as i64 }
    pub fn contains(&self, p: [i32; 2]) -> bool {
        p[0] >= self.offset[0] && p[1] >= self.offset[1]
            && p[0] < self.offset[0] + self.extent
            && p[1] < self.offset[1] + self.extent
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphereProbeData {
    pub world_to_probe_transposed: [[f32; 4]; 3],
    pub location: [f32; 3],
    pub parallax_distance: f32,
    pub parallax_shape: LightProbeShape,
    pub influence_shape: LightProbeShape,
    pub influence_scale: f32,
    pub influence_bias: f32,
    pub atlas_coord: SphereProbeUvArea,
    pub low_freq_light: ReflectionProbeLowFreqLight,
}
impl Default for SphereProbeData {
    fn default() -> Self {
        Self {
            world_to_probe_transposed: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]],
            location: [0.0; 3], parallax_distance: 0.0,
            parallax_shape: LightProbeShape::Ellipsoid,
            influence_shape: LightProbeShape::Ellipsoid,
            influence_scale: 0.0, influence_bias: 0.0,
            atlas_coord: SphereProbeUvArea::default(),
            low_freq_light: ReflectionProbeLowFreqLight::default(),
        }
    }
}
impl SphereProbeData {
    /// Influence weight from normalized distance, clamped to [0,1].
    pub fn influence_weight(&self, dist_norm: f32) -> f32 {
        (dist_norm * self.influence_scale + self.influence_bias).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SphereProbeDisplayData { pub probe_index: i32, pub display_size: f32 }

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SphereProbeHarmonic {
    pub l0_m0: [f32; 4], pub l1_mn1: [f32; 4],
    pub l1_m0: [f32; 4], pub l1_mp1: [f32; 4],
}
impl SphereProbeHarmonic {
    pub fn add_assign(&mut self, o: &Self) {
        for (a, b) in [(&mut self.l0_m0, &o.l0_m0), (&mut self.l1_mn1, &o.l1_mn1),
                       (&mut self.l1_m0, &o.l1_m0), (&mut self.l1_mp1, &o.l1_mp1)] {
            for i in 0..4 { a[i] += b[i]; }
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SphereProbeSunLight { pub direction: [f32; 4], pub radiance: [f32; 3] }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarProbeData {
    pub viewmat: [[f32; 4]; 4], pub winmat: [[f32; 4]; 4], pub wininv: [[f32; 4]; 4],
    pub world_to_object_transposed: [[f32; 4]; 3],
    pub normal: [f32; 3], pub layer_id: i32, pub parallax_distance: f32,
}
impl Default for PlanarProbeData {
    fn default() -> Self {
        let id = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        Self { viewmat: id, winmat: id, wininv: id,
               world_to_object_transposed: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]],
               normal: [0.0, 0.0, 1.0], layer_id: -1, parallax_distance: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarProbeDisplayData { pub plane_to_world: [[f32; 4]; 4], pub probe_index: i32 }
impl Default for PlanarProbeDisplayData {
    fn default() -> Self {
        Self { plane_to_world: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
               probe_index: -1 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeProbeData {
    pub world_to_grid_transposed: [[f32; 4]; 3],
    pub grid_size_padded: [i32; 3],
    pub brick_offset: i32,
    pub normal_bias: f32, pub view_bias: f32, pub facing_bias: f32,
}
impl Default for VolumeProbeData {
    fn default() -> Self {
        Self { world_to_grid_transposed: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]],
               grid_size_padded: [0; 3], brick_offset: 0,
               normal_bias: 0.0, view_bias: 0.0, facing_bias: 0.0 }
    }
}
impl VolumeProbeData {
    pub fn brick_count(&self) -> i64 {
        self.grid_size_padded.iter().map(|&v| v.max(0) as i64).product()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IrradianceBrick { pub atlas_coord: [u32; 2] }
pub type IrradianceBrickPacked = u32;
pub fn irradiance_brick_pack(brick: IrradianceBrick) -> IrradianceBrickPacked {
    (brick.atlas_coord[0] & 0xFFFF) | ((brick.atlas_coord[1] & 0xFFFF) << 16)
}
pub fn irradiance_brick_unpack(packed: IrradianceBrickPacked) -> IrradianceBrick {
    IrradianceBrick { atlas_coord: [packed & 0xFFFF, (packed >> 16) & 0xFFFF] }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SurfelRadiance {
    pub front: [f32; 4], pub back: [f32; 4],
    pub front_weight: f32, pub back_weight: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surfel {
    pub position: [f32; 3], pub prev: i32,
    pub normal: [f32; 3], pub next: i32,
    pub albedo_front: [f32; 3], pub ray_distance: f32,
    pub albedo_back: [f32; 3], pub cluster_id: i32,
    pub double_sided: bool, pub receiver_light_set: u32,
    pub list_id: i32, pub index_in_sorted_list: i32,
    pub radiance_direct: SurfelRadiance,
    pub radiance_indirect: [SurfelRadiance; 2],
}
impl Default for Surfel {
    fn default() -> Self {
        Self { position: [0.0; 3], prev: -1, normal: [0.0, 0.0, 1.0], next: -1,
               albedo_front: [0.0; 3], ray_distance: 0.0, albedo_back: [0.0; 3],
               cluster_id: -1, double_sided: false, receiver_light_set: 0,
               list_id: -1, index_in_sorted_list: -1,
               radiance_direct: SurfelRadiance::default(),
               radiance_indirect: [SurfelRadiance::default(); 2] }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaptureInfoData {
    pub irradiance_grid_size: [i32; 3],
    pub do_surfel_output: bool, pub do_surfel_count: bool,
    pub surfel_len: u32, pub sample_count: f32, pub sample_index: f32,
    pub grid_local_to_world: [[f32; 4]; 4],
    pub grid_world_to_local: [[f32; 4]; 4],
    pub grid_world_to_local_rotation: [[f32; 4]; 4],
    pub scene_bound_min: [i32; 3], pub scene_bound_max: [i32; 3],
    pub clamp_direct: f32, pub clamp_indirect: f32,
    pub min_distance_to_surface: f32, pub max_virtual_offset: f32,
    pub surfel_radius: f32,
    pub capture_world_direct: bool, pub capture_world_indirect: bool,
    pub capture_visibility_direct: bool, pub capture_visibility_indirect: bool,
    pub capture_indirect: bool, pub capture_emission: bool,
    pub world_atlas_coord: SphereProbeUvArea,
}
impl Default for CaptureInfoData {
    fn default() -> Self {
        let id = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        Self { irradiance_grid_size: [0; 3], do_surfel_output: false,
               do_surfel_count: false, surfel_len: 0, sample_count: 0.0,
               sample_index: 0.0, grid_local_to_world: id,
               grid_world_to_local: id, grid_world_to_local_rotation: id,
               scene_bound_min: [0; 3], scene_bound_max: [0; 3],
               clamp_direct: 0.0, clamp_indirect: 0.0,
               min_distance_to_surface: 0.0, max_virtual_offset: 0.0,
               surfel_radius: 0.0, capture_world_direct: false,
               capture_world_indirect: false, capture_visibility_direct: false,
               capture_visibility_indirect: false, capture_indirect: false,
               capture_emission: false, world_atlas_coord: SphereProbeUvArea::default() }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SurfelListInfoData {
    pub ray_grid_size: [i32; 2], pub list_max: i32, pub list_prefix_sum: i32,
}
impl SurfelListInfoData {
    pub fn new(ray_grid_size: [i32; 2]) -> Self {
        Self { ray_grid_size, list_max: ray_grid_size[0] * ray_grid_size[1],
               list_prefix_sum: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brick_roundtrip() {
        let b = IrradianceBrick { atlas_coord: [1234, 65000] };
        assert_eq!(irradiance_brick_unpack(irradiance_brick_pack(b)), b);
        // Overflow bits are masked, as in the original.
        let big = IrradianceBrick { atlas_coord: [0x1_0001, 0] };
        assert_eq!(irradiance_brick_unpack(irradiance_brick_pack(big)).atlas_coord, [1, 0]);
    }
    #[test]
    fn uv_area_apply() {
        let a = SphereProbeUvArea { offset: [0.25, 0.5], scale: 0.25, layer: 2.0 };
        assert_eq!(a.apply([1.0, 0.0]), [0.5, 0.5]);
    }
}
