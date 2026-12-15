// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_camera_api.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written-partial: view_frame function definition and camera frame math (perspective/ortho, sensor fit, scene aspect, shift) ported; omissions: RNA runtime registration and Python binding of the function";

/// One entry of an RNA enum property item table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    /// Upstream constant expression the value was resolved from.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    /// Icon constant name as written upstream ("0" when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Metadata for one RNA property (or one RNA function parameter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, float_array, string, enum,
    /// enum_flag, pointer, collection, bool_array, ...
    pub kind: &'static str,
    /// Subtype constant or array size argument, when given.
    pub subtype: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    /// SDNA member the property is bound to, when bound directly.
    pub sdna: Option<&'static str>,
    /// Flag constant for bit-bound boolean/enum properties.
    pub sdna_flag: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub range_raw: Option<&'static str>,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<i32>,
    /// Default value exactly as written upstream.
    pub default_value: Option<&'static str>,
    /// Update callback name, when one is registered.
    pub update: Option<&'static str>,
    /// Getter/setter/item-function callback list as written upstream.
    pub funcs: Option<&'static str>,
    /// Enum item table name for enum properties.
    pub items: Option<&'static str>,
    /// Target struct type for pointer/collection properties.
    pub struct_type: Option<&'static str>,
    pub lib_overridable: Option<bool>,
    /// Every remaining builder call, in order, as `method(args)`.
    pub extra: &'static [&'static str],
}

/// One RNA function declared on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// One RNA struct definition with its properties and functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub sdna: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    pub icon: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FuncDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &[EnumItem], value: i32) -> Option<&EnumItem> {
    items.iter().find(|i| i.value == value)
}

/// Clamp a numeric value to a property's declared hard range, mirroring
/// what the RNA runtime does on assignment.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Whether a flag-style enum value only uses bits present in the table.
pub fn enum_flag_value_valid(items: &[EnumItem], value: i32) -> bool {
    let known: i32 = items.iter().fold(0, |acc, i| acc | i.value);
    value & !known == 0
}

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Camera", parent: None, sdna: None, label: None, description: None, icon: None,
        extra: &["api_extension: function added to the existing Camera struct by RNA_api_camera"],
        properties: &[
        ],
        functions: &[
            FuncDef { identifier: "view_frame", callback: "rna_camera_view_frame", description: Some("Return 4 points for the cameras frame (before object transformation)"), extra: &["description(\"Return 4 points for the cameras frame (before object transformation)\")"], params: &[
                PropDef { identifier: "scene", kind: "pointer", subtype: None, label: Some(""), description: Some("Scene to use for aspect calculation, when omitted 1:1 aspect is used"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Scene"), lib_overridable: None, extra: &["struct_type(\"Scene\")", "label(\"\")", "description(\"Scene to use for aspect calculation, when omitted 1:1 aspect is used\")"] },
                PropDef { identifier: "result_1", kind: "float_array", subtype: Some("3"), label: Some("Result"), description: Some(""), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Result\")", "description(nullptr)", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "function_output()"] },
                PropDef { identifier: "result_2", kind: "float_array", subtype: Some("3"), label: Some("Result"), description: Some(""), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Result\")", "description(nullptr)", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "function_output()"] },
                PropDef { identifier: "result_3", kind: "float_array", subtype: Some("3"), label: Some("Result"), description: Some(""), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Result\")", "description(nullptr)", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "function_output()"] },
                PropDef { identifier: "result_4", kind: "float_array", subtype: Some("3"), label: Some("Result"), description: Some(""), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Result\")", "description(nullptr)", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "function_output()"] },
            ] },
        ],
    },
];

// ---------------------------------------------------------------------------
// Hand-written logic: `Camera.view_frame(scene)` and the frame math it
// delegates to (`BKE_camera_view_frame` with draw size 1, unit scale,
// no clip adjustment), reproduced over a local camera stand-in.
// ---------------------------------------------------------------------------

pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
pub const CAM_PANO: i32 = 2;
pub const CAM_CUSTOM: i32 = 3;
pub const CAMERA_SENSOR_FIT_AUTO: i32 = 0;
pub const CAMERA_SENSOR_FIT_HOR: i32 = 1;
pub const CAMERA_SENSOR_FIT_VERT: i32 = 2;

/// The camera fields the view-frame calculation reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraView {
    pub cam_type: i32,
    pub lens: f32,
    pub sensor_fit: i32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub ortho_scale: f32,
    pub shift_x: f32,
    pub shift_y: f32,
}

impl Default for CameraView {
    fn default() -> Self {
        // Blender's new-camera defaults: 50mm lens, 36x24mm sensor.
        Self {
            cam_type: CAM_PERSP,
            lens: 50.0,
            sensor_fit: CAMERA_SENSOR_FIT_AUTO,
            sensor_x: 36.0,
            sensor_y: 24.0,
            ortho_scale: 6.0,
            shift_x: 0.0,
            shift_y: 0.0,
        }
    }
}

/// Render resolution/aspect inputs taken from the scene, when given.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneAspect {
    pub x_resolution: f32,
    pub y_resolution: f32,
    pub x_aspect: f32,
    pub y_aspect: f32,
}

/// Resolve AUTO sensor fit against the frame size.
pub fn sensor_fit_resolved(sensor_fit: i32, size_x: f32, size_y: f32) -> i32 {
    if sensor_fit == CAMERA_SENSOR_FIT_AUTO {
        if size_x >= size_y {
            return CAMERA_SENSOR_FIT_HOR;
        }
        return CAMERA_SENSOR_FIT_VERT;
    }
    sensor_fit
}

/// Sensor size used for fitting: vertical fit uses `sensor_y`,
/// everything else (including AUTO) uses `sensor_x`.
pub fn sensor_size(sensor_fit: i32, sensor_x: f32, sensor_y: f32) -> f32 {
    if sensor_fit == CAMERA_SENSOR_FIT_VERT {
        sensor_y
    } else {
        sensor_x
    }
}

/// The four corners of the camera frame in camera space, ordered
/// top-right, bottom-right, bottom-left, top-left, before any object
/// transformation. Without a scene a 1:1 aspect is used.
pub fn camera_view_frame(camera: &CameraView, scene: Option<&SceneAspect>) -> [[f32; 3]; 4] {
    let asp: [f32; 2] = match scene {
        Some(scene) => {
            let asp_x = scene.x_resolution * scene.x_aspect;
            let asp_y = scene.y_resolution * scene.y_aspect;
            if sensor_fit_resolved(camera.sensor_fit, asp_x, asp_y) == CAMERA_SENSOR_FIT_HOR {
                [1.0, asp_y / asp_x]
            } else {
                [asp_x / asp_y, 1.0]
            }
        }
        None => [1.0, 1.0],
    };

    let (fac_x, fac_y, shift, depth);
    if camera.cam_type == CAM_ORTHO {
        fac_x = 0.5 * camera.ortho_scale * asp[0];
        fac_y = 0.5 * camera.ortho_scale * asp[1];
        shift = [
            camera.shift_x * camera.ortho_scale,
            camera.shift_y * camera.ortho_scale,
        ];
        depth = -1.0; // -drawsize, drawsize = 1 for the RNA call.
    } else {
        // Fixed frame size, depth varies with focal length so the
        // frame stays a reasonable size in the 3D view.
        let half_sensor = 0.5 * sensor_size(camera.sensor_fit, camera.sensor_x, camera.sensor_y);
        let drawsize = 0.5; // (drawsize / 2) / mean(unit scale)
        depth = drawsize * camera.lens / (-half_sensor);
        fac_x = drawsize * asp[0];
        fac_y = drawsize * asp[1];
        shift = [
            camera.shift_x * drawsize * 2.0,
            camera.shift_y * drawsize * 2.0,
        ];
    }

    [
        [shift[0] + fac_x, shift[1] + fac_y, depth],
        [shift[0] + fac_x, shift[1] - fac_y, depth],
        [shift[0] - fac_x, shift[1] - fac_y, depth],
        [shift[0] - fac_x, shift[1] + fac_y, depth],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perspective_frame_no_scene_is_square_at_focal_depth() {
        let cam = CameraView::default();
        let frame = camera_view_frame(&cam, None);
        // Half sensor 18mm, lens 50mm: depth = 0.5 * 50 / -18.
        assert!((frame[0][2] - (0.5 * 50.0 / -18.0)).abs() < 1e-6);
        assert_eq!(frame[0][0], 0.5);
        assert_eq!(frame[0][1], 0.5);
        assert_eq!(frame[2], [-0.5, -0.5, frame[0][2]]);
    }

    #[test]
    fn scene_aspect_shrinks_vertical_extent_for_wide_frame() {
        let cam = CameraView::default();
        let scene = SceneAspect {
            x_resolution: 1920.0,
            y_resolution: 1080.0,
            x_aspect: 1.0,
            y_aspect: 1.0,
        };
        let frame = camera_view_frame(&cam, Some(&scene));
        assert_eq!(frame[0][0], 0.5);
        assert!((frame[0][1] - 0.5 * 1080.0 / 1920.0).abs() < 1e-6);
    }

    #[test]
    fn ortho_frame_uses_ortho_scale_and_unit_depth() {
        let cam = CameraView {
            cam_type: CAM_ORTHO,
            ortho_scale: 8.0,
            shift_x: 0.25,
            ..Default::default()
        };
        let frame = camera_view_frame(&cam, None);
        assert_eq!(frame[0], [0.25 * 8.0 + 4.0, 4.0, -1.0]);
        assert_eq!(frame[2], [0.25 * 8.0 - 4.0, -4.0, -1.0]);
    }

    #[test]
    fn vertical_sensor_fit_uses_sensor_y_for_depth() {
        let cam = CameraView {
            sensor_fit: CAMERA_SENSOR_FIT_VERT,
            ..Default::default()
        };
        let frame = camera_view_frame(&cam, None);
        assert!((frame[0][2] - (0.5 * 50.0 / -12.0)).abs() < 1e-6);
        assert_eq!(sensor_fit_resolved(CAMERA_SENSOR_FIT_AUTO, 100.0, 200.0), CAMERA_SENSOR_FIT_VERT);
    }

    #[test]
    fn view_frame_function_definition() {
        let cam = find_struct("Camera").unwrap();
        let func = cam.function("view_frame").unwrap();
        assert_eq!(func.callback, "rna_camera_view_frame");
        assert_eq!(func.params.len(), 5);
        assert_eq!(func.params[0].identifier, "scene");
        assert_eq!(func.params[0].struct_type, Some("Scene"));
        for param in &func.params[1..] {
            assert_eq!(param.kind, "float_array");
            assert_eq!(param.subtype, Some("3"));
            assert!(param.extra.iter().any(|e| *e == "function_output()"));
        }
    }
}
