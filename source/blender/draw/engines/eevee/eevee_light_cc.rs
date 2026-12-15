//! Rust mirror of `source/blender/draw/engines/eevee/eevee_light.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_light.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 695;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU culling/update/shape-display passes and shadow tilemap allocation omitted; light sync math, radiance and CPU tile/zbin culling mirrored";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnaLightType { Point, Sun, Spot, Area }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EeveeLightType { Sun, SunOrtho, OmniSphere, OmniDisk, SpotSphere, SpotDisk, Rect, Ellipse }

/// `to_light_type`: DNA type + shape flags -> eevee type.
pub fn to_light_type(dna: DnaLightType, use_shadow_jitter: bool,
                     area_shape_is_ellipse: bool, spot_is_disk: bool) -> EeveeLightType {
    match dna {
        DnaLightType::Sun => if use_shadow_jitter { EeveeLightType::Sun } else { EeveeLightType::SunOrtho },
        DnaLightType::Point => if spot_is_disk { EeveeLightType::OmniDisk } else { EeveeLightType::OmniSphere },
        DnaLightType::Spot => if spot_is_disk { EeveeLightType::SpotDisk } else { EeveeLightType::SpotSphere },
        DnaLightType::Area => if area_shape_is_ellipse { EeveeLightType::Ellipse } else { EeveeLightType::Rect },
    }
}

pub fn uint64_to_uint2(v: u64) -> [u32; 2] { [v as u32, (v >> 32) as u32] }
pub fn negate_v3(v: [f32; 3]) -> [f32; 3] { [-v[0], -v[1], -v[2]] }
fn len3(v: [f32; 3]) -> f32 { (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt() }
fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = len3(v);
    if l <= 0.0 { [0.0, 0.0, 1.0] } else { [v[0]/l, v[1]/l, v[2]/l] }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeParameters {
    pub shape_radius: f32, pub shadow_radius: f32,
    pub spot_mul: f32, pub spot_bias: f32, pub spot_tan: f32,
    pub area_size: [f32; 2],
}
/// `shape_parameters_set` CPU core.
pub fn shape_parameters_set(kind: EeveeLightType, radius: f32,
                            spot_angle: f32, spot_blend: f32,
                            area_size: [f32; 2]) -> ShapeParameters {
    let mut p = ShapeParameters {
        shape_radius: radius.max(0.0), shadow_radius: radius.max(0.0),
        spot_mul: 0.0, spot_bias: 0.0, spot_tan: 0.0, area_size,
    };
    if matches!(kind, EeveeLightType::SpotSphere | EeveeLightType::SpotDisk) {
        let half = (spot_angle.clamp(0.0, core::f32::consts::PI) * 0.5).max(1e-4);
        p.spot_tan = half.tan();
        let cos_outer = half.cos();
        let cos_inner = (half * (1.0 - spot_blend.clamp(0.0, 1.0))).cos();
        let denom = (cos_inner - cos_outer).max(1e-6);
        p.spot_mul = 1.0 / denom;
        p.spot_bias = -cos_outer / denom;
    }
    if matches!(kind, EeveeLightType::Rect | EeveeLightType::Ellipse) {
        p.shape_radius = 0.5 * (area_size[0]*area_size[0] + area_size[1]*area_size[1]).sqrt();
        p.shadow_radius = p.shape_radius;
    }
    p
}

/// Radiance of the light shape itself (for camera-visible shapes).
pub fn shape_radiance_get(power: f32, radius: f32) -> f32 {
    let area = core::f32::consts::PI * radius.max(1e-4).powi(2);
    power / area
}
/// Point-light radiance factor with inverse-square falloff clamp.
pub fn point_radiance_get(power: f32, distance: f32, radius: f32) -> f32 {
    let d = distance.max(radius).max(1e-4);
    power / (d * d)
}
pub fn attenuation_radius_get(power: f32, threshold: f32) -> f32 {
    if power <= 0.0 || threshold <= 0.0 { 0.0 } else { (power / threshold).sqrt() }
}
pub fn shadow_lod_min_get(shape_radius: f32, distance: f32) -> f32 {
    if distance <= 0.0 { 0.0 } else { (shape_radius / distance).max(1e-6).log2().max(0.0) }
}

/// CPU mirror of tile + zbin culling assignment for one local light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CullItem {
    pub screen_min: [f32; 2], pub screen_max: [f32; 2],
    pub z_near: f32, pub z_far: f32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CullAssignment {
    pub tiles: Vec<(u32, u32)>, pub zbin_min: u32, pub zbin_max: u32,
}
pub fn cull_assign(item: &CullItem, tile_res: u32, tile_count: [u32; 2],
                   zbin_scale: f32, zbin_bias: f32, zbin_count: u32) -> CullAssignment {
    let tr = tile_res.max(1) as f32;
    let x0 = ((item.screen_min[0] / tr).floor() as i32).clamp(0, tile_count[0].saturating_sub(1) as i32);
    let y0 = ((item.screen_min[1] / tr).floor() as i32).clamp(0, tile_count[1].saturating_sub(1) as i32);
    let x1 = ((item.screen_max[0] / tr).floor() as i32).clamp(0, tile_count[0].saturating_sub(1) as i32);
    let y1 = ((item.screen_max[1] / tr).floor() as i32).clamp(0, tile_count[1].saturating_sub(1) as i32);
    let mut tiles = Vec::new();
    for y in y0..=y1 { for x in x0..=x1 { tiles.push((x as u32, y as u32)); } }
    let zb = |z: f32| ((z * zbin_scale + zbin_bias) as i32)
        .clamp(0, zbin_count.saturating_sub(1) as i32) as u32;
    CullAssignment { tiles, zbin_min: zb(item.z_near), zbin_max: zb(item.z_far) }
}

/// World sun extraction: direction is negated object Z.
pub fn world_sun_direction(object_z_axis: [f32; 3]) -> [f32; 3] {
    normalize3(negate_v3(object_z_axis))
}

/// Debug sphere descriptor for `debug_draw`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugSphere { pub center: [f32; 3], pub radius: f32 }
pub fn debug_sphere(position: [f32; 3], influence_radius: f32) -> DebugSphere {
    DebugSphere { center: position, radius: influence_radius.max(0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_mapping_and_spot() {
        assert_eq!(to_light_type(DnaLightType::Area, false, true, false), EeveeLightType::Ellipse);
        let p = shape_parameters_set(EeveeLightType::SpotSphere, 0.1, 1.0, 0.5, [0.0; 2]);
        assert!(p.spot_tan > 0.0 && p.spot_mul > 0.0);
        // At the cone edge the spot factor reaches 0.
        let cos_outer = 0.5f32.cos();
        assert!((cos_outer * p.spot_mul + p.spot_bias).abs() < 1e-4);
    }
    #[test]
    fn culling_tiles() {
        let item = CullItem { screen_min: [0.0, 0.0], screen_max: [40.0, 20.0],
                              z_near: 1.0, z_far: 9.0 };
        let a = cull_assign(&item, 16, [10, 10], 1.0, 0.0, 4096);
        assert_eq!(a.tiles.len(), 3 * 2);
        assert_eq!((a.zbin_min, a.zbin_max), (1, 9));
    }
}
