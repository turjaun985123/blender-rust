// Rust port of `source/blender/makesdna/DNA_brush_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_brush_types.h";
pub const ORIGINAL_LINES: usize = 524;
pub const STATUS: &str = "written";


// Constants referenced from neighbouring DNA headers.
pub const OB_MODE_ALL_PAINT_MESH: i32 = 30;

pub const AUTOMASKING_BOUNDARY_EDGES_MAX_PROPAGATION_STEPS: i32 = 20;

/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ColorBand { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CurveMapping { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibrary { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Library { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryWeakReference { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Material { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct MeshAutomaskingSettings { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct PreviewImage { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Tex { pub _opaque: [u8; 0] }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BrushGpencilSettings {
    pub fill_factor: f32,
    pub draw_strength: f32,
    pub draw_jitter: f32,
    pub draw_angle: f32,
    pub draw_angle_factor: f32,
    pub draw_random_press: f32,
    pub draw_random_strength: f32,
    pub draw_smoothlvl: i16,
    pub draw_subdivide: i16,
    pub fill_layer_mode: eGP_FillLayerModes,
    pub fill_direction: i16,
    pub fill_threshold: f32,
    pub fill_solver: i16,
    pub caps_type: i8,
    pub _pad1: [u8; 1],
    pub flag2: eGPDbrush_Flag2,
    pub fill_simplylvl: i32,
    pub fill_draw_mode: eGP_FillDrawModes,
    pub fill_extend_mode: eGP_FillExtendModes,
    pub input_samples: i32,
    pub uv_random: f32,
    pub brush_type: i32,
    pub eraser_mode: eGP_BrushEraserMode,
    pub active_smooth: f32,
    pub era_strength_f: f32,
    pub era_thickness_f: f32,
    pub flag: eGPDbrush_Flag,
    pub hardness: f32,
    pub aspect_ratio: [f32; 2],
    pub simplify_f: f32,
    pub vertex_factor: f32,
    pub vertex_mode: eGp_Vertex_Mode,
    pub sculpt_flag: eGP_Sculpt_Flag,
    pub sculpt_mode_flag: eGP_Sculpt_Mode_Flag,
    pub _pad2: [u8; 2],
    pub brush_draw_mode: eGP_BrushMode,
    pub random_hue: f32,
    pub random_saturation: f32,
    pub random_value: f32,
    pub color_jitter_flag: eBrushColorJitterSettings_Flag,
    pub _pad3: [u8; 4],
    pub fill_extend_fac: f32,
    pub dilate_pixels: i32,
    pub curve_sensitivity: Option<Box<CurveMapping>>,
    pub curve_strength: Option<Box<CurveMapping>>,
    pub curve_jitter: Option<Box<CurveMapping>>,
    pub curve_rand_pressure: Option<Box<CurveMapping>>,
    pub curve_rand_strength: Option<Box<CurveMapping>>,
    pub curve_rand_uv: Option<Box<CurveMapping>>,
    pub curve_rand_hue: Option<Box<CurveMapping>>,
    pub curve_rand_saturation: Option<Box<CurveMapping>>,
    pub curve_rand_value: Option<Box<CurveMapping>>,
    pub outline_fac: f32,
    pub simplify_px: f32,
    pub conversion_threshold: f32,
    pub curve_type: i8,
    pub _pad4: [u8; 3],
    pub fill_gap_factor: f32,
    pub _pad5: [u8; 4],
    pub material: Option<Box<Material>>,
    pub material_alt: Option<Box<Material>>,
}
impl Default for BrushGpencilSettings {
    fn default() -> Self {
        Self {
            fill_factor: 0.0,
            draw_strength: 0.0,
            draw_jitter: 0.0,
            draw_angle: 0.0,
            draw_angle_factor: 0.0,
            draw_random_press: 0.0,
            draw_random_strength: 0.0,
            draw_smoothlvl: 0,
            draw_subdivide: 0,
            fill_layer_mode: eGP_FillLayerModes::GP_FILL_GPLMODE_VISIBLE,
            fill_direction: 0,
            fill_threshold: 0.0,
            fill_solver: 0,
            caps_type: 0,
            _pad1: core::array::from_fn(|_| 0),
            flag2: eGPDbrush_Flag2(0),
            fill_simplylvl: 0,
            fill_draw_mode: eGP_FillDrawModes::GP_FILL_DMODE_BOTH,
            fill_extend_mode: eGP_FillExtendModes::GP_FILL_EMODE_EXTEND,
            input_samples: 0,
            uv_random: 0.0,
            brush_type: 0,
            eraser_mode: eGP_BrushEraserMode::GP_BRUSH_ERASER_SOFT,
            active_smooth: 0.0,
            era_strength_f: 0.0,
            era_thickness_f: 0.0,
            flag: eGPDbrush_Flag(0),
            hardness: 0.0,
            aspect_ratio: core::array::from_fn(|_| 0.0),
            simplify_f: 0.0,
            vertex_factor: 0.0,
            vertex_mode: eGp_Vertex_Mode::GPPAINT_MODE_STROKE,
            sculpt_flag: eGP_Sculpt_Flag(0),
            sculpt_mode_flag: eGP_Sculpt_Mode_Flag(0),
            _pad2: core::array::from_fn(|_| 0),
            brush_draw_mode: eGP_BrushMode::GP_BRUSH_MODE_ACTIVE,
            random_hue: 0.0,
            random_saturation: 0.0,
            random_value: 0.0,
            color_jitter_flag: eBrushColorJitterSettings_Flag(0),
            _pad3: core::array::from_fn(|_| 0),
            fill_extend_fac: 0.0,
            dilate_pixels: 0,
            curve_sensitivity: None,
            curve_strength: None,
            curve_jitter: None,
            curve_rand_pressure: None,
            curve_rand_strength: None,
            curve_rand_uv: None,
            curve_rand_hue: None,
            curve_rand_saturation: None,
            curve_rand_value: None,
            outline_fac: 0.0,
            simplify_px: 0.0,
            conversion_threshold: 0.0,
            curve_type: 0,
            _pad4: core::array::from_fn(|_| 0),
            fill_gap_factor: 0.0,
            _pad5: core::array::from_fn(|_| 0),
            material: None,
            material_alt: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BrushCurvesSculptSettings {
    pub add_amount: i32,
    pub points_per_curve: i32,
    pub flag: eBrushCurvesSculptFlag,
    pub minimum_length: f32,
    pub curve_length: f32,
    pub minimum_distance: f32,
    pub curve_radius: f32,
    pub density_add_attempts: i32,
    pub density_mode: eBrushCurvesSculptDensityMode,
    pub _pad: [u8; 7],
    pub curve_parameter_falloff: Option<Box<CurveMapping>>,
}
impl Default for BrushCurvesSculptSettings {
    fn default() -> Self {
        Self {
            add_amount: 0,
            points_per_curve: 0,
            flag: eBrushCurvesSculptFlag(0),
            minimum_length: 0.0,
            curve_length: 0.0,
            minimum_distance: 0.0,
            curve_radius: 0.0,
            density_add_attempts: 0,
            density_mode: eBrushCurvesSculptDensityMode::BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO,
            _pad: core::array::from_fn(|_| 0),
            curve_parameter_falloff: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BrushTipSettings {
    pub flags: eBrushTipFlags,
    pub _pad: [u8; 3],
    pub random_angle: f32,
    pub angle: f32,
}
impl Default for BrushTipSettings {
    fn default() -> Self {
        Self {
            flags: eBrushTipFlags::BRUSH_TIP_RAKE,
            _pad: core::array::from_fn(|_| 0),
            random_angle: 2.0 * core::f32::consts::PI,
            angle: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Brush {
    pub id: ID,
    pub curve_distance_falloff: Option<Box<CurveMapping>>,
    pub mtex: MTex,
    pub mask_mtex: MTex,
    pub preview: Option<Box<PreviewImage>>,
    pub gradient: Option<Box<ColorBand>>,
    pub paint_curve: Option<Box<PaintCurve>>,
    pub normal_weight: f32,
    pub rake_factor: f32,
    pub blend: i16,
    pub ob_mode: i16,
    pub weight: f32,
    pub size: i32,
    pub flag: eBrushFlags,
    pub flag2: eBrushFlags2,
    pub sampling_flag: eBrushSamplingFlags,
    pub stroke_method: eBrushStrokeType,
    pub _pad: [u8; 7],
    pub input_samples: i32,
    pub mask_pressure: BrushMaskPressureFlags,
    pub jitter: f32,
    pub jitter_absolute: i32,
    pub overlay_flags: eOverlayFlags,
    pub spacing: i32,
    pub smooth_stroke_radius: i32,
    pub smooth_stroke_factor: f32,
    pub rate: f32,
    pub color: [f32; 3],
    pub color_jitter_flag: eBrushColorJitterSettings_Flag,
    pub hsv_jitter: [f32; 3],
    pub curve_rand_hue: Option<Box<CurveMapping>>,
    pub curve_rand_saturation: Option<Box<CurveMapping>>,
    pub curve_rand_value: Option<Box<CurveMapping>>,
    pub curve_size: Option<Box<CurveMapping>>,
    pub curve_strength: Option<Box<CurveMapping>>,
    pub curve_jitter: Option<Box<CurveMapping>>,
    pub curve_hardness: Option<Box<CurveMapping>>,
    pub curve_auto_smooth: Option<Box<CurveMapping>>,
    pub curve_spacing: Option<Box<CurveMapping>>,
    pub curve_plane_offset: Option<Box<CurveMapping>>,
    pub curve_area_radius: Option<Box<CurveMapping>>,
    pub curve_flow: Option<Box<CurveMapping>>,
    pub curve_wet_mix: Option<Box<CurveMapping>>,
    pub curve_wet_persistence: Option<Box<CurveMapping>>,
    pub curve_density: Option<Box<CurveMapping>>,
    pub alpha: f32,
    pub hardness: f32,
    pub flow: f32,
    pub wet_mix: f32,
    pub wet_persistence: f32,
    pub density: f32,
    pub paint_flags: ePaintBrush_flag,
    pub tip_roundness: f32,
    pub tip_scale_x: f32,
    pub secondary_color: [f32; 3],
    pub rgb: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub dash_ratio: f32,
    pub dash_samples: i32,
    pub sculpt_plane: eBrushSculpt_DispDir,
    pub plane_offset: f32,
    pub gradient_spacing: i32,
    pub gradient_stroke_mode: eBrushGradientSourceStroke,
    pub gradient_fill_mode: eBrushGradientSourceFill,
    pub has_unsaved_changes: i8,
    pub falloff_shape: eBrushFalloffShape,
    pub falloff_angle_legacy: f32,
    pub sculpt_brush_type: eBrushSculptType,
    pub vertex_brush_type: eBrushVertexPaintType,
    pub weight_brush_type: eBrushWeightPaintType,
    pub image_brush_type: eBrushImagePaintType,
    pub mask_tool: BrushMaskTool,
    pub gpencil_brush_type: eBrushGPaintType,
    pub gpencil_vertex_brush_type: eBrushGPVertexType,
    pub gpencil_sculpt_brush_type: eBrushGPSculptType,
    pub gpencil_weight_brush_type: eBrushGPWeightType,
    pub curves_sculpt_brush_type: eBrushCurvesSculptType,
    pub _pad1: [u8; 2],
    pub autosmooth_factor: f32,
    pub tilt_strength_factor: f32,
    pub topology_rake_factor: f32,
    pub crease_pinch_factor: f32,
    pub normal_radius_factor: f32,
    pub area_radius_factor: f32,
    pub wet_paint_radius_factor: f32,
    pub plane_trim: f32,
    pub height: f32,
    pub plane_height: f32,
    pub plane_depth: f32,
    pub stabilize_normal: f32,
    pub stabilize_plane: f32,
    pub plane_inversion_mode: eBrushPlaneInversionMode,
    pub texture_sample_bias: f32,
    pub curve_distance_falloff_preset: eBrushCurvePreset,
    pub disconnected_distance_max: f32,
    pub deform_target: eBrushDeformTarget,
    pub automasking_flags: i32,
    pub automasking_boundary_edges_propagation_steps: i32,
    pub automasking_start_normal_limit: f32,
    pub automasking_start_normal_falloff: f32,
    pub automasking_view_normal_limit: f32,
    pub automasking_view_normal_falloff: f32,
    pub elastic_deform_type: eBrushElasticDeformType,
    pub elastic_deform_volume_preservation: f32,
    pub snake_hook_deform_type: eBrushSnakeHookDeformType,
    pub pose_deform_type: eBrushPoseDeformType,
    pub pose_offset: f32,
    pub pose_smooth_iterations: i32,
    pub pose_ik_segments: i32,
    pub pose_origin_type: eBrushPoseOriginType,
    pub boundary_deform_type: eBrushBoundaryDeformType,
    pub boundary_falloff_type: eBrushBoundaryFalloffType,
    pub boundary_offset: f32,
    pub cloth_deform_type: eBrushClothDeformType,
    pub cloth_force_falloff_type: eBrushClothForceFalloffType,
    pub cloth_simulation_area_type: eBrushClothSimulationAreaType,
    pub cloth_mass: f32,
    pub cloth_damping: f32,
    pub cloth_sim_limit: f32,
    pub cloth_sim_falloff: f32,
    pub cloth_constraint_softbody_strength: f32,
    pub smooth_deform_type: eBrushSmoothDeformType,
    pub surface_smooth_shape_preservation: f32,
    pub surface_smooth_current_vertex: f32,
    pub surface_smooth_iterations: i32,
    pub multiplane_scrape_angle: f32,
    pub smear_deform_type: eBrushSmearDeformType,
    pub slide_deform_type: eBrushSlideDeformType,
    pub project_ray_direction_type: eBrushProjectRayDirection,
    pub _pad2: [u8; 3],
    pub minimum_distance: f32,
    pub texture_overlay_alpha: i32,
    pub mask_overlay_alpha: i32,
    pub cursor_overlay_alpha: i32,
    pub unprojected_size: f32,
    pub sharp_threshold: f32,
    pub blur_kernel_radius: i32,
    pub blur_mode: eBlurKernelType,
    pub fill_threshold: f32,
    pub add_col: [f32; 4],
    pub sub_col: [f32; 4],
    pub stencil_pos: [f32; 2],
    pub stencil_dimension: [f32; 2],
    pub mask_stencil_pos: [f32; 2],
    pub mask_stencil_dimension: [f32; 2],
    pub gpencil_settings: Option<Box<BrushGpencilSettings>>,
    pub curves_sculpt_settings: Option<Box<BrushCurvesSculptSettings>>,
    pub automasking_cavity_blur_steps: i32,
    pub automasking_cavity_factor: f32,
    pub automasking_cavity_curve: Option<Box<CurveMapping>>,
    pub mesh_automasking_settings: Option<Box<MeshAutomaskingSettings>>,
    pub tip_settings: BrushTipSettings,
    pub unified_paint_flags: eBrushUnifiedPaintFlags,
}
impl Default for Brush {
    fn default() -> Self {
        Self {
            id: Default::default(),
            curve_distance_falloff: None,
            mtex: Default::default(),
            mask_mtex: Default::default(),
            preview: None,
            gradient: None,
            paint_curve: None,
            normal_weight: 0.0,
            rake_factor: 0.0,
            blend: 0,
            ob_mode: OB_MODE_ALL_PAINT_MESH as i16,
            weight: 1.0,
            size: 70,
            flag: eBrushFlags::BRUSH_ALPHA_PRESSURE | eBrushFlags::BRUSH_SPACE_ATTEN,
            flag2: eBrushFlags2(0),
            sampling_flag: eBrushSamplingFlags::BRUSH_PAINT_ANTIALIASING,
            stroke_method: eBrushStrokeType::BRUSH_STROKE_SPACE,
            _pad: core::array::from_fn(|_| 0),
            input_samples: 1,
            mask_pressure: BrushMaskPressureFlags(0),
            jitter: 0.0,
            jitter_absolute: 0,
            overlay_flags: eOverlayFlags(0),
            spacing: 10,
            smooth_stroke_radius: 75,
            smooth_stroke_factor: 0.9,
            rate: 0.1,
            color: [1.0, 1.0, 1.0],
            color_jitter_flag: eBrushColorJitterSettings_Flag(0),
            hsv_jitter: core::array::from_fn(|_| 0.0),
            curve_rand_hue: None,
            curve_rand_saturation: None,
            curve_rand_value: None,
            curve_size: None,
            curve_strength: None,
            curve_jitter: None,
            curve_hardness: None,
            curve_auto_smooth: None,
            curve_spacing: None,
            curve_plane_offset: None,
            curve_area_radius: None,
            curve_flow: None,
            curve_wet_mix: None,
            curve_wet_persistence: None,
            curve_density: None,
            alpha: 1.0,
            hardness: 0.0,
            flow: 0.0,
            wet_mix: 0.0,
            wet_persistence: 0.0,
            density: 0.0,
            paint_flags: ePaintBrush_flag(0),
            tip_roundness: 1.0,
            tip_scale_x: 1.0,
            secondary_color: [0.0, 0.0, 0.0],
            rgb: [1.0, 1.0, 1.0],
            secondary_rgb: [0.0, 0.0, 0.0],
            dash_ratio: 1.0,
            dash_samples: 20,
            sculpt_plane: eBrushSculpt_DispDir::SCULPT_DISP_DIR_AREA,
            plane_offset: 0.0,
            gradient_spacing: 0,
            gradient_stroke_mode: eBrushGradientSourceStroke::BRUSH_GRADIENT_PRESSURE,
            gradient_fill_mode: eBrushGradientSourceFill::BRUSH_GRADIENT_LINEAR,
            has_unsaved_changes: 0,
            falloff_shape: eBrushFalloffShape::PAINT_FALLOFF_SHAPE_SPHERE,
            falloff_angle_legacy: 0.0,
            sculpt_brush_type: eBrushSculptType::SCULPT_BRUSH_TYPE_DRAW,
            vertex_brush_type: eBrushVertexPaintType::VPAINT_BRUSH_TYPE_DRAW,
            weight_brush_type: eBrushWeightPaintType::WPAINT_BRUSH_TYPE_DRAW,
            image_brush_type: eBrushImagePaintType::IMAGE_PAINT_BRUSH_TYPE_DRAW,
            mask_tool: BrushMaskTool::BRUSH_MASK_DRAW,
            gpencil_brush_type: eBrushGPaintType::GPAINT_BRUSH_TYPE_DRAW,
            gpencil_vertex_brush_type: eBrushGPVertexType::GPVERTEX_BRUSH_TYPE_DRAW,
            gpencil_sculpt_brush_type: eBrushGPSculptType::GPSCULPT_BRUSH_TYPE_SMOOTH,
            gpencil_weight_brush_type: eBrushGPWeightType::GPWEIGHT_BRUSH_TYPE_DRAW,
            curves_sculpt_brush_type: eBrushCurvesSculptType::CURVES_SCULPT_BRUSH_TYPE_COMB,
            _pad1: core::array::from_fn(|_| 0),
            autosmooth_factor: 0.0,
            tilt_strength_factor: 0.0,
            topology_rake_factor: 0.0,
            crease_pinch_factor: 0.5,
            normal_radius_factor: 0.5,
            area_radius_factor: 0.5,
            wet_paint_radius_factor: 0.5,
            plane_trim: 0.5,
            height: 0.0,
            plane_height: 0.0,
            plane_depth: 0.0,
            stabilize_normal: 0.0,
            stabilize_plane: 0.0,
            plane_inversion_mode: eBrushPlaneInversionMode::BRUSH_PLANE_INVERT_DISPLACEMENT,
            texture_sample_bias: 0.0,
            curve_distance_falloff_preset: eBrushCurvePreset::BRUSH_CURVE_CUSTOM,
            disconnected_distance_max: 0.1,
            deform_target: eBrushDeformTarget::BRUSH_DEFORM_TARGET_GEOMETRY,
            automasking_flags: 0,
            automasking_boundary_edges_propagation_steps: 1,
            automasking_start_normal_limit: 0.34906585,
            automasking_start_normal_falloff: 0.25,
            automasking_view_normal_limit: 1.570796,
            automasking_view_normal_falloff: 0.25,
            elastic_deform_type: eBrushElasticDeformType::BRUSH_ELASTIC_DEFORM_GRAB,
            elastic_deform_volume_preservation: 0.0,
            snake_hook_deform_type: eBrushSnakeHookDeformType::BRUSH_SNAKE_HOOK_DEFORM_FALLOFF,
            pose_deform_type: eBrushPoseDeformType::BRUSH_POSE_DEFORM_ROTATE_TWIST,
            pose_offset: 0.0,
            pose_smooth_iterations: 4,
            pose_ik_segments: 1,
            pose_origin_type: eBrushPoseOriginType::BRUSH_POSE_ORIGIN_TOPOLOGY,
            boundary_deform_type: eBrushBoundaryDeformType::BRUSH_BOUNDARY_DEFORM_BEND,
            boundary_falloff_type: eBrushBoundaryFalloffType::BRUSH_BOUNDARY_FALLOFF_CONSTANT,
            boundary_offset: 0.0,
            cloth_deform_type: eBrushClothDeformType::BRUSH_CLOTH_DEFORM_DRAG,
            cloth_force_falloff_type: eBrushClothForceFalloffType::BRUSH_CLOTH_FORCE_FALLOFF_RADIAL,
            cloth_simulation_area_type: eBrushClothSimulationAreaType::BRUSH_CLOTH_SIMULATION_AREA_LOCAL,
            cloth_mass: 1.0,
            cloth_damping: 0.01,
            cloth_sim_limit: 2.5,
            cloth_sim_falloff: 0.75,
            cloth_constraint_softbody_strength: 0.0,
            smooth_deform_type: eBrushSmoothDeformType::BRUSH_SMOOTH_DEFORM_LAPLACIAN,
            surface_smooth_shape_preservation: 0.0,
            surface_smooth_current_vertex: 0.0,
            surface_smooth_iterations: 0,
            multiplane_scrape_angle: 0.0,
            smear_deform_type: eBrushSmearDeformType::BRUSH_SMEAR_DEFORM_DRAG,
            slide_deform_type: eBrushSlideDeformType::BRUSH_SLIDE_DEFORM_DRAG,
            project_ray_direction_type: eBrushProjectRayDirection::BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL,
            _pad2: core::array::from_fn(|_| 0),
            minimum_distance: 0.0,
            texture_overlay_alpha: 33,
            mask_overlay_alpha: 33,
            cursor_overlay_alpha: 33,
            unprojected_size: 0.10,
            sharp_threshold: 0.0,
            blur_kernel_radius: 2,
            blur_mode: eBlurKernelType::KERNEL_GAUSSIAN,
            fill_threshold: 0.2,
            add_col: [1.0, 0.39, 0.39, 0.9],
            sub_col: [0.39, 0.39, 1.0, 0.9],
            stencil_pos: [256.0, 256.0],
            stencil_dimension: [256.0, 256.0],
            mask_stencil_pos: [256.0, 256.0],
            mask_stencil_dimension: [256.0, 256.0],
            gpencil_settings: None,
            curves_sculpt_settings: None,
            automasking_cavity_blur_steps: 0,
            automasking_cavity_factor: 1.0,
            automasking_cavity_curve: None,
            mesh_automasking_settings: None,
            tip_settings: Default::default(),
            unified_paint_flags: eBrushUnifiedPaintFlags::BRUSH_USE_UNIFIED_PAINT_SIZE |
                                                eBrushUnifiedPaintFlags::BRUSH_USE_UNIFIED_PAINT_COLOR,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct PaletteColor {
    pub next: Option<Box<PaletteColor>>,
    pub prev: Option<Box<PaletteColor>>,
    pub color: [f32; 3],
    pub value: f32,
    pub rgb: [f32; 3],
    pub _pad: f32,
}
impl Default for PaletteColor {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            color: core::array::from_fn(|_| 0.0),
            value: 0.0,
            rgb: core::array::from_fn(|_| 0.0),
            _pad: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Palette {
    pub id: ID,
    pub colors: ListBaseT<PaletteColor>,
    pub active_color: i32,
    pub _pad: [u8; 4],
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            id: Default::default(),
            colors: ListBaseT::default(),
            active_color: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}
impl Palette { pub const ID_TYPE: ID_Type = ID_Type::ID_PAL; }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct PaintCurvePoint {
    pub bez: BezTriple,
    pub pressure: f32,
}
impl Default for PaintCurvePoint {
    fn default() -> Self {
        Self {
            bez: Default::default(),
            pressure: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct PaintCurve {
    pub id: ID,
    pub points: Option<Box<PaintCurvePoint>>,
    pub tot_points: i32,
    pub add_index: i32,
}
impl Default for PaintCurve {
    fn default() -> Self {
        Self {
            id: Default::default(),
            points: None,
            tot_points: 0,
            add_index: 0,
        }
    }
}
impl PaintCurve { pub const ID_TYPE: ID_Type = ID_Type::ID_PC; }

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_brush_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eGP_FillLayerModes {
    GP_FILL_GPLMODE_VISIBLE = 0,
    GP_FILL_GPLMODE_ACTIVE = 1,
    GP_FILL_GPLMODE_ALL_ABOVE = 2,
    GP_FILL_GPLMODE_ALL_BELOW = 3,
    GP_FILL_GPLMODE_ABOVE = 4,
    GP_FILL_GPLMODE_BELOW = 5,
}
impl Default for eGP_FillLayerModes { fn default() -> Self { Self::GP_FILL_GPLMODE_VISIBLE } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGPDbrush_Flag2(pub i32);
impl eGPDbrush_Flag2 {
    pub const GP_BRUSH_UNUSED_2: Self = Self(1);
    pub const GP_BRUSH_UNUSED_3: Self = Self(2);
    pub const GP_BRUSH_UNUSED_4: Self = Self(4);
    pub const GP_BRUSH_USE_PRESS_AT_STROKE: Self = Self(8);
    pub const GP_BRUSH_USE_STRENGTH_AT_STROKE: Self = Self(16);
    pub const GP_BRUSH_USE_UV_AT_STROKE: Self = Self(32);
    pub const GP_BRUSH_UNUSED_5: Self = Self(64);
    pub const GP_BRUSH_UNUSED_6: Self = Self(128);
    pub const GP_BRUSH_UNUSED_7: Self = Self(256);
    pub const GP_BRUSH_USE_PRESSURE_RAND_PRESS: Self = Self(512);
    pub const GP_BRUSH_USE_STRENGTH_RAND_PRESS: Self = Self(1024);
    pub const GP_BRUSH_USE_UV_RAND_PRESS: Self = Self(2048);
    pub const GP_BRUSH_USE_STROKE: Self = Self(4096);
    pub const GP_BRUSH_USE_FILL: Self = Self(8192);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDbrush_Flag2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDbrush_Flag2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDbrush_Flag2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGPDbrush_Flag2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGPDbrush_Flag2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGPDbrush_Flag2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_FillDrawModes {
    GP_FILL_DMODE_BOTH = 0,
    GP_FILL_DMODE_STROKE = 1,
    GP_FILL_DMODE_CONTROL = 2,
}
impl Default for eGP_FillDrawModes { fn default() -> Self { Self::GP_FILL_DMODE_BOTH } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_FillExtendModes {
    GP_FILL_EMODE_EXTEND = 0,
    GP_FILL_EMODE_RADIUS = 1,
}
impl Default for eGP_FillExtendModes { fn default() -> Self { Self::GP_FILL_EMODE_EXTEND } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGP_BrushEraserMode {
    GP_BRUSH_ERASER_SOFT = 0,
    GP_BRUSH_ERASER_HARD = 1,
    GP_BRUSH_ERASER_STROKE = 2,
}
impl Default for eGP_BrushEraserMode { fn default() -> Self { Self::GP_BRUSH_ERASER_SOFT } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGPDbrush_Flag(pub i32);
impl eGPDbrush_Flag {
    pub const GP_BRUSH_USE_PRESSURE: Self = Self(1);
    pub const GP_BRUSH_USE_STRENGTH_PRESSURE: Self = Self(2);
    pub const GP_BRUSH_USE_JITTER_PRESSURE: Self = Self(4);
    pub const GP_BRUSH_FILL_FIT_DISABLE: Self = Self(8);
    pub const GP_BRUSH_FILL_SHOW_EXTENDLINES: Self = Self(16);
    pub const GP_BRUSH_FILL_HIDE: Self = Self(64);
    pub const GP_BRUSH_FILL_SHOW_HELPLINES: Self = Self(128);
    pub const GP_BRUSH_STABILIZE_MOUSE: Self = Self(256);
    pub const GP_BRUSH_STABILIZE_MOUSE_TEMP: Self = Self(512);
    pub const GP_BRUSH_UNUSED_1: Self = Self(1024);
    pub const GP_BRUSH_GROUP_SETTINGS: Self = Self(2048);
    pub const GP_BRUSH_GROUP_RANDOM: Self = Self(4096);
    pub const GP_BRUSH_MATERIAL_PINNED: Self = Self(8192);
    pub const GP_BRUSH_DISSABLE_LASSO: Self = Self(16384);
    pub const GP_BRUSH_OCCLUDE_ERASER: Self = Self(32768);
    pub const GP_BRUSH_TRIM_STROKE: Self = Self(65536);
    pub const GP_BRUSH_OUTLINE_STROKE: Self = Self(131072);
    pub const GP_BRUSH_FILL_STROKE_COLLIDE: Self = Self(262144);
    pub const GP_BRUSH_ERASER_KEEP_CAPS: Self = Self(524288);
    pub const GP_BRUSH_ACTIVE_LAYER_ONLY: Self = Self(1048576);
    pub const GP_BRUSH_FILL_AUTO_REMOVE_FILL_GUIDES: Self = Self(2097152);
    pub const GP_BRUSH_FILL_INTERNAL_GAPS: Self = Self(4194304);
    pub const GP_BRUSH_USE_CYCLIC_STROKE: Self = Self(8388608);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGPDbrush_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGPDbrush_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGPDbrush_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGPDbrush_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGPDbrush_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGPDbrush_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eGp_Vertex_Mode {
    GPPAINT_MODE_STROKE = 0,
    GPPAINT_MODE_FILL = 1,
    GPPAINT_MODE_BOTH = 2,
}
impl Default for eGp_Vertex_Mode { fn default() -> Self { Self::GPPAINT_MODE_STROKE } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGP_Sculpt_Flag(pub i32);
impl eGP_Sculpt_Flag {
    pub const GP_SCULPT_FLAG_INVERT: Self = Self(1);
    pub const GP_SCULPT_FLAG_TMP_INVERT: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGP_Sculpt_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGP_Sculpt_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGP_Sculpt_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGP_Sculpt_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGP_Sculpt_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGP_Sculpt_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eGP_Sculpt_Mode_Flag(pub i32);
impl eGP_Sculpt_Mode_Flag {
    pub const GP_SCULPT_FLAGMODE_APPLY_POSITION: Self = Self(1);
    pub const GP_SCULPT_FLAGMODE_APPLY_STRENGTH: Self = Self(2);
    pub const GP_SCULPT_FLAGMODE_APPLY_THICKNESS: Self = Self(4);
    pub const GP_SCULPT_FLAGMODE_APPLY_UV: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGP_Sculpt_Mode_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGP_Sculpt_Mode_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGP_Sculpt_Mode_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eGP_Sculpt_Mode_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGP_Sculpt_Mode_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eGP_Sculpt_Mode_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eGP_BrushMode {
    GP_BRUSH_MODE_ACTIVE = 0,
    GP_BRUSH_MODE_MATERIAL = 1,
    GP_BRUSH_MODE_VERTEXCOLOR = 2,
}
impl Default for eGP_BrushMode { fn default() -> Self { Self::GP_BRUSH_MODE_ACTIVE } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushColorJitterSettings_Flag(pub i32);
impl eBrushColorJitterSettings_Flag {
    pub const BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE: Self = Self(1);
    pub const BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE: Self = Self(2);
    pub const BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE: Self = Self(4);
    pub const BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS: Self = Self(8);
    pub const BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS: Self = Self(16);
    pub const BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushColorJitterSettings_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushColorJitterSettings_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushColorJitterSettings_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushColorJitterSettings_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushColorJitterSettings_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushColorJitterSettings_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushCurvesSculptFlag(pub u32);
impl eBrushCurvesSculptFlag {
    pub const BRUSH_CURVES_SCULPT_FLAG_SCALE_UNIFORM: Self = Self(1);
    pub const BRUSH_CURVES_SCULPT_FLAG_GROW_SHRINK_INVERT: Self = Self(2);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_LENGTH: Self = Self(4);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_SHAPE: Self = Self(8);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_POINT_COUNT: Self = Self(16);
    pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS: Self = Self(32);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushCurvesSculptFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushCurvesSculptFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushCurvesSculptFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushCurvesSculptFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushCurvesSculptFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushCurvesSculptFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum eBrushCurvesSculptDensityMode {
    BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO = 0,
    BRUSH_CURVES_SCULPT_DENSITY_MODE_ADD = 1,
    BRUSH_CURVES_SCULPT_DENSITY_MODE_REMOVE = 2,
}
impl Default for eBrushCurvesSculptDensityMode { fn default() -> Self { Self::BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushTipFlags(pub i8);
impl eBrushTipFlags {
    pub const BRUSH_TIP_RAKE: Self = Self(1);
    pub const BRUSH_TIP_RANDOM_ANGLE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushTipFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushTipFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushTipFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushTipFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushTipFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushTipFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: Option<Box<ID>>,
    pub lib: Option<Box<Library>>,
    pub asset_data: Option<Box<AssetMetaData>>,
    pub name: [u8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: Option<Box<IDOverrideLibrary>>,
    pub orig_id: Option<Box<ID>>,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: Option<Box<LibraryWeakReference>>,
    pub runtime: Option<Box<ID_Runtime>>,
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: None,
            lib: None,
            asset_data: None,
            name: core::array::from_fn(|_| Default::default()),
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: None,
            system_properties: None,
            _pad1: core::ptr::null_mut(),
            override_library: None,
            orig_id: None,
            py_instance: core::ptr::null_mut(),
            library_weak_reference: None,
            runtime: None,
        }
    }
}
impl ID {
    /// Two-character type code packed from the first name bytes.
    pub fn id_type(&self) -> i16 { i16::from_le_bytes([self.name[0], self.name[1]]) }
}

// From DNA_ID.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDHash {
    pub data: [u8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}
impl IDHash {
    pub fn hash(&self) -> u64 { u64::from_le_bytes(self.data[..8].try_into().unwrap()) }
    pub fn get_null() -> Self { Self::default() }
    pub fn is_null(&self) -> bool { *self == Self::get_null() }
}

// From DNA_texture_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct MTex {
    pub blendtype: eMTex_BlendType,
    pub _pad2: [u8; 2],
    pub object: Option<Box<Object>>,
    pub tex: Option<Box<Tex>>,
    pub uvname: [u8; 68],
    pub projx: eTex_Projection,
    pub projy: eTex_Projection,
    pub projz: eTex_Projection,
    pub mapping: eMTex_Mapping,
    pub brush_map_mode: eMTex_BrushMapMode,
    pub brush_angle_mode_legacy: eMTex_BrushAngleMode,
    pub which_output: i16,
    pub ofs: [f32; 3],
    pub size: [f32; 3],
    pub rot_legacy: f32,
    pub random_angle_legacy: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub k: f32,
    pub def_var: f32,
    pub colfac: f32,
    pub alphafac: f32,
    pub timefac: f32,
    pub lengthfac: f32,
    pub clumpfac: f32,
    pub dampfac: f32,
    pub kinkfac: f32,
    pub kinkampfac: f32,
    pub roughfac: f32,
    pub padensfac: f32,
    pub gravityfac: f32,
    pub lifefac: f32,
    pub sizefac: f32,
    pub ivelfac: f32,
    pub fieldfac: f32,
    pub twistfac: f32,
    pub stencil_angle: f32,
    pub _pad3: [u8; 4],
}
impl Default for MTex {
    fn default() -> Self {
        Self {
            blendtype: eMTex_BlendType::MTEX_BLEND,
            _pad2: core::array::from_fn(|_| 0),
            object: None,
            tex: None,
            uvname: core::array::from_fn(|_| Default::default()),
            projx: eTex_Projection::PROJ_X,
            projy: eTex_Projection::PROJ_Y,
            projz: eTex_Projection::PROJ_Z,
            mapping: eMTex_Mapping::MTEX_FLAT,
            brush_map_mode: eMTex_BrushMapMode::MTEX_MAP_MODE_VIEW,
            brush_angle_mode_legacy: eMTex_BrushAngleMode(0),
            which_output: 0,
            ofs: [0.0, 0.0, 0.0],
            size: [1.0, 1.0, 1.0],
            rot_legacy: 0.0,
            random_angle_legacy: 2.0 * core::f32::consts::PI,
            r: 1.0,
            g: 0.0,
            b: 1.0,
            k: 1.0,
            def_var: 1.0,
            colfac: 1.0,
            alphafac: 1.0,
            timefac: 1.0,
            lengthfac: 1.0,
            clumpfac: 1.0,
            dampfac: 1.0,
            kinkfac: 1.0,
            kinkampfac: 1.0,
            roughfac: 1.0,
            padensfac: 1.0,
            gravityfac: 1.0,
            lifefac: 1.0,
            sizefac: 1.0,
            ivelfac: 1.0,
            fieldfac: 1.0,
            twistfac: 1.0,
            stencil_angle: 0.0,
            _pad3: core::array::from_fn(|_| 0),
        }
    }
}

// From DNA_texture_types.h:
/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eMTex_BlendType {
    MTEX_BLEND = 0,
    MTEX_MUL = 1,
    MTEX_ADD = 2,
    MTEX_SUB = 3,
    MTEX_DIV = 4,
    MTEX_DARK = 5,
    MTEX_DIFF = 6,
    MTEX_LIGHT = 7,
    MTEX_SCREEN = 8,
    MTEX_OVERLAY = 9,
    MTEX_BLEND_HUE = 10,
    MTEX_BLEND_SAT = 11,
    MTEX_BLEND_VAL = 12,
    MTEX_BLEND_COLOR = 13,
    MTEX_SOFT_LIGHT = 15,
    MTEX_LIN_LIGHT = 16,
}
impl Default for eMTex_BlendType { fn default() -> Self { Self::MTEX_BLEND } }

// From DNA_texture_types.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eTex_Projection {
    PROJ_N = 0,
    PROJ_X = 1,
    PROJ_Y = 2,
    PROJ_Z = 3,
}
impl Default for eTex_Projection { fn default() -> Self { Self::PROJ_N } }

// From DNA_texture_types.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eMTex_Mapping {
    MTEX_FLAT = 0,
    MTEX_CUBE = 1,
    MTEX_TUBE = 2,
    MTEX_SPHERE = 3,
}
impl Default for eMTex_Mapping { fn default() -> Self { Self::MTEX_FLAT } }

// From DNA_texture_types.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eMTex_BrushMapMode {
    MTEX_MAP_MODE_VIEW = 0,
    MTEX_MAP_MODE_TILED = 1,
    MTEX_MAP_MODE_3D = 2,
    MTEX_MAP_MODE_AREA = 3,
    MTEX_MAP_MODE_RANDOM = 4,
    MTEX_MAP_MODE_STENCIL = 5,
}
impl Default for eMTex_BrushMapMode { fn default() -> Self { Self::MTEX_MAP_MODE_VIEW } }

// From DNA_texture_types.h:
/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eMTex_BrushAngleMode(pub i8);
impl eMTex_BrushAngleMode {
    pub const MTEX_ANGLE_RANDOM: Self = Self(1);
    pub const MTEX_ANGLE_RAKE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMTex_BrushAngleMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMTex_BrushAngleMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMTex_BrushAngleMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eMTex_BrushAngleMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMTex_BrushAngleMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eMTex_BrushAngleMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushFlags(pub u32);
impl eBrushFlags {
    pub const BRUSH_HARDNESS_PRESSURE: Self = Self(1);
    pub const BRUSH_INVERT_TO_SCRAPE_FILL: Self = Self(2);
    pub const BRUSH_ALPHA_PRESSURE: Self = Self(4);
    pub const BRUSH_SIZE_PRESSURE: Self = Self(8);
    pub const BRUSH_JITTER_PRESSURE: Self = Self(16);
    pub const BRUSH_SPACING_PRESSURE: Self = Self(32);
    pub const BRUSH_ORIGINAL_PLANE: Self = Self(64);
    pub const BRUSH_GRAB_ACTIVE_VERTEX: Self = Self(128);
    pub const BRUSH_UNUSED_2: Self = Self(256);
    pub const BRUSH_DIR_IN: Self = Self(512);
    pub const BRUSH_UNUSED_3: Self = Self(1024);
    pub const BRUSH_SMOOTH_STROKE: Self = Self(2048);
    pub const BRUSH_PERSISTENT: Self = Self(4096);
    pub const BRUSH_ACCUMULATE: Self = Self(8192);
    pub const BRUSH_LOCK_ALPHA: Self = Self(16384);
    pub const BRUSH_ORIGINAL_NORMAL: Self = Self(32768);
    pub const BRUSH_OFFSET_PRESSURE: Self = Self(65536);
    pub const BRUSH_SCENE_SPACING: Self = Self(131072);
    pub const BRUSH_SPACE_ATTEN: Self = Self(262144);
    pub const BRUSH_ADAPTIVE_SPACE: Self = Self(524288);
    pub const BRUSH_LOCK_SIZE: Self = Self(1048576);
    pub const BRUSH_USE_GRADIENT: Self = Self(2097152);
    pub const BRUSH_EDGE_TO_EDGE: Self = Self(4194304);
    pub const BRUSH_UNUSED_4: Self = Self(8388608);
    pub const BRUSH_SMOOTH_PRESSURE: Self = Self(16777216);
    pub const BRUSH_UNUSED_7: Self = Self(33554432);
    pub const BRUSH_PLANE_TRIM: Self = Self(67108864);
    pub const BRUSH_FRONTFACE: Self = Self(134217728);
    pub const BRUSH_UNUSED_8: Self = Self(268435456);
    pub const BRUSH_UNUSED_5: Self = Self(536870912);
    pub const BRUSH_ABSOLUTE_JITTER: Self = Self(1073741824);
    pub const BRUSH_UNUSED_6: Self = Self(2147483648);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushFlags2(pub i32);
impl eBrushFlags2 {
    pub const BRUSH_MULTIPLANE_SCRAPE_DYNAMIC: Self = Self(1);
    pub const BRUSH_MULTIPLANE_SCRAPE_PLANES_PREVIEW: Self = Self(2);
    pub const BRUSH_POSE_IK_ANCHORED: Self = Self(4);
    pub const BRUSH_USE_CONNECTED_ONLY: Self = Self(8);
    pub const BRUSH_CLOTH_PIN_SIMULATION_BOUNDARY: Self = Self(16);
    pub const BRUSH_POSE_USE_LOCK_ROTATION: Self = Self(32);
    pub const BRUSH_CLOTH_USE_COLLISION: Self = Self(64);
    pub const BRUSH_AREA_RADIUS_PRESSURE: Self = Self(128);
    pub const BRUSH_GRAB_SILHOUETTE: Self = Self(256);
    pub const BRUSH_USE_COLOR_AS_DISPLACEMENT: Self = Self(512);
    pub const BRUSH_JITTER_COLOR: Self = Self(1024);
    pub const BRUSH_PROJECT_USE_BIDIRECTIONAL: Self = Self(2048);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushFlags2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushFlags2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushFlags2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushFlags2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushFlags2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushFlags2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushSamplingFlags(pub i32);
impl eBrushSamplingFlags {
    pub const BRUSH_PAINT_ANTIALIASING: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushSamplingFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushSamplingFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushSamplingFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushSamplingFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushSamplingFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushSamplingFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushStrokeType {
    BRUSH_STROKE_DOTS = 0,
    BRUSH_STROKE_AIRBRUSH = 1,
    BRUSH_STROKE_ANCHORED = 2,
    BRUSH_STROKE_SPACE = 3,
    BRUSH_STROKE_DRAG_DOT = 4,
    BRUSH_STROKE_LINE = 5,
    BRUSH_STROKE_CURVE = 6,
}
impl Default for eBrushStrokeType { fn default() -> Self { Self::BRUSH_STROKE_DOTS } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct BrushMaskPressureFlags(pub i32);
impl BrushMaskPressureFlags {
    pub const BRUSH_MASK_PRESSURE_RAMP: Self = Self(2);
    pub const BRUSH_MASK_PRESSURE_CUTOFF: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for BrushMaskPressureFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BrushMaskPressureFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BrushMaskPressureFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for BrushMaskPressureFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BrushMaskPressureFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for BrushMaskPressureFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eOverlayFlags(pub i32);
impl eOverlayFlags {
    pub const BRUSH_OVERLAY_CURSOR: Self = Self(1);
    pub const BRUSH_OVERLAY_PRIMARY: Self = Self(2);
    pub const BRUSH_OVERLAY_SECONDARY: Self = Self(4);
    pub const BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE: Self = Self(8);
    pub const BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE: Self = Self(16);
    pub const BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOverlayFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOverlayFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOverlayFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eOverlayFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eOverlayFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eOverlayFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePaintBrush_flag(pub i32);
impl ePaintBrush_flag {
    pub const BRUSH_PAINT_UNUSED_1: Self = Self(1);
    pub const BRUSH_PAINT_UNUSED_2: Self = Self(2);
    pub const BRUSH_PAINT_FLOW_PRESSURE: Self = Self(4);
    pub const BRUSH_PAINT_UNUSED_3: Self = Self(8);
    pub const BRUSH_PAINT_WET_MIX_PRESSURE: Self = Self(16);
    pub const BRUSH_PAINT_UNUSED_4: Self = Self(32);
    pub const BRUSH_PAINT_WET_PERSISTENCE_PRESSURE: Self = Self(64);
    pub const BRUSH_PAINT_UNUSED_5: Self = Self(128);
    pub const BRUSH_PAINT_DENSITY_PRESSURE: Self = Self(256);
    pub const BRUSH_PAINT_UNUSED_6: Self = Self(512);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePaintBrush_flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePaintBrush_flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePaintBrush_flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePaintBrush_flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePaintBrush_flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePaintBrush_flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSculpt_DispDir {
    SCULPT_DISP_DIR_AREA = 0,
    SCULPT_DISP_DIR_VIEW = 1,
    SCULPT_DISP_DIR_X = 2,
    SCULPT_DISP_DIR_Y = 3,
    SCULPT_DISP_DIR_Z = 4,
}
impl Default for eBrushSculpt_DispDir { fn default() -> Self { Self::SCULPT_DISP_DIR_AREA } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGradientSourceStroke {
    BRUSH_GRADIENT_PRESSURE = 0,
    BRUSH_GRADIENT_SPACING_REPEAT = 1,
    BRUSH_GRADIENT_SPACING_CLAMP = 2,
}
impl Default for eBrushGradientSourceStroke { fn default() -> Self { Self::BRUSH_GRADIENT_PRESSURE } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGradientSourceFill {
    BRUSH_GRADIENT_LINEAR = 0,
    BRUSH_GRADIENT_RADIAL = 1,
}
impl Default for eBrushGradientSourceFill { fn default() -> Self { Self::BRUSH_GRADIENT_LINEAR } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushFalloffShape {
    PAINT_FALLOFF_SHAPE_SPHERE = 0,
    PAINT_FALLOFF_SHAPE_TUBE = 1,
}
impl Default for eBrushFalloffShape { fn default() -> Self { Self::PAINT_FALLOFF_SHAPE_SPHERE } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushSculptType {
    SCULPT_BRUSH_TYPE_DRAW = 1,
    SCULPT_BRUSH_TYPE_SMOOTH = 2,
    SCULPT_BRUSH_TYPE_PINCH = 3,
    SCULPT_BRUSH_TYPE_INFLATE = 4,
    SCULPT_BRUSH_TYPE_GRAB = 5,
    SCULPT_BRUSH_TYPE_LAYER = 6,
    SCULPT_BRUSH_TYPE_FLATTEN = 7,
    SCULPT_BRUSH_TYPE_CLAY = 8,
    SCULPT_BRUSH_TYPE_FILL = 9,
    SCULPT_BRUSH_TYPE_SCRAPE = 10,
    SCULPT_BRUSH_TYPE_NUDGE = 11,
    SCULPT_BRUSH_TYPE_THUMB = 12,
    SCULPT_BRUSH_TYPE_SNAKE_HOOK = 13,
    SCULPT_BRUSH_TYPE_ROTATE = 14,
    SCULPT_BRUSH_TYPE_SIMPLIFY = 15,
    SCULPT_BRUSH_TYPE_CREASE = 16,
    SCULPT_BRUSH_TYPE_BLOB = 17,
    SCULPT_BRUSH_TYPE_CLAY_STRIPS = 18,
    SCULPT_BRUSH_TYPE_MASK = 19,
    SCULPT_BRUSH_TYPE_DRAW_SHARP = 20,
    SCULPT_BRUSH_TYPE_ELASTIC_DEFORM = 21,
    SCULPT_BRUSH_TYPE_POSE = 22,
    SCULPT_BRUSH_TYPE_MULTIPLANE_SCRAPE = 23,
    SCULPT_BRUSH_TYPE_SLIDE_RELAX = 24,
    SCULPT_BRUSH_TYPE_CLAY_THUMB = 25,
    SCULPT_BRUSH_TYPE_CLOTH = 26,
    SCULPT_BRUSH_TYPE_DRAW_FACE_SETS = 27,
    SCULPT_BRUSH_TYPE_PAINT = 28,
    SCULPT_BRUSH_TYPE_SMEAR = 29,
    SCULPT_BRUSH_TYPE_BOUNDARY = 30,
    SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER = 31,
    SCULPT_BRUSH_TYPE_DISPLACEMENT_SMEAR = 32,
    SCULPT_BRUSH_TYPE_PLANE = 33,
    SCULPT_BRUSH_TYPE_BLUR = 34,
    SCULPT_BRUSH_TYPE_SCENE_PROJECT = 35,
}
impl Default for eBrushSculptType { fn default() -> Self { Self::SCULPT_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushVertexPaintType {
    VPAINT_BRUSH_TYPE_DRAW = 0,
    VPAINT_BRUSH_TYPE_BLUR = 1,
    VPAINT_BRUSH_TYPE_AVERAGE = 2,
    VPAINT_BRUSH_TYPE_SMEAR = 3,
}
impl Default for eBrushVertexPaintType { fn default() -> Self { Self::VPAINT_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushWeightPaintType {
    WPAINT_BRUSH_TYPE_DRAW = 0,
    WPAINT_BRUSH_TYPE_BLUR = 1,
    WPAINT_BRUSH_TYPE_AVERAGE = 2,
    WPAINT_BRUSH_TYPE_SMEAR = 3,
}
impl Default for eBrushWeightPaintType { fn default() -> Self { Self::WPAINT_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushImagePaintType {
    IMAGE_PAINT_BRUSH_TYPE_DRAW = 0,
    IMAGE_PAINT_BRUSH_TYPE_SOFTEN = 1,
    IMAGE_PAINT_BRUSH_TYPE_SMEAR = 2,
    IMAGE_PAINT_BRUSH_TYPE_CLONE = 3,
    IMAGE_PAINT_BRUSH_TYPE_FILL = 4,
    IMAGE_PAINT_BRUSH_TYPE_MASK = 5,
}
impl Default for eBrushImagePaintType { fn default() -> Self { Self::IMAGE_PAINT_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum BrushMaskTool {
    BRUSH_MASK_DRAW = 0,
    BRUSH_MASK_SMOOTH = 1,
}
impl Default for BrushMaskTool { fn default() -> Self { Self::BRUSH_MASK_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPaintType {
    GPAINT_BRUSH_TYPE_DRAW = 0,
    GPAINT_BRUSH_TYPE_FILL = 1,
    GPAINT_BRUSH_TYPE_ERASE = 2,
    GPAINT_BRUSH_TYPE_TINT = 3,
}
impl Default for eBrushGPaintType { fn default() -> Self { Self::GPAINT_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPVertexType {
    GPVERTEX_BRUSH_TYPE_DRAW = 0,
    GPVERTEX_BRUSH_TYPE_BLUR = 1,
    GPVERTEX_BRUSH_TYPE_AVERAGE = 2,
    GPVERTEX_BRUSH_TYPE_TINT = 3,
    GPVERTEX_BRUSH_TYPE_SMEAR = 4,
    GPVERTEX_BRUSH_TYPE_REPLACE = 5,
}
impl Default for eBrushGPVertexType { fn default() -> Self { Self::GPVERTEX_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPSculptType {
    GPSCULPT_BRUSH_TYPE_SMOOTH = 0,
    GPSCULPT_BRUSH_TYPE_THICKNESS = 1,
    GPSCULPT_BRUSH_TYPE_STRENGTH = 2,
    GPSCULPT_BRUSH_TYPE_GRAB = 3,
    GPSCULPT_BRUSH_TYPE_PUSH = 4,
    GPSCULPT_BRUSH_TYPE_TWIST = 5,
    GPSCULPT_BRUSH_TYPE_PINCH = 6,
    GPSCULPT_BRUSH_TYPE_RANDOMIZE = 7,
    GPSCULPT_BRUSH_TYPE_CLONE = 8,
}
impl Default for eBrushGPSculptType { fn default() -> Self { Self::GPSCULPT_BRUSH_TYPE_SMOOTH } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushGPWeightType {
    GPWEIGHT_BRUSH_TYPE_DRAW = 0,
    GPWEIGHT_BRUSH_TYPE_BLUR = 1,
    GPWEIGHT_BRUSH_TYPE_AVERAGE = 2,
    GPWEIGHT_BRUSH_TYPE_SMEAR = 3,
}
impl Default for eBrushGPWeightType { fn default() -> Self { Self::GPWEIGHT_BRUSH_TYPE_DRAW } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushCurvesSculptType {
    CURVES_SCULPT_BRUSH_TYPE_COMB = 0,
    CURVES_SCULPT_BRUSH_TYPE_DELETE = 1,
    CURVES_SCULPT_BRUSH_TYPE_SNAKE_HOOK = 2,
    CURVES_SCULPT_BRUSH_TYPE_ADD = 3,
    CURVES_SCULPT_BRUSH_TYPE_GROW_SHRINK = 4,
    CURVES_SCULPT_BRUSH_TYPE_SELECTION_PAINT = 5,
    CURVES_SCULPT_BRUSH_TYPE_PINCH = 6,
    CURVES_SCULPT_BRUSH_TYPE_SMOOTH = 7,
    CURVES_SCULPT_BRUSH_TYPE_PUFF = 8,
    CURVES_SCULPT_BRUSH_TYPE_DENSITY = 9,
    CURVES_SCULPT_BRUSH_TYPE_SLIDE = 10,
    CURVES_SCULPT_BRUSH_TYPE_CUT = 11,
}
impl Default for eBrushCurvesSculptType { fn default() -> Self { Self::CURVES_SCULPT_BRUSH_TYPE_COMB } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushPlaneInversionMode {
    BRUSH_PLANE_INVERT_DISPLACEMENT = 0,
    BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH = 1,
}
impl Default for eBrushPlaneInversionMode { fn default() -> Self { Self::BRUSH_PLANE_INVERT_DISPLACEMENT } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushCurvePreset {
    BRUSH_CURVE_CUSTOM = 0,
    BRUSH_CURVE_SMOOTH = 1,
    BRUSH_CURVE_SPHERE = 2,
    BRUSH_CURVE_ROOT = 3,
    BRUSH_CURVE_SHARP = 4,
    BRUSH_CURVE_LIN = 5,
    BRUSH_CURVE_POW4 = 6,
    BRUSH_CURVE_INVSQUARE = 7,
    BRUSH_CURVE_CONSTANT = 8,
    BRUSH_CURVE_SMOOTHER = 9,
}
impl Default for eBrushCurvePreset { fn default() -> Self { Self::BRUSH_CURVE_CUSTOM } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushDeformTarget {
    BRUSH_DEFORM_TARGET_GEOMETRY = 0,
    BRUSH_DEFORM_TARGET_CLOTH_SIM = 1,
}
impl Default for eBrushDeformTarget { fn default() -> Self { Self::BRUSH_DEFORM_TARGET_GEOMETRY } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushElasticDeformType {
    BRUSH_ELASTIC_DEFORM_GRAB = 0,
    BRUSH_ELASTIC_DEFORM_GRAB_BISCALE = 1,
    BRUSH_ELASTIC_DEFORM_GRAB_TRISCALE = 2,
    BRUSH_ELASTIC_DEFORM_SCALE = 3,
    BRUSH_ELASTIC_DEFORM_TWIST = 4,
}
impl Default for eBrushElasticDeformType { fn default() -> Self { Self::BRUSH_ELASTIC_DEFORM_GRAB } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSnakeHookDeformType {
    BRUSH_SNAKE_HOOK_DEFORM_FALLOFF = 0,
    BRUSH_SNAKE_HOOK_DEFORM_ELASTIC = 1,
}
impl Default for eBrushSnakeHookDeformType { fn default() -> Self { Self::BRUSH_SNAKE_HOOK_DEFORM_FALLOFF } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushPoseDeformType {
    BRUSH_POSE_DEFORM_ROTATE_TWIST = 0,
    BRUSH_POSE_DEFORM_SCALE_TRANSLATE = 1,
    BRUSH_POSE_DEFORM_SQUASH_STRETCH = 2,
}
impl Default for eBrushPoseDeformType { fn default() -> Self { Self::BRUSH_POSE_DEFORM_ROTATE_TWIST } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushPoseOriginType {
    BRUSH_POSE_ORIGIN_TOPOLOGY = 0,
    BRUSH_POSE_ORIGIN_FACE_SETS = 1,
    BRUSH_POSE_ORIGIN_FACE_SETS_FK = 2,
}
impl Default for eBrushPoseOriginType { fn default() -> Self { Self::BRUSH_POSE_ORIGIN_TOPOLOGY } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushBoundaryDeformType {
    BRUSH_BOUNDARY_DEFORM_BEND = 0,
    BRUSH_BOUNDARY_DEFORM_EXPAND = 1,
    BRUSH_BOUNDARY_DEFORM_INFLATE = 2,
    BRUSH_BOUNDARY_DEFORM_GRAB = 3,
    BRUSH_BOUNDARY_DEFORM_TWIST = 4,
    BRUSH_BOUNDARY_DEFORM_SMOOTH = 5,
}
impl Default for eBrushBoundaryDeformType { fn default() -> Self { Self::BRUSH_BOUNDARY_DEFORM_BEND } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushBoundaryFalloffType {
    BRUSH_BOUNDARY_FALLOFF_CONSTANT = 0,
    BRUSH_BOUNDARY_FALLOFF_RADIUS = 1,
    BRUSH_BOUNDARY_FALLOFF_LOOP = 2,
    BRUSH_BOUNDARY_FALLOFF_LOOP_INVERT = 3,
}
impl Default for eBrushBoundaryFalloffType { fn default() -> Self { Self::BRUSH_BOUNDARY_FALLOFF_CONSTANT } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushClothDeformType {
    BRUSH_CLOTH_DEFORM_DRAG = 0,
    BRUSH_CLOTH_DEFORM_PUSH = 1,
    BRUSH_CLOTH_DEFORM_GRAB = 2,
    BRUSH_CLOTH_DEFORM_PINCH_POINT = 3,
    BRUSH_CLOTH_DEFORM_PINCH_PERPENDICULAR = 4,
    BRUSH_CLOTH_DEFORM_INFLATE = 5,
    BRUSH_CLOTH_DEFORM_EXPAND = 6,
    BRUSH_CLOTH_DEFORM_SNAKE_HOOK = 7,
}
impl Default for eBrushClothDeformType { fn default() -> Self { Self::BRUSH_CLOTH_DEFORM_DRAG } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushClothForceFalloffType {
    BRUSH_CLOTH_FORCE_FALLOFF_RADIAL = 0,
    BRUSH_CLOTH_FORCE_FALLOFF_PLANE = 1,
}
impl Default for eBrushClothForceFalloffType { fn default() -> Self { Self::BRUSH_CLOTH_FORCE_FALLOFF_RADIAL } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushClothSimulationAreaType {
    BRUSH_CLOTH_SIMULATION_AREA_LOCAL = 0,
    BRUSH_CLOTH_SIMULATION_AREA_GLOBAL = 1,
    BRUSH_CLOTH_SIMULATION_AREA_DYNAMIC = 2,
}
impl Default for eBrushClothSimulationAreaType { fn default() -> Self { Self::BRUSH_CLOTH_SIMULATION_AREA_LOCAL } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSmoothDeformType {
    BRUSH_SMOOTH_DEFORM_LAPLACIAN = 0,
    BRUSH_SMOOTH_DEFORM_SURFACE = 1,
}
impl Default for eBrushSmoothDeformType { fn default() -> Self { Self::BRUSH_SMOOTH_DEFORM_LAPLACIAN } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSmearDeformType {
    BRUSH_SMEAR_DEFORM_DRAG = 0,
    BRUSH_SMEAR_DEFORM_PINCH = 1,
    BRUSH_SMEAR_DEFORM_EXPAND = 2,
}
impl Default for eBrushSmearDeformType { fn default() -> Self { Self::BRUSH_SMEAR_DEFORM_DRAG } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBrushSlideDeformType {
    BRUSH_SLIDE_DEFORM_DRAG = 0,
    BRUSH_SLIDE_DEFORM_PINCH = 1,
    BRUSH_SLIDE_DEFORM_EXPAND = 2,
}
impl Default for eBrushSlideDeformType { fn default() -> Self { Self::BRUSH_SLIDE_DEFORM_DRAG } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBrushProjectRayDirection {
    BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL = 0,
    BRUSH_PROJECT_RAY_DIRECTION_PLANE_NORMAL = 1,
}
impl Default for eBrushProjectRayDirection { fn default() -> Self { Self::BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL } }

// From DNA_brush_enums.h:
/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBlurKernelType {
    KERNEL_GAUSSIAN = 0,
    KERNEL_BOX = 1,
}
impl Default for eBlurKernelType { fn default() -> Self { Self::KERNEL_GAUSSIAN } }

// From DNA_brush_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBrushUnifiedPaintFlags(pub i32);
impl eBrushUnifiedPaintFlags {
    pub const BRUSH_USE_UNIFIED_PAINT_SIZE: Self = Self(1);
    pub const BRUSH_USE_UNIFIED_PAINT_ALPHA: Self = Self(2);
    pub const BRUSH_USE_UNIFIED_PAINT_WEIGHT: Self = Self(4);
    pub const BRUSH_USE_UNIFIED_PAINT_COLOR: Self = Self(8);
    pub const BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES: Self = Self(16);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBrushUnifiedPaintFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBrushUnifiedPaintFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBrushUnifiedPaintFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBrushUnifiedPaintFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBrushUnifiedPaintFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBrushUnifiedPaintFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_curve_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub tilt: f32,
    pub weight: f32,
    pub radius: f32,
    pub ipo: eBezTriple_Interpolation,
    pub h1: eBezTriple_Handle,
    pub h2: eBezTriple_Handle,
    pub f1: eBezTriple_Flag,
    pub f2: eBezTriple_Flag,
    pub f3: eBezTriple_Flag,
    pub hide: i8,
    pub easing: eBezTriple_Easing,
    pub back: f32,
    pub amplitude: f32,
    pub period: f32,
    pub auto_handle_type: eBezTriple_Auto_Type,
    pub _pad: [u8; 3],
}
impl Default for BezTriple {
    fn default() -> Self {
        Self {
            vec: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            tilt: 0.0,
            weight: 0.0,
            radius: 0.0,
            ipo: eBezTriple_Interpolation::BEZT_IPO_CONST,
            h1: eBezTriple_Handle::HD_FREE,
            h2: eBezTriple_Handle::HD_FREE,
            f1: eBezTriple_Flag(0),
            f2: eBezTriple_Flag(0),
            f3: eBezTriple_Flag(0),
            hide: 0,
            easing: eBezTriple_Easing::BEZT_IPO_EASE_AUTO,
            back: 0.0,
            amplitude: 0.0,
            period: 0.0,
            auto_handle_type: eBezTriple_Auto_Type::HD_AUTOTYPE_NORMAL,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

// From DNA_curve_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_Interpolation {
    BEZT_IPO_CONST = 0,
    BEZT_IPO_LIN = 1,
    BEZT_IPO_BEZ = 2,
    BEZT_IPO_BACK = 3,
    BEZT_IPO_BOUNCE = 4,
    BEZT_IPO_CIRC = 5,
    BEZT_IPO_CUBIC = 6,
    BEZT_IPO_ELASTIC = 7,
    BEZT_IPO_EXPO = 8,
    BEZT_IPO_QUAD = 9,
    BEZT_IPO_QUART = 10,
    BEZT_IPO_QUINT = 11,
    BEZT_IPO_SINE = 12,
}
impl Default for eBezTriple_Interpolation { fn default() -> Self { Self::BEZT_IPO_CONST } }

// From DNA_curve_enums.h:
/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum eBezTriple_Handle {
    HD_FREE = 0,
    HD_AUTO = 1,
    HD_VECT = 2,
    HD_ALIGN = 3,
    HD_AUTO_ANIM = 4,
    HD_ALIGN_DOUBLESIDE = 5,
}
impl Default for eBezTriple_Handle { fn default() -> Self { Self::HD_FREE } }

// From DNA_curve_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBezTriple_Flag(pub u8);
impl eBezTriple_Flag {
    pub const BEZT_FLAG_SELECT: Self = Self(1);
    pub const BEZT_FLAG_TEMP_TAG: Self = Self(2);
    pub const BEZT_FLAG_IGNORE_TAG: Self = Self(4);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBezTriple_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBezTriple_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBezTriple_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_curve_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_Easing {
    BEZT_IPO_EASE_AUTO = 0,
    BEZT_IPO_EASE_IN = 1,
    BEZT_IPO_EASE_OUT = 2,
    BEZT_IPO_EASE_IN_OUT = 3,
}
impl Default for eBezTriple_Easing { fn default() -> Self { Self::BEZT_IPO_EASE_AUTO } }

// From DNA_curve_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_Auto_Type {
    HD_AUTOTYPE_NORMAL = 0,
    HD_AUTOTYPE_LOCKED_FINAL = 1,
}
impl Default for eBezTriple_Auto_Type { fn default() -> Self { Self::HD_AUTOTYPE_NORMAL } }

// From DNA_ID_enums.h:
/// Enumeration stored as `u16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ID_Type {
    ID_SCE = 17235,
    ID_LI = 18764,
    ID_OB = 16975,
    ID_ME = 17741,
    ID_CU_LEGACY = 21827,
    ID_MB = 16973,
    ID_MA = 16717,
    ID_TE = 17748,
    ID_IM = 19785,
    ID_LT = 21580,
    ID_LA = 16716,
    ID_CA = 16707,
    ID_KE = 17739,
    ID_WO = 20311,
    ID_SCR = 21075,
    ID_VF = 18006,
    ID_TXT = 22612,
    ID_SPK = 19283,
    ID_SO = 20307,
    ID_GR = 21063,
    ID_AR = 21057,
    ID_AC = 17217,
    ID_NT = 21582,
    ID_BR = 21058,
    ID_PA = 16720,
    ID_GD_LEGACY = 17479,
    ID_WM = 19799,
    ID_MC = 17229,
    ID_MSK = 21325,
    ID_LS = 21324,
    ID_PAL = 19536,
    ID_PC = 17232,
    ID_CF = 17987,
    ID_WS = 21335,
    ID_LP = 20556,
    ID_CV = 22083,
    ID_PT = 21584,
    ID_VO = 20310,
    ID_GP = 20551,
    ID_OV = 22095,
}
impl Default for ID_Type { fn default() -> Self { Self::ID_SCE } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<BrushGpencilSettings>(), 272, "BrushGpencilSettings");
        assert_eq!(core::mem::size_of::<BrushCurvesSculptSettings>(), 48, "BrushCurvesSculptSettings");
        assert_eq!(core::mem::size_of::<BrushTipSettings>(), 12, "BrushTipSettings");
        assert_eq!(core::mem::size_of::<Brush>(), 1584, "Brush");
        assert_eq!(core::mem::size_of::<PaletteColor>(), 48, "PaletteColor");
        assert_eq!(core::mem::size_of::<Palette>(), 432, "Palette");
        assert_eq!(core::mem::size_of::<PaintCurvePoint>(), 76, "PaintCurvePoint");
        assert_eq!(core::mem::size_of::<PaintCurve>(), 424, "PaintCurve");
    }
    #[test] fn struct_defaults() {
        assert_eq!(BrushGpencilSettings::default().draw_smoothlvl, 0);
        assert_eq!(BrushCurvesSculptSettings::default().add_amount, 0);
        assert_eq!(Brush::default().blend, 0);
        assert_eq!(Palette::default().active_color, 0);
        assert_eq!(PaintCurve::default().tot_points, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
