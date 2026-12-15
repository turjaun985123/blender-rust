//! Cycles add-on UI: panel registry (render/camera/object/light/world/
//! material/bake/viewport), device & denoiser visibility helpers, preset
//! panels, node-editor panel variants, and register/unregister.
//! Layout drawing itself is bpy; panel identity, hierarchy, poll rules
//! and the helper logic are modeled here.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/ui.py";
pub const ORIGINAL_LINES: u32 = 2715;
pub const STATUS: &str = "written-partial: bpy Panel/layout drawing is a stand-in registry; per-panel draw() bodies omitted";

use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComputeDeviceType { None, Cuda, Optix, Hip, Metal, OneApi }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneDevice { Cpu, Gpu }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denoiser { OpenImageDenoise, Optix, Dlss, Auto }

#[derive(Clone, Debug)]
pub struct UiContext {
    pub engine: String,
    pub compute_device_type: ComputeDeviceType,
    pub has_active_gpu: bool,
    pub has_multi_device: bool,
    pub has_oidn_gpu: bool,
    pub has_dlss_gpu: bool,
    pub has_optixdenoiser_gpu: bool,
    pub scene_device: SceneDevice,
    pub use_preview_denoising: bool,
    pub preview_denoiser: Denoiser,
    pub use_denoising: bool,
    pub denoiser: Denoiser,
    pub use_cycles_debug: bool,
    pub show_developer_ui: bool,
    pub with_osl: bool,
    pub osl_version: (u32, u32),
    /// Bumped by preset post-callback to force a depsgraph update.
    pub filter_size_touches: u32,
}

impl Default for UiContext {
    fn default() -> Self {
        Self { engine: "CYCLES".into(), compute_device_type: ComputeDeviceType::None,
            has_active_gpu: false, has_multi_device: false, has_oidn_gpu: false,
            has_dlss_gpu: false, has_optixdenoiser_gpu: false,
            scene_device: SceneDevice::Cpu, use_preview_denoising: false,
            preview_denoiser: Denoiser::Auto, use_denoising: false,
            denoiser: Denoiser::OpenImageDenoise, use_cycles_debug: false,
            show_developer_ui: false, with_osl: false, osl_version: (1, 13),
            filter_size_touches: 0 }
    }
}

pub fn get_device_type(context: &UiContext) -> ComputeDeviceType {
    context.compute_device_type
}
pub fn backend_has_active_gpu(context: &UiContext) -> bool {
    context.has_active_gpu
}
pub fn use_cpu(context: &UiContext) -> bool {
    get_device_type(context) == ComputeDeviceType::None
        || context.scene_device == SceneDevice::Cpu
        || !backend_has_active_gpu(context)
}
pub fn use_gpu(context: &UiContext) -> bool {
    get_device_type(context) != ComputeDeviceType::None
        && context.scene_device == SceneDevice::Gpu
        && backend_has_active_gpu(context)
}
pub fn use_metal(context: &UiContext) -> bool {
    get_device_type(context) == ComputeDeviceType::Metal && use_gpu(context)
}
pub fn use_cuda(context: &UiContext) -> bool {
    get_device_type(context) == ComputeDeviceType::Cuda && use_gpu(context)
}
pub fn use_hip(context: &UiContext) -> bool {
    get_device_type(context) == ComputeDeviceType::Hip && use_gpu(context)
}
pub fn use_optix(context: &UiContext) -> bool {
    get_device_type(context) == ComputeDeviceType::Optix && use_gpu(context)
}
pub fn use_oneapi(context: &UiContext) -> bool {
    get_device_type(context) == ComputeDeviceType::OneApi && use_gpu(context)
}
pub fn use_multi_device(context: &UiContext) -> bool {
    use_gpu(context) && context.has_multi_device
}
pub fn show_device_active(context: &UiContext) -> bool {
    context.scene_device == SceneDevice::Cpu || use_gpu(context)
}
pub fn has_oidn_gpu_devices(context: &UiContext) -> bool { context.has_oidn_gpu }
pub fn has_dlss_gpu_devices(context: &UiContext) -> bool { context.has_dlss_gpu }
pub fn has_optixdenoiser_gpu_devices(context: &UiContext) -> bool {
    context.has_optixdenoiser_gpu
}

pub fn show_preview_denoise_active(context: &UiContext) -> bool {
    if !context.use_preview_denoising {
        return false;
    }
    match context.preview_denoiser {
        Denoiser::Dlss => has_dlss_gpu_devices(context),
        Denoiser::Optix => has_optixdenoiser_gpu_devices(context),
        // OIDN is always available thanks to CPU support.
        _ => true,
    }
}
pub fn show_denoise_active(context: &UiContext) -> bool {
    if !context.use_denoising {
        return false;
    }
    match context.denoiser {
        Denoiser::Optix => has_optixdenoiser_gpu_devices(context),
        _ => true,
    }
}
pub fn show_preview_dlss_active(context: &UiContext) -> bool {
    context.use_preview_denoising
        && context.preview_denoiser == Denoiser::Dlss
        && has_dlss_gpu_devices(context)
}
pub fn get_effective_preview_denoiser(context: &UiContext,
                                      has_oidn_gpu: bool) -> Denoiser {
    if context.preview_denoiser != Denoiser::Auto {
        return context.preview_denoiser;
    }
    if has_oidn_gpu {
        return Denoiser::OpenImageDenoise;
    }
    if has_optixdenoiser_gpu_devices(context) {
        return Denoiser::Optix;
    }
    Denoiser::OpenImageDenoise
}

/// Preset panels: applying a preset touches a built-in scene property to
/// force a depsgraph update, since add-on properties don't.
pub fn preset_post_cb(context: &mut UiContext) {
    context.filter_size_touches += 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresetPanel {
    pub idname: &'static str,
    pub label: &'static str,
    pub preset_subdir: &'static str,
    pub preset_add_operator: &'static str,
}
pub const PRESET_OPERATOR: &str = "script.execute_preset";
pub const PRESET_PANELS: [PresetPanel; 4] = [
    PresetPanel { idname: "CYCLES_PT_sampling_presets", label: "Sampling Presets",
        preset_subdir: "cycles/sampling",
        preset_add_operator: "render.cycles_sampling_preset_add" },
    PresetPanel { idname: "CYCLES_PT_viewport_sampling_presets",
        label: "Viewport Sampling Presets", preset_subdir: "cycles/viewport_sampling",
        preset_add_operator: "render.cycles_viewport_sampling_preset_add" },
    PresetPanel { idname: "CYCLES_PT_integrator_presets", label: "Integrator Presets",
        preset_subdir: "cycles/integrator",
        preset_add_operator: "render.cycles_integrator_preset_add" },
    PresetPanel { idname: "CYCLES_PT_performance_presets",
        label: "Performance Presets", preset_subdir: "cycles/performance",
        preset_add_operator: "render.cycles_performance_preset_add" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub parent: Option<&'static str>,
    pub context: &'static str,
    pub debug_only: bool,
}

const fn panel(idname: &'static str, label: &'static str,
               parent: Option<&'static str>, context: &'static str) -> PanelDef {
    PanelDef { idname, label, parent, context, debug_only: false }
}
const fn debug_panel(idname: &'static str, label: &'static str,
                     parent: Option<&'static str>, context: &'static str) -> PanelDef {
    PanelDef { idname, label, parent, context, debug_only: true }
}

/// All Cycles panels in registration order (preset panels first).
pub const PANELS: &[PanelDef] = &[
    panel("CYCLES_RENDER_PT_sampling", "Sampling", None, "render"),
    panel("CYCLES_RENDER_PT_sampling_viewport", "Viewport", Some("CYCLES_RENDER_PT_sampling"), "render"),
    panel("CYCLES_RENDER_PT_sampling_viewport_denoise", "Denoise", Some("CYCLES_RENDER_PT_sampling_viewport"), "render"),
    panel("CYCLES_RENDER_PT_sampling_render", "Render", Some("CYCLES_RENDER_PT_sampling"), "render"),
    panel("CYCLES_RENDER_PT_sampling_render_denoise", "Denoise", Some("CYCLES_RENDER_PT_sampling_render"), "render"),
    panel("CYCLES_RENDER_PT_sampling_path_guiding", "Path Guiding", Some("CYCLES_RENDER_PT_sampling"), "render"),
    debug_panel("CYCLES_RENDER_PT_sampling_path_guiding_debug", "Debug", Some("CYCLES_RENDER_PT_sampling_path_guiding"), "render"),
    panel("CYCLES_RENDER_PT_sampling_lights", "Lights", Some("CYCLES_RENDER_PT_sampling"), "render"),
    panel("CYCLES_RENDER_PT_sampling_advanced", "Advanced", Some("CYCLES_RENDER_PT_sampling"), "render"),
    panel("CYCLES_RENDER_PT_sampling_advanced_sample_subset", "Sample Subset", Some("CYCLES_RENDER_PT_sampling_advanced"), "render"),
    panel("CYCLES_RENDER_PT_light_paths", "Light Paths", None, "render"),
    panel("CYCLES_RENDER_PT_light_paths_max_bounces", "Max Bounces", Some("CYCLES_RENDER_PT_light_paths"), "render"),
    panel("CYCLES_RENDER_PT_light_paths_clamping", "Clamping", Some("CYCLES_RENDER_PT_light_paths"), "render"),
    panel("CYCLES_RENDER_PT_light_paths_caustics", "Caustics", Some("CYCLES_RENDER_PT_light_paths"), "render"),
    panel("CYCLES_RENDER_PT_light_paths_fast_gi", "Fast GI Approximation", Some("CYCLES_RENDER_PT_light_paths"), "render"),
    panel("CYCLES_RENDER_PT_volumes", "Volumes", None, "render"),
    panel("CYCLES_RENDER_PT_subdivision", "Subdivision", None, "render"),
    panel("CYCLES_RENDER_PT_curves", "Curves", None, "render"),
    panel("CYCLES_RENDER_PT_curves_viewport_display", "Viewport Display", Some("CYCLES_RENDER_PT_curves"), "render"),
    panel("CYCLES_RENDER_PT_simplify", "Simplify", None, "render"),
    panel("CYCLES_RENDER_PT_simplify_viewport", "Viewport", Some("CYCLES_RENDER_PT_simplify"), "render"),
    panel("CYCLES_RENDER_PT_simplify_render", "Render", Some("CYCLES_RENDER_PT_simplify"), "render"),
    panel("CYCLES_RENDER_PT_simplify_culling", "Culling", Some("CYCLES_RENDER_PT_simplify"), "render"),
    panel("CYCLES_VIEW3D_PT_simplify_greasepencil", "Grease Pencil", Some("CYCLES_RENDER_PT_simplify"), "render"),
    panel("CYCLES_VIEW3D_PT_shading_lighting", "Lighting", None, "view3d"),
    panel("CYCLES_VIEW3D_PT_shading_render_pass", "Render Pass", None, "view3d"),
    debug_panel("CYCLES_VIEW3D_PT_shading_debug", "Debug", None, "view3d"),
    panel("CYCLES_RENDER_PT_motion_blur", "Motion Blur", None, "render"),
    panel("CYCLES_RENDER_PT_motion_blur_curve", "Shutter Curve", Some("CYCLES_RENDER_PT_motion_blur"), "render"),
    panel("CYCLES_RENDER_PT_film", "Film", None, "render"),
    panel("CYCLES_RENDER_PT_film_pixel_filter", "Pixel Filter", Some("CYCLES_RENDER_PT_film"), "render"),
    panel("CYCLES_RENDER_PT_film_transparency", "Transparent", Some("CYCLES_RENDER_PT_film"), "render"),
    panel("CYCLES_RENDER_PT_performance", "Performance", None, "render"),
    panel("CYCLES_RENDER_PT_performance_compositor", "Compositor", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_performance_compositor_denoise_settings", "Denoise", Some("CYCLES_RENDER_PT_performance_compositor"), "render"),
    panel("CYCLES_RENDER_PT_performance_threads", "Threads", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_performance_memory", "Memory", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_performance_texture_cache", "Texture Cache", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_performance_acceleration_structure", "Acceleration Structure", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_performance_final_render", "Final Render", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_performance_viewport", "Viewport", Some("CYCLES_RENDER_PT_performance"), "render"),
    panel("CYCLES_RENDER_PT_passes", "Passes", None, "view_layer"),
    panel("CYCLES_RENDER_PT_passes_data", "Data", Some("CYCLES_RENDER_PT_passes"), "view_layer"),
    panel("CYCLES_RENDER_PT_passes_light", "Light", Some("CYCLES_RENDER_PT_passes"), "view_layer"),
    panel("CYCLES_RENDER_PT_passes_crypto", "Cryptomatte", Some("CYCLES_RENDER_PT_passes"), "view_layer"),
    panel("CYCLES_RENDER_PT_passes_aov", "Shader AOV", Some("CYCLES_RENDER_PT_passes"), "view_layer"),
    panel("CYCLES_RENDER_PT_passes_lightgroups", "Light Groups", Some("CYCLES_RENDER_PT_passes"), "view_layer"),
    panel("CYCLES_RENDER_PT_filter", "Filter", None, "view_layer"),
    panel("CYCLES_PT_post_processing", "Post Processing", None, "output"),
    panel("CYCLES_CAMERA_PT_dof", "Depth of Field", None, "data"),
    panel("CYCLES_CAMERA_PT_dof_aperture", "Aperture", Some("CYCLES_CAMERA_PT_dof"), "data"),
    panel("CYCLES_CAMERA_PT_lens_custom_parameters", "Parameters", Some("DATA_PT_lens"), "data"),
    panel("CYCLES_PT_context_material", "", None, "material"),
    panel("CYCLES_OBJECT_PT_motion_blur", "Motion Blur", None, "object"),
    panel("CYCLES_OBJECT_PT_shading_gi_approximation", "Fast GI Approximation", Some("OBJECT_PT_shading"), "object"),
    panel("CYCLES_OBJECT_PT_shading_caustics", "Caustics", Some("OBJECT_PT_shading"), "object"),
    panel("CYCLES_OBJECT_PT_lightgroup", "Light Group", Some("OBJECT_PT_shading"), "object"),
    panel("CYCLES_OBJECT_PT_visibility", "Visibility", None, "object"),
    panel("CYCLES_OBJECT_PT_visibility_ray_visibility", "Ray Visibility", Some("CYCLES_OBJECT_PT_visibility"), "object"),
    panel("CYCLES_OBJECT_PT_visibility_culling", "Culling", Some("CYCLES_OBJECT_PT_visibility"), "object"),
    panel("CYCLES_LIGHT_PT_preview", "Preview", None, "data"),
    panel("CYCLES_LIGHT_PT_light", "Light", None, "data"),
    panel("CYCLES_LIGHT_PT_settings", "Settings", None, "data"),
    panel("CYCLES_LIGHT_PT_nodes", "Nodes", None, "data"),
    panel("CYCLES_LIGHT_PT_beam_shape", "Beam Shape", Some("CYCLES_LIGHT_PT_light"), "data"),
    panel("CYCLES_WORLD_PT_preview", "Preview", None, "world"),
    panel("CYCLES_WORLD_PT_surface", "Surface", None, "world"),
    panel("CYCLES_WORLD_PT_volume", "Volume", None, "world"),
    panel("CYCLES_WORLD_PT_mist", "Mist Pass", None, "world"),
    panel("CYCLES_WORLD_PT_ray_visibility", "Ray Visibility", None, "world"),
    panel("CYCLES_WORLD_PT_settings", "Settings", None, "world"),
    panel("CYCLES_WORLD_PT_settings_surface", "Surface", Some("CYCLES_WORLD_PT_settings"), "world"),
    panel("CYCLES_WORLD_PT_settings_volume", "Volume", Some("CYCLES_WORLD_PT_settings"), "world"),
    panel("CYCLES_WORLD_PT_settings_light_group", "Light Group", Some("CYCLES_WORLD_PT_settings"), "world"),
    panel("CYCLES_MATERIAL_PT_preview", "Preview", None, "material"),
    panel("CYCLES_MATERIAL_PT_surface", "Surface", None, "material"),
    panel("CYCLES_MATERIAL_PT_volume", "Volume", None, "material"),
    panel("CYCLES_MATERIAL_PT_displacement", "Displacement", None, "material"),
    panel("CYCLES_MATERIAL_PT_settings", "Settings", None, "material"),
    panel("CYCLES_MATERIAL_PT_settings_surface", "Surface", Some("CYCLES_MATERIAL_PT_settings"), "material"),
    panel("CYCLES_MATERIAL_PT_settings_volume", "Volume", Some("CYCLES_MATERIAL_PT_settings"), "material"),
    panel("CYCLES_RENDER_PT_bake", "Bake", None, "render"),
    panel("CYCLES_RENDER_PT_bake_influence", "Influence", Some("CYCLES_RENDER_PT_bake"), "render"),
    panel("CYCLES_RENDER_PT_bake_selected_to_active", "Selected to Active", Some("CYCLES_RENDER_PT_bake"), "render"),
    panel("CYCLES_RENDER_PT_bake_output", "Output", Some("CYCLES_RENDER_PT_bake"), "render"),
    panel("CYCLES_RENDER_PT_bake_output_margin", "Margin", Some("CYCLES_RENDER_PT_bake_output"), "render"),
    debug_panel("CYCLES_RENDER_PT_debug", "Debug", None, "render"),
];

/// Panels also registered in the node editor (NODE_ prefixed copies).
pub const NODE_PANEL_SOURCES: [&str; 10] = [
    "CYCLES_MATERIAL_PT_settings",
    "CYCLES_MATERIAL_PT_settings_surface",
    "CYCLES_MATERIAL_PT_settings_volume",
    "CYCLES_WORLD_PT_ray_visibility",
    "CYCLES_WORLD_PT_settings",
    "CYCLES_WORLD_PT_settings_surface",
    "CYCLES_WORLD_PT_settings_volume",
    "CYCLES_LIGHT_PT_light",
    "CYCLES_LIGHT_PT_settings",
    "CYCLES_LIGHT_PT_beam_shape",
];

pub fn node_panel_idname(idname: &str) -> String {
    format!("NODE_{idname}")
}
pub fn node_panel_parent(parent: Option<&str>) -> Option<String> {
    parent.map(node_panel_idname)
}

/// CyclesButtonsPanel.poll / CyclesDebugButtonsPanel.poll.
pub fn panel_poll(panel: &PanelDef, context: &UiContext) -> bool {
    if context.engine != "CYCLES" {
        return false;
    }
    if panel.debug_only {
        return context.use_cycles_debug && context.show_developer_ui;
    }
    true
}

/// Built-in panels Cycles replaces rather than adopts.
pub const EXCLUDE_PANELS: [&str; 14] = [
    "DATA_PT_camera_dof", "DATA_PT_falloff_curve", "DATA_PT_light",
    "DATA_PT_preview", "DATA_PT_spot", "MATERIAL_PT_context_material",
    "MATERIAL_PT_preview", "NODE_DATA_PT_light", "NODE_DATA_PT_spot",
    "OBJECT_PT_visibility", "VIEWLAYER_PT_filter",
    "VIEWLAYER_PT_layer_passes", "RENDER_PT_post_processing",
    "RENDER_PT_simplify",
];

/// Built-in BLENDER_RENDER panels that also become Cycles-compatible.
pub fn get_panels(builtin: &[(String, HashSet<String>)]) -> Vec<String> {
    builtin.iter()
        .filter(|(name, engines)| {
            engines.contains("BLENDER_RENDER")
                && !EXCLUDE_PANELS.contains(&name.as_str())
        })
        .map(|(name, _)| name.clone())
        .collect()
}

/// What draw_device shows in the render context panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceDraw {
    pub show_device: bool,
    pub device_active: bool,
    pub show_shading_system: bool,
}

pub fn draw_device(context: &UiContext) -> DeviceDraw {
    if context.engine != "CYCLES" {
        return DeviceDraw { show_device: false, device_active: false,
            show_shading_system: false };
    }
    // OSL shading system only on CPU, or OptiX with OSL >= 1.13.
    let osl_ok = context.with_osl
        && (use_cpu(context)
            || (use_optix(context)
                && (context.osl_version.1 >= 13 || context.osl_version.0 > 1)));
    DeviceDraw { show_device: true, device_active: show_device_active(context),
        show_shading_system: osl_ok }
}

#[derive(Clone, Debug, Default)]
pub struct Registration {
    pub registered: Vec<String>,
    pub compat_engines_added: Vec<String>,
    pub draw_device_appended: bool,
}

pub fn register(builtin: &[(String, HashSet<String>)]) -> Registration {
    let mut reg = Registration { draw_device_appended: true, ..Default::default() };
    reg.compat_engines_added = get_panels(builtin);
    for preset in PRESET_PANELS {
        reg.registered.push(preset.idname.to_string());
    }
    for panel in PANELS {
        reg.registered.push(panel.idname.to_string());
    }
    for source in NODE_PANEL_SOURCES {
        reg.registered.push(node_panel_idname(source));
    }
    reg
}

pub fn unregister(reg: &mut Registration) {
    reg.registered.clear();
    reg.compat_engines_added.clear();
    reg.draw_device_appended = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gpu_context() -> UiContext {
        UiContext { compute_device_type: ComputeDeviceType::Optix,
            has_active_gpu: true, scene_device: SceneDevice::Gpu,
            with_osl: true, ..Default::default() }
    }
    #[test]
    fn device_helpers() {
        let ctx = gpu_context();
        assert!(use_gpu(&ctx) && use_optix(&ctx) && !use_cpu(&ctx));
        assert!(show_device_active(&ctx));
        assert!(draw_device(&ctx).show_shading_system);
        let cpu = UiContext::default();
        assert!(use_cpu(&cpu) && !use_gpu(&cpu));
    }
    #[test]
    fn denoiser_helpers() {
        let mut ctx = gpu_context();
        ctx.use_preview_denoising = true;
        ctx.preview_denoiser = Denoiser::Dlss;
        assert!(!show_preview_denoise_active(&ctx)); // no DLSS devices
        ctx.has_dlss_gpu = true;
        assert!(show_preview_dlss_active(&ctx));
        ctx.preview_denoiser = Denoiser::Auto;
        assert_eq!(get_effective_preview_denoiser(&ctx, false),
            Denoiser::OpenImageDenoise);
        ctx.has_optixdenoiser_gpu = true;
        assert_eq!(get_effective_preview_denoiser(&ctx, false), Denoiser::Optix);
    }
    #[test]
    fn registry_and_poll() {
        let builtin = vec![
            ("RENDER_PT_simplify".to_string(),
                HashSet::from(["BLENDER_RENDER".to_string()])),
            ("RENDER_PT_output".to_string(),
                HashSet::from(["BLENDER_RENDER".to_string()])),
        ];
        assert_eq!(get_panels(&builtin), vec!["RENDER_PT_output".to_string()]);
        let mut reg = register(&builtin);
        assert_eq!(reg.registered.len(), 4 + PANELS.len() + 10);
        assert!(reg.registered.iter().any(|n| n == "NODE_CYCLES_LIGHT_PT_light"));
        let debug = PANELS.iter().find(|p| p.debug_only).unwrap();
        assert!(!panel_poll(debug, &UiContext::default()));
        let mut ctx = UiContext::default();
        ctx.use_cycles_debug = true;
        ctx.show_developer_ui = true;
        assert!(panel_poll(debug, &ctx));
        unregister(&mut reg);
        assert!(reg.registered.is_empty() && !reg.draw_device_appended);
    }
}
