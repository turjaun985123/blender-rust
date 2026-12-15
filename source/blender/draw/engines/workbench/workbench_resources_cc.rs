//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_resources.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_resources.cc";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial: matcap/studiolight lookup and GPU texture creation recorded as plans; blue-noise table supplied by caller";

//! Scene resources: world uniform fill, studio-light/matcap selection,
//! blue-noise jitter texture data, dummy textures, missing texture.

pub const JITTER_TX_SIZE: usize = 64;
pub const CLIP_PLANES_MAX: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolidLightInput {
    pub enabled: bool,
    pub vec: [f32; 3],
    pub spec: [f32; 3],
    pub col: [f32; 3],
    pub smooth: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolidLightData {
    pub direction: [f32; 4],
    pub specular_color: [f32; 4],
    pub diffuse_color_wrap: [f32; 4],
}

pub fn transform_direction(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    // Column-major like Blender float4x4: result = sum of columns scaled.
    [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
     m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
     m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]]
}

pub fn light_data_from_studio(light: Option<&SolidLightInput>,
                              rotation: &[[f32; 4]; 4]) -> SolidLightData {
    match light {
        Some(sl) if sl.enabled => {
            let d = transform_direction(rotation, sl.vec);
            SolidLightData { direction: [d[0], d[1], d[2], 0.0],
                specular_color: [sl.spec[0], sl.spec[1], sl.spec[2], 0.0],
                diffuse_color_wrap: [sl.col[0], sl.col[1], sl.col[2], sl.smooth] }
        }
        _ => SolidLightData { direction: [1.0, 0.0, 0.0, 0.0],
                              specular_color: [0.0; 4], diffuse_color_wrap: [0.0; 4] },
    }
}

/// World-orientation shading rotation: view * rotZ(-angle), then swap the
/// Y/Z rows and negate the new Z row.
pub fn world_shading_rotation(view: &[[f32; 4]; 4], rot_z: f32) -> [[f32; 4]; 4] {
    let (s, c) = (-rot_z).sin_cos();
    // rotZ columns.
    let rz = [[c, s, 0.0, 0.0], [-s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let mut r = [[0.0f32; 4]; 4];
    for col in 0..4 { for row in 0..4 {
        r[col][row] = (0..4).map(|k| view[k][row] * rz[col][k]).sum();
    } }
    for col in 0..4 { r[col].swap(1, 2); r[col][2] = -r[col][2]; }
    r
}

/// Combine diffuse (+optional specular) matcap layers; returns layer count.
pub fn matcap_layers(has_diffuse: bool, has_specular: bool) -> Option<usize> {
    if !has_diffuse { return None; }
    Some(if has_specular { 2 } else { 1 })
}

/// Blue-noise jitter texels: xy = rotation, z = clamped offset scaled by
/// 1/total_samples, w = raw noise. `blue_noise[y][x] = [angle01, offset01]`.
pub fn jitter_texels(blue_noise: &dyn Fn(usize, usize) -> [f32; 2],
                     total_samples: i32) -> Vec<[f32; 4]> {
    let inv = 1.0 / total_samples.max(1) as f32;
    let mut out = Vec::with_capacity(JITTER_TX_SIZE * JITTER_TX_SIZE);
    for y in 0..JITTER_TX_SIZE { for x in 0..JITTER_TX_SIZE {
        let bn = blue_noise(x, y);
        let phi = bn[0] * 2.0 * std::f32::consts::PI;
        let offset = (bn[1] - 0.5).clamp(-0.499, 0.499);
        out.push([phi.cos(), phi.sin(), offset * inv, bn[1]]);
    } }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightingKind { Flat, Studio, Matcap }

#[derive(Clone, Debug, Default)]
pub struct ResourcesInput {
    pub viewport_size: [f32; 2],
    pub xray_mode: bool,
    pub xray_alpha: f32,
    pub background_color: [f32; 4],
    pub object_outline_color: [f32; 3],
    pub is_image_render: bool,
    pub pixel_size: f32,
    pub matcap_flip_x: bool,
    pub alpha_hash_scale: f32,
    pub lighting: Option<LightingKind>,
    pub edit_studio_light: bool,
    pub world_orientation: bool,
    pub studiolight_rot_z: f32,
    pub specular_highlight_flag: bool,
    pub draw_dof: bool,
    pub jitter_valid: bool,
    pub clip_planes: Vec<[f32; 4]>,
    pub missing_texture_exists: bool,
    pub has_volume_cube_batch: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResourcesPlan {
    pub viewport_size_inv: [f32; 2],
    pub ui_scale: f32,
    pub matcap_orientation: i32,
    pub use_edit_studio_light: bool,
    pub load_matcap: bool,
    pub fallback_studio_light: bool,
    pub ensure_dummy_matcap_1x1: bool,
    pub ambient_color: [f32; 4],
    pub use_specular: bool,
    pub load_jitter_for_dof: bool,
    pub clip_planes_buf: [[f32; 4]; CLIP_PLANES_MAX],
    pub create_missing_texture: bool, // 2px error texture, "Missing Texture"
    pub dummy_textures_1px: Vec<&'static str>,
    pub create_volume_cube_batch: bool,
}

pub fn resources_init(input: &ResourcesInput, studio_light_found: bool,
                      matcap_found: bool, matcap_tx_valid: bool,
                      ambient: [f32; 3], studio_specular_pass: bool) -> ResourcesPlan {
    let use_edit = input.edit_studio_light && input.lighting == Some(LightingKind::Studio);
    let load_matcap = !use_edit && input.lighting == Some(LightingKind::Matcap) && matcap_found;
    let have_studio = use_edit || matcap_found || studio_light_found;
    let mut clip = [[0.0f32; 4]; CLIP_PLANES_MAX];
    for (i, plane) in input.clip_planes.iter().take(CLIP_PLANES_MAX).enumerate() {
        clip[i] = *plane;
    }
    ResourcesPlan {
        viewport_size_inv: [1.0 / input.viewport_size[0], 1.0 / input.viewport_size[1]],
        ui_scale: if input.is_image_render { 1.0 } else { input.pixel_size },
        matcap_orientation: input.matcap_flip_x as i32,
        use_edit_studio_light: use_edit,
        load_matcap,
        fallback_studio_light: !use_edit && !matcap_found,
        ensure_dummy_matcap_1x1: !matcap_tx_valid && !load_matcap,
        ambient_color: if have_studio { [ambient[0], ambient[1], ambient[2], 0.0] }
                       else { [1.0, 1.0, 1.0, 0.0] },
        use_specular: have_studio && input.specular_highlight_flag && studio_specular_pass,
        load_jitter_for_dof: input.draw_dof && !input.jitter_valid,
        clip_planes_buf: clip,
        create_missing_texture: !input.missing_texture_exists,
        dummy_textures_1px: vec!["dummy_texture", "dummy_tile_array", "dummy_tile_data"],
        create_volume_cube_batch: !input.has_volume_cube_batch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn jitter_and_lights() {
        let tex = jitter_texels(&|_, _| [0.25, 1.0], 4);
        assert_eq!(tex.len(), 4096);
        assert!((tex[0][2] - 0.499 / 4.0).abs() < 1e-6);
        let ident = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        assert_eq!(light_data_from_studio(None, &ident).direction, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(matcap_layers(true, true), Some(2));
        assert_eq!(matcap_layers(false, true), None);
    }
    #[test] fn plan_defaults() {
        let input = ResourcesInput { viewport_size: [800.0, 600.0], pixel_size: 2.0,
            clip_planes: vec![[1.0, 0.0, 0.0, 0.5]], ..Default::default() };
        let plan = resources_init(&input, false, false, false, [0.0; 3], false);
        assert_eq!(plan.ui_scale, 2.0);
        assert_eq!(plan.ambient_color, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(plan.clip_planes_buf[1], [0.0; 4]);
        assert!(plan.create_missing_texture && plan.create_volume_cube_batch);
    }
}
