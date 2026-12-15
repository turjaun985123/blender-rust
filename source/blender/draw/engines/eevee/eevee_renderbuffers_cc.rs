//! Render-pass index assignment with dependent-pass rules, buffer acquisition extents/formats and release/swizzle handling. Texture allocation is described, not executed.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_renderbuffers.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 172;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live texture pool acquisition/release and swizzle calls omitted (described as allocation plans)";

/// Pass flags (stand-in bits, mirrored from the header mirror).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PassFlags(pub u32);
impl PassFlags {
    pub const NORMAL: u32 = 1 << 2;
    pub const POSITION: u32 = 1 << 3;
    pub const DIFFUSE_LIGHT: u32 = 1 << 4;
    pub const DIFFUSE_COLOR: u32 = 1 << 5;
    pub const SPECULAR_LIGHT: u32 = 1 << 6;
    pub const SPECULAR_COLOR: u32 = 1 << 7;
    pub const TRANSMISSION_LIGHT: u32 = 1 << 8;
    pub const TRANSMISSION_COLOR: u32 = 1 << 9;
    pub const VOLUME_LIGHT: u32 = 1 << 10;
    pub const EMIT: u32 = 1 << 11;
    pub const ENVIRONMENT: u32 = 1 << 12;
    pub const SHADOW: u32 = 1 << 13;
    pub const AO: u32 = 1 << 14;
    pub const TRANSPARENT: u32 = 1 << 15;
    pub const VECTOR: u32 = 1 << 16;
    pub const CRYPTOMATTE: u32 = (1 << 17) | (1 << 18) | (1 << 19);
    pub const DENOISING_DEPTH: u32 = 1 << 20;
    pub const DENOISING_NORMAL: u32 = 1 << 21;
    pub const DENOISING_ROUGHNESS: u32 = 1 << 22;
    pub const DENOISING_DIFFUSE_ALBEDO: u32 = 1 << 23;
    pub const DENOISING_SPECULAR_ALBEDO: u32 = 1 << 24;
    pub fn any(self, flags: u32) -> bool { self.0 & flags != 0 }
    fn is_value(pass: u32) -> bool {
        matches!(pass, Self::SHADOW | Self::AO | Self::DENOISING_ROUGHNESS)
    }
}

/// Assigned layer indices; -1 = pass disabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PassIndices {
    pub color_len: i32,
    pub value_len: i32,
    pub normal_id: i32,
    pub position_id: i32,
    pub diffuse_light_id: i32,
    pub diffuse_color_id: i32,
    pub specular_light_id: i32,
    pub specular_color_id: i32,
    pub transmission_light_id: i32,
    pub transmission_color_id: i32,
    pub volume_light_id: i32,
    pub emission_id: i32,
    pub environment_id: i32,
    pub transparent_id: i32,
    pub shadow_id: i32,
    pub ambient_occlusion_id: i32,
    pub denoising_depth_id: i32,
    pub denoising_normal_id: i32,
    pub denoising_roughness_id: i32,
    pub denoising_diffuse_albedo_id: i32,
    pub denoising_specular_albedo_id: i32,
}

/// Assign indices in upstream order. A pass is stored when it or any
/// dependent pass is enabled (hybrid lighting needs light+color pairs;
/// denoising specular albedo pulls in transmission and specular).
pub fn assign_pass_indices(enabled: PassFlags) -> PassIndices {
    let mut idx = PassIndices {
        normal_id: -1, position_id: -1, diffuse_light_id: -1,
        diffuse_color_id: -1, specular_light_id: -1, specular_color_id: -1,
        transmission_light_id: -1, transmission_color_id: -1,
        volume_light_id: -1, emission_id: -1, environment_id: -1,
        transparent_id: -1, shadow_id: -1, ambient_occlusion_id: -1,
        denoising_depth_id: -1, denoising_normal_id: -1,
        denoising_roughness_id: -1, denoising_diffuse_albedo_id: -1,
        denoising_specular_albedo_id: -1, ..Default::default() };
    let mut assign = |pass: u32, dependents: u32| -> i32 {
        if enabled.any(pass | dependents) {
            if PassFlags::is_value(pass) {
                let id = idx.value_len; idx.value_len += 1; id
            } else {
                let id = idx.color_len; idx.color_len += 1; id
            }
        } else { -1 }
    };
    idx.normal_id = assign(PassFlags::NORMAL, PassFlags::AO);
    idx.position_id = assign(PassFlags::POSITION, 0);
    idx.diffuse_light_id = assign(PassFlags::DIFFUSE_LIGHT,
                                  PassFlags::DIFFUSE_COLOR);
    idx.diffuse_color_id = assign(PassFlags::DIFFUSE_COLOR,
                                  PassFlags::DIFFUSE_LIGHT);
    idx.specular_light_id = assign(PassFlags::SPECULAR_LIGHT,
                                   PassFlags::SPECULAR_COLOR);
    idx.specular_color_id = assign(PassFlags::SPECULAR_COLOR,
                                   PassFlags::SPECULAR_LIGHT);
    let transmission_dependents = PassFlags::TRANSMISSION_LIGHT
        | PassFlags::TRANSMISSION_COLOR
        | if enabled.any(PassFlags::DENOISING_SPECULAR_ALBEDO) {
              PassFlags::SPECULAR_LIGHT | PassFlags::SPECULAR_COLOR
          } else { 0 };
    idx.transmission_light_id = assign(PassFlags::TRANSMISSION_LIGHT,
                                       transmission_dependents);
    idx.transmission_color_id = assign(PassFlags::TRANSMISSION_COLOR,
                                       transmission_dependents);
    idx.volume_light_id = assign(PassFlags::VOLUME_LIGHT, 0);
    idx.emission_id = assign(PassFlags::EMIT, 0);
    idx.environment_id = assign(PassFlags::ENVIRONMENT, 0);
    idx.shadow_id = assign(PassFlags::SHADOW, 0);
    idx.ambient_occlusion_id = assign(PassFlags::AO, 0);
    idx.transparent_id = assign(PassFlags::TRANSPARENT, 0);
    // Denoising depth shares layer 0 of the value array when enabled.
    idx.denoising_depth_id = if enabled.any(PassFlags::DENOISING_DEPTH) {
        0 } else { -1 };
    idx.denoising_normal_id = assign(PassFlags::DENOISING_NORMAL, 0);
    idx.denoising_roughness_id = assign(PassFlags::DENOISING_ROUGHNESS, 0);
    idx.denoising_diffuse_albedo_id =
        assign(PassFlags::DENOISING_DIFFUSE_ALBEDO, 0);
    idx.denoising_specular_albedo_id =
        assign(PassFlags::DENOISING_SPECULAR_ALBEDO, 0);
    idx
}

/// One texture acquisition in the acquire plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcquireDesc {
    pub name: &'static str,
    pub extent: [i32; 2],
    pub layers: i32,
    pub format: &'static str,
    pub usage: &'static str,
    pub swizzle: Option<&'static str>,
}

pub fn vector_tx_format(enabled: PassFlags, motion_blur_postfx: bool,
                        is_viewport: bool) -> &'static str {
    if (enabled.any(PassFlags::VECTOR) || motion_blur_postfx) && !is_viewport {
        "SFLOAT_16_16_16_16"
    } else {
        "SFLOAT_16_16"
    }
}

/// Full acquisition plan for an extent. Disabled/conditional buffers
/// still acquire 1x1 dummies so shader bindings stay valid; RG vector
/// textures get an `rgrg` swizzle (reset to `rgba` on release).
pub fn acquire_plan(
    extent: [i32; 2], enabled: PassFlags, has_raycast: bool,
    color_len: i32, value_len: i32, aov_color_len: i32, aov_value_len: i32,
    motion_blur_postfx: bool, is_viewport: bool,
) -> Vec<AcquireDesc> {
    let dummy = [1, 1];
    let raycast_extent = if has_raycast { extent } else { dummy };
    let vector_format = vector_tx_format(enabled, motion_blur_postfx,
                                         is_viewport);
    let swizzle = if vector_format == "SFLOAT_16_16" {
        Some("rgrg") } else { None };
    let color_total = color_len + aov_color_len;
    let value_total = value_len + aov_value_len;
    vec![
        AcquireDesc { name: "depth_tx", extent, layers: 1,
            format: "SFLOAT_32_DEPTH_UINT_8",
            usage: "shader_read|attachment", swizzle: None },
        AcquireDesc { name: "combined_tx", extent, layers: 1,
            format: "SFLOAT_16_16_16_16", usage: "default", swizzle: None },
        AcquireDesc { name: "vector_tx", extent, layers: 1,
            format: vector_format,
            usage: "attachment|shader_read|shader_write", swizzle },
        AcquireDesc { name: "raycast_depth_tx", extent: raycast_extent,
            layers: 1, format: "SFLOAT_32_DEPTH_UINT_8",
            usage: "shader_read", swizzle: None },
        AcquireDesc { name: "object_id_tx", extent: raycast_extent,
            layers: 1, format: "UINT_16",
            usage: "shader_read|attachment", swizzle: None },
        AcquireDesc { name: "prepass_normal_tx", extent: raycast_extent,
            layers: 1, format: "UNORM_10_10_10_2",
            usage: "shader_read|attachment", swizzle: None },
        AcquireDesc { name: "rp_color_tx",
            extent: if color_total > 0 { extent } else { dummy },
            layers: color_total.max(1), format: "SFLOAT_16_16_16_16",
            usage: "attachment|shader_read|shader_write", swizzle: None },
        AcquireDesc { name: "rp_value_tx",
            extent: if value_total > 0 { extent } else { dummy },
            layers: value_total.max(1), format: "SFLOAT_16",
            usage: "attachment|shader_read|shader_write", swizzle: None },
        AcquireDesc { name: "cryptomatte_tx",
            extent: if enabled.any(PassFlags::CRYPTOMATTE) {
                extent } else { dummy },
            layers: 1, format: "SFLOAT_32_32_32_32",
            usage: "shader_read|shader_write", swizzle: None },
    ]
}

/// Release order, with the vector swizzle reset when it was set.
pub fn release_plan(vector_format: &str) -> Vec<(&'static str, Option<&'static str>)> {
    let reset = if vector_format == "SFLOAT_16_16" {
        Some("rgba") } else { None };
    vec![("depth_tx", None), ("combined_tx", None), ("vector_tx", reset),
         ("raycast_depth_tx", None), ("object_id_tx", None),
         ("prepass_normal_tx", None), ("cryptomatte_tx", None),
         ("rp_color_tx", None), ("rp_value_tx", None)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_assignment() {
        let idx = assign_pass_indices(PassFlags(
            PassFlags::DIFFUSE_COLOR | PassFlags::AO
            | PassFlags::DENOISING_DEPTH));
        // Diffuse color pulls in diffuse light; AO pulls in normal.
        assert_eq!(idx.normal_id, 0);
        assert_eq!(idx.diffuse_light_id, 1);
        assert_eq!(idx.diffuse_color_id, 2);
        assert_eq!(idx.ambient_occlusion_id, 0);
        assert_eq!(idx.denoising_depth_id, 0);
        assert_eq!(idx.color_len, 3);
        assert_eq!(idx.value_len, 1);
        let plan = acquire_plan([800, 600], PassFlags(0), false,
                                0, 0, 0, 0, false, true);
        assert_eq!(plan[3].extent, [1, 1]);
        assert_eq!(plan[2].swizzle, Some("rgrg"));
        assert_eq!(release_plan("SFLOAT_16_16")[2].1, Some("rgba"));
    }
}
