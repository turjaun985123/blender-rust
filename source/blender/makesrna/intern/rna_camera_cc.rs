// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_camera.cc";
pub const ORIGINAL_LINES: u32 = 1194;
pub const STATUS: &str = "written-partial: all definitions plus angle/lens conversion, custom mode/bytecode, background-image lifecycle/paths/override-insert and aperture-blades logic ported; omissions: depsgraph tagging, notifiers and sequencer invalidation (returned as CameraUpdate effects), render-engine custom-camera hook, blend-relative filepath conversion, ID user-count management, RNA runtime registration and Python binding";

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

/// Enum item table `bgpic_source_items` (2 items).
pub const BGPIC_SOURCE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAM_BGIMG_SOURCE_IMAGE", identifier: "IMAGE", icon: "0", name: "Image", description: "" },
    EnumItem { value: 1, value_expr: "CAM_BGIMG_SOURCE_MOVIE", identifier: "MOVIE_CLIP", icon: "0", name: "Movie Clip", description: "" },
];

/// Enum item table `bgpic_camera_frame_items` (3 items).
pub const BGPIC_CAMERA_FRAME_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "STRETCH", icon: "0", name: "Stretch", description: "" },
    EnumItem { value: 32, value_expr: "CAM_BGIMG_FLAG_CAMERA_ASPECT", identifier: "FIT", icon: "0", name: "Fit", description: "" },
    EnumItem { value: 96, value_expr: "CAM_BGIMG_FLAG_CAMERA_ASPECT | CAM_BGIMG_FLAG_CAMERA_CROP", identifier: "CROP", icon: "0", name: "Crop", description: "" },
];

/// Enum item table `bgpic_display_depth_items` (2 items).
pub const BGPIC_DISPLAY_DEPTH_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "BACK", icon: "0", name: "Back", description: "" },
    EnumItem { value: 16, value_expr: "CAM_BGIMG_FLAG_FOREGROUND", identifier: "FRONT", icon: "0", name: "Front", description: "" },
];

/// Enum item table `convergence_mode_items` (3 items).
pub const CONVERGENCE_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAM_S3D_OFFAXIS", identifier: "OFFAXIS", icon: "0", name: "Off-Axis", description: "Off-axis frustums converging in a plane" },
    EnumItem { value: 1, value_expr: "CAM_S3D_PARALLEL", identifier: "PARALLEL", icon: "0", name: "Parallel", description: "Parallel cameras with no convergence" },
    EnumItem { value: 2, value_expr: "CAM_S3D_TOE", identifier: "TOE", icon: "0", name: "Toe-in", description: "Rotated cameras, looking at the same point at the convergence distance" },
];

/// Enum item table `pivot_items` (3 items).
pub const PIVOT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAM_S3D_PIVOT_LEFT", identifier: "LEFT", icon: "0", name: "Left", description: "" },
    EnumItem { value: 1, value_expr: "CAM_S3D_PIVOT_RIGHT", identifier: "RIGHT", icon: "0", name: "Right", description: "" },
    EnumItem { value: 2, value_expr: "CAM_S3D_PIVOT_CENTER", identifier: "CENTER", icon: "0", name: "Center", description: "" },
];

/// Enum item table `prop_type_items` (4 items).
pub const PROP_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAM_PERSP", identifier: "PERSP", icon: "0", name: "Perspective", description: "" },
    EnumItem { value: 1, value_expr: "CAM_ORTHO", identifier: "ORTHO", icon: "0", name: "Orthographic", description: "" },
    EnumItem { value: 2, value_expr: "CAM_PANO", identifier: "PANO", icon: "0", name: "Panoramic", description: "" },
    EnumItem { value: 3, value_expr: "CAM_CUSTOM", identifier: "CUSTOM", icon: "0", name: "Custom", description: "" },
];

/// Enum item table `prop_lens_unit_items` (2 items).
pub const PROP_LENS_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "MILLIMETERS", icon: "0", name: "Millimeters", description: "Specify focal length of the lens in millimeters" },
    EnumItem { value: 32, value_expr: "CAM_ANGLETOGGLE", identifier: "FOV", icon: "0", name: "Field of View", description: "Specify the lens as the field of view's angle" },
];

/// Enum item table `sensor_fit_items` (3 items).
pub const SENSOR_FIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAMERA_SENSOR_FIT_AUTO", identifier: "AUTO", icon: "0", name: "Auto", description: "Fit to the sensor width or height depending on image resolution" },
    EnumItem { value: 1, value_expr: "CAMERA_SENSOR_FIT_HOR", identifier: "HORIZONTAL", icon: "0", name: "Horizontal", description: "Fit to the sensor width" },
    EnumItem { value: 2, value_expr: "CAMERA_SENSOR_FIT_VERT", identifier: "VERTICAL", icon: "0", name: "Vertical", description: "Fit to the sensor height" },
];

/// Enum item table `panorama_type_items` (7 items).
pub const PANORAMA_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAM_PANORAMA_EQUIRECTANGULAR", identifier: "EQUIRECTANGULAR", icon: "0", name: "Equirectangular", description: "Spherical camera for environment maps, also known as Lat Long panorama" },
    EnumItem { value: 5, value_expr: "CAM_PANORAMA_EQUIANGULAR_CUBEMAP_FACE", identifier: "EQUIANGULAR_CUBEMAP_FACE", icon: "0", name: "Equiangular Cubemap Face", description: "Single face of an equiangular cubemap" },
    EnumItem { value: 3, value_expr: "CAM_PANORAMA_MIRRORBALL", identifier: "MIRRORBALL", icon: "0", name: "Mirror Ball", description: "Mirror ball mapping for environment maps" },
    EnumItem { value: 1, value_expr: "CAM_PANORAMA_FISHEYE_EQUIDISTANT", identifier: "FISHEYE_EQUIDISTANT", icon: "0", name: "Fisheye Equidistant", description: "Ideal for fulldomes, ignore the sensor dimensions" },
    EnumItem { value: 2, value_expr: "CAM_PANORAMA_FISHEYE_EQUISOLID", identifier: "FISHEYE_EQUISOLID", icon: "0", name: "Fisheye Equisolid", description: "Similar to most fisheye modern lens, takes sensor dimensions into consideration" },
    EnumItem { value: 4, value_expr: "CAM_PANORAMA_FISHEYE_LENS_POLYNOMIAL", identifier: "FISHEYE_LENS_POLYNOMIAL", icon: "0", name: "Fisheye Lens Polynomial", description: "Defines the lens projection as polynomial to allow real world camera lenses to be mimicked" },
    EnumItem { value: 6, value_expr: "CAM_PANORAMA_CENTRAL_CYLINDRICAL", identifier: "CENTRAL_CYLINDRICAL", icon: "0", name: "Central Cylindrical", description: "Projection onto a virtual cylinder from its center, similar as a rotating panoramic camera" },
];

/// Enum item table `custom_mode_items` (2 items).
pub const CUSTOM_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CAM_CUSTOM_SHADER_INTERNAL", identifier: "INTERNAL", icon: "0", name: "Internal", description: "Use internal text data-block" },
    EnumItem { value: 1, value_expr: "CAM_CUSTOM_SHADER_EXTERNAL", identifier: "EXTERNAL", icon: "0", name: "External", description: "Use external file" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "CameraBackgroundImage", parent: None, sdna: Some("CameraBGImage"), label: Some("Background Image"), description: Some("Image and settings for display in the 3D View background"), icon: None,
        extra: &["sdna(\"CameraBGImage\")", "label(\"Background Image\")", "description(\"Image and settings for display in the 3D View background\")", "path_func(\"rna_Camera_background_image_path\")"],
        properties: &[
            PropDef { identifier: "is_override_data", kind: "bool", subtype: None, label: Some("Override Background Image"), description: Some("In a local override camera, whether this background image comes from the linked reference camera, or is local to the override"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Override Background Image\")", "description(\"In a local override camera, whether this background image comes from \" \"the linked reference camera, or is local to the override\")", "editable(false)", "sdna_negative(\"flag\", CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL)"] },
            PropDef { identifier: "source", kind: "enum", subtype: None, label: Some("Background Source"), description: Some("Data source used for background"), sdna: Some("source"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: Some("bgpic_source_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"source\")", "items(bgpic_source_items)", "label(\"Background Source\")", "description(\"Data source used for background\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "image", kind: "pointer", subtype: None, label: Some("Image"), description: Some("Image displayed and edited in this space"), sdna: Some("ima"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"ima\")", "label(\"Image\")", "description(\"Image displayed and edited in this space\")", "editable()", "overridable_library()", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "clip", kind: "pointer", subtype: None, label: Some("MovieClip"), description: Some("Movie clip displayed and edited in this space"), sdna: Some("clip"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"clip\")", "label(\"MovieClip\")", "description(\"Movie clip displayed and edited in this space\")", "editable()", "overridable_library()", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "image_user", kind: "pointer", subtype: None, label: Some("Image User"), description: Some("Parameters defining which layer, pass and frame of the image is displayed"), sdna: Some("iuser"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: Some("ImageUser"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"ImageUser\")", "sdna(\"iuser\")", "label(\"Image User\")", "description(\"Parameters defining which layer, pass and frame of the image is displayed\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "clip_user", kind: "pointer", subtype: None, label: Some("Clip User"), description: Some("Parameters defining which frame of the movie clip is displayed"), sdna: Some("cuser"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: Some("MovieClipUser"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"MovieClipUser\")", "sdna(\"cuser\")", "label(\"Clip User\")", "description(\"Parameters defining which frame of the movie clip is displayed\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "offset", kind: "float_array", subtype: Some("2"), label: Some("Offset"), description: None, sdna: Some("offset"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(5), default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_XYZ)", "sdna(\"offset\")", "label(\"Offset\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(0.1)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "scale", kind: "float", subtype: None, label: Some("Scale"), description: Some("Scale the background image"), sdna: Some("scale"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: Some(5), default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"scale\")", "label(\"Scale\")", "description(\"Scale the background image\")", "range(0.0, FLT_MAX)", "soft_range(0.0, 10.0)", "step(0.100)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "rotation", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Rotation"), description: Some("Rotation for the background image (ortho view only)"), sdna: Some("rotation"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"rotation\")", "label(\"Rotation\")", "description(\"Rotation for the background image (ortho view only)\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "use_flip_x", kind: "bool", subtype: None, label: Some("Flip Horizontally"), description: Some("Flip the background image horizontally"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_FLIP_X"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_BGIMG_FLAG_FLIP_X)", "label(\"Flip Horizontally\")", "description(\"Flip the background image horizontally\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "use_flip_y", kind: "bool", subtype: None, label: Some("Flip Vertically"), description: Some("Flip the background image vertically"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_FLIP_Y"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_BGIMG_FLAG_FLIP_Y)", "label(\"Flip Vertically\")", "description(\"Flip the background image vertically\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "alpha", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Opacity"), description: Some("Image opacity to blend the image against the background color"), sdna: Some("alpha"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0, 1.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"alpha\")", "label(\"Opacity\")", "description(\"Image opacity to blend the image against the background color\")", "range(0.0, 1.0)", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_expanded", kind: "bool", subtype: None, label: Some("Show Expanded"), description: Some("Show the details in the user interface"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_EXPANDED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["no_deg_update()", "sdna(\"flag\", CAM_BGIMG_FLAG_EXPANDED)", "label(\"Show Expanded\")", "description(\"Show the details in the user interface\")", "icon(ICON_RIGHTARROW, 1)"] },
            PropDef { identifier: "use_camera_clip", kind: "bool", subtype: None, label: Some("Camera Clip"), description: Some("Use movie clip from active scene camera"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_CAMERACLIP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_BGIMG_FLAG_CAMERACLIP)", "label(\"Camera Clip\")", "description(\"Use movie clip from active scene camera\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_background_image", kind: "bool", subtype: None, label: Some("Show Background Image"), description: Some("Show this image as background"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_DISABLED [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"flag\", CAM_BGIMG_FLAG_DISABLED)", "label(\"Show Background Image\")", "description(\"Show this image as background\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_on_foreground", kind: "bool", subtype: None, label: Some("Show On Foreground"), description: Some("Show this image in front of objects in viewport"), sdna: Some("flag"), sdna_flag: Some("CAM_BGIMG_FLAG_FOREGROUND"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_BGIMG_FLAG_FOREGROUND)", "label(\"Show On Foreground\")", "description(\"Show this image in front of objects in viewport\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "display_depth", kind: "enum", subtype: None, label: Some("Depth"), description: Some("Display under or over everything"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: Some("bgpic_display_depth_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitflag(\"flag\")", "items(bgpic_display_depth_items)", "label(\"Depth\")", "description(\"Display under or over everything\")", "translation_context(BLT_I18NCONTEXT_ID_CAMERA)", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "frame_method", kind: "enum", subtype: None, label: Some("Frame Method"), description: Some("How the image fits in the camera frame"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("CAM_BGIMG_FLAG_CAMERA_ASPECT"), update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: Some("bgpic_camera_frame_items"), struct_type: Some("CameraBackgroundImages"), lib_overridable: Some(true), extra: &["sdna_bitflag(\"flag\")", "items(bgpic_camera_frame_items)", "default_value(CAM_BGIMG_FLAG_CAMERA_ASPECT)", "label(\"Frame Method\")", "description(\"How the image fits in the camera frame\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)", "collection_srna(\"CameraBackgroundImages\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CameraBackgroundImages", parent: None, sdna: Some("Camera"), label: Some("Background Images"), description: Some("Collection of background images"), icon: None,
        extra: &["sdna(\"Camera\")", "label(\"Background Images\")", "description(\"Collection of background images\")"],
        properties: &[
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_Camera_background_images_new", description: Some("Add new background image"), extra: &["description(\"Add new background image\")"], params: &[
                PropDef { identifier: "image", kind: "pointer", subtype: None, label: Some(""), description: Some("Image displayed as viewport background"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CameraBackgroundImage"), lib_overridable: Some(false), extra: &["struct_type(\"CameraBackgroundImage\")", "label(\"\")", "description(\"Image displayed as viewport background\")", "never_null()", "function_return()"] },
            ] },
            FuncDef { identifier: "remove", callback: "rna_Camera_background_images_remove", description: Some("Remove background image"), extra: &["description(\"Remove background image\")", "use_reports()"], params: &[
                PropDef { identifier: "image", kind: "pointer", subtype: None, label: Some(""), description: Some("Image displayed as viewport background"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CameraBackgroundImage"), lib_overridable: Some(false), extra: &["struct_type(\"CameraBackgroundImage\")", "label(\"\")", "description(\"Image displayed as viewport background\")", "never_null()", "required()", "rna_pointer_ref()"] },
            ] },
            FuncDef { identifier: "clear", callback: "rna_Camera_background_images_clear", description: Some("Remove all background images"), extra: &["description(\"Remove all background images\")"], params: &[
            ] },
        ],
    },
    StructDef {
        name: "CameraStereoData", parent: None, sdna: Some("CameraStereoSettings"), label: Some("Stereo"), description: Some("Stereoscopy settings for a Camera data-block"), icon: None,
        extra: &["sdna(\"CameraStereoSettings\")", "nested(brna, \"Camera\")", "label(\"Stereo\")", "description(\"Stereoscopy settings for a Camera data-block\")"],
        properties: &[
            PropDef { identifier: "convergence_mode", kind: "enum", subtype: None, label: Some("Mode"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: Some("convergence_mode_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(convergence_mode_items)", "label(\"Mode\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "pivot", kind: "enum", subtype: None, label: Some("Pivot"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: Some("pivot_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(pivot_items)", "label(\"Pivot\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "interocular_distance", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Interocular Distance"), description: Some("Set the distance between the eyes - the stereo plane distance / 30 should be fine"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, FLT_MAX)", "soft_range(0.0f, 1e4f)", "step(1)", "label(\"Interocular Distance\")", "description(\"Set the distance between the eyes - the stereo plane distance / 30 should be fine\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "convergence_distance", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Convergence Plane Distance"), description: Some("The converge point for the stereo cameras (often the distance between a projector and the projection screen)"), sdna: None, sdna_flag: None, range: Some((1e-05, 3.4028235e+38)), range_raw: Some("0.00001f, FLT_MAX"), soft_range: Some((1e-05, 15.0)), step: Some(1.0), precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.00001f, FLT_MAX)", "soft_range(0.00001f, 15.0f)", "step(1)", "label(\"Convergence Plane Distance\")", "description(\"The converge point for the stereo cameras \" \"(often the distance between a projector and the projection screen)\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_spherical_stereo", kind: "bool", subtype: None, label: Some("Spherical Stereo"), description: Some("Render every pixel rotating the camera around the middle of the interocular distance"), sdna: Some("flag"), sdna_flag: Some("CAM_S3D_SPHERICAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_S3D_SPHERICAL)", "label(\"Spherical Stereo\")", "description(\"Render every pixel rotating the camera around the \" \"middle of the interocular distance\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_pole_merge", kind: "bool", subtype: None, label: Some("Use Pole Merge"), description: Some("Fade interocular distance to 0 after the given cutoff angle"), sdna: Some("flag"), sdna_flag: Some("CAM_S3D_POLE_MERGE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_S3D_POLE_MERGE)", "label(\"Use Pole Merge\")", "description(\"Fade interocular distance to 0 after the given cutoff angle\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "pole_merge_angle_from", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Pole Merge Start Angle"), description: Some("Angle at which interocular distance starts to fade to 0"), sdna: None, sdna_flag: None, range: Some((0.0, 1.5707963267948966)), range_raw: Some("0.0f, M_PI_2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, M_PI_2)", "label(\"Pole Merge Start Angle\")", "description(\"Angle at which interocular distance starts to fade to 0\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "pole_merge_angle_to", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Pole Merge End Angle"), description: Some("Angle at which interocular distance is 0"), sdna: None, sdna_flag: None, range: Some((0.0, 1.5707963267948966)), range_raw: Some("0.0f, M_PI_2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, M_PI_2)", "label(\"Pole Merge End Angle\")", "description(\"Angle at which interocular distance is 0\")", "update(NC_OBJECT | ND_DRAW)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CameraDOFSettings", parent: None, sdna: Some("CameraDOFSettings"), label: Some("Depth of Field"), description: Some("Depth of Field settings"), icon: None,
        extra: &["sdna(\"CameraDOFSettings\")", "path_func(\"rna_CameraDOFSettings_path\")", "label(\"Depth of Field\")", "description(\"Depth of Field settings\")"],
        properties: &[
            PropDef { identifier: "use_dof", kind: "bool", subtype: None, label: Some("Depth of Field"), description: Some("Use Depth of Field"), sdna: Some("flag"), sdna_flag: Some("CAM_DOF_ENABLED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_dof_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_DOF_ENABLED)", "label(\"Depth of Field\")", "description(\"Use Depth of Field\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dof_update\")"] },
            PropDef { identifier: "focus_object", kind: "pointer", subtype: None, label: Some("Focus Object"), description: Some("Use this object to define the depth of field focal point"), sdna: Some("focus_object"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_dependency_update"), funcs: None, items: None, struct_type: Some("Object"), lib_overridable: Some(true), extra: &["struct_type(\"Object\")", "sdna(\"focus_object\")", "editable()", "overridable_library()", "label(\"Focus Object\")", "description(\"Use this object to define the depth of field focal point\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dependency_update\")"] },
            PropDef { identifier: "focus_subtarget", kind: "string", subtype: None, label: Some("Focus Bone"), description: Some("Use this armature bone to define the depth of field focal point"), sdna: Some("focus_subtarget"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_dependency_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"focus_subtarget\")", "label(\"Focus Bone\")", "description(\"Use this armature bone to define the depth of field focal point\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dependency_update\")"] },
            PropDef { identifier: "focus_distance", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Focus Distance"), description: Some("Distance to the focus point for depth of field"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 5000.0)), step: Some(1.0), precision: Some(4), default_value: None, update: Some("rna_Camera_dof_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, FLT_MAX)", "soft_range(0.0f, 5000.0f)", "step(1)", "precision(4)", "label(\"Focus Distance\")", "description(\"Distance to the focus point for depth of field\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dof_update\")"] },
            PropDef { identifier: "aperture_fstop", kind: "float", subtype: None, label: Some("F-Stop"), description: Some("F-Stop ratio (lower numbers give more defocus, higher numbers give a sharper image)"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.1, 128.0)), step: None, precision: Some(1), default_value: None, update: Some("rna_Camera_dof_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"F-Stop\")", "description(\"F-Stop ratio (lower numbers give more defocus, higher numbers give a sharper image)\")", "range(0.0f, FLT_MAX)", "soft_range(0.1f, 128.0f)", "precision(1)", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dof_update\")"] },
            PropDef { identifier: "aperture_blades", kind: "int", subtype: None, label: Some("Blades"), description: Some("Number of blades in aperture for polygonal bokeh (at least 3)"), sdna: None, sdna_flag: None, range: Some((0.0, 16.0)), range_raw: Some("0, 16"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_dof_update"), funcs: Some("nullptr, \"rna_CameraDOFSettings_aperture_blades_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Blades\")", "description(\"Number of blades in aperture for polygonal bokeh (at least 3)\")", "range(0, 16)", "funcs(nullptr, \"rna_CameraDOFSettings_aperture_blades_set\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dof_update\")"] },
            PropDef { identifier: "aperture_rotation", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Rotation"), description: Some("Rotation of blades in aperture"), sdna: None, sdna_flag: None, range: Some((-3.141592653589793, 3.141592653589793)), range_raw: Some("-M_PI, M_PI"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_dof_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Rotation\")", "description(\"Rotation of blades in aperture\")", "range(-M_PI, M_PI)", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dof_update\")"] },
            PropDef { identifier: "aperture_ratio", kind: "float", subtype: None, label: Some("Ratio"), description: Some("Distortion to simulate anamorphic lens bokeh"), sdna: None, sdna_flag: None, range: Some((0.01, 3.4028235e+38)), range_raw: Some("0.01f, FLT_MAX"), soft_range: Some((0.01, 2.0)), step: Some(0.1), precision: None, default_value: None, update: Some("rna_Camera_dof_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Ratio\")", "description(\"Distortion to simulate anamorphic lens bokeh\")", "range(0.01f, FLT_MAX)", "soft_range(0.01f, 2.0f)", "step(0.1)", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_dof_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Camera", parent: Some("ID"), sdna: None, label: Some("Camera"), description: Some("Camera data-block for storing camera settings"), icon: Some("ICON_CAMERA_DATA"),
        extra: &["label(\"Camera\")", "description(\"Camera data-block for storing camera settings\")", "icon(ICON_CAMERA_DATA)", "animdata_common"],
        properties: &[
            PropDef { identifier: "type", kind: "enum", subtype: None, label: Some("Type"), description: Some("Camera types"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: Some("prop_type_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(prop_type_items)", "label(\"Type\")", "description(\"Camera types\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "sensor_fit", kind: "enum", subtype: None, label: Some("Sensor Fit"), description: Some("Method to fit image and field of view angle inside the sensor"), sdna: Some("sensor_fit"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: Some("sensor_fit_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"sensor_fit\")", "items(sensor_fit_items)", "label(\"Sensor Fit\")", "description(\"Method to fit image and field of view angle inside the sensor\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "passepartout_alpha", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Passepartout Alpha"), description: Some("Opacity (alpha) of the darkened overlay in Camera view"), sdna: Some("passepartalpha"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"passepartalpha\")", "label(\"Passepartout Alpha\")", "description(\"Opacity (alpha) of the darkened overlay in Camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "angle_x", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Horizontal FOV"), description: Some("Camera lens horizontal field of view"), sdna: None, sdna_flag: None, range: Some((0.0064053583548191895, 3.016749252194639)), range_raw: Some("DEG2RAD(0.367), DEG2RAD(172.847)"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: Some("\"rna_Camera_angle_x_get\", \"rna_Camera_angle_x_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(DEG2RAD(0.367), DEG2RAD(172.847))", "animatable(false)", "label(\"Horizontal FOV\")", "description(\"Camera lens horizontal field of view\")", "funcs(\"rna_Camera_angle_x_get\", \"rna_Camera_angle_x_set\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "angle_y", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Vertical FOV"), description: Some("Camera lens vertical field of view"), sdna: None, sdna_flag: None, range: Some((0.0064053583548191895, 3.016749252194639)), range_raw: Some("DEG2RAD(0.367), DEG2RAD(172.847)"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: Some("\"rna_Camera_angle_y_get\", \"rna_Camera_angle_y_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(DEG2RAD(0.367), DEG2RAD(172.847))", "animatable(false)", "label(\"Vertical FOV\")", "description(\"Camera lens vertical field of view\")", "funcs(\"rna_Camera_angle_y_get\", \"rna_Camera_angle_y_set\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Field of View"), description: Some("Camera lens field of view"), sdna: None, sdna_flag: None, range: Some((0.0064053583548191895, 3.016749252194639)), range_raw: Some("DEG2RAD(0.367), DEG2RAD(172.847)"), soft_range: None, step: None, precision: None, default_value: Some("0.6911504f"), update: Some("rna_Camera_update"), funcs: Some("\"rna_Camera_angle_get\", \"rna_Camera_angle_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(DEG2RAD(0.367), DEG2RAD(172.847))", "animatable(false)", "label(\"Field of View\")", "description(\"Camera lens field of view\")", "funcs(\"rna_Camera_angle_get\", \"rna_Camera_angle_set\")", "default_value(0.6911504f)", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "clip_start", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Clip Start"), description: Some("Camera near clipping distance"), sdna: None, sdna_flag: None, range: Some((1e-06, 3.4028235e+38)), range_raw: Some("1e-6f, FLT_MAX"), soft_range: Some((0.001, 3.4028235e+38)), step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(1e-6f, FLT_MAX)", "soft_range(0.001f, FLT_MAX)", "label(\"Clip Start\")", "description(\"Camera near clipping distance\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "clip_end", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Clip End"), description: Some("Camera far clipping distance"), sdna: None, sdna_flag: None, range: Some((1e-06, 3.4028235e+38)), range_raw: Some("1e-6f, FLT_MAX"), soft_range: Some((0.001, 3.4028235e+38)), step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(1e-6f, FLT_MAX)", "soft_range(0.001f, FLT_MAX)", "label(\"Clip End\")", "description(\"Camera far clipping distance\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "lens", kind: "float", subtype: Some("PROP_DISTANCE_CAMERA"), label: Some("Focal Length"), description: Some("Perspective Camera focal length value in millimeters"), sdna: Some("lens"), sdna_flag: None, range: Some((1.0, 3.4028235e+38)), range_raw: Some("1.0f, FLT_MAX"), soft_range: Some((1.0, 5000.0)), step: Some(100.0), precision: Some(4), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"lens\")", "range(1.0f, FLT_MAX)", "soft_range(1.0f, 5000.0f)", "step(100)", "precision(4)", "label(\"Focal Length\")", "description(\"Perspective Camera focal length value in millimeters\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "sensor_width", kind: "float", subtype: Some("PROP_DISTANCE_CAMERA"), label: Some("Sensor Width"), description: Some("Horizontal size of the image sensor area in millimeters"), sdna: Some("sensor_x"), sdna_flag: None, range: Some((1.0, 3.4028235e+38)), range_raw: Some("1.0f, FLT_MAX"), soft_range: Some((1.0, 100.0)), step: Some(100.0), precision: Some(4), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"sensor_x\")", "range(1.0f, FLT_MAX)", "soft_range(1.0f, 100.0f)", "step(100)", "precision(4)", "label(\"Sensor Width\")", "description(\"Horizontal size of the image sensor area in millimeters\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "sensor_height", kind: "float", subtype: Some("PROP_DISTANCE_CAMERA"), label: Some("Sensor Height"), description: Some("Vertical size of the image sensor area in millimeters"), sdna: Some("sensor_y"), sdna_flag: None, range: Some((1.0, 3.4028235e+38)), range_raw: Some("1.0f, FLT_MAX"), soft_range: Some((1.0, 100.0)), step: Some(100.0), precision: Some(4), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"sensor_y\")", "range(1.0f, FLT_MAX)", "soft_range(1.0f, 100.0f)", "step(100)", "precision(4)", "label(\"Sensor Height\")", "description(\"Vertical size of the image sensor area in millimeters\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "ortho_scale", kind: "float", subtype: None, label: Some("Orthographic Scale"), description: Some("Orthographic Camera scale (similar to zoom)"), sdna: Some("ortho_scale"), sdna_flag: None, range: Some((1.17549435e-38, 3.4028235e+38)), range_raw: Some("FLT_MIN, FLT_MAX"), soft_range: Some((0.001, 10000.0)), step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"ortho_scale\")", "range(FLT_MIN, FLT_MAX)", "soft_range(0.001f, 10000.0f)", "label(\"Orthographic Scale\")", "description(\"Orthographic Camera scale (similar to zoom)\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "display_size", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Display Size"), description: Some("Apparent size of the Camera object in the 3D View"), sdna: Some("drawsize"), sdna_flag: None, range: Some((0.01, 1000.0)), range_raw: Some("0.01f, 1000.0f"), soft_range: Some((0.01, 100.0)), step: Some(1.0), precision: Some(2), default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"drawsize\")", "range(0.01f, 1000.0f)", "soft_range(0.01, 100)", "step(1)", "precision(2)", "label(\"Display Size\")", "description(\"Apparent size of the Camera object in the 3D View\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "shift_x", kind: "float", subtype: None, label: Some("Shift X"), description: Some("Camera horizontal shift"), sdna: Some("shiftx"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-2.0, 2.0)), step: Some(1.0), precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shiftx\")", "soft_range(-2.0, 2.0)", "step(1)", "label(\"Shift X\")", "description(\"Camera horizontal shift\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "shift_y", kind: "float", subtype: None, label: Some("Shift Y"), description: Some("Camera vertical shift"), sdna: Some("shifty"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-2.0, 2.0)), step: Some(1.0), precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shifty\")", "soft_range(-2.0, 2.0)", "step(1)", "label(\"Shift Y\")", "description(\"Camera vertical shift\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "stereo", kind: "pointer", subtype: None, label: Some("Stereo"), description: None, sdna: Some("stereo"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CameraStereoData"), lib_overridable: Some(true), extra: &["never_null()", "sdna(\"stereo\")", "struct_type(\"CameraStereoData\")", "label(\"Stereo\")"] },
            PropDef { identifier: "show_limits", kind: "bool", subtype: None, label: Some("Show Limits"), description: Some("Display the clipping range and focus point on the camera"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOWLIMITS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOWLIMITS)", "label(\"Show Limits\")", "description(\"Display the clipping range and focus point on the camera\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_mist", kind: "bool", subtype: None, label: Some("Show Mist"), description: Some("Display a line from the Camera to indicate the mist area"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOWMIST"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOWMIST)", "label(\"Show Mist\")", "description(\"Display a line from the Camera to indicate the mist area\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_passepartout", kind: "bool", subtype: None, label: Some("Show Passepartout"), description: Some("Show a darkened overlay outside the image area in Camera view"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOWPASSEPARTOUT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOWPASSEPARTOUT)", "label(\"Show Passepartout\")", "description(\"Show a darkened overlay outside the image area in Camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_safe_areas", kind: "bool", subtype: None, label: Some("Show Safe Areas"), description: Some("Show TV title safe and action safe areas in Camera view"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOW_SAFE_MARGINS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOW_SAFE_MARGINS)", "label(\"Show Safe Areas\")", "description(\"Show TV title safe and action safe areas in Camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_safe_center", kind: "bool", subtype: None, label: Some("Show Center-Cut Safe Areas"), description: Some("Show safe areas to fit content in a different aspect ratio"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOW_SAFE_CENTER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOW_SAFE_CENTER)", "label(\"Show Center-Cut Safe Areas\")", "description(\"Show safe areas to fit content in a different aspect ratio\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_name", kind: "bool", subtype: None, label: Some("Show Name"), description: Some("Show the active Camera's name in Camera view"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOWNAME"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOWNAME)", "label(\"Show Name\")", "description(\"Show the active Camera's name in Camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_sensor", kind: "bool", subtype: None, label: Some("Show Sensor Size"), description: Some("Show sensor size (film gate) in Camera view"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOWSENSOR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOWSENSOR)", "label(\"Show Sensor Size\")", "description(\"Show sensor size (film gate) in Camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_background_images", kind: "bool", subtype: None, label: Some("Display Background Images"), description: Some("Display reference images behind objects in the 3D View"), sdna: Some("flag"), sdna_flag: Some("CAM_SHOW_BG_IMAGE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", CAM_SHOW_BG_IMAGE)", "label(\"Display Background Images\")", "description(\"Display reference images behind objects in the 3D View\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "lens_unit", kind: "enum", subtype: None, label: Some("Lens Unit"), description: Some("Unit to edit lens in for the user interface"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: Some("prop_lens_unit_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitflag(\"flag\")", "items(prop_lens_unit_items)", "label(\"Lens Unit\")", "description(\"Unit to edit lens in for the user interface\")"] },
            PropDef { identifier: "composition_guide_color", kind: "float_array", subtype: Some("4"), label: Some("Composition Guide Color"), description: Some("Color and alpha for compositional guide overlays"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_COLOR)", "label(\"Composition Guide Color\")", "description(\"Color and alpha for compositional guide overlays\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_center", kind: "bool", subtype: None, label: Some("Center"), description: Some("Display center composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_CENTER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_CENTER)", "label(\"Center\")", "description(\"Display center composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_center_diagonal", kind: "bool", subtype: None, label: Some("Center Diagonal"), description: Some("Display diagonal center composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_CENTER_DIAG"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_CENTER_DIAG)", "label(\"Center Diagonal\")", "description(\"Display diagonal center composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_thirds", kind: "bool", subtype: None, label: Some("Thirds"), description: Some("Display rule of thirds composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_THIRDS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_THIRDS)", "label(\"Thirds\")", "description(\"Display rule of thirds composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_golden", kind: "bool", subtype: None, label: Some("Golden Ratio"), description: Some("Display golden ratio composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_GOLDEN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_GOLDEN)", "label(\"Golden Ratio\")", "description(\"Display golden ratio composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_golden_tria_a", kind: "bool", subtype: None, label: Some("Golden Triangle A"), description: Some("Display golden triangle A composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_GOLDEN_TRI_A"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_GOLDEN_TRI_A)", "label(\"Golden Triangle A\")", "description(\"Display golden triangle A composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_golden_tria_b", kind: "bool", subtype: None, label: Some("Golden Triangle B"), description: Some("Display golden triangle B composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_GOLDEN_TRI_B"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_GOLDEN_TRI_B)", "label(\"Golden Triangle B\")", "description(\"Display golden triangle B composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_harmony_tri_a", kind: "bool", subtype: None, label: Some("Harmonious Triangle A"), description: Some("Display harmony A composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_HARMONY_TRI_A"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_HARMONY_TRI_A)", "label(\"Harmonious Triangle A\")", "description(\"Display harmony A composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "show_composition_harmony_tri_b", kind: "bool", subtype: None, label: Some("Harmonious Triangle B"), description: Some("Display harmony B composition guide inside the camera view"), sdna: Some("composition_guide_flags"), sdna_flag: Some("COMPOSITION_GUIDES_HARMONY_TRI_B"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"composition_guide_flags\", COMPOSITION_GUIDES_HARMONY_TRI_B)", "label(\"Harmonious Triangle B\")", "description(\"Display harmony B composition guide inside the camera view\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
            PropDef { identifier: "panorama_type", kind: "enum", subtype: None, label: Some("Panorama Type"), description: Some("Distortion to use for the calculation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: Some("panorama_type_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(panorama_type_items)", "label(\"Panorama Type\")", "description(\"Distortion to use for the calculation\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_fov", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Field of View"), description: Some("Field of view for the fisheye lens"), sdna: None, sdna_flag: None, range: Some((0.1745, 31.41592653589793)), range_raw: Some("0.1745, 10.0 * M_PI"), soft_range: Some((0.1745, 6.283185307179586)), step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.1745, 10.0 * M_PI)", "soft_range(0.1745, 2.0 * M_PI)", "step(3)", "precision(2)", "label(\"Field of View\")", "description(\"Field of view for the fisheye lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_lens", kind: "float", subtype: None, label: Some("Fisheye Lens"), description: Some("Lens focal length (mm)"), sdna: None, sdna_flag: None, range: Some((0.01, 100.0)), range_raw: Some("0.01, 100.0"), soft_range: Some((0.01, 15.0)), step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.01, 100.0)", "soft_range(0.01, 15.0)", "step(3)", "precision(2)", "label(\"Fisheye Lens\")", "description(\"Lens focal length (mm)\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "latitude_min", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Min Latitude"), description: Some("Minimum latitude (vertical angle) for the equirectangular lens"), sdna: None, sdna_flag: None, range: Some((-1.5707963267948966, 1.5707963267948966)), range_raw: Some("-0.5 * M_PI, 0.5 * M_PI"), soft_range: None, step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(-0.5 * M_PI, 0.5 * M_PI)", "step(3)", "precision(2)", "label(\"Min Latitude\")", "description(\"Minimum latitude (vertical angle) for the equirectangular lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "latitude_max", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Max Latitude"), description: Some("Maximum latitude (vertical angle) for the equirectangular lens"), sdna: None, sdna_flag: None, range: Some((-1.5707963267948966, 1.5707963267948966)), range_raw: Some("-0.5 * M_PI, 0.5 * M_PI"), soft_range: None, step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(-0.5 * M_PI, 0.5 * M_PI)", "step(3)", "precision(2)", "label(\"Max Latitude\")", "description(\"Maximum latitude (vertical angle) for the equirectangular lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "longitude_min", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Min Longitude"), description: Some("Minimum longitude (horizontal angle) for the equirectangular lens"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.141592653589793, 3.141592653589793)), step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-M_PI, M_PI)", "step(3)", "precision(2)", "label(\"Min Longitude\")", "description(\"Minimum longitude (horizontal angle) for the equirectangular lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "longitude_max", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Max Longitude"), description: Some("Maximum longitude (horizontal angle) for the equirectangular lens"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.141592653589793, 3.141592653589793)), step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-M_PI, M_PI)", "step(3)", "precision(2)", "label(\"Max Longitude\")", "description(\"Maximum longitude (horizontal angle) for the equirectangular lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_polynomial_k0", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Fisheye Polynomial K0"), description: Some("Coefficient K0 of the lens polynomial"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(6), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-FLT_MAX, FLT_MAX)", "step(0.1)", "precision(6)", "label(\"Fisheye Polynomial K0\")", "description(\"Coefficient K0 of the lens polynomial\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_polynomial_k1", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Fisheye Polynomial K1"), description: Some("Coefficient K1 of the lens polynomial"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(6), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-FLT_MAX, FLT_MAX)", "step(0.1)", "precision(6)", "label(\"Fisheye Polynomial K1\")", "description(\"Coefficient K1 of the lens polynomial\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_polynomial_k2", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Fisheye Polynomial K2"), description: Some("Coefficient K2 of the lens polynomial"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(6), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-FLT_MAX, FLT_MAX)", "step(0.1)", "precision(6)", "label(\"Fisheye Polynomial K2\")", "description(\"Coefficient K2 of the lens polynomial\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_polynomial_k3", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Fisheye Polynomial K3"), description: Some("Coefficient K3 of the lens polynomial"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(6), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-FLT_MAX, FLT_MAX)", "step(0.1)", "precision(6)", "label(\"Fisheye Polynomial K3\")", "description(\"Coefficient K3 of the lens polynomial\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "fisheye_polynomial_k4", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Fisheye Polynomial K4"), description: Some("Coefficient K4 of the lens polynomial"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(6), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-FLT_MAX, FLT_MAX)", "step(0.1)", "precision(6)", "label(\"Fisheye Polynomial K4\")", "description(\"Coefficient K4 of the lens polynomial\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "central_cylindrical_range_u_min", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Min Longitude"), description: Some("Minimum Longitude value for the central cylindrical lens"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.141592653589793, 3.141592653589793)), step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-M_PI, M_PI)", "step(3)", "precision(2)", "label(\"Min Longitude\")", "description(\"Minimum Longitude value for the central cylindrical lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "central_cylindrical_range_u_max", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Max Longitude"), description: Some("Maximum Longitude value for the central cylindrical lens"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.141592653589793, 3.141592653589793)), step: Some(3.0), precision: Some(2), default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-M_PI, M_PI)", "step(3)", "precision(2)", "label(\"Max Longitude\")", "description(\"Maximum Longitude value for the central cylindrical lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "central_cylindrical_range_v_min", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Min Height"), description: Some("Minimum Height value for the central cylindrical lens"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-10.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-10.0f, 10.0f)", "step(0.1f)", "label(\"Min Height\")", "description(\"Minimum Height value for the central cylindrical lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "central_cylindrical_range_v_max", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Max Height"), description: Some("Maximum Height value for the central cylindrical lens"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-10.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["soft_range(-10.0f, 10.0f)", "step(0.1f)", "label(\"Max Height\")", "description(\"Maximum Height value for the central cylindrical lens\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "central_cylindrical_radius", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Cylinder Radius"), description: Some("Radius of the virtual cylinder"), sdna: None, sdna_flag: None, range: Some((1e-05, 3.4028235e+38)), range_raw: Some("0.00001f, FLT_MAX"), soft_range: Some((1e-05, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.00001f, FLT_MAX)", "soft_range(0.00001f, 10.0f)", "step(0.1f)", "label(\"Cylinder Radius\")", "description(\"Radius of the virtual cylinder\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "custom_filepath", kind: "string", subtype: Some("PROP_FILEPATH"), label: Some("Custom File Path"), description: Some("Path to the shader defining the custom camera"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_custom_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Custom File Path\")", "description(\"Path to the shader defining the custom camera\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_custom_update\")"] },
            PropDef { identifier: "custom_shader", kind: "pointer", subtype: None, label: Some("Custom Shader"), description: Some("Shader defining the custom camera"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_custom_update"), funcs: None, items: None, struct_type: Some("Text"), lib_overridable: Some(true), extra: &["struct_type(\"Text\")", "editable()", "id_refcount()", "label(\"Custom Shader\")", "description(\"Shader defining the custom camera\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_custom_update\")"] },
            PropDef { identifier: "custom_mode", kind: "enum", subtype: None, label: Some("Custom shader source"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: Some("nullptr, \"rna_Camera_custom_mode_set\""), items: Some("custom_mode_items"), struct_type: None, lib_overridable: Some(true), extra: &["funcs(nullptr, \"rna_Camera_custom_mode_set\")", "items(custom_mode_items)", "label(\"Custom shader source\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "custom_bytecode", kind: "string", subtype: None, label: Some("Custom Bytecode"), description: Some("Compiled bytecode of the custom shader"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: Some("\"rna_Camera_custom_bytecode_get\", \"rna_Camera_custom_bytecode_length\", \"rna_Camera_custom_bytecode_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_Camera_custom_bytecode_get\", \"rna_Camera_custom_bytecode_length\", \"rna_Camera_custom_bytecode_set\")", "label(\"Custom Bytecode\")", "description(\"Compiled bytecode of the custom shader\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "custom_bytecode_hash", kind: "string", subtype: None, label: Some("Custom Bytecode Hash"), description: Some("Hash of the compiled bytecode of the custom shader, for quick equality checking"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Camera_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Custom Bytecode Hash\")", "description(\"Hash of the compiled bytecode of the custom shader, for quick equality checking\")", "update(NC_OBJECT | ND_DRAW, \"rna_Camera_update\")"] },
            PropDef { identifier: "dof", kind: "pointer", subtype: None, label: Some("Depth Of Field"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: Some("CameraDOFSettings"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"CameraDOFSettings\")", "label(\"Depth Of Field\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "background_images", kind: "collection", subtype: None, label: Some("Background Images"), description: Some("List of background images"), sdna: Some("bg_images"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_CAMERA | ND_DRAW_RENDER_VIEWPORT"), funcs: None, items: None, struct_type: Some("CameraBackgroundImage"), lib_overridable: Some(true), extra: &["sdna(\"bg_images\")", "struct_type(\"CameraBackgroundImage\")", "label(\"Background Images\")", "description(\"List of background images\")", "override_library_insertion()", "override_no_prop_name()", "override_funcs(nullptr, nullptr, \"rna_Camera_background_images_override_apply\")", "update(NC_CAMERA | ND_DRAW_RENDER_VIEWPORT)"] },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Hand-written accessor logic over local stand-ins for the camera DNA.
// Depsgraph tagging, notifiers, render-engine custom-camera hooks and
// library-override insertion need host systems; those are represented
// as returned effects / pure list operations (see STATUS).
// ---------------------------------------------------------------------------

pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
pub const CAM_PANO: i32 = 2;
pub const CAM_CUSTOM: i32 = 3;
pub const CAM_CUSTOM_SHADER_INTERNAL: i32 = 0;
pub const CAM_CUSTOM_SHADER_EXTERNAL: i32 = 1;
pub const CAMERA_SENSOR_FIT_AUTO: i32 = 0;
pub const CAMERA_SENSOR_FIT_HOR: i32 = 1;
pub const CAMERA_SENSOR_FIT_VERT: i32 = 2;

/// What an update callback asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraUpdate {
    /// Tag the camera ID (no recalc flags).
    TagId,
    /// Tag relations for rebuild, then tag the ID.
    TagRelationsAndId,
    /// Let the render engine refresh its custom camera, then tag.
    CustomEngineThenTag,
    /// Invalidate sequencer strips and post a sequencer notifier.
    DofSequencer,
    /// Post a camera draw notifier (background image edits).
    BackgroundImageDraw,
}

/// Focal length (mm) to field of view (radians) for a sensor size.
pub fn focallength_to_fov(focal_length: f32, sensor: f32) -> f32 {
    2.0 * ((sensor / 2.0) / focal_length).atan()
}

/// Field of view (radians) to focal length (mm) for a sensor size.
pub fn fov_to_focallength(hfov: f32, sensor: f32) -> f32 {
    (sensor / 2.0) / (hfov * 0.5).tan()
}

/// Sensor dimension the fit mode locks to (AUTO locks to x here).
pub fn sensor_size(sensor_fit: i32, sensor_x: f32, sensor_y: f32) -> f32 {
    if sensor_fit == CAMERA_SENSOR_FIT_VERT {
        sensor_y
    } else {
        sensor_x
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CameraBackgroundImage {
    pub source: i32,
    pub image_name: Option<String>,
    pub clip_name: Option<String>,
    pub flag: i32,
    pub alpha: f32,
    pub depth: i32,
    pub display_aspect: [f32; 2],
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
    pub use_flip_x: bool,
    pub use_flip_y: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CameraDofSettings {
    pub focus_distance: f32,
    pub aperture_fstop: f32,
    pub aperture_blades: i32,
    pub aperture_rotation: f32,
    pub aperture_ratio: f32,
}

impl CameraDofSettings {
    /// `rna_CameraDOFSettings_aperture_blades_set`: 1 and 2 are not
    /// usable blade counts, so they toggle between 0 (round) and 3.
    pub fn set_aperture_blades(&mut self, value: i32) {
        if value == 1 || value == 2 {
            self.aperture_blades = if self.aperture_blades == 0 { 3 } else { 0 };
        } else {
            self.aperture_blades = value;
        }
    }

    /// RNA path of the DOF settings on a camera owner.
    pub fn rna_path(owner_is_camera: bool) -> &'static str {
        if owner_is_camera {
            "dof"
        } else {
            ""
        }
    }
}

/// Stand-in for the `Camera` ID data-block (fields the accessors touch).
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub name: String,
    pub cam_type: i32,
    pub lens: f32,
    pub sensor_fit: i32,
    pub sensor_x: f32,
    pub sensor_y: f32,
    pub custom_mode: i32,
    pub custom_filepath: String,
    /// Name/filepath of the assigned shader text data-block, if any.
    pub custom_shader_text: Option<(String, Option<String>)>,
    pub custom_bytecode: Option<String>,
    pub custom_bytecode_hash: String,
    pub bg_images: Vec<CameraBackgroundImage>,
    pub dof: CameraDofSettings,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            name: String::new(),
            cam_type: CAM_PERSP,
            lens: 50.0,
            sensor_fit: CAMERA_SENSOR_FIT_AUTO,
            sensor_x: 36.0,
            sensor_y: 24.0,
            custom_mode: CAM_CUSTOM_SHADER_INTERNAL,
            custom_filepath: String::new(),
            custom_shader_text: None,
            custom_bytecode: None,
            custom_bytecode_hash: String::new(),
            bg_images: Vec::new(),
            dof: CameraDofSettings::default(),
        }
    }
}

impl Camera {
    /// `rna_Camera_angle_get`: FOV across the fitted sensor dimension.
    pub fn angle(&self) -> f32 {
        focallength_to_fov(self.lens, sensor_size(self.sensor_fit, self.sensor_x, self.sensor_y))
    }
    pub fn set_angle(&mut self, value: f32) {
        self.lens = fov_to_focallength(value, sensor_size(self.sensor_fit, self.sensor_x, self.sensor_y));
    }
    pub fn angle_x(&self) -> f32 {
        focallength_to_fov(self.lens, self.sensor_x)
    }
    pub fn set_angle_x(&mut self, value: f32) {
        self.lens = fov_to_focallength(value, self.sensor_x);
    }
    pub fn angle_y(&self) -> f32 {
        focallength_to_fov(self.lens, self.sensor_y)
    }
    pub fn set_angle_y(&mut self, value: f32) {
        self.lens = fov_to_focallength(value, self.sensor_y);
    }

    pub fn update_effect() -> CameraUpdate {
        CameraUpdate::TagId
    }
    pub fn dependency_update_effect() -> CameraUpdate {
        CameraUpdate::TagRelationsAndId
    }
    pub fn custom_update_effect() -> CameraUpdate {
        CameraUpdate::CustomEngineThenTag
    }
    pub fn dof_update_effect() -> CameraUpdate {
        CameraUpdate::DofSequencer
    }

    /// `rna_Camera_custom_mode_set`: switching mode clears the file
    /// path and any compiled bytecode; switching to external mode
    /// first adopts the shader text's filepath (the blend-relative
    /// path conversion itself needs the host file system layer).
    /// Returns the dropped shader text name, if one was released.
    pub fn set_custom_mode(&mut self, value: i32) -> Option<String> {
        if self.custom_mode == value {
            return None;
        }
        self.custom_mode = value;
        self.custom_filepath.clear();
        let mut dropped = None;
        if let Some((text_name, text_filepath)) = self.custom_shader_text.take() {
            if value == CAM_CUSTOM_SHADER_EXTERNAL {
                if let Some(path) = text_filepath {
                    self.custom_filepath = path;
                }
            }
            dropped = Some(text_name);
        }
        self.custom_bytecode = None;
        self.custom_bytecode_hash.clear();
        dropped
    }

    /// `rna_Camera_custom_bytecode_get` / `_length` / `_set`:
    /// empty input clears the stored bytecode.
    pub fn custom_bytecode(&self) -> &str {
        self.custom_bytecode.as_deref().unwrap_or("")
    }
    pub fn custom_bytecode_length(&self) -> usize {
        self.custom_bytecode().len()
    }
    pub fn set_custom_bytecode(&mut self, value: &str) {
        self.custom_bytecode = if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        };
    }

    /// `background_images.new()`: append a fresh background image.
    pub fn background_images_new(&mut self) -> (usize, CameraUpdate) {
        self.bg_images.push(CameraBackgroundImage {
            alpha: 0.5,
            scale: 1.0,
            ..Default::default()
        });
        (self.bg_images.len() - 1, CameraUpdate::BackgroundImageDraw)
    }

    /// `background_images.remove()`: unknown entries report an error
    /// (upstream still attempts the removal and invalidates the
    /// pointer; with no matching entry nothing is removed).
    pub fn background_images_remove(&mut self, index: Option<usize>) -> Result<CameraUpdate, String> {
        match index {
            Some(i) if i < self.bg_images.len() => {
                self.bg_images.remove(i);
                Ok(CameraUpdate::BackgroundImageDraw)
            }
            _ => Err("Background image cannot be removed".to_string()),
        }
    }

    pub fn background_images_clear(&mut self) -> CameraUpdate {
        self.bg_images.clear();
        CameraUpdate::BackgroundImageDraw
    }

    /// RNA path of a background image, e.g. `background_images[2]`.
    pub fn background_image_path(&self, index: usize) -> Option<String> {
        if index < self.bg_images.len() {
            Some(format!("background_images[{index}]"))
        } else {
            None
        }
    }

    /// RNA path of an image/clip user inside a background image.
    pub fn background_image_user_path(&self, index: usize, clip_user: bool) -> Option<String> {
        if index < self.bg_images.len() {
            Some(format!(
                "background_images[{index}].{}",
                if clip_user { "clip_user" } else { "image_user" }
            ))
        } else {
            None
        }
    }

    /// Library-override insert-after for background images: copy the
    /// source entry in after the anchor index (head when no anchor).
    /// Returns false when the source entry does not exist.
    pub fn background_images_override_insert(
        &mut self,
        source: &Camera,
        source_index: usize,
        anchor_index: Option<usize>,
    ) -> bool {
        let Some(entry) = source.bg_images.get(source_index) else {
            return false;
        };
        let entry = entry.clone();
        let at = match anchor_index {
            Some(anchor) if anchor < self.bg_images.len() => anchor + 1,
            _ => 0,
        };
        self.bg_images.insert(at, entry);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_roundtrips_through_lens() {
        let mut cam = Camera::default();
        let angle = cam.angle();
        assert!((angle - 2.0 * (18.0f32 / 50.0).atan()).abs() < 1e-6);
        cam.set_angle_x(cam.angle_x());
        assert!((cam.lens - 50.0).abs() < 1e-3);
        cam.set_angle_y(1.0);
        assert!((cam.angle_y() - 1.0).abs() < 1e-5);
        // Vertical fit makes `angle` track sensor_y.
        cam.sensor_fit = CAMERA_SENSOR_FIT_VERT;
        assert!((cam.angle() - cam.angle_y()).abs() < 1e-6);
    }

    #[test]
    fn custom_mode_switch_clears_bytecode_and_adopts_filepath() {
        let mut cam = Camera {
            custom_shader_text: Some(("shader.osl".into(), Some("//shader.osl".into()))),
            custom_bytecode: Some("BC".into()),
            custom_bytecode_hash: "abc".into(),
            ..Default::default()
        };
        // Same mode: no-op.
        assert_eq!(cam.set_custom_mode(CAM_CUSTOM_SHADER_INTERNAL), None);
        assert_eq!(cam.custom_bytecode(), "BC");
        let dropped = cam.set_custom_mode(CAM_CUSTOM_SHADER_EXTERNAL);
        assert_eq!(dropped.as_deref(), Some("shader.osl"));
        assert_eq!(cam.custom_filepath, "//shader.osl");
        assert_eq!(cam.custom_bytecode_length(), 0);
        assert!(cam.custom_bytecode_hash.is_empty());
        cam.set_custom_bytecode("xyz");
        assert_eq!(cam.custom_bytecode_length(), 3);
        cam.set_custom_bytecode("");
        assert_eq!(cam.custom_bytecode(), "");
    }

    #[test]
    fn aperture_blades_one_and_two_toggle() {
        let mut dof = CameraDofSettings::default();
        dof.set_aperture_blades(1);
        assert_eq!(dof.aperture_blades, 3);
        dof.set_aperture_blades(2);
        assert_eq!(dof.aperture_blades, 0);
        dof.set_aperture_blades(6);
        assert_eq!(dof.aperture_blades, 6);
        assert_eq!(CameraDofSettings::rna_path(true), "dof");
    }

    #[test]
    fn background_images_lifecycle_and_paths() {
        let mut cam = Camera::default();
        let (i, _) = cam.background_images_new();
        cam.background_images_new();
        assert_eq!(cam.background_image_path(i).as_deref(), Some("background_images[0]"));
        assert_eq!(
            cam.background_image_user_path(1, true).as_deref(),
            Some("background_images[1].clip_user")
        );
        assert!(cam.background_images_remove(None).is_err());
        assert!(cam.background_images_remove(Some(0)).is_ok());
        assert_eq!(cam.bg_images.len(), 1);
        cam.background_images_clear();
        assert!(cam.bg_images.is_empty());
    }

    #[test]
    fn override_insert_after_anchor_and_head() {
        let mut src = Camera::default();
        src.background_images_new();
        src.bg_images[0].alpha = 0.25;
        let mut dst = Camera::default();
        dst.background_images_new();
        assert!(dst.background_images_override_insert(&src, 0, None));
        assert_eq!(dst.bg_images[0].alpha, 0.25);
        assert!(!dst.background_images_override_insert(&src, 9, None));
    }

    #[test]
    fn definitions_and_enums() {
        let cam = find_struct("Camera").unwrap();
        assert_eq!(cam.parent, Some("ID"));
        assert!(cam.property("angle").is_some());
        let bg = find_struct("CameraBackgroundImages").unwrap();
        assert!(bg.function("new").is_some());
        assert!(bg.function("remove").is_some());
        assert!(bg.function("clear").is_some());
        assert_eq!(enum_by_identifier(PROP_TYPE_ITEMS, "ORTHO").unwrap().value, CAM_ORTHO);
        assert_eq!(enum_by_identifier(BGPIC_DISPLAY_DEPTH_ITEMS, "FRONT").unwrap().value, 1 << 4);
    }
}
