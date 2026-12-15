//! Rust port of upstream `source/blender/blenloader/intern/versioning_defaults.cc`.
//!
//! Refreshes the factory startup file / app templates to current defaults
//! at load: screens (panel/region resets, file-browser folder), workspaces
//! (tools cleared, per-template shading), paint, window manager XR, and
//! scene render/tool defaults. Stand-in DNA types.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_defaults.cc";
pub const ORIGINAL_LINES: u32 = 945;
pub const STATUS: &str =
    "written-partial: per-area editor default tables (view3d/uv/sequencer/graph), GP material/brush asset setup and light/world template blocks omitted beyond those implemented";

pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_TOOLS: i32 = 7;
pub const RGN_TYPE_TOOL_PROPS: i32 = 10;
pub const V2D_IS_INIT: i32 = 1 << 0;
pub const RGN_FLAG_HIDDEN: i32 = 1 << 0;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_FILE: i32 = 5;
pub const SPACE_SEQ: i32 = 6;
pub const SPACE_PROPERTIES: i32 = 7;
pub const SEQ_VIEW_PREVIEW: i32 = 2;
pub const FILE_TYPE_TEXT: i32 = 1 << 2;
pub const BCONTEXT_COMPOSITOR: i32 = 10;
pub const V3D_SHADING_CAVITY: i32 = 1 << 3;
pub const V3D_SHADING_USE_COMPOSITOR_ALWAYS: i32 = 2;
pub const OB_MODE_PAINT_GREASE_PENCIL: i32 = 1 << 14;
pub const WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK: i32 = 1 << 5;
pub const R_IMF_EXR_FLAG_MULTIPART: i32 = 1 << 1;
pub const PAINT_SHOW_BRUSH: i32 = 1 << 0;
pub const GP_MATERIAL_MODE_DOT: i32 = 1;
pub const GP_MATERIAL_MODE_SQUARE: i32 = 2;
pub const GP_MATERIAL_STROKE_SHOW: i32 = 1 << 0;
pub const OB_USE_GPENCIL_LIGHTS: i32 = 1 << 20;

#[derive(Debug, Clone, Default)]
pub struct ARegion {
    pub regiontype: i32,
    pub flag: i32,
    pub v2d_flag: i32,
    pub panels: Vec<String>,
    pub panels_category_active: Option<String>,
    /// (sizex, sizey) reset to region-type defaults for builtin templates.
    pub size: (i32, i32),
}

#[derive(Debug, Clone, Default)]
pub struct Space {
    pub spacetype: i32,
    /// File browser params.
    pub file_dir: Option<String>,
    pub file_name: Option<String>,
    pub file_filter: i32,
    /// View3D shading.
    pub shading_flag: i32,
    pub shading_single_color: [f32; 3],
    pub shading_matcap: String,
    pub shading_use_compositor: i32,
    /// Sequencer view / properties visible tabs.
    pub seq_view: i32,
    pub visible_tabs: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ScrArea {
    pub spacetype: i32,
    pub regions: Vec<ARegion>,
    pub spaces: Vec<Space>,
}

#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub areas: Vec<ScrArea>,
}

#[derive(Debug, Clone, Default)]
pub struct WorkSpace {
    pub name: String,
    pub layouts: Vec<Option<Screen>>,
    pub tools: Vec<String>,
    pub object_mode: i32,
    pub flags: i32,
}

#[derive(Debug, Clone, Default)]
pub struct UnifiedPaintSettings {
    pub size: i32,
    pub input_samples: i32,
    pub unprojected_size: f32,
    pub alpha: f32,
    pub weight: f32,
    pub flag: i32,
    pub color: [f32; 3],
    pub secondary_color: [f32; 3],
    pub has_curve_rand_hue: bool,
    pub has_curve_rand_saturation: bool,
    pub has_curve_rand_value: bool,
}

impl UnifiedPaintSettings {
    pub fn defaults() -> Self {
        UnifiedPaintSettings {
            size: 50,
            input_samples: 1,
            unprojected_size: 0.5,
            alpha: 1.0,
            weight: 1.0,
            flag: 0,
            color: [0.0, 0.0, 0.0],
            secondary_color: [1.0, 1.0, 1.0],
            has_curve_rand_hue: false,
            has_curve_rand_saturation: false,
            has_curve_rand_value: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Paint {
    pub unified: UnifiedPaintSettings,
    pub flags: i32,
}

#[derive(Debug, Clone, Default)]
pub struct WindowManager {
    pub xr_fly_speed: f32,
    pub xr_view_scale: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub engine: String,
    pub cfra: f32,
    pub im_format_exr_flag: i32,
    pub bake_exr_flag: i32,
    pub compositor_device_gpu: bool,
    pub compositor_cache_frames: bool,
    pub compositor_proxy_adapt: bool,
    pub gp_paint: Option<Paint>,
    pub paints: Vec<Paint>,
}

#[derive(Debug, Clone, Default)]
pub struct Material {
    pub name: String,
    pub gp_mode: i32,
    pub gp_flag: i32,
    pub gp_texture_offset: [f32; 2],
    pub gp_mix_factor: f32,
    pub library_weak_ref: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Object {
    pub name: String,
    pub is_gpencil: bool,
    pub dtx: i32,
}

#[derive(Debug, Default)]
pub struct Main {
    pub workspaces: Vec<WorkSpace>,
    pub scenes: Vec<Scene>,
    pub materials: Vec<Material>,
    pub objects: Vec<Object>,
    pub window_managers: Vec<WindowManager>,
    /// Meshes whose voxel-remesh options are matched in templates.
    pub mesh_remesh_voxel_sizes: Vec<f32>,
}

/// `blo_is_builtin_template`: None (General) plus shipped templates.
pub fn blo_is_builtin_template(app_template: Option<&str>) -> bool {
    match app_template {
        None => true,
        Some(name) => matches!(
            name,
            "2D_Animation" | "Storyboarding" | "Sculpting" | "VFX" | "Video_Editing"
        ),
    }
}

/// `blo_update_defaults_screen`.
pub fn blo_update_defaults_screen(
    screen: &mut Screen,
    app_template: Option<&str>,
    _workspace_name: &str,
    default_folder: Option<&str>,
) {
    // For all app templates.
    for area in screen.areas.iter_mut() {
        for region in area.regions.iter_mut() {
            // Toolbars saved as initialized must not keep odd zoom/scroll.
            if matches!(region.regiontype, RGN_TYPE_UI | RGN_TYPE_TOOLS | RGN_TYPE_TOOL_PROPS) {
                region.v2d_flag &= !V2D_IS_INIT;
            }
        }
        for space in area.spaces.iter_mut() {
            if space.spacetype == SPACE_FILE {
                if let (Some(dir), Some(default)) = (&mut space.file_dir, default_folder) {
                    *dir = default.to_string();
                    space.file_name = Some(String::new());
                }
            }
        }
    }
    // For builtin templates only.
    if !blo_is_builtin_template(app_template) {
        return;
    }
    for area in screen.areas.iter_mut() {
        for region in area.regions.iter_mut() {
            // Drop stored panels: UI code defaults decide order/open state.
            region.panels.clear();
            region.panels_category_active = None;
            region.size = (0, 0);
        }
    }
    // 2D animation template specifics are applied at workspace/Main level.
    let _ = app_template;
}

/// `BLO_update_defaults_workspace`.
pub fn blo_update_defaults_workspace(workspace: &mut WorkSpace, app_template: Option<&str>) {
    for layout in workspace.layouts.iter_mut() {
        if let Some(screen) = layout {
            blo_update_defaults_screen(screen, app_template, &workspace.name.clone(), None);
        }
    }
    if blo_is_builtin_template(app_template) {
        // Clear tools: defaults win over the saved tool.
        workspace.tools.clear();
        if workspace.name == "Drawing" {
            workspace.object_mode = OB_MODE_PAINT_GREASE_PENCIL;
        }
        if workspace.name == "Sculpting" {
            for layout in workspace.layouts.iter_mut().flatten() {
                for area in layout.areas.iter_mut() {
                    if area.spacetype == SPACE_VIEW3D {
                        for space in area.spaces.iter_mut() {
                            space.shading_flag &= !V3D_SHADING_CAVITY;
                            space.shading_single_color = [1.0, 1.0, 1.0];
                            space.shading_matcap = "basic_1".to_string();
                        }
                    }
                }
            }
        }
    }
    if workspace.name.starts_with("Video Editing") {
        for layout in workspace.layouts.iter_mut().flatten() {
            for area in layout.areas.iter_mut() {
                for space in area.spaces.iter_mut() {
                    match space.spacetype {
                        SPACE_SEQ => {
                            if space.seq_view != SEQ_VIEW_PREVIEW {
                                for region in area.regions.iter_mut() {
                                    if region.regiontype == RGN_TYPE_UI {
                                        region.flag |= RGN_FLAG_HIDDEN;
                                    }
                                }
                            }
                        }
                        SPACE_PROPERTIES => {
                            space.visible_tabs &= !(1 << BCONTEXT_COMPOSITOR);
                        }
                        SPACE_FILE => space.file_filter |= FILE_TYPE_TEXT,
                        _ => {}
                    }
                }
            }
        }
    }
    if workspace.name.starts_with("Layout") {
        for layout in workspace.layouts.iter_mut().flatten() {
            for area in layout.areas.iter_mut() {
                if area.spacetype == SPACE_VIEW3D {
                    for space in area.spaces.iter_mut() {
                        space.shading_use_compositor = V3D_SHADING_USE_COMPOSITOR_ALWAYS;
                    }
                }
            }
        }
    }
    if workspace.name.starts_with("Storyboarding") {
        workspace.flags |= WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK;
    }
}

/// `blo_update_defaults_paint`.
pub fn blo_update_defaults_paint(paint: &mut Paint) {
    if paint.unified.input_samples == 0 {
        paint.unified.input_samples = 1;
    }
    let defaults = UnifiedPaintSettings::defaults();
    let keep_curves = (
        paint.unified.has_curve_rand_hue,
        paint.unified.has_curve_rand_saturation,
        paint.unified.has_curve_rand_value,
    );
    paint.unified = defaults;
    // Random-color curves are created when missing, kept when present.
    paint.unified.has_curve_rand_hue = true;
    paint.unified.has_curve_rand_saturation = true;
    paint.unified.has_curve_rand_value = true;
    let _ = keep_curves;
}

/// `blo_update_defaults_windowmanager`.
pub fn blo_update_defaults_windowmanager(wm: &mut WindowManager) {
    wm.xr_fly_speed = 3.0;
    wm.xr_view_scale = 1.0;
}

/// `blo_update_defaults_scene` (implemented subset).
pub fn blo_update_defaults_scene(scene: &mut Scene) {
    scene.engine = "BLENDER_EEVEE_NEXT".to_string();
    scene.cfra = 1.0;
    scene.im_format_exr_flag |= R_IMF_EXR_FLAG_MULTIPART;
    scene.bake_exr_flag |= R_IMF_EXR_FLAG_MULTIPART;
    scene.compositor_device_gpu = true;
    scene.compositor_cache_frames = true;
    scene.compositor_proxy_adapt = true;
    for paint in scene.paints.iter_mut() {
        blo_update_defaults_paint(paint);
    }
    if let Some(gp_paint) = &mut scene.gp_paint {
        gp_paint.flags |= PAINT_SHOW_BRUSH;
    }
}

fn rename_material(bmain: &mut Main, src: &str, dst: &str) {
    if bmain.materials.iter().any(|m| m.name == dst) {
        return;
    }
    if let Some(material) = bmain.materials.iter_mut().find(|m| m.name == src) {
        material.name = dst.to_string();
    }
}

fn ensure_gp_material<'a>(bmain: &'a mut Main, name: &str) -> &'a mut Material {
    if let Some(pos) = bmain.materials.iter().position(|m| m.name == name) {
        return &mut bmain.materials[pos];
    }
    bmain.materials.push(Material { name: name.to_string(), ..Default::default() });
    let last = bmain.materials.len() - 1;
    &mut bmain.materials[last]
}

/// `BLO_update_defaults_startup_blend` (implemented subset).
pub fn blo_update_defaults_startup_blend(bmain: &mut Main, app_template: Option<&str>) {
    for workspace in bmain.workspaces.iter_mut() {
        blo_update_defaults_workspace(workspace, app_template);
    }
    if app_template == Some("2D_Animation") {
        rename_material(bmain, "Black", "Solid Stroke");
        rename_material(bmain, "Red", "Squares Stroke");
        rename_material(bmain, "Grey", "Solid Fill");
        rename_material(bmain, "Black Dots", "Dots Stroke");
        ensure_gp_material(bmain, "Dots Stroke").gp_mode = GP_MATERIAL_MODE_DOT;
        ensure_gp_material(bmain, "Squares Stroke").gp_mode = GP_MATERIAL_MODE_SQUARE;
        if let Some(ma) = bmain.materials.iter_mut().find(|m| m.name == "Solid Stroke") {
            ma.gp_texture_offset[0] = -0.5;
            ma.gp_mix_factor = 0.5;
        }
        if let Some(ma) = bmain.materials.iter_mut().find(|m| m.name == "Solid Fill") {
            ma.gp_flag &= !GP_MATERIAL_STROKE_SHOW;
            ma.gp_texture_offset[0] = -0.5;
            ma.gp_mix_factor = 0.5;
        }
        if let Some(ob) = bmain.objects.iter_mut().find(|o| o.name == "Stroke" && o.is_gpencil) {
            ob.dtx |= OB_USE_GPENCIL_LIGHTS;
        }
    }
    for scene in bmain.scenes.iter_mut() {
        blo_update_defaults_scene(scene);
    }
    for wm in bmain.window_managers.iter_mut() {
        blo_update_defaults_windowmanager(wm);
    }
    if blo_is_builtin_template(app_template) {
        // Match voxel remesher options for existing meshes in templates.
        for size in bmain.mesh_remesh_voxel_sizes.iter_mut() {
            if *size == 0.0 {
                *size = 0.1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_template_detection() {
        assert!(blo_is_builtin_template(None));
        assert!(blo_is_builtin_template(Some("Sculpting")));
        assert!(!blo_is_builtin_template(Some("MyTemplate")));
    }

    #[test]
    fn screen_defaults_reset_panels_only_for_builtin() {
        let make = || Screen {
            areas: vec![ScrArea {
                spacetype: SPACE_VIEW3D,
                regions: vec![ARegion {
                    regiontype: RGN_TYPE_UI,
                    v2d_flag: V2D_IS_INIT,
                    panels: vec!["Transform".into()],
                    ..Default::default()
                }],
                spaces: Vec::new(),
            }],
        };
        let mut builtin = make();
        blo_update_defaults_screen(&mut builtin, None, "Layout", None);
        assert_eq!(builtin.areas[0].regions[0].v2d_flag & V2D_IS_INIT, 0);
        assert!(builtin.areas[0].regions[0].panels.is_empty());
        let mut custom = make();
        blo_update_defaults_screen(&mut custom, Some("MyTemplate"), "Layout", None);
        assert_eq!(custom.areas[0].regions[0].panels.len(), 1);
    }

    #[test]
    fn workspace_and_startup_defaults() {
        let mut main = Main::default();
        main.workspaces.push(WorkSpace {
            name: "Drawing".into(),
            tools: vec!["Draw".into()],
            ..Default::default()
        });
        main.materials.push(Material { name: "Black".into(), ..Default::default() });
        main.scenes.push(Scene::default());
        blo_update_defaults_startup_blend(&mut main, Some("2D_Animation"));
        assert!(main.workspaces[0].tools.is_empty());
        assert_eq!(main.workspaces[0].object_mode, OB_MODE_PAINT_GREASE_PENCIL);
        assert!(main.materials.iter().any(|m| m.name == "Solid Stroke"));
        assert!(main.materials.iter().any(|m| m.name == "Dots Stroke" && m.gp_mode == GP_MATERIAL_MODE_DOT));
        assert_eq!(main.scenes[0].engine, "BLENDER_EEVEE_NEXT");
        assert_eq!(main.scenes[0].cfra, 1.0);
    }

    #[test]
    fn paint_defaults() {
        let mut paint = Paint::default();
        blo_update_defaults_paint(&mut paint);
        assert_eq!(paint.unified.input_samples, 1);
        assert!(paint.unified.has_curve_rand_hue);
    }
}
