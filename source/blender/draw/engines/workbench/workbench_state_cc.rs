//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_state.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_state.cc";
pub const ORIGINAL_LINES: u32 = 396;
pub const STATUS: &str = "written-partial: DNA/context lookups supplied as stand-in inputs; state derivation implemented";

//! Scene/object state derivation from viewport shading settings.

#[derive(Clone, Debug, PartialEq)]
pub struct ShadingSettings {
    pub shading_type: i32, // OB_WIRE=1, OB_SOLID=2, OB_TEXTURE=3, OB_MATERIAL=4, OB_RENDER=5 (stand-in order)
    pub color_type: i32,
    pub flag: u32,
    pub light: i32, // 0 flat, 1 studio, 2 matcap (workbench lighting order)
    pub background_type: i32,
    pub cavity_type: i32, // 0 ssao, 1 curvature, 2 both (stand-in)
    pub wire_color_type: i32,
    pub studio_light: String,
    pub matcap: String,
    pub shadow_intensity: f32,
    pub single_color: [f32; 3],
    pub studiolight_rot_z: f32,
    pub object_outline_color: [f32; 3],
    pub xray_alpha: f32,
    pub xray_alpha_wire: f32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub background_color: [f32; 3],
    pub curvature_ridge_factor: f32,
    pub curvature_valley_factor: f32,
}
impl Default for ShadingSettings {
    fn default() -> Self { Self { shading_type: 2, color_type: 0, flag: 0, light: 1,
        background_type: 0, cavity_type: 0, wire_color_type: 0,
        studio_light: String::new(), matcap: String::new(), shadow_intensity: 0.0,
        single_color: [0.0; 3], studiolight_rot_z: 0.0, object_outline_color: [0.0; 3],
        xray_alpha: 1.0, xray_alpha_wire: 1.0, cavity_valley_factor: 0.0,
        cavity_ridge_factor: 0.0, background_color: [0.0; 3],
        curvature_ridge_factor: 0.0, curvature_valley_factor: 0.0 } }
}

/// Only the fields Workbench actually reads participate in change detection.
pub fn shading_differs(a: &ShadingSettings, b: &ShadingSettings) -> bool {
    a.shading_type != b.shading_type || a.color_type != b.color_type || a.flag != b.flag
        || a.light != b.light || a.background_type != b.background_type
        || a.cavity_type != b.cavity_type || a.wire_color_type != b.wire_color_type
        || a.studio_light != b.studio_light || a.matcap != b.matcap
        || a.shadow_intensity != b.shadow_intensity || a.single_color != b.single_color
        || a.studiolight_rot_z != b.studiolight_rot_z
        || a.object_outline_color != b.object_outline_color
        || a.xray_alpha != b.xray_alpha || a.xray_alpha_wire != b.xray_alpha_wire
        || a.cavity_valley_factor != b.cavity_valley_factor
        || a.cavity_ridge_factor != b.cavity_ridge_factor
        || a.background_color != b.background_color
        || a.curvature_ridge_factor != b.curvature_ridge_factor
        || a.curvature_valley_factor != b.curvature_valley_factor
}

// Shading flag stand-ins (bit positions local to this port).
pub const FLAG_BACKFACE_CULLING: u32 = 1 << 0;
pub const FLAG_SHADOW: u32 = 1 << 1;
pub const FLAG_CAVITY: u32 = 1 << 2;
pub const FLAG_DEPTH_OF_FIELD: u32 = 1 << 3;
pub const FLAG_OBJECT_OUTLINE: u32 = 1 << 4;

pub const OB_WIRE: i32 = 1;
pub const OB_SOLID: i32 = 2;
pub const OB_MATERIAL: i32 = 4;
pub const OB_RENDER: i32 = 5;

#[derive(Clone, Debug, Default)]
pub struct SceneStateInput {
    pub scene_updated: bool,
    pub reset_taa_next_sample: bool,
    pub resolution: [i32; 2],
    pub previous_resolution: [i32; 2],
    pub has_view3d: bool,
    pub viewport_shading: ShadingSettings,
    pub scene_shading: ShadingSettings,
    pub previous_shading: ShadingSettings,
    pub clipping_enabled: bool,
    pub previous_clip_plane_count: usize,
    pub box_clip: bool,
    pub clip_planes: Vec<[f32; 4]>,
    pub xray_enabled: bool,
    pub xray_alpha_value: f32,
    pub alphamode_premul: bool,
    pub background_is_viewport: bool,
    pub world_color: Option<[f32; 3]>,
    pub gpu_light_update_tag: bool,
    pub view_projection_changed: bool,
    pub is_playback: bool,
    pub is_navigating: bool,
    pub user_viewport_aa: i32,
    pub scene_viewport_aa: i32,
    pub scene_render_aa: i32,
    pub is_scene_render: bool,
    pub previous_samples_len: i32,
    pub previous_sample: i32,
    pub has_camera: bool,
    pub camera_dof_enabled: bool,
    pub rt_shadows_user_flag: bool,
    pub ray_query_support: bool,
    pub previous_shadows_use_rt: bool,
    pub paint_bvh_debug: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneStateResult {
    pub updated: bool,
    pub reset_taa: bool,
    pub reset_taa_next_sample: bool,
    pub is_render_mode: bool,
    pub shading: ShadingSettings,
    pub cull_backface: bool,
    pub clip_planes: Vec<[f32; 4]>,
    pub xray_mode: bool,
    pub background_color: [f32; 4],
    pub samples_len: i32,
    pub draw_aa: bool,
    pub alpha_hash_scale: f32,
    pub draw_cavity: bool,
    pub draw_curvature: bool,
    pub draw_shadows: bool,
    pub draw_outline: bool,
    pub draw_dof: bool,
    pub draw_object_id: bool,
    pub shadows_use_rt: bool,
    pub sample: i32,
    pub render_finished: bool,
}

pub fn scene_state_init(input: &SceneStateInput) -> SceneStateResult {
    let mut reset_taa = input.reset_taa_next_sample || input.scene_updated;
    let mut reset_next = false;
    if input.resolution != input.previous_resolution { reset_taa = true; }
    let is_render_mode = !input.has_view3d
        || matches!(input.viewport_shading.shading_type, OB_RENDER | OB_MATERIAL);
    let mut shading = if is_render_mode { input.scene_shading.clone() }
                      else { input.viewport_shading.clone() };
    let cull_backface = shading.flag & FLAG_BACKFACE_CULLING != 0;
    let clip_now = input.clipping_enabled;
    let clip_before = input.previous_clip_plane_count > 0;
    if clip_now != clip_before { reset_taa = true; }
    let clip_planes = if clip_now {
        let len = if input.box_clip { 4 } else { 6 };
        input.clip_planes.iter().take(len).copied().collect()
    } else { Vec::new() };
    if shading.shading_type < OB_SOLID {
        shading.light = 0; // flat
        shading.color_type = 1; // object color (stand-in)
        shading.xray_alpha = 0.0;
    } else if input.xray_enabled {
        shading.xray_alpha = input.xray_alpha_value;
    } else {
        shading.xray_alpha = 1.0;
    }
    let xray_mode = shading.xray_alpha != 1.0;
    if xray_mode {
        shading.flag &= !(FLAG_SHADOW | FLAG_CAVITY | FLAG_DEPTH_OF_FIELD);
    }
    if shading_differs(&shading, &input.previous_shading) { reset_taa = true; }
    let mut background_color = [0.0f32; 4];
    if is_render_mode && !input.alphamode_premul {
        if input.background_is_viewport {
            background_color = [shading.background_color[0], shading.background_color[1],
                                shading.background_color[2], 1.0];
        } else if let Some(w) = input.world_color {
            background_color = [w[0], w[1], w[2], 1.0];
        }
    }
    if input.gpu_light_update_tag { reset_taa = true; }
    if input.view_projection_changed { reset_taa = true; }
    if input.is_playback || input.is_navigating {
        reset_taa = true;
        reset_next = true;
    }
    let mut samples = input.user_viewport_aa;
    if input.has_view3d && matches!(input.viewport_shading.shading_type, OB_RENDER | OB_MATERIAL) {
        samples = input.scene_viewport_aa;
    } else if input.is_scene_render {
        samples = input.scene_render_aa;
    }
    if input.is_navigating || input.is_playback { samples = samples.min(1); }
    let draw_aa = samples > 0;
    samples = samples.max(1);
    if input.previous_samples_len != samples { reset_taa = true; }
    let alpha_hash_scale = if input.is_navigating || input.is_playback { 1.0 } else { 0.1 };
    let draw_cavity = shading.flag & FLAG_CAVITY != 0 && matches!(shading.cavity_type, 0 | 2);
    let draw_curvature = shading.flag & FLAG_CAVITY != 0 && matches!(shading.cavity_type, 1 | 2);
    let draw_shadows = shading.flag & FLAG_SHADOW != 0;
    let draw_outline = shading.flag & FLAG_OBJECT_OUTLINE != 0;
    let draw_dof = input.has_camera && input.camera_dof_enabled
        && shading.flag & FLAG_DEPTH_OF_FIELD != 0;
    let shadows_use_rt = draw_shadows && input.rt_shadows_user_flag && input.ray_query_support;
    if shadows_use_rt != input.previous_shadows_use_rt { reset_taa = true; }
    let sample = if reset_taa || samples <= 1 { 0 } else { input.previous_sample + 1 };
    SceneStateResult {
        updated: input.scene_updated, reset_taa, reset_taa_next_sample: reset_next,
        is_render_mode, shading, cull_backface, clip_planes, xray_mode, background_color,
        samples_len: samples, draw_aa, alpha_hash_scale, draw_cavity, draw_curvature,
        draw_shadows, draw_outline, draw_dof,
        draw_object_id: draw_outline || draw_curvature,
        shadows_use_rt, sample,
        render_finished: sample >= samples && samples > 1,
    }
}

// Color types (stand-in order): single, object, random, vertex, texture, material.
pub const COLOR_SINGLE: i32 = 0;
pub const COLOR_OBJECT: i32 = 1;
pub const COLOR_RANDOM: i32 = 2;
pub const COLOR_VERTEX: i32 = 3;
pub const COLOR_TEXTURE: i32 = 4;
pub const COLOR_MATERIAL: i32 = 5;

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectStateInput {
    pub color_type: i32,
    pub is_mesh: bool,
    pub is_pointcloud_gsplat: bool,
    pub sculpt_pbvh: bool,
    pub pbvh_is_mesh_or_grids: bool,
    pub draw_shadows: bool,
    pub no_shadow_cast: bool,
    pub is_active: bool,
    pub hide_faces: bool,
    pub has_color_attribute: bool,
    pub has_uv_map: bool,
    pub draw_type_below_texture: bool,
    pub is_scene_render: bool,
    pub vertpaint_mode: bool,
    pub texpaint_mode: bool,
    pub image_paint_mode_image: bool,
    pub image_paint_has_canvas: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ObjectStateResult {
    pub color_type: i32,
    pub draw_shadow: bool,
    pub sculpt_pbvh: bool,
    pub show_missing_texture: bool,
    pub image_paint_override: Option<&'static str>, // "canvas" | "missing"
    pub use_per_material_batches: bool,
}

pub fn object_state_init(input: &ObjectStateInput) -> ObjectStateResult {
    let mut color_type = input.color_type;
    let draw_shadow = input.draw_shadows && !input.no_shadow_cast && !input.sculpt_pbvh
        && !input.is_pointcloud_gsplat && !(input.is_active && input.hide_faces);
    if color_type == COLOR_TEXTURE && (!input.has_uv_map || input.draw_type_below_texture) {
        color_type = COLOR_MATERIAL;
    } else if color_type == COLOR_VERTEX && !input.has_color_attribute {
        color_type = COLOR_MATERIAL;
    }
    let mut show_missing = false;
    let mut override_tex = None;
    if input.sculpt_pbvh {
        if color_type == COLOR_TEXTURE && !input.pbvh_is_mesh_or_grids {
            color_type = COLOR_MATERIAL;
        }
    } else if input.is_mesh && !input.is_scene_render {
        if input.is_active && input.vertpaint_mode && input.has_color_attribute {
            color_type = COLOR_VERTEX;
        } else if input.is_active && input.texpaint_mode && input.has_uv_map {
            color_type = COLOR_TEXTURE;
            show_missing = true;
            if input.image_paint_mode_image {
                override_tex = Some(if input.image_paint_has_canvas { "canvas" } else { "missing" });
            }
        }
    }
    ObjectStateResult {
        color_type, draw_shadow, sculpt_pbvh: input.sculpt_pbvh,
        show_missing_texture: show_missing, image_paint_override: override_tex,
        use_per_material_batches: override_tex.is_none()
            && matches!(color_type, COLOR_TEXTURE | COLOR_MATERIAL),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn xray_disables_effects() {
        let mut shading = ShadingSettings::default();
        shading.flag = FLAG_SHADOW | FLAG_CAVITY | FLAG_DEPTH_OF_FIELD | FLAG_OBJECT_OUTLINE;
        let input = SceneStateInput { has_view3d: true, viewport_shading: shading.clone(),
            previous_shading: shading, xray_enabled: true, xray_alpha_value: 0.5,
            user_viewport_aa: 8, previous_samples_len: 8, ..Default::default() };
        let r = scene_state_init(&input);
        assert!(r.xray_mode && !r.draw_shadows && !r.draw_cavity && r.draw_outline);
        assert_eq!(r.alpha_hash_scale, 0.1);
    }
    #[test] fn sample_progression() {
        let input = SceneStateInput { has_view3d: true, user_viewport_aa: 8,
            previous_samples_len: 8, previous_sample: 7, ..Default::default() };
        let r = scene_state_init(&input);
        assert_eq!(r.sample, 8);
        assert!(r.render_finished);
        let nav = SceneStateInput { is_navigating: true, ..input };
        let r = scene_state_init(&nav);
        assert_eq!((r.samples_len, r.sample), (1, 0));
        assert!(r.reset_taa_next_sample);
    }
    #[test] fn object_fallbacks() {
        let input = ObjectStateInput { color_type: COLOR_TEXTURE, is_mesh: true,
            has_uv_map: false, ..Default::default() };
        assert_eq!(object_state_init(&input).color_type, COLOR_MATERIAL);
        let input = ObjectStateInput { color_type: COLOR_SINGLE, is_mesh: true, is_active: true,
            texpaint_mode: true, has_uv_map: true, image_paint_mode_image: true,
            ..Default::default() };
        let r = object_state_init(&input);
        assert_eq!(r.image_paint_override, Some("missing"));
        assert!(!r.use_per_material_batches);
    }
}
