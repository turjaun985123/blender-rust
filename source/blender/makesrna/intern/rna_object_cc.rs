// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_object.cc";
pub const ORIGINAL_LINES: u32 = 4005;
pub const STATUS: &str = "written-partial: all 11 structs (visibility helper inlined into Object; animdata/animviz/motionpath common blocks recorded as external_common), 24 enum tables, matrix basis/local/world get-set with decomposition, rotation-mode conversion (quat/euler all orders/axis-angle), dimensions, bound-box corners, transform-lock editability, data assignment rules and type mapping, parent/type/bone and instance-collection logic with item filters, vertex-group active/name/weight operations, material-slot link/name/active logic, constraint/modifier/shader-fx list operations, mesh symmetry, light-group/linking slots and override-apply helpers ported; omissions: editor parent_set parent-inverse recomputation and collection cycle search (inputs), evaluated depsgraph data (matrix_world/bound_box are stored inputs), edit-mode mesh/curve/lattice reload on shape-key update, ID user-count and material-length synchronisation, pose rebuild, depsgraph tagging/notifiers (returned as ObjectUpdate effects), RNA runtime registration and Python binding";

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
    /// Update callback / notifier expression, when registered.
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


/// Enum item table `rna_enum_object_mode_items` (14 items).
pub const RNA_ENUM_OBJECT_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_MODE_OBJECT", identifier: "OBJECT", icon: "ICON_OBJECT_DATAMODE", name: "Object Mode", description: "" },
    EnumItem { value: 1, value_expr: "OB_MODE_EDIT", identifier: "EDIT", icon: "ICON_EDITMODE_HLT", name: "Edit Mode", description: "" },
    EnumItem { value: 64, value_expr: "OB_MODE_POSE", identifier: "POSE", icon: "ICON_POSE_HLT", name: "Pose Mode", description: "" },
    EnumItem { value: 2, value_expr: "OB_MODE_SCULPT", identifier: "SCULPT", icon: "ICON_SCULPTMODE_HLT", name: "Sculpt Mode", description: "" },
    EnumItem { value: 4, value_expr: "OB_MODE_VERTEX_PAINT", identifier: "VERTEX_PAINT", icon: "ICON_VPAINT_HLT", name: "Vertex Paint", description: "" },
    EnumItem { value: 8, value_expr: "OB_MODE_WEIGHT_PAINT", identifier: "WEIGHT_PAINT", icon: "ICON_WPAINT_HLT", name: "Weight Paint", description: "" },
    EnumItem { value: 16, value_expr: "OB_MODE_TEXTURE_PAINT", identifier: "TEXTURE_PAINT", icon: "ICON_TPAINT_HLT", name: "Texture Paint", description: "" },
    EnumItem { value: 32, value_expr: "OB_MODE_PARTICLE_EDIT", identifier: "PARTICLE_EDIT", icon: "ICON_PARTICLEMODE", name: "Particle Edit", description: "" },
    EnumItem { value: 128, value_expr: "OB_MODE_EDIT_GPENCIL_LEGACY", identifier: "EDIT_GPENCIL", icon: "ICON_EDITMODE_HLT", name: "Edit Mode", description: "Edit Grease Pencil Strokes" },
    EnumItem { value: 512, value_expr: "OB_MODE_SCULPT_GREASE_PENCIL", identifier: "SCULPT_GREASE_PENCIL", icon: "ICON_SCULPTMODE_HLT", name: "Sculpt Mode", description: "Sculpt Grease Pencil Strokes" },
    EnumItem { value: 256, value_expr: "OB_MODE_PAINT_GREASE_PENCIL", identifier: "PAINT_GREASE_PENCIL", icon: "ICON_GREASEPENCIL", name: "Draw Mode", description: "Paint Grease Pencil Strokes" },
    EnumItem { value: 1024, value_expr: "OB_MODE_WEIGHT_GREASE_PENCIL", identifier: "WEIGHT_GREASE_PENCIL", icon: "ICON_WPAINT_HLT", name: "Weight Paint", description: "Grease Pencil Weight Paint Strokes" },
    EnumItem { value: 2048, value_expr: "OB_MODE_VERTEX_GREASE_PENCIL", identifier: "VERTEX_GREASE_PENCIL", icon: "ICON_VPAINT_HLT", name: "Vertex Paint", description: "Grease Pencil Vertex Paint Strokes" },
    EnumItem { value: 4096, value_expr: "OB_MODE_SCULPT_CURVES", identifier: "SCULPT_CURVES", icon: "ICON_SCULPTMODE_HLT", name: "Sculpt Mode", description: "" },
];

/// Enum item table `rna_enum_workspace_object_mode_items` (13 items).
pub const RNA_ENUM_WORKSPACE_OBJECT_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_MODE_OBJECT", identifier: "OBJECT", icon: "ICON_OBJECT_DATAMODE", name: "Object Mode", description: "" },
    EnumItem { value: 1, value_expr: "OB_MODE_EDIT", identifier: "EDIT", icon: "ICON_EDITMODE_HLT", name: "Edit Mode", description: "" },
    EnumItem { value: 64, value_expr: "OB_MODE_POSE", identifier: "POSE", icon: "ICON_POSE_HLT", name: "Pose Mode", description: "" },
    EnumItem { value: 2, value_expr: "OB_MODE_SCULPT", identifier: "SCULPT", icon: "ICON_SCULPTMODE_HLT", name: "Sculpt Mode", description: "" },
    EnumItem { value: 4, value_expr: "OB_MODE_VERTEX_PAINT", identifier: "VERTEX_PAINT", icon: "ICON_VPAINT_HLT", name: "Vertex Paint", description: "" },
    EnumItem { value: 8, value_expr: "OB_MODE_WEIGHT_PAINT", identifier: "WEIGHT_PAINT", icon: "ICON_WPAINT_HLT", name: "Weight Paint", description: "" },
    EnumItem { value: 16, value_expr: "OB_MODE_TEXTURE_PAINT", identifier: "TEXTURE_PAINT", icon: "ICON_TPAINT_HLT", name: "Texture Paint", description: "" },
    EnumItem { value: 32, value_expr: "OB_MODE_PARTICLE_EDIT", identifier: "PARTICLE_EDIT", icon: "ICON_PARTICLEMODE", name: "Particle Edit", description: "" },
    EnumItem { value: 128, value_expr: "OB_MODE_EDIT_GPENCIL_LEGACY", identifier: "EDIT_GPENCIL", icon: "ICON_EDITMODE_HLT", name: "Grease Pencil Edit Mode", description: "Edit Grease Pencil Strokes" },
    EnumItem { value: 512, value_expr: "OB_MODE_SCULPT_GREASE_PENCIL", identifier: "SCULPT_GREASE_PENCIL", icon: "ICON_SCULPTMODE_HLT", name: "Grease Pencil Sculpt Mode", description: "Sculpt Grease Pencil Strokes" },
    EnumItem { value: 256, value_expr: "OB_MODE_PAINT_GREASE_PENCIL", identifier: "PAINT_GREASE_PENCIL", icon: "ICON_GREASEPENCIL", name: "Grease Pencil Draw", description: "Paint Grease Pencil Strokes" },
    EnumItem { value: 2048, value_expr: "OB_MODE_VERTEX_GREASE_PENCIL", identifier: "VERTEX_GREASE_PENCIL", icon: "ICON_VPAINT_HLT", name: "Grease Pencil Vertex Paint", description: "Grease Pencil Vertex Paint Strokes" },
    EnumItem { value: 1024, value_expr: "OB_MODE_WEIGHT_GREASE_PENCIL", identifier: "WEIGHT_GREASE_PENCIL", icon: "ICON_WPAINT_HLT", name: "Grease Pencil Weight Paint", description: "Grease Pencil Weight Paint Strokes" },
];

/// Enum item table `rna_enum_object_empty_drawtype_items` (8 items).
pub const RNA_ENUM_OBJECT_EMPTY_DRAWTYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "OB_PLAINAXES", identifier: "PLAIN_AXES", icon: "ICON_EMPTY_AXIS", name: "Plain Axes", description: "" },
    EnumItem { value: 1, value_expr: "OB_ARROWS", identifier: "ARROWS", icon: "ICON_EMPTY_ARROWS", name: "Arrows", description: "" },
    EnumItem { value: 4, value_expr: "OB_SINGLE_ARROW", identifier: "SINGLE_ARROW", icon: "ICON_EMPTY_SINGLE_ARROW", name: "Single Arrow", description: "" },
    EnumItem { value: 3, value_expr: "OB_CIRCLE", identifier: "CIRCLE", icon: "ICON_MESH_CIRCLE", name: "Circle", description: "" },
    EnumItem { value: 5, value_expr: "OB_CUBE", identifier: "CUBE", icon: "ICON_CUBE", name: "Cube", description: "" },
    EnumItem { value: 6, value_expr: "OB_EMPTY_SPHERE", identifier: "SPHERE", icon: "ICON_SPHERE", name: "Sphere", description: "" },
    EnumItem { value: 7, value_expr: "OB_EMPTY_CONE", identifier: "CONE", icon: "ICON_CONE", name: "Cone", description: "" },
    EnumItem { value: 8, value_expr: "OB_EMPTY_IMAGE", identifier: "IMAGE", icon: "ICON_FILE_IMAGE", name: "Image", description: "" },
];

/// Enum item table `rna_enum_object_empty_image_depth_items` (3 items).
pub const RNA_ENUM_OBJECT_EMPTY_IMAGE_DEPTH_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_EMPTY_IMAGE_DEPTH_DEFAULT", identifier: "DEFAULT", icon: "0", name: "Default", description: "" },
    EnumItem { value: 1, value_expr: "OB_EMPTY_IMAGE_DEPTH_FRONT", identifier: "FRONT", icon: "0", name: "Front", description: "" },
    EnumItem { value: 2, value_expr: "OB_EMPTY_IMAGE_DEPTH_BACK", identifier: "BACK", icon: "0", name: "Back", description: "" },
];

/// Enum item table `rna_enum_object_gpencil_type_items` (6 items).
pub const RNA_ENUM_OBJECT_GPENCIL_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_EMPTY", identifier: "EMPTY", icon: "ICON_EMPTY_AXIS", name: "Blank", description: "Create an empty Grease Pencil object" },
    EnumItem { value: 1, value_expr: "GP_STROKE", identifier: "STROKE", icon: "ICON_STROKE", name: "Stroke", description: "Create a simple stroke with basic colors" },
    EnumItem { value: 2, value_expr: "GP_MONKEY", identifier: "MONKEY", icon: "ICON_MONKEY", name: "Monkey", description: "Construct a Suzanne Grease Pencil object" },
    EnumItem { value: 3, value_expr: "GREASE_PENCIL_LINEART_SCENE", identifier: "LINEART_SCENE", icon: "ICON_SCENE_DATA", name: "Scene Line Art", description: "Quickly set up Line Art for the entire scene" },
    EnumItem { value: 5, value_expr: "GREASE_PENCIL_LINEART_COLLECTION", identifier: "LINEART_COLLECTION", icon: "ICON_OUTLINER_COLLECTION", name: "Collection Line Art", description: "Quickly set up Line Art for the active collection" },
    EnumItem { value: 4, value_expr: "GREASE_PENCIL_LINEART_OBJECT", identifier: "LINEART_OBJECT", icon: "ICON_OBJECT_DATA", name: "Object Line Art", description: "Quickly set up Line Art for the active object" },
];

/// Enum item table `parent_type_items` (6 items).
pub const PARENT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PAROBJECT", identifier: "OBJECT", icon: "0", name: "Object", description: "The object is parented to an object" },
    EnumItem { value: 4, value_expr: "PARSKEL", identifier: "ARMATURE", icon: "0", name: "Armature", description: "" },
    EnumItem { value: 4, value_expr: "PARSKEL", identifier: "LATTICE", icon: "0", name: "Lattice", description: "The object is parented to a lattice" },
    EnumItem { value: 5, value_expr: "PARVERT1", identifier: "VERTEX", icon: "0", name: "Vertex", description: "The object is parented to a vertex" },
    EnumItem { value: 6, value_expr: "PARVERT3", identifier: "VERTEX_3", icon: "0", name: "3 Vertices", description: "" },
    EnumItem { value: 7, value_expr: "PARBONE", identifier: "BONE", icon: "0", name: "Bone", description: "The object is parented to a bone" },
];

/// Enum item table `instance_items` (4 items).
pub const INSTANCE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 16, value_expr: "OB_DUPLIVERTS", identifier: "VERTS", icon: "0", name: "Vertices", description: "Instantiate child objects on all vertices" },
    EnumItem { value: 512, value_expr: "OB_DUPLIFACES", identifier: "FACES", icon: "0", name: "Faces", description: "Instantiate child objects on all faces" },
    EnumItem { value: 256, value_expr: "OB_DUPLICOLLECTION", identifier: "COLLECTION", icon: "0", name: "Collection", description: "Enable collection instancing" },
];

/// Enum item table `instance_items_nogroup` (3 items).
pub const INSTANCE_ITEMS_NOGROUP: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 16, value_expr: "OB_DUPLIVERTS", identifier: "VERTS", icon: "0", name: "Vertices", description: "Instantiate child objects on all vertices" },
    EnumItem { value: 512, value_expr: "OB_DUPLIFACES", identifier: "FACES", icon: "0", name: "Faces", description: "Instantiate child objects on all faces" },
];

/// Enum item table `instance_items_empty` (2 items).
pub const INSTANCE_ITEMS_EMPTY: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 256, value_expr: "OB_DUPLICOLLECTION", identifier: "COLLECTION", icon: "0", name: "Collection", description: "Enable collection instancing" },
];

/// Enum item table `instance_items_font` (2 items).
pub const INSTANCE_ITEMS_FONT: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 16, value_expr: "OB_DUPLIVERTS", identifier: "VERTS", icon: "0", name: "Vertices", description: "Use Object Font on characters" },
];

/// Enum item table `rna_enum_metaelem_type_items` (5 items).
pub const RNA_ENUM_METAELEM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MB_BALL", identifier: "BALL", icon: "ICON_META_BALL", name: "Ball", description: "" },
    EnumItem { value: 4, value_expr: "MB_TUBE", identifier: "CAPSULE", icon: "ICON_META_CAPSULE", name: "Capsule", description: "" },
    EnumItem { value: 5, value_expr: "MB_PLANE", identifier: "PLANE", icon: "ICON_META_PLANE", name: "Plane", description: "" },
    EnumItem { value: 6, value_expr: "MB_ELLIPSOID", identifier: "ELLIPSOID", icon: "ICON_META_ELLIPSOID", name: "Ellipsoid", description: "" },
    EnumItem { value: 7, value_expr: "MB_CUBE", identifier: "CUBE", icon: "ICON_META_CUBE", name: "Cube", description: "" },
];

/// Enum item table `rna_enum_lightprobes_type_items` (3 items).
pub const RNA_ENUM_LIGHTPROBES_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "LIGHTPROBE_TYPE_SPHERE", identifier: "SPHERE", icon: "ICON_LIGHTPROBE_SPHERE", name: "Sphere", description: "" },
    EnumItem { value: 1, value_expr: "LIGHTPROBE_TYPE_PLANE", identifier: "PLANE", icon: "ICON_LIGHTPROBE_PLANE", name: "Plane", description: "" },
    EnumItem { value: 2, value_expr: "LIGHTPROBE_TYPE_VOLUME", identifier: "VOLUME", icon: "ICON_LIGHTPROBE_VOLUME", name: "Volume", description: "" },
];

/// Enum item table `rna_enum_object_type_items` (16 items).
pub const RNA_ENUM_OBJECT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "OB_MESH", identifier: "MESH", icon: "ICON_OUTLINER_OB_MESH", name: "Mesh", description: "" },
    EnumItem { value: 2, value_expr: "OB_CURVES_LEGACY", identifier: "CURVE", icon: "ICON_OUTLINER_OB_CURVE", name: "Curve", description: "" },
    EnumItem { value: 3, value_expr: "OB_SURF", identifier: "SURFACE", icon: "ICON_OUTLINER_OB_SURFACE", name: "Surface", description: "" },
    EnumItem { value: 5, value_expr: "OB_MBALL", identifier: "META", icon: "ICON_OUTLINER_OB_META", name: "Metaball", description: "" },
    EnumItem { value: 4, value_expr: "OB_FONT", identifier: "FONT", icon: "ICON_OUTLINER_OB_FONT", name: "Text", description: "" },
    EnumItem { value: 27, value_expr: "OB_CURVES", identifier: "CURVES", icon: "ICON_OUTLINER_OB_CURVES", name: "Hair Curves", description: "" },
    EnumItem { value: 28, value_expr: "OB_POINTCLOUD", identifier: "POINTCLOUD", icon: "ICON_OUTLINER_OB_POINTCLOUD", name: "Point Cloud", description: "" },
    EnumItem { value: 29, value_expr: "OB_VOLUME", identifier: "VOLUME", icon: "ICON_OUTLINER_OB_VOLUME", name: "Volume", description: "" },
    EnumItem { value: 30, value_expr: "OB_GREASE_PENCIL", identifier: "GREASEPENCIL", icon: "ICON_OUTLINER_OB_GREASEPENCIL", name: "Grease Pencil", description: "" },
    EnumItem { value: 25, value_expr: "OB_ARMATURE", identifier: "ARMATURE", icon: "ICON_OUTLINER_OB_ARMATURE", name: "Armature", description: "" },
    EnumItem { value: 22, value_expr: "OB_LATTICE", identifier: "LATTICE", icon: "ICON_OUTLINER_OB_LATTICE", name: "Lattice", description: "" },
    EnumItem { value: 0, value_expr: "OB_EMPTY", identifier: "EMPTY", icon: "ICON_OUTLINER_OB_EMPTY", name: "Empty", description: "" },
    EnumItem { value: 10, value_expr: "OB_LAMP", identifier: "LIGHT", icon: "ICON_OUTLINER_OB_LIGHT", name: "Light", description: "" },
    EnumItem { value: 13, value_expr: "OB_LIGHTPROBE", identifier: "LIGHT_PROBE", icon: "ICON_OUTLINER_OB_LIGHTPROBE", name: "Light Probe", description: "" },
    EnumItem { value: 11, value_expr: "OB_CAMERA", identifier: "CAMERA", icon: "ICON_OUTLINER_OB_CAMERA", name: "Camera", description: "" },
    EnumItem { value: 12, value_expr: "OB_SPEAKER", identifier: "SPEAKER", icon: "ICON_OUTLINER_OB_SPEAKER", name: "Speaker", description: "" },
];

/// Enum item table `rna_enum_object_type_curve_items` (3 items).
pub const RNA_ENUM_OBJECT_TYPE_CURVE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "OB_CURVES_LEGACY", identifier: "CURVE", icon: "ICON_OUTLINER_OB_CURVE", name: "Curve", description: "" },
    EnumItem { value: 3, value_expr: "OB_SURF", identifier: "SURFACE", icon: "ICON_OUTLINER_OB_SURFACE", name: "Surface", description: "" },
    EnumItem { value: 4, value_expr: "OB_FONT", identifier: "FONT", icon: "ICON_OUTLINER_OB_FONT", name: "Text", description: "" },
];

/// Enum item table `rna_enum_object_rotation_mode_items` (8 items).
pub const RNA_ENUM_OBJECT_ROTATION_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "ROT_MODE_QUAT", identifier: "QUATERNION", icon: "0", name: "Quaternion (WXYZ)", description: "No Gimbal Lock" },
    EnumItem { value: 1, value_expr: "ROT_MODE_XYZ", identifier: "XYZ", icon: "0", name: "XYZ Euler", description: "XYZ Rotation Order - prone to Gimbal Lock (default)" },
    EnumItem { value: 2, value_expr: "ROT_MODE_XZY", identifier: "XZY", icon: "0", name: "XZY Euler", description: "XZY Rotation Order - prone to Gimbal Lock" },
    EnumItem { value: 3, value_expr: "ROT_MODE_YXZ", identifier: "YXZ", icon: "0", name: "YXZ Euler", description: "YXZ Rotation Order - prone to Gimbal Lock" },
    EnumItem { value: 4, value_expr: "ROT_MODE_YZX", identifier: "YZX", icon: "0", name: "YZX Euler", description: "YZX Rotation Order - prone to Gimbal Lock" },
    EnumItem { value: 5, value_expr: "ROT_MODE_ZXY", identifier: "ZXY", icon: "0", name: "ZXY Euler", description: "ZXY Rotation Order - prone to Gimbal Lock" },
    EnumItem { value: 6, value_expr: "ROT_MODE_ZYX", identifier: "ZYX", icon: "0", name: "ZYX Euler", description: "ZYX Rotation Order - prone to Gimbal Lock" },
    EnumItem { value: -1, value_expr: "ROT_MODE_AXISANGLE", identifier: "AXIS_ANGLE", icon: "0", name: "Axis Angle", description: "Axis Angle (W+XYZ), defines a rotation around some axis defined by 3D-Vector" },
];

/// Enum item table `rna_enum_object_axis_items` (6 items).
pub const RNA_ENUM_OBJECT_AXIS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_POSX", identifier: "POS_X", icon: "0", name: "+X", description: "" },
    EnumItem { value: 1, value_expr: "OB_POSY", identifier: "POS_Y", icon: "0", name: "+Y", description: "" },
    EnumItem { value: 2, value_expr: "OB_POSZ", identifier: "POS_Z", icon: "0", name: "+Z", description: "" },
    EnumItem { value: 3, value_expr: "OB_NEGX", identifier: "NEG_X", icon: "0", name: "-X", description: "" },
    EnumItem { value: 4, value_expr: "OB_NEGY", identifier: "NEG_Y", icon: "0", name: "-Y", description: "" },
    EnumItem { value: 5, value_expr: "OB_NEGZ", identifier: "NEG_Z", icon: "0", name: "-Z", description: "" },
];

/// Enum item table `rna_enum_object_axis_flip_items` (6 items).
pub const RNA_ENUM_OBJECT_AXIS_FLIP_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_POSX", identifier: "POS_X", icon: "0", name: "-X to +X", description: "" },
    EnumItem { value: 1, value_expr: "OB_POSY", identifier: "POS_Y", icon: "0", name: "-Y to +Y", description: "" },
    EnumItem { value: 2, value_expr: "OB_POSZ", identifier: "POS_Z", icon: "0", name: "-Z to +Z", description: "" },
    EnumItem { value: 3, value_expr: "OB_NEGX", identifier: "NEG_X", icon: "0", name: "+X to -X", description: "" },
    EnumItem { value: 4, value_expr: "OB_NEGY", identifier: "NEG_Y", icon: "0", name: "+Y to -Y", description: "" },
    EnumItem { value: 5, value_expr: "OB_NEGZ", identifier: "NEG_Z", icon: "0", name: "+Z to -Z", description: "" },
];

/// Enum item table `assign_mode_items` (3 items).
pub const ASSIGN_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "WEIGHT_REPLACE", identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace" },
    EnumItem { value: 2, value_expr: "WEIGHT_ADD", identifier: "ADD", icon: "0", name: "Add", description: "Add" },
    EnumItem { value: 3, value_expr: "WEIGHT_SUBTRACT", identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "Subtract" },
];

/// Enum item table `link_items` (2 items).
pub const LINK_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "1", identifier: "OBJECT", icon: "ICON_OBJECT_DATAMODE", name: "Object", description: "" },
    EnumItem { value: 0, value_expr: "0", identifier: "DATA", icon: "ICON_MESH_DATA", name: "Data", description: "" },
];

/// Enum item table `prop_feature_line_usage_items` (7 items).
pub const PROP_FEATURE_LINE_USAGE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OBJECT_LRT_INHERIT", identifier: "INHERIT", icon: "0", name: "Inherit", description: "Use settings from the parent collection" },
    EnumItem { value: 1, value_expr: "OBJECT_LRT_INCLUDE", identifier: "INCLUDE", icon: "0", name: "Include", description: "Generate feature lines for this object's data" },
    EnumItem { value: 2, value_expr: "OBJECT_LRT_OCCLUSION_ONLY", identifier: "OCCLUSION_ONLY", icon: "0", name: "Occlusion Only", description: "Only use the object data to produce occlusion" },
    EnumItem { value: 4, value_expr: "OBJECT_LRT_EXCLUDE", identifier: "EXCLUDE", icon: "0", name: "Exclude", description: "Don't use this object for Line Art rendering" },
    EnumItem { value: 8, value_expr: "OBJECT_LRT_INTERSECTION_ONLY", identifier: "INTERSECTION_ONLY", icon: "0", name: "Intersection Only", description: "Only generate intersection lines for this collection" },
    EnumItem { value: 16, value_expr: "OBJECT_LRT_NO_INTERSECTION", identifier: "NO_INTERSECTION", icon: "0", name: "No Intersection", description: "Include this object but do not generate intersection lines" },
    EnumItem { value: 32, value_expr: "OBJECT_LRT_FORCE_INTERSECTION", identifier: "FORCE_INTERSECTION", icon: "0", name: "Force Intersection", description: "Generate intersection lines even with objects that disabled intersection" },
];

/// Enum item table `up_items` (3 items).
pub const UP_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_POSX", identifier: "X", icon: "0", name: "X", description: "" },
    EnumItem { value: 1, value_expr: "OB_POSY", identifier: "Y", icon: "0", name: "Y", description: "" },
    EnumItem { value: 2, value_expr: "OB_POSZ", identifier: "Z", icon: "0", name: "Z", description: "" },
];

/// Enum item table `drawtype_items` (4 items).
pub const DRAWTYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "OB_BOUNDBOX", identifier: "BOUNDS", icon: "0", name: "Bounds", description: "Display the bounds of the object" },
    EnumItem { value: 2, value_expr: "OB_WIRE", identifier: "WIRE", icon: "0", name: "Wire", description: "Display the object as a wireframe" },
    EnumItem { value: 3, value_expr: "OB_SOLID", identifier: "SOLID", icon: "0", name: "Solid", description: "Display the object as a solid (if solid drawing is enabled in the viewport)" },
    EnumItem { value: 5, value_expr: "OB_TEXTURE", identifier: "TEXTURED", icon: "0", name: "Textured", description: "Display the object with textures (if textures are enabled in the viewport)" },
];

/// Enum item table `boundtype_items` (5 items).
pub const BOUNDTYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_BOUND_BOX", identifier: "BOX", icon: "0", name: "Box", description: "Display bounds as box" },
    EnumItem { value: 1, value_expr: "OB_BOUND_SPHERE", identifier: "SPHERE", icon: "0", name: "Sphere", description: "Display bounds as sphere" },
    EnumItem { value: 2, value_expr: "OB_BOUND_CYLINDER", identifier: "CYLINDER", icon: "0", name: "Cylinder", description: "Display bounds as cylinder" },
    EnumItem { value: 3, value_expr: "OB_BOUND_CONE", identifier: "CONE", icon: "0", name: "Cone", description: "Display bounds as cone" },
    EnumItem { value: 7, value_expr: "OB_BOUND_CAPSULE", identifier: "CAPSULE", icon: "0", name: "Capsule", description: "Display bounds as capsule" },
];

/// Enum item table `prop_empty_image_side_items` (3 items).
pub const PROP_EMPTY_IMAGE_SIDE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "DOUBLE_SIDED", icon: "0", name: "Both", description: "" },
    EnumItem { value: 4, value_expr: "OB_EMPTY_IMAGE_HIDE_BACK", identifier: "FRONT", icon: "0", name: "Front", description: "" },
    EnumItem { value: 8, value_expr: "OB_EMPTY_IMAGE_HIDE_FRONT", identifier: "BACK", icon: "0", name: "Back", description: "" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Object", parent: Some("ID"), sdna: None, label: Some("Object"), description: Some("Object data-block defining an object in a scene"), icon: Some("ICON_OBJECT_DATA"),
        extra: &["label(\"Object\")", "description(\"Object data-block defining an object in a scene\")", "id_refcount(false)", "icon(ICON_OBJECT_DATA)", "external_common(rna_def_animdata_common(srna))", "external_common(rna_def_animviz_common(srna))", "external_common(rna_def_motionpath_common(srna))"],
        properties: &[
            PropDef { identifier: "data", kind: "pointer", subtype: None, label: Some("Data"), description: Some("Object data"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Object_data_update\""), funcs: Some("\"rna_Object_data_get\", \"rna_Object_data_set\", \"rna_Object_data_typef\""), items: None, struct_type: Some("ID"), lib_overridable: Some(true), extra: &["struct_type(\"ID\")", "funcs(\"rna_Object_data_get\", \"rna_Object_data_set\", \"rna_Object_data_typef\")", "editable_func(\"rna_ID_owner_editable_if_in_bmain\")", "editable()", "never_unlink()", "label(\"Data\")", "description(\"Object data\")", "update(\"rna_Object_data_update\")"] },
            PropDef { identifier: "type", kind: "enum", subtype: None, label: Some("Type"), description: Some("Type of object"), sdna: Some("type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: Some("rna_enum_object_type_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"type\")", "items(rna_enum_object_type_items)", "editable(false)", "overridable_library(false)", "label(\"Type\")", "description(\"Type of object\")", "translation_context(BLT_I18NCONTEXT_ID_ID)"] },
            PropDef { identifier: "mode", kind: "enum", subtype: None, label: Some("Mode"), description: Some("Object interaction mode"), sdna: Some("mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: Some("rna_enum_object_mode_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"mode\")", "items(rna_enum_object_mode_items)", "editable(false)", "label(\"Mode\")", "description(\"Object interaction mode\")"] },
            PropDef { identifier: "bound_box", kind: "float_array", subtype: Some("{8, 3}"), label: Some("Bounding Box"), description: Some("Object's bounding box in object-space coordinates, all values are -1.0 when not available"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_boundbox_get\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["editable(false)", "overridable_library(false)", "override_no_comparison()", "funcs(\"rna_Object_boundbox_get\")", "label(\"Bounding Box\")", "description(\"Object's bounding box in object-space coordinates, all values are -1.0 when \" \"not available\")"] },
            PropDef { identifier: "parent", kind: "pointer", subtype: None, label: Some("Parent"), description: Some("Parent object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\""), funcs: Some("nullptr, \"rna_Object_parent_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(nullptr, \"rna_Object_parent_set\")", "editable()", "id_self_check()", "override_funcs(nullptr, nullptr, \"rna_Object_parent_override_apply\")", "label(\"Parent\")", "description(\"Parent object\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\")"] },
            PropDef { identifier: "parent_type", kind: "enum", subtype: None, label: Some("Parent Type"), description: Some("Type of parent relation"), sdna: Some("partype"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\""), funcs: Some("nullptr, \"rna_Object_parent_type_set\", \"rna_Object_parent_type_itemf\""), items: Some("parent_type_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitflag(\"partype\")", "items(parent_type_items)", "funcs(nullptr, \"rna_Object_parent_type_set\", \"rna_Object_parent_type_itemf\")", "override_funcs(nullptr, nullptr, \"rna_Object_parent_type_override_apply\")", "label(\"Parent Type\")", "description(\"Type of parent relation\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\")"] },
            PropDef { identifier: "parent_vertices", kind: "int_array", subtype: Some("3"), label: Some("Parent Vertices"), description: Some("Indices of vertices in case of a vertex parenting relation"), sdna: Some("par1"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_UNSIGNED)", "sdna(\"par1\")", "label(\"Parent Vertices\")", "description(\"Indices of vertices in case of a vertex parenting relation\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "parent_bone", kind: "string", subtype: None, label: Some("Parent Bone"), description: Some("Name of parent bone in case of a bone parenting relation"), sdna: Some("parsubstr"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\""), funcs: Some("nullptr, nullptr, \"rna_Object_parent_bone_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"parsubstr\")", "funcs(nullptr, nullptr, \"rna_Object_parent_bone_set\")", "override_funcs(nullptr, nullptr, \"rna_Object_parent_bone_override_apply\")", "label(\"Parent Bone\")", "description(\"Name of parent bone in case of a bone parenting relation\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\")"] },
            PropDef { identifier: "parent_bone_head_tail_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Parent Bone Head/Tail"), description: Some("Position along the length of bone"), sdna: Some("parent_bone_head_tail_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(1.0), precision: Some(2), default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"parent_bone_head_tail_factor\")", "range(0.0f, 1.0f)", "step(1)", "precision(2)", "label(\"Parent Bone Head/Tail\")", "description(\"Position along the length of bone\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "use_parent_final_indices", kind: "bool", subtype: None, label: Some("Use Final Indices"), description: Some("Use the final evaluated indices rather than the original mesh indices"), sdna: Some("transflag"), sdna_flag: Some("OB_PARENT_USE_FINAL_INDICES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"transflag\", OB_PARENT_USE_FINAL_INDICES)", "label(\"Use Final Indices\")", "description(\"Use the final evaluated indices rather than the original mesh indices\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "use_camera_lock_parent", kind: "bool", subtype: None, label: Some("Camera Parent Lock"), description: Some("View Lock 3D viewport camera transformation affects the object's parent instead"), sdna: Some("transflag"), sdna_flag: Some("OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"transflag\", OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK)", "label(\"Camera Parent Lock\")", "description(\"View Lock 3D viewport camera transformation affects the object's \" \"parent instead\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "track_axis", kind: "enum", subtype: None, label: Some("Track Axis"), description: Some("Axis that points in the 'forward' direction (applies to Instance Vertices when Align to Vertex Normal is enabled)"), sdna: Some("trackflag"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: Some("rna_enum_object_axis_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"trackflag\")", "items(rna_enum_object_axis_items)", "label(\"Track Axis\")", "description(\"Axis that points in the 'forward' direction (applies to Instance Vertices when \" \"Align to Vertex Normal is enabled)\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "up_axis", kind: "enum", subtype: None, label: Some("Up Axis"), description: Some("Axis that points in the upward direction (applies to Instance Vertices when Align to Vertex Normal is enabled)"), sdna: Some("upflag"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: Some("up_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"upflag\")", "items(up_items)", "label(\"Up Axis\")", "description(\"Axis that points in the upward direction (applies to Instance Vertices when \" \"Align to Vertex Normal is enabled)\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "material_slots", kind: "collection", subtype: None, label: Some("Material Slots"), description: Some("Material slots in the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_material_slots_begin\", \"rna_Object_material_slots_next\", \"rna_Object_material_slots_end\", \"rna_Object_material_slots_get\", \"rna_Object_material_slots_length\""), items: None, struct_type: Some("MaterialSlot"), lib_overridable: Some(true), extra: &["struct_type(\"MaterialSlot\")", "override_no_prop_name()", "funcs(\"rna_Object_material_slots_begin\", \"rna_Object_material_slots_next\", \"rna_Object_material_slots_end\", \"rna_Object_material_slots_get\", \"rna_Object_material_slots_length\")", "label(\"Material Slots\")", "description(\"Material slots in the object\")"] },
            PropDef { identifier: "active_material", kind: "pointer", subtype: None, label: Some("Active Material"), description: Some("Active material being displayed"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_MaterialSlot_update\""), funcs: Some("\"rna_Object_active_material_get\", \"rna_Object_active_material_set\", nullptr, \"rna_MaterialSlot_material_poll\""), items: None, struct_type: Some("Material"), lib_overridable: Some(true), extra: &["struct_type(\"Material\")", "funcs(\"rna_Object_active_material_get\", \"rna_Object_active_material_set\", nullptr, \"rna_MaterialSlot_material_poll\")", "editable()", "id_refcount()", "editable_func(\"rna_Object_active_material_editable\")", "label(\"Active Material\")", "description(\"Active material being displayed\")", "update(NC_OBJECT | ND_DRAW, \"rna_MaterialSlot_update\")"] },
            PropDef { identifier: "active_material_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Material Index"), description: Some("Index of active material slot"), sdna: Some("actcol"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_MATERIAL | ND_SHADING_LINKS"), funcs: Some("\"rna_Object_active_material_index_get\", \"rna_Object_active_material_index_set\", \"rna_Object_active_material_index_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"actcol\")", "no_deg_update()", "animatable(false)", "funcs(\"rna_Object_active_material_index_get\", \"rna_Object_active_material_index_set\", \"rna_Object_active_material_index_range\")", "label(\"Active Material Index\")", "description(\"Index of active material slot\")", "update(NC_MATERIAL | ND_SHADING_LINKS)"] },
            PropDef { identifier: "location", kind: "float_array", subtype: Some("3"), label: Some("Location"), description: Some("Location of the object"), sdna: Some("loc"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(1.0), precision: Some(3), default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_TRANSLATION)", "sdna(\"loc\")", "editable_item_func(\"rna_Object_location_editable\")", "label(\"Location\")", "description(\"Location of the object\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(1)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "rotation_quaternion", kind: "float_array", subtype: Some("4"), label: Some("Quaternion Rotation"), description: Some("Rotation in Quaternions"), sdna: Some("quat"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_QUATERNION)", "sdna(\"quat\")", "editable_item_func(\"rna_Object_rotation_4d_editable\")", "label(\"Quaternion Rotation\")", "description(\"Rotation in Quaternions\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "rotation_axis_angle", kind: "float_array", subtype: Some("4"), label: Some("Axis-Angle Rotation"), description: Some("Angle of Rotation for Axis-Angle rotation representation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("rna_default_axis_angle"), update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: Some("\"rna_Object_rotation_axis_angle_get\", \"rna_Object_rotation_axis_angle_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_AXISANGLE)", "funcs(\"rna_Object_rotation_axis_angle_get\", \"rna_Object_rotation_axis_angle_set\")", "editable_item_func(\"rna_Object_rotation_4d_editable\")", "default_value(rna_default_axis_angle)", "label(\"Axis-Angle Rotation\")", "description(\"Angle of Rotation for Axis-Angle rotation representation\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "rotation_euler", kind: "float_array", subtype: Some("3"), label: Some("Euler Rotation"), description: Some("Rotation in Eulers"), sdna: Some("rot"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(100.0), precision: Some(3), default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_EULER)", "sdna(\"rot\")", "editable_item_func(\"rna_Object_rotation_euler_editable\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(100)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "label(\"Euler Rotation\")", "description(\"Rotation in Eulers\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "rotation_mode", kind: "enum", subtype: None, label: Some("Rotation Mode"), description: Some("The kind of rotation to apply, values from other rotation modes are not used"), sdna: Some("rotmode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: Some("nullptr, \"rna_Object_rotation_mode_set\""), items: Some("rna_enum_object_rotation_mode_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"rotmode\")", "items(rna_enum_object_rotation_mode_items)", "funcs(nullptr, \"rna_Object_rotation_mode_set\")", "label(\"Rotation Mode\")", "description(\"The kind of rotation to apply, values from other rotation modes are not used\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "scale", kind: "float_array", subtype: Some("3"), label: Some("Scale"), description: Some("Scaling of the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(1.0), precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_XYZ)", "proportional()", "editable_item_func(\"rna_Object_scale_editable\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(1)", "label(\"Scale\")", "description(\"Scaling of the object\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "dimensions", kind: "float_array", subtype: Some("3"), label: Some("Dimensions"), description: Some("Absolute bounding box dimensions of the object.\nWarning: Assigning to it or its members multiple consecutive times will not work correctly, as this needs up-to-date evaluated data"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 3.4028235e+38)), step: Some(1.0), precision: Some(3), default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: Some("\"rna_Object_dimensions_get\", \"rna_Object_dimensions_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_XYZ_LENGTH)", "animatable(false)", "override_no_comparison()", "overridable_library(false)", "funcs(\"rna_Object_dimensions_get\", \"rna_Object_dimensions_set\")", "soft_range(0.0f, FLT_MAX)", "step(1)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "label(\"Dimensions\")", "description(\"Absolute bounding box dimensions of the object.\\n\" \"Warning: Assigning to it or its members multiple consecutive times \" \"will not work correctly, as this needs up-to-date evaluated data\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "delta_location", kind: "float_array", subtype: Some("3"), label: Some("Delta Location"), description: Some("Extra translation added to the location of the object"), sdna: Some("dloc"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(1.0), precision: Some(3), default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_TRANSLATION)", "sdna(\"dloc\")", "label(\"Delta Location\")", "description(\"Extra translation added to the location of the object\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(1)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "delta_rotation_euler", kind: "float_array", subtype: Some("3"), label: Some("Delta Rotation (Euler)"), description: Some("Extra rotation added to the rotation of the object (when using Euler rotations)"), sdna: Some("drot"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(100.0), precision: Some(3), default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_EULER)", "sdna(\"drot\")", "label(\"Delta Rotation (Euler)\")", "description(\"Extra rotation added to the rotation of the object (when using Euler rotations)\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(100)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "delta_rotation_quaternion", kind: "float_array", subtype: Some("4"), label: Some("Delta Rotation (Quaternion)"), description: Some("Extra rotation added to the rotation of the object (when using Quaternion rotations)"), sdna: Some("dquat"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_QUATERNION)", "sdna(\"dquat\")", "label(\"Delta Rotation (Quaternion)\")", "description(\"Extra rotation added to the rotation of the object (when using Quaternion \" \"rotations)\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "delta_rotation_axis_angle", kind: "float_array", subtype: Some("4"), label: Some("Delta Rotation (Axis Angle)"), description: Some("Extra rotation added to the rotation of the object (when using Axis-Angle rotations)"), sdna: Some("dquat"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("rna_default_axis_angle"), update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_AXISANGLE)", "sdna(\"dquat\")", "default_value(rna_default_axis_angle)", "label(\"Delta Rotation (Axis Angle)\")", "description(\"Extra rotation added to the rotation of the object (when using Axis-Angle rotations)\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "delta_scale", kind: "float_array", subtype: Some("3"), label: Some("Delta Scale"), description: Some("Extra scaling added to the scale of the object"), sdna: Some("dscale"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(1.0), precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_XYZ)", "sdna(\"dscale\")", "proportional()", "soft_range(-FLT_MAX, FLT_MAX)", "step(1)", "label(\"Delta Scale\")", "description(\"Extra scaling added to the scale of the object\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "lock_location", kind: "bool_array", subtype: Some("3"), label: Some("Lock Location"), description: Some("Lock editing of location when transforming"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitset(\"protectflag\", OB_LOCK_LOCX)", "label(\"Lock Location\")", "description(\"Lock editing of location when transforming\")", "icon(ICON_UNLOCKED, 1)", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "lock_rotation", kind: "bool_array", subtype: Some("3"), label: Some("Lock Rotation"), description: Some("Lock editing of rotation when transforming"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitset(\"protectflag\", OB_LOCK_ROTX)", "label(\"Lock Rotation\")", "description(\"Lock editing of rotation when transforming\")", "icon(ICON_UNLOCKED, 1)", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "lock_rotation_w", kind: "bool", subtype: None, label: Some("Lock Rotation (4D Angle)"), description: Some("Lock editing of 'angle' component of four-component rotations when transforming"), sdna: Some("protectflag"), sdna_flag: Some("OB_LOCK_ROTW"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"protectflag\", OB_LOCK_ROTW)", "icon(ICON_UNLOCKED, 1)", "label(\"Lock Rotation (4D Angle)\")", "description(\"Lock editing of 'angle' component of four-component rotations when transforming\")"] },
            PropDef { identifier: "lock_rotations_4d", kind: "bool", subtype: None, label: Some("Lock Rotations (4D)"), description: Some("Lock editing of four component rotations by components (instead of as Eulers)"), sdna: Some("protectflag"), sdna_flag: Some("OB_LOCK_ROT4D"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"protectflag\", OB_LOCK_ROT4D)", "label(\"Lock Rotations (4D)\")", "description(\"Lock editing of four component rotations by components (instead of as Eulers)\")"] },
            PropDef { identifier: "lock_scale", kind: "bool_array", subtype: Some("3"), label: Some("Lock Scale"), description: Some("Lock editing of scale when transforming"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitset(\"protectflag\", OB_LOCK_SCALEX)", "label(\"Lock Scale\")", "description(\"Lock editing of scale when transforming\")", "icon(ICON_UNLOCKED, 1)", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "matrix_world", kind: "float_array", subtype: Some("{4, 4}"), label: Some("Matrix World"), description: Some("Worldspace transformation matrix"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_matrix_world_update\""), funcs: Some("\"rna_Object_matrix_world_get\", \"rna_Object_matrix_world_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_MATRIX)", "animatable(false)", "override_no_comparison()", "overridable_library(false)", "funcs(\"rna_Object_matrix_world_get\", \"rna_Object_matrix_world_set\")", "label(\"Matrix World\")", "description(\"Worldspace transformation matrix\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_matrix_world_update\")"] },
            PropDef { identifier: "matrix_local", kind: "float_array", subtype: Some("{4, 4}"), label: Some("Local Matrix"), description: Some("Parent relative transformation matrix.\nWarning: Only takes into account object parenting, so e.g. in case of bone parenting you get a matrix relative to the Armature object, not to the actual parent bone"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: Some("\"rna_Object_matrix_local_get\", \"rna_Object_matrix_local_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_MATRIX)", "animatable(false)", "override_no_comparison()", "overridable_library(false)", "label(\"Local Matrix\")", "description(\"Parent relative transformation matrix.\\n\" \"Warning: Only takes into account object parenting, so e.g. in case of bone parenting \" \"you get a matrix relative to the Armature object, not to the actual parent bone\")", "funcs(\"rna_Object_matrix_local_get\", \"rna_Object_matrix_local_set\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "matrix_basis", kind: "float_array", subtype: Some("{4, 4}"), label: Some("Input Matrix"), description: Some("Matrix access to location, rotation and scale (including deltas), before constraints and parenting are applied"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: Some("\"rna_Object_matrix_basis_get\", \"rna_Object_matrix_basis_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_MATRIX)", "animatable(false)", "override_no_comparison()", "overridable_library(false)", "label(\"Input Matrix\")", "description(\"Matrix access to location, rotation and scale (including deltas), \" \"before constraints and parenting are applied\")", "funcs(\"rna_Object_matrix_basis_get\", \"rna_Object_matrix_basis_set\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "matrix_parent_inverse", kind: "float_array", subtype: Some("{4, 4}"), label: Some("Parent Inverse Matrix"), description: Some("Inverse of object's parent matrix at time of parenting"), sdna: Some("parentinv"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_MATRIX)", "sdna(\"parentinv\")", "label(\"Parent Inverse Matrix\")", "description(\"Inverse of object's parent matrix at time of parenting\")", "update(NC_OBJECT | ND_TRANSFORM, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "modifiers", kind: "collection", subtype: None, label: Some("Modifiers"), description: Some("Modifiers affecting the geometric data of the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Modifier"), lib_overridable: Some(true), extra: &["struct_type(\"Modifier\")", "label(\"Modifiers\")", "description(\"Modifiers affecting the geometric data of the object\")", "override_funcs(nullptr, nullptr, \"rna_Object_modifiers_override_apply\")", "override_library_insertion()"] },
            PropDef { identifier: "shader_effects", kind: "collection", subtype: None, label: Some("Shader Effects"), description: Some("Effects affecting display of object"), sdna: Some("shader_fx"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ShaderFx"), lib_overridable: Some(true), extra: &["sdna(\"shader_fx\")", "struct_type(\"ShaderFx\")", "label(\"Shader Effects\")", "description(\"Effects affecting display of object\")"] },
            PropDef { identifier: "constraints", kind: "collection", subtype: None, label: Some("Constraints"), description: Some("Constraints affecting the transformation of the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Constraint"), lib_overridable: Some(true), extra: &["struct_type(\"Constraint\")", "override_library_insertion()", "label(\"Constraints\")", "description(\"Constraints affecting the transformation of the object\")", "override_funcs(nullptr, nullptr, \"rna_Object_constraints_override_apply\")"] },
            PropDef { identifier: "vertex_groups", kind: "collection", subtype: None, label: Some("Vertex Groups"), description: Some("Vertex groups of the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_vertex_groups_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_iterator_listbase_get\""), items: None, struct_type: Some("VertexGroup"), lib_overridable: Some(true), extra: &["funcs(\"rna_Object_vertex_groups_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_iterator_listbase_get\")", "struct_type(\"VertexGroup\")", "overridable_library(false)", "label(\"Vertex Groups\")", "description(\"Vertex groups of the object\")"] },
            PropDef { identifier: "empty_display_type", kind: "enum", subtype: None, label: Some("Empty Display Type"), description: Some("Viewport display style for empties"), sdna: Some("empty_drawtype"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: Some("nullptr, \"rna_Object_empty_display_type_set\""), items: Some("rna_enum_object_empty_drawtype_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"empty_drawtype\")", "items(rna_enum_object_empty_drawtype_items)", "funcs(nullptr, \"rna_Object_empty_display_type_set\")", "label(\"Empty Display Type\")", "description(\"Viewport display style for empties\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "empty_display_size", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Empty Display Size"), description: Some("Size of display for empties in the viewport"), sdna: Some("empty_drawsize"), sdna_flag: None, range: Some((0.0001, 1000.0)), range_raw: Some("0.0001f, 1000.0f"), soft_range: Some((0.01, 100.0)), step: Some(1.0), precision: Some(2), default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"empty_drawsize\")", "range(0.0001f, 1000.0f)", "soft_range(0.01, 100)", "step(1)", "precision(2)", "label(\"Empty Display Size\")", "description(\"Size of display for empties in the viewport\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "empty_image_offset", kind: "float_array", subtype: Some("2"), label: Some("Origin Offset"), description: Some("Origin offset distance"), sdna: Some("ima_ofs"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(0.1), precision: Some(2), default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"ima_ofs\")", "label(\"Origin Offset\")", "description(\"Origin offset distance\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(0.1f)", "precision(2)", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "image_user", kind: "pointer", subtype: None, label: Some("Image User"), description: Some("Parameters defining which layer, pass and frame of the image is displayed"), sdna: Some("iuser"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["never_null()", "sdna(\"iuser\")", "label(\"Image User\")", "description(\"Parameters defining which layer, pass and frame of the image is displayed\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "empty_image_depth", kind: "enum", subtype: None, label: Some("Empty Image Depth"), description: Some("Determine which other objects will occlude the image"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: Some("rna_enum_object_empty_image_depth_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(rna_enum_object_empty_image_depth_items)", "label(\"Empty Image Depth\")", "description(\"Determine which other objects will occlude the image\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_empty_image_perspective", kind: "bool", subtype: None, label: Some("Display in Perspective Mode"), description: Some("Display image in perspective mode"), sdna: Some("empty_image_visibility_flag"), sdna_flag: Some("OB_EMPTY_IMAGE_HIDE_PERSPECTIVE [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"empty_image_visibility_flag\", OB_EMPTY_IMAGE_HIDE_PERSPECTIVE)", "label(\"Display in Perspective Mode\")", "description(\"Display image in perspective mode\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_empty_image_orthographic", kind: "bool", subtype: None, label: Some("Display in Orthographic Mode"), description: Some("Display image in orthographic mode"), sdna: Some("empty_image_visibility_flag"), sdna_flag: Some("OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"empty_image_visibility_flag\", OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC)", "label(\"Display in Orthographic Mode\")", "description(\"Display image in orthographic mode\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_empty_image_only_axis_aligned", kind: "bool", subtype: None, label: Some("Display Only Axis Aligned"), description: Some("Only display the image when it is aligned with the view axis"), sdna: Some("empty_image_visibility_flag"), sdna_flag: Some("OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"empty_image_visibility_flag\", OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED)", "label(\"Display Only Axis Aligned\")", "description(\"Only display the image when it is aligned with the view axis\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_empty_image_alpha", kind: "bool", subtype: None, label: Some("Use Alpha"), description: Some("Use alpha blending instead of alpha test (can produce sorting artifacts)"), sdna: Some("empty_image_flag"), sdna_flag: Some("OB_EMPTY_IMAGE_USE_ALPHA_BLEND"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"empty_image_flag\", OB_EMPTY_IMAGE_USE_ALPHA_BLEND)", "label(\"Use Alpha\")", "description(\"Use alpha blending instead of alpha test (can produce sorting artifacts)\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "empty_image_side", kind: "enum", subtype: None, label: Some("Empty Image Side"), description: Some("Show front/back side"), sdna: Some("empty_image_visibility_flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: Some("prop_empty_image_side_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitflag(\"empty_image_visibility_flag\")", "items(prop_empty_image_side_items)", "label(\"Empty Image Side\")", "description(\"Show front/back side\")", "translation_context(BLT_I18NCONTEXT_ID_IMAGE)", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "add_rest_position_attribute", kind: "bool", subtype: None, label: Some("Add Rest Position"), description: Some("Add a \"rest_position\" attribute that is a copy of the position attribute before shape keys and modifiers are evaluated"), sdna: Some("modifier_flag"), sdna_flag: Some("OB_MODIFIER_FLAG_ADD_REST_POSITION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_data\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"modifier_flag\", OB_MODIFIER_FLAG_ADD_REST_POSITION)", "label(\"Add Rest Position\")", "description(\"Add a \\\"rest_position\\\" attribute that is a copy of the position \" \"attribute before shape keys and modifiers are evaluated\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_data\")"] },
            PropDef { identifier: "pass_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Pass Index"), description: Some("Index number for the \"Object Index\" render pass"), sdna: Some("index"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"index\")", "label(\"Pass Index\")", "description(\"Index number for the \\\"Object Index\\\" render pass\")", "update(NC_OBJECT, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "color", kind: "float_array", subtype: Some("4"), label: Some("Color"), description: Some("Object color and alpha, used when the Object Color mode is enabled"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_COLOR)", "label(\"Color\")", "description(\"Object color and alpha, used when the Object Color mode is enabled\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "field", kind: "pointer", subtype: None, label: Some("Field Settings"), description: Some("Settings for using the object as a field in physics simulation"), sdna: Some("pd"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_field_get\""), items: None, struct_type: Some("FieldSettings"), lib_overridable: Some(true), extra: &["sdna(\"pd\")", "struct_type(\"FieldSettings\")", "funcs(\"rna_Object_field_get\")", "label(\"Field Settings\")", "description(\"Settings for using the object as a field in physics simulation\")"] },
            PropDef { identifier: "collision", kind: "pointer", subtype: None, label: Some("Collision Settings"), description: Some("Settings for using the object as a collider in physics simulation"), sdna: Some("pd"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_collision_get\""), items: None, struct_type: Some("CollisionSettings"), lib_overridable: Some(true), extra: &["sdna(\"pd\")", "struct_type(\"CollisionSettings\")", "funcs(\"rna_Object_collision_get\")", "label(\"Collision Settings\")", "description(\"Settings for using the object as a collider in physics simulation\")"] },
            PropDef { identifier: "soft_body", kind: "pointer", subtype: None, label: Some("Soft Body Settings"), description: Some("Settings for soft body simulation"), sdna: Some("soft"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("SoftBodySettings"), lib_overridable: Some(true), extra: &["sdna(\"soft\")", "struct_type(\"SoftBodySettings\")", "label(\"Soft Body Settings\")", "description(\"Settings for soft body simulation\")"] },
            PropDef { identifier: "particle_systems", kind: "collection", subtype: None, label: Some("Particle Systems"), description: Some("Particle systems emitted from the object"), sdna: Some("particlesystem"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleSystem"), lib_overridable: Some(true), extra: &["sdna(\"particlesystem\")", "struct_type(\"ParticleSystem\")", "label(\"Particle Systems\")", "description(\"Particle systems emitted from the object\")"] },
            PropDef { identifier: "rigid_body", kind: "pointer", subtype: None, label: Some("Rigid Body Settings"), description: Some("Settings for rigid body simulation"), sdna: Some("rigidbody_object"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("RigidBodyObject"), lib_overridable: Some(true), extra: &["sdna(\"rigidbody_object\")", "struct_type(\"RigidBodyObject\")", "label(\"Rigid Body Settings\")", "description(\"Settings for rigid body simulation\")"] },
            PropDef { identifier: "rigid_body_constraint", kind: "pointer", subtype: None, label: Some("Rigid Body Constraint"), description: Some("Constraint constraining rigid bodies"), sdna: Some("rigidbody_constraint"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("RigidBodyConstraint"), lib_overridable: Some(true), extra: &["sdna(\"rigidbody_constraint\")", "struct_type(\"RigidBodyConstraint\")", "label(\"Rigid Body Constraint\")", "description(\"Constraint constraining rigid bodies\")"] },
            PropDef { identifier: "use_simulation_cache", kind: "bool", subtype: None, label: Some("Use Simulation Cache"), description: Some("Cache frames during simulation nodes playback"), sdna: Some("flag"), sdna_flag: Some("OB_FLAG_USE_SIMULATION_CACHE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", OB_FLAG_USE_SIMULATION_CACHE)", "label(\"Use Simulation Cache\")", "description(\"Cache frames during simulation nodes playback\")", "animatable(false)", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "hide_viewport", kind: "bool", subtype: None, label: Some("Disable in Viewports"), description: Some("Globally disable in viewports"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_VIEWPORT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_VIEWPORT)", "label(\"Disable in Viewports\")", "description(\"Globally disable in viewports\")", "icon(ICON_RESTRICT_VIEW_OFF, -1)", "update(NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\")"] },
            PropDef { identifier: "hide_select", kind: "bool", subtype: None, label: Some("Disable Selection"), description: Some("Disable selection in viewport"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_SELECT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_SELECT)", "animatable(false)", "label(\"Disable Selection\")", "description(\"Disable selection in viewport\")", "icon(ICON_RESTRICT_SELECT_OFF, -1)", "update(NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\")"] },
            PropDef { identifier: "hide_render", kind: "bool", subtype: None, label: Some("Disable in Renders"), description: Some("Globally disable in renders"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_RENDER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_RENDER)", "label(\"Disable in Renders\")", "description(\"Globally disable in renders\")", "icon(ICON_RESTRICT_RENDER_OFF, -1)", "update(NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\")"] },
            PropDef { identifier: "hide_probe_volume", kind: "bool", subtype: None, label: Some("Disable in Volume Probes"), description: Some("Globally disable in volume probes"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_PROBE_VOLUME"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_PROBE_VOLUME)", "label(\"Disable in Volume Probes\")", "description(\"Globally disable in volume probes\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "hide_probe_sphere", kind: "bool", subtype: None, label: Some("Disable in Spherical Light Probes"), description: Some("Globally disable in spherical light probes"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_PROBE_CUBEMAP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_PROBE_CUBEMAP)", "label(\"Disable in Spherical Light Probes\")", "description(\"Globally disable in spherical light probes\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "hide_probe_plane", kind: "bool", subtype: None, label: Some("Disable in Planar Light Probes"), description: Some("Globally disable in planar light probes"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_PROBE_PLANAR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_PROBE_PLANAR)", "label(\"Disable in Planar Light Probes\")", "description(\"Globally disable in planar light probes\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "hide_surface_pick", kind: "bool", subtype: None, label: Some("Disable in Surface Picking"), description: Some("Disable surface influence during selection, snapping and depth-picking operators. Usually used to avoid semi-transparent objects to affect scene navigation"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_SURFACE_PICK"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HIDE_SURFACE_PICK)", "label(\"Disable in Surface Picking\")", "description(\"Disable surface influence during selection, snapping and depth-picking operators. \" \"Usually used to avoid semi-transparent objects to affect scene navigation\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "show_instancer_for_render", kind: "bool", subtype: None, label: Some("Render Instancer"), description: Some("Make instancer visible when rendering"), sdna: Some("duplicator_visibility_flag"), sdna_flag: Some("OB_DUPLI_FLAG_RENDER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_duplicator_visibility_flag_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"duplicator_visibility_flag\", OB_DUPLI_FLAG_RENDER)", "label(\"Render Instancer\")", "description(\"Make instancer visible when rendering\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_duplicator_visibility_flag_update\")"] },
            PropDef { identifier: "show_instancer_for_viewport", kind: "bool", subtype: None, label: Some("Display Instancer"), description: Some("Make instancer visible in the viewport"), sdna: Some("duplicator_visibility_flag"), sdna_flag: Some("OB_DUPLI_FLAG_VIEWPORT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_duplicator_visibility_flag_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"duplicator_visibility_flag\", OB_DUPLI_FLAG_VIEWPORT)", "label(\"Display Instancer\")", "description(\"Make instancer visible in the viewport\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_duplicator_visibility_flag_update\")"] },
            PropDef { identifier: "visible_camera", kind: "bool", subtype: None, label: Some("Camera Visibility"), description: Some("Object visibility to camera rays"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_CAMERA [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_CAMERA)", "label(\"Camera Visibility\")", "description(\"Object visibility to camera rays\")", "icon(ICON_INDIRECT_ONLY_OFF, 1)", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "visible_diffuse", kind: "bool", subtype: None, label: Some("Diffuse Visibility"), description: Some("Object visibility to diffuse rays"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_DIFFUSE [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_DIFFUSE)", "label(\"Diffuse Visibility\")", "description(\"Object visibility to diffuse rays\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "visible_glossy", kind: "bool", subtype: None, label: Some("Glossy Visibility"), description: Some("Object visibility to glossy rays"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_GLOSSY [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_GLOSSY)", "label(\"Glossy Visibility\")", "description(\"Object visibility to glossy rays\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "visible_transmission", kind: "bool", subtype: None, label: Some("Transmission Visibility"), description: Some("Object visibility to transmission rays"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_TRANSMISSION [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_TRANSMISSION)", "label(\"Transmission Visibility\")", "description(\"Object visibility to transmission rays\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "visible_volume_scatter", kind: "bool", subtype: None, label: Some("Volume Scatter Visibility"), description: Some("Object visibility to volume scattering rays"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_VOLUME_SCATTER [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_VOLUME_SCATTER)", "label(\"Volume Scatter Visibility\")", "description(\"Object visibility to volume scattering rays\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "visible_shadow", kind: "bool", subtype: None, label: Some("Shadow Visibility"), description: Some("Object visibility to shadow rays"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_SHADOW [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_SHADOW)", "label(\"Shadow Visibility\")", "description(\"Object visibility to shadow rays\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "is_holdout", kind: "bool", subtype: None, label: Some("Holdout"), description: Some("Render objects as a holdout or matte, creating a hole in the image with zero alpha, to fill out in compositing with real footage or another render"), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HOLDOUT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_HOLDOUT)", "label(\"Holdout\")", "description(\"Render objects as a holdout or matte, creating a hole in the image with zero alpha, to \" \"fill out in compositing with real footage or another render\")", "icon(ICON_HOLDOUT_OFF, 1)", "update(NC_OBJECT | ND_DRAW, \"rna_Object_hide_update\")"] },
            PropDef { identifier: "is_shadow_catcher", kind: "bool", subtype: None, label: Some("Shadow Catcher"), description: Some("Only render shadows and reflections on this object, for compositing renders into real footage. Objects with this setting are considered to already exist in the footage, objects without it are synthetic objects being composited into it."), sdna: Some("visibility_flag"), sdna_flag: Some("OB_SHADOW_CATCHER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"visibility_flag\", OB_SHADOW_CATCHER)", "label(\"Shadow Catcher\")", "description(\"Only render shadows and reflections on this object, for compositing renders into real \" \"footage. Objects with this setting are considered to already exist in the footage, \" \"objects without it are synthetic objects being composited into it.\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "visible_raycast", kind: "bool", subtype: None, label: Some("Raycast Visibility"), description: Some("Object visibility to raycast rays. Implicitly false for Blended materials in EEVEE."), sdna: Some("visibility_flag"), sdna_flag: Some("OB_HIDE_RAYCAST [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"visibility_flag\", OB_HIDE_RAYCAST)", "label(\"Raycast Visibility\")", "description(\"Object visibility to raycast rays. Implicitly false for Blended materials in EEVEE.\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "instance_type", kind: "enum", subtype: None, label: Some("Instance Type"), description: Some("If not None, object instancing method to use"), sdna: Some("transflag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\""), funcs: Some("nullptr, nullptr, \"rna_Object_instance_type_itemf\""), items: Some("instance_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitflag(\"transflag\")", "items(instance_items)", "funcs(nullptr, nullptr, \"rna_Object_instance_type_itemf\")", "label(\"Instance Type\")", "description(\"If not None, object instancing method to use\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\")"] },
            PropDef { identifier: "use_instance_vertices_rotation", kind: "bool", subtype: None, label: Some("Orient with Normals"), description: Some("Rotate instance according to vertex normal"), sdna: Some("transflag"), sdna_flag: Some("OB_DUPLIROT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"transflag\", OB_DUPLIROT)", "label(\"Orient with Normals\")", "description(\"Rotate instance according to vertex normal\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_instance_faces_scale", kind: "bool", subtype: None, label: Some("Scale to Face Sizes"), description: Some("Scale instance based on face size"), sdna: Some("transflag"), sdna_flag: Some("OB_DUPLIFACES_SCALE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"transflag\", OB_DUPLIFACES_SCALE)", "label(\"Scale to Face Sizes\")", "description(\"Scale instance based on face size\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "instance_faces_scale", kind: "float", subtype: None, label: Some("Instance Faces Scale"), description: Some("Scale the face instance objects"), sdna: Some("instance_faces_scale"), sdna_flag: None, range: Some((0.001, 10000.0)), range_raw: Some("0.001f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"instance_faces_scale\")", "range(0.001f, 10000.0f)", "label(\"Instance Faces Scale\")", "description(\"Scale the face instance objects\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "instance_collection", kind: "pointer", subtype: None, label: Some("Instance Collection"), description: Some("Instance an existing collection"), sdna: Some("instance_collection"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\""), funcs: Some("nullptr, \"rna_Object_dup_collection_set\""), items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["struct_type(\"Collection\")", "sdna(\"instance_collection\")", "editable()", "id_refcount()", "funcs(nullptr, \"rna_Object_dup_collection_set\")", "label(\"Instance Collection\")", "description(\"Instance an existing collection\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_dependency_update\")"] },
            PropDef { identifier: "is_instancer", kind: "bool", subtype: None, label: None, description: None, sdna: Some("transflag"), sdna_flag: Some("OB_DUPLI"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"transflag\", OB_DUPLI)", "editable(false)", "override_no_comparison()", "overridable_library(false)"] },
            PropDef { identifier: "display_type", kind: "enum", subtype: None, label: Some("Display As"), description: Some("How to display object in viewport"), sdna: Some("dt"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\""), funcs: None, items: Some("drawtype_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dt\")", "items(drawtype_items)", "label(\"Display As\")", "description(\"How to display object in viewport\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update\")"] },
            PropDef { identifier: "show_bounds", kind: "bool", subtype: None, label: Some("Display Bounds"), description: Some("Display the object's bounds"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAWBOUNDOX"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_DRAWBOUNDOX)", "label(\"Display Bounds\")", "description(\"Display the object's bounds\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "display_bounds_type", kind: "enum", subtype: None, label: Some("Display Bounds Type"), description: Some("Object boundary display type"), sdna: Some("boundtype"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: Some("boundtype_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"boundtype\")", "items(boundtype_items)", "label(\"Display Bounds Type\")", "description(\"Object boundary display type\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_name", kind: "bool", subtype: None, label: Some("Display Name"), description: Some("Display the object's name"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAWNAME"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_DRAWNAME)", "label(\"Display Name\")", "description(\"Display the object's name\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_axis", kind: "bool", subtype: None, label: Some("Display Axes"), description: Some("Display the object's origin and axes"), sdna: Some("dtx"), sdna_flag: Some("OB_AXIS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_AXIS)", "label(\"Display Axes\")", "description(\"Display the object's origin and axes\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_texture_space", kind: "bool", subtype: None, label: Some("Display Texture Space"), description: Some("Display the object's texture space"), sdna: Some("dtx"), sdna_flag: Some("OB_TEXSPACE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_TEXSPACE)", "label(\"Display Texture Space\")", "description(\"Display the object's texture space\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_wire", kind: "bool", subtype: None, label: Some("Display Wire"), description: Some("Display the object's wireframe over solid shading"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAWWIRE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_DRAWWIRE)", "label(\"Display Wire\")", "description(\"Display the object's wireframe over solid shading\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_all_edges", kind: "bool", subtype: None, label: Some("Display All Edges"), description: Some("Display all edges for mesh objects"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAW_ALL_EDGES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_DRAW_ALL_EDGES)", "label(\"Display All Edges\")", "description(\"Display all edges for mesh objects\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_grease_pencil_lights", kind: "bool", subtype: None, label: Some("Use Lights"), description: Some("Lights affect Grease Pencil object"), sdna: Some("dtx"), sdna_flag: Some("OB_USE_GPENCIL_LIGHTS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("NC_OBJECT | ND_DRAW, \"rna_grease_pencil_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_USE_GPENCIL_LIGHTS)", "default_value(true)", "label(\"Use Lights\")", "description(\"Lights affect Grease Pencil object\")", "update(NC_OBJECT | ND_DRAW, \"rna_grease_pencil_update\")"] },
            PropDef { identifier: "show_transparent", kind: "bool", subtype: None, label: Some("Display Transparent"), description: Some("Display material transparency in the object"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAWTRANSP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_DRAWTRANSP)", "label(\"Display Transparent\")", "description(\"Display material transparency in the object\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "show_in_front", kind: "bool", subtype: None, label: Some("In Front"), description: Some("Make the object display in front of others"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAW_IN_FRONT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_grease_pencil_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"dtx\", OB_DRAW_IN_FRONT)", "label(\"In Front\")", "description(\"Make the object display in front of others\")", "update(NC_OBJECT | ND_DRAW, \"rna_grease_pencil_update\")"] },
            PropDef { identifier: "pose", kind: "pointer", subtype: None, label: Some("Pose"), description: Some("Current pose for armatures"), sdna: Some("pose"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Pose"), lib_overridable: Some(true), extra: &["sdna(\"pose\")", "struct_type(\"Pose\")", "label(\"Pose\")", "description(\"Current pose for armatures\")"] },
            PropDef { identifier: "show_only_shape_key", kind: "bool", subtype: None, label: Some("Solo Active Shape Key"), description: Some("Only show the active shape key at full value"), sdna: Some("shapeflag"), sdna_flag: Some("OB_SHAPE_LOCK"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Object_internal_update_data\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shapeflag\", OB_SHAPE_LOCK)", "label(\"Solo Active Shape Key\")", "description(\"Only show the active shape key at full value\")", "icon(ICON_SOLO_OFF, 1)", "update(\"rna_Object_internal_update_data\")"] },
            PropDef { identifier: "use_shape_key_edit_mode", kind: "bool", subtype: None, label: Some("Shape Key Edit Mode"), description: Some("Display shape keys in edit mode (for meshes only)"), sdna: Some("shapeflag"), sdna_flag: Some("OB_SHAPE_EDIT_MODE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Object_internal_update_data\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shapeflag\", OB_SHAPE_EDIT_MODE)", "label(\"Shape Key Edit Mode\")", "description(\"Display shape keys in edit mode (for meshes only)\")", "icon(ICON_EDITMODE_HLT)", "update(\"rna_Object_internal_update_data\")"] },
            PropDef { identifier: "active_shape_key", kind: "pointer", subtype: None, label: Some("Active Shape Key"), description: Some("Current shape key"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_active_shape_key_get\""), items: None, struct_type: Some("ShapeKey"), lib_overridable: Some(true), extra: &["struct_type(\"ShapeKey\")", "override_ignore()", "override_no_comparison()", "overridable_library(false)", "funcs(\"rna_Object_active_shape_key_get\")", "label(\"Active Shape Key\")", "description(\"Current shape key\")"] },
            PropDef { identifier: "active_shape_key_index", kind: "int", subtype: None, label: Some("Active Shape Key Index"), description: Some("Current shape key index"), sdna: Some("shapenr"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Object_active_shape_update\""), funcs: Some("\"rna_Object_active_shape_key_index_get\", \"rna_Object_active_shape_key_index_set\", \"rna_Object_active_shape_key_index_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shapenr\")", "animatable(false)", "funcs(\"rna_Object_active_shape_key_index_get\", \"rna_Object_active_shape_key_index_set\", \"rna_Object_active_shape_key_index_range\")", "label(\"Active Shape Key Index\")", "description(\"Current shape key index\")", "update(\"rna_Object_active_shape_update\")"] },
            PropDef { identifier: "use_dynamic_topology_sculpting", kind: "bool", subtype: None, label: Some("Dynamic Topology Sculpting"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_use_dynamic_topology_sculpting_get\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_Object_use_dynamic_topology_sculpting_get\")", "editable(false)", "label(\"Dynamic Topology Sculpting\")", "description(nullptr)"] },
            PropDef { identifier: "is_from_instancer", kind: "bool", subtype: None, label: Some("Base from Instancer"), description: Some("Object comes from a instancer"), sdna: Some("base_flag"), sdna_flag: Some("BASE_FROM_DUPLI"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"base_flag\", BASE_FROM_DUPLI)", "label(\"Base from Instancer\")", "description(\"Object comes from a instancer\")", "editable(false)", "override_no_comparison()", "overridable_library(false)"] },
            PropDef { identifier: "is_from_set", kind: "bool", subtype: None, label: Some("Base from Set"), description: Some("Object comes from a background set"), sdna: Some("base_flag"), sdna_flag: Some("BASE_FROM_SET"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"base_flag\", BASE_FROM_SET)", "label(\"Base from Set\")", "description(\"Object comes from a background set\")", "editable(false)", "override_no_comparison()", "overridable_library(false)"] },
            PropDef { identifier: "display", kind: "pointer", subtype: None, label: Some("Object Display"), description: Some("Object display settings for 3D viewport"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_display_get\""), items: None, struct_type: Some("ObjectDisplay"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"ObjectDisplay\")", "funcs(\"rna_Object_display_get\")", "label(\"Object Display\")", "description(\"Object display settings for 3D viewport\")"] },
            PropDef { identifier: "lineart", kind: "pointer", subtype: None, label: Some("Line Art"), description: Some("Line Art settings for the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ObjectLineArt"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"ObjectLineArt\")", "label(\"Line Art\")", "description(\"Line Art settings for the object\")"] },
            PropDef { identifier: "use_mesh_mirror_x", kind: "bool", subtype: None, label: Some("X"), description: Some("Enable mesh symmetry in the X axis"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: Some("\"rna_Object_mesh_symmetry_x_get\", \"rna_Object_mesh_symmetry_x_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_Object_mesh_symmetry_x_get\", \"rna_Object_mesh_symmetry_x_set\")", "editable()", "label(\"X\")", "description(\"Enable mesh symmetry in the X axis\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_mesh_mirror_y", kind: "bool", subtype: None, label: Some("Y"), description: Some("Enable mesh symmetry in the Y axis"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: Some("\"rna_Object_mesh_symmetry_y_get\", \"rna_Object_mesh_symmetry_y_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_Object_mesh_symmetry_y_get\", \"rna_Object_mesh_symmetry_y_set\")", "editable()", "editable_func(\"rna_Object_mesh_symmetry_yz_editable\")", "label(\"Y\")", "description(\"Enable mesh symmetry in the Y axis\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "use_mesh_mirror_z", kind: "bool", subtype: None, label: Some("Z"), description: Some("Enable mesh symmetry in the Z axis"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: Some("\"rna_Object_mesh_symmetry_z_get\", \"rna_Object_mesh_symmetry_z_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_Object_mesh_symmetry_z_get\", \"rna_Object_mesh_symmetry_z_set\")", "editable()", "editable_func(\"rna_Object_mesh_symmetry_yz_editable\")", "label(\"Z\")", "description(\"Enable mesh symmetry in the Z axis\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "lightgroup", kind: "string", subtype: None, label: Some("Lightgroup"), description: Some("Lightgroup that the object belongs to"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\""), funcs: Some("\"rna_Object_lightgroup_get\", \"rna_Object_lightgroup_length\", \"rna_Object_lightgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_Object_lightgroup_get\", \"rna_Object_lightgroup_length\", \"rna_Object_lightgroup_set\")", "editable()", "label(\"Lightgroup\")", "description(\"Lightgroup that the object belongs to\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_internal_update_draw\")"] },
            PropDef { identifier: "light_linking", kind: "pointer", subtype: None, label: Some("Light Linking"), description: Some("Light linking settings"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_light_linking_get\""), items: None, struct_type: Some("ObjectLightLinking"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"ObjectLightLinking\")", "funcs(\"rna_Object_light_linking_get\")", "overridable_library()", "override_funcs(nullptr, nullptr, \"rna_Object_light_linking_override_apply\")", "label(\"Light Linking\")", "description(\"Light linking settings\")"] },
            PropDef { identifier: "shadow_terminator_normal_offset", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Shadow Terminator Normal Offset"), description: Some("Offset rays from the surface to reduce shadow terminator artifact on low poly geometry. Only affect triangles that are affected by the geometry offset"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(0.01), precision: Some(4), default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, FLT_MAX)", "soft_range(0.0, 10)", "step(0.01f)", "precision(4)", "label(\"Shadow Terminator Normal Offset\")", "description(\"Offset rays from the surface to reduce shadow terminator artifact on low poly \" \"geometry. \" \"Only affect triangles that are affected by the geometry offset\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "shadow_terminator_geometry_offset", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shadow Terminator Geometry Offset"), description: Some("Offset rays from the surface to reduce shadow terminator artifact on low poly geometry. Only affects triangles at grazing angles to light"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 1.0)), step: Some(1.0), precision: Some(2), default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, FLT_MAX)", "soft_range(0.0, 1.0)", "step(1)", "precision(2)", "label(\"Shadow Terminator Geometry Offset\")", "description(\"Offset rays from the surface to reduce shadow terminator artifact on \" \"low poly geometry. Only affects triangles at grazing angles to light\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "shadow_terminator_shading_offset", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shadow Terminator Shading Offset"), description: Some("Push the shadow terminator towards the light to hide artifacts on low poly geometry"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 1.0)), step: Some(1.0), precision: Some(2), default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, FLT_MAX)", "soft_range(0.0, 1.0)", "step(1)", "precision(2)", "label(\"Shadow Terminator Shading Offset\")", "description(\"Push the shadow terminator towards the light to hide artifacts on low poly geometry\")", "update(NC_OBJECT | ND_DRAW)"] },
        ],
        functions: &[
            FuncDef { identifier: "convert_rotation_mode", callback: "rna_Object_convert_rotation_mode", description: Some("Changes the rotation mode and converts all animation to match that new mode"),
                extra: &["description(\"Changes the rotation mode and converts all animation to match that new mode\")", "use_context()"],
                params: &[
                    PropDef { identifier: "rotation_mode", kind: "enum", subtype: None, label: Some("Rotation Mode"), description: Some("The rotation mode to change to"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("ROT_MODE_XYZ"), update: None, funcs: None, items: Some("rna_enum_object_rotation_mode_items"), struct_type: None, lib_overridable: None, extra: &["label(\"Rotation Mode\")", "description(\"The rotation mode to change to\")", "items(rna_enum_object_rotation_mode_items)", "default_value(ROT_MODE_XYZ)", "required()"] },
                    PropDef { identifier: "bake", kind: "bool", subtype: None, label: Some("Bake"), description: Some("Insert a key on every frame to ensure interpolation is preserved"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Bake\")", "description(\"Insert a key on every frame to ensure interpolation is preserved\")"] },
                ] },
        ],
    },
    StructDef {
        name: "ObjectModifiers", parent: None, sdna: Some("Object"), label: Some("Object Modifiers"), description: Some("Collection of object modifiers"), icon: None,
        extra: &["cprop.srna(\"ObjectModifiers\")", "sdna(\"Object\")", "label(\"Object Modifiers\")", "description(\"Collection of object modifiers\")"],
        properties: &[
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active EditBone"), description: Some("Armatures active edit bone"), sdna: Some("act_edbone"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("nullptr, \"rna_Armature_act_edit_bone_set\""), items: None, struct_type: Some("EditBone"), lib_overridable: Some(true), extra: &["struct_type(\"EditBone\")", "sdna(\"act_edbone\")", "editable()", "label(\"Active EditBone\")", "description(\"Armatures active edit bone\")", "funcs(nullptr, \"rna_Armature_act_edit_bone_set\")"] },
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active Modifier"), description: Some("The active modifier in the list"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_MODIFIER"), funcs: Some("\"rna_Object_active_modifier_get\", \"rna_Object_active_modifier_set\""), items: None, struct_type: Some("Modifier"), lib_overridable: Some(true), extra: &["struct_type(\"Modifier\")", "funcs(\"rna_Object_active_modifier_get\", \"rna_Object_active_modifier_set\")", "editable()", "no_deg_update()", "overridable_library()", "label(\"Active Modifier\")", "description(\"The active modifier in the list\")", "update(NC_OBJECT | ND_MODIFIER)"] },
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_Object_modifier_new", description: Some("Add a new modifier"),
                extra: &["use_context()", "use_reports()", "description(\"Add a new modifier\")"],
                params: &[
                    PropDef { identifier: "name", kind: "string", subtype: None, label: Some(""), description: Some("New name for the modifier"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("\"Name\""), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"New name for the modifier\")", "default_value(\"Name\")", "required()"] },
                    PropDef { identifier: "type", kind: "enum", subtype: None, label: Some(""), description: Some("Modifier type to add"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("1"), update: None, funcs: None, items: Some("rna_enum_object_modifier_type_items"), struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Modifier type to add\")", "items(rna_enum_object_modifier_type_items)", "default_value(1)", "required()"] },
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Newly created modifier"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Modifier"), lib_overridable: None, extra: &["struct_type(\"Modifier\")", "label(\"\")", "description(\"Newly created modifier\")", "function_return()"] },
                ] },
            FuncDef { identifier: "remove", callback: "rna_Object_modifier_remove", description: Some("Remove an existing modifier from the object"),
                extra: &["use_context()", "use_reports()", "description(\"Remove an existing modifier from the object\")"],
                params: &[
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Modifier to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Modifier"), lib_overridable: None, extra: &["struct_type(\"Modifier\")", "label(\"\")", "description(\"Modifier to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ] },
            FuncDef { identifier: "clear", callback: "rna_Object_modifier_clear", description: Some("Remove all modifiers from the object"),
                extra: &["use_context()", "description(\"Remove all modifiers from the object\")"],
                params: &[
                ] },
            FuncDef { identifier: "move", callback: "rna_Object_modifier_move", description: Some("Move a modifier to a different position"),
                extra: &["description(\"Move a modifier to a different position\")", "use_reports()"],
                params: &[
                    PropDef { identifier: "from_index", kind: "int", subtype: None, label: Some("From Index"), description: Some("Index to move"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: Some("-1"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"From Index\")", "description(\"Index to move\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                    PropDef { identifier: "to_index", kind: "int", subtype: None, label: Some("To Index"), description: Some("Target index"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: Some("-1"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"To Index\")", "description(\"Target index\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                ] },
        ],
    },
    StructDef {
        name: "ObjectShaderFx", parent: None, sdna: Some("Object"), label: Some("Object Shader Effects"), description: Some("Collection of object effects"), icon: None,
        extra: &["cprop.srna(\"ObjectShaderFx\")", "sdna(\"Object\")", "label(\"Object Shader Effects\")", "description(\"Collection of object effects\")"],
        properties: &[
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_Object_shaderfx_new", description: Some("Add a new shader fx"),
                extra: &["use_context()", "use_reports()", "description(\"Add a new shader fx\")"],
                params: &[
                    PropDef { identifier: "name", kind: "string", subtype: None, label: Some(""), description: Some("New name for the effect"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("\"Name\""), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"New name for the effect\")", "default_value(\"Name\")", "required()"] },
                    PropDef { identifier: "type", kind: "enum", subtype: None, label: Some(""), description: Some("Effect type to add"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("1"), update: None, funcs: None, items: Some("rna_enum_object_shaderfx_type_items"), struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Effect type to add\")", "items(rna_enum_object_shaderfx_type_items)", "default_value(1)", "required()"] },
                    PropDef { identifier: "shader_fx", kind: "pointer", subtype: None, label: Some(""), description: Some("Newly created effect"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ShaderFx"), lib_overridable: None, extra: &["struct_type(\"ShaderFx\")", "label(\"\")", "description(\"Newly created effect\")", "function_return()"] },
                ] },
            FuncDef { identifier: "remove", callback: "rna_Object_shaderfx_remove", description: Some("Remove an existing effect from the object"),
                extra: &["use_context()", "use_reports()", "description(\"Remove an existing effect from the object\")"],
                params: &[
                    PropDef { identifier: "shader_fx", kind: "pointer", subtype: None, label: Some(""), description: Some("Effect to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ShaderFx"), lib_overridable: None, extra: &["struct_type(\"ShaderFx\")", "label(\"\")", "description(\"Effect to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ] },
            FuncDef { identifier: "clear", callback: "rna_Object_shaderfx_clear", description: Some("Remove all effects from the object"),
                extra: &["use_context()", "description(\"Remove all effects from the object\")"],
                params: &[
                ] },
        ],
    },
    StructDef {
        name: "ObjectConstraints", parent: None, sdna: Some("Object"), label: Some("Object Constraints"), description: Some("Collection of object constraints"), icon: None,
        extra: &["cprop.srna(\"ObjectConstraints\")", "sdna(\"Object\")", "label(\"Object Constraints\")", "description(\"Collection of object constraints\")"],
        properties: &[
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active Constraint"), description: Some("Active Object constraint"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Object_active_constraint_get\", \"rna_Object_active_constraint_set\""), items: None, struct_type: Some("Constraint"), lib_overridable: Some(true), extra: &["struct_type(\"Constraint\")", "funcs(\"rna_Object_active_constraint_get\", \"rna_Object_active_constraint_set\")", "editable()", "label(\"Active Constraint\")", "description(\"Active Object constraint\")"] },
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_Object_constraints_new", description: Some("Add a new constraint to this object"),
                extra: &["description(\"Add a new constraint to this object\")", "use_main()"],
                params: &[
                    PropDef { identifier: "type", kind: "enum", subtype: None, label: Some(""), description: Some("Constraint type to add"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("1"), update: None, funcs: None, items: Some("rna_enum_constraint_type_items"), struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Constraint type to add\")", "items(rna_enum_constraint_type_items)", "default_value(1)", "required()"] },
                    PropDef { identifier: "name", kind: "string", subtype: None, label: Some(""), description: Some("Name of the new constraint. If empty, the name of the constraint type is used"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Name of the new constraint. If empty, the name of the constraint type is used\")"] },
                    PropDef { identifier: "constraint", kind: "pointer", subtype: None, label: Some(""), description: Some("New constraint"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Constraint"), lib_overridable: None, extra: &["struct_type(\"Constraint\")", "label(\"\")", "description(\"New constraint\")", "never_null()", "function_return()"] },
                ] },
            FuncDef { identifier: "remove", callback: "rna_Object_constraints_remove", description: Some("Remove a constraint from this object"),
                extra: &["description(\"Remove a constraint from this object\")", "use_main()", "use_reports()"],
                params: &[
                    PropDef { identifier: "constraint", kind: "pointer", subtype: None, label: Some(""), description: Some("Removed constraint"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Constraint"), lib_overridable: None, extra: &["struct_type(\"Constraint\")", "label(\"\")", "description(\"Removed constraint\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ] },
            FuncDef { identifier: "remove_constraints", callback: "rna_Object_constraints_remove_constraints", description: Some("Remove multiple constraints from this object specified by indices. If no indices are provided, remove all constraints."),
                extra: &["description(\"Remove multiple constraints from this object specified by \" \"indices. If no indices are provided, remove all constraints.\")", "use_main()", "use_reports()"],
                params: &[
                    PropDef { identifier: "indices", kind: "int_array", subtype: Some("1"), label: Some("Indices"), description: Some("The indices of the constraints to remove"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 2147483647.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["dynamic()", "label(\"Indices\")", "description(\"The indices of the constraints to remove\")", "range(INT_MIN, INT_MAX)", "soft_range(0, INT_MAX)"] },
                ] },
            FuncDef { identifier: "clear", callback: "rna_Object_constraints_clear", description: Some("Remove all constraint from this object"),
                extra: &["use_main()", "description(\"Remove all constraint from this object\")"],
                params: &[
                ] },
            FuncDef { identifier: "move", callback: "rna_Object_constraints_move", description: Some("Move a constraint to a different position"),
                extra: &["description(\"Move a constraint to a different position\")", "use_main()", "use_reports()"],
                params: &[
                    PropDef { identifier: "from_index", kind: "int", subtype: None, label: Some("From Index"), description: Some("Index to move"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: Some("-1"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"From Index\")", "description(\"Index to move\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                    PropDef { identifier: "to_index", kind: "int", subtype: None, label: Some("To Index"), description: Some("Target index"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: Some("-1"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"To Index\")", "description(\"Target index\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                ] },
            FuncDef { identifier: "copy", callback: "rna_Object_constraints_copy", description: Some("Add a new constraint that is a copy of the given one"),
                extra: &["description(\"Add a new constraint that is a copy of the given one\")", "use_main()"],
                params: &[
                    PropDef { identifier: "constraint", kind: "pointer", subtype: None, label: Some(""), description: Some("Constraint to copy - may belong to a different object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Constraint"), lib_overridable: None, extra: &["struct_type(\"Constraint\")", "label(\"\")", "description(\"Constraint to copy - may belong to a different object\")", "never_null()", "required()", "rna_pointer_ref()"] },
                    PropDef { identifier: "new_constraint", kind: "pointer", subtype: None, label: Some(""), description: Some("New constraint"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Constraint"), lib_overridable: None, extra: &["struct_type(\"Constraint\")", "label(\"\")", "description(\"New constraint\")", "never_null()", "function_return()"] },
                ] },
        ],
    },
    StructDef {
        name: "VertexGroups", parent: None, sdna: Some("Object"), label: Some("Vertex Groups"), description: Some("Collection of vertex groups"), icon: None,
        extra: &["cprop.srna(\"VertexGroups\")", "sdna(\"Object\")", "label(\"Vertex Groups\")", "description(\"Collection of vertex groups\")"],
        properties: &[
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active Vertex Group"), description: Some("Vertex groups of the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_GEOM | ND_DATA, \"rna_Object_vertex_groups_update\""), funcs: Some("\"rna_Object_active_vertex_group_get\", \"rna_Object_active_vertex_group_set\""), items: None, struct_type: Some("VertexGroup"), lib_overridable: Some(true), extra: &["struct_type(\"VertexGroup\")", "funcs(\"rna_Object_active_vertex_group_get\", \"rna_Object_active_vertex_group_set\")", "editable()", "label(\"Active Vertex Group\")", "description(\"Vertex groups of the object\")", "update(NC_GEOM | ND_DATA, \"rna_Object_vertex_groups_update\")"] },
            PropDef { identifier: "active_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Vertex Group Index"), description: Some("Active index in vertex group array"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_GEOM | ND_DATA, \"rna_Object_vertex_groups_update\""), funcs: Some("\"rna_Object_active_vertex_group_index_get\", \"rna_Object_active_vertex_group_index_set\", \"rna_Object_active_vertex_group_index_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["animatable(false)", "funcs(\"rna_Object_active_vertex_group_index_get\", \"rna_Object_active_vertex_group_index_set\", \"rna_Object_active_vertex_group_index_range\")", "label(\"Active Vertex Group Index\")", "description(\"Active index in vertex group array\")", "update(NC_GEOM | ND_DATA, \"rna_Object_vertex_groups_update\")"] },
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_Object_vgroup_new", description: Some("Add vertex group to object"),
                extra: &["use_main()", "use_reports()", "description(\"Add vertex group to object\")"],
                params: &[
                    PropDef { identifier: "name", kind: "string", subtype: None, label: Some(""), description: Some("Vertex group name"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("\"Group\""), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Vertex group name\")", "default_value(\"Group\")"] },
                    PropDef { identifier: "group", kind: "pointer", subtype: None, label: Some(""), description: Some("New vertex group"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("VertexGroup"), lib_overridable: None, extra: &["struct_type(\"VertexGroup\")", "label(\"\")", "description(\"New vertex group\")", "never_null()", "function_return()"] },
                ] },
            FuncDef { identifier: "remove", callback: "rna_Object_vgroup_remove", description: Some("Delete vertex group from object"),
                extra: &["use_main()", "use_reports()", "description(\"Delete vertex group from object\")"],
                params: &[
                    PropDef { identifier: "group", kind: "pointer", subtype: None, label: Some(""), description: Some("Vertex group to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("VertexGroup"), lib_overridable: None, extra: &["struct_type(\"VertexGroup\")", "label(\"\")", "description(\"Vertex group to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ] },
            FuncDef { identifier: "clear", callback: "rna_Object_vgroup_clear", description: Some("Delete all vertex groups from object"),
                extra: &["use_main()", "use_reports()", "description(\"Delete all vertex groups from object\")"],
                params: &[
                ] },
        ],
    },
    StructDef {
        name: "ParticleSystems", parent: None, sdna: Some("Object"), label: Some("Particle Systems"), description: Some("Collection of particle systems"), icon: None,
        extra: &["cprop.srna(\"ParticleSystems\")", "sdna(\"Object\")", "label(\"Particle Systems\")", "description(\"Collection of particle systems\")"],
        properties: &[
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active Particle System"), description: Some("Active particle system being displayed"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: Some("\"rna_Object_active_particle_system_get\""), items: None, struct_type: Some("ParticleSystem"), lib_overridable: Some(true), extra: &["struct_type(\"ParticleSystem\")", "funcs(\"rna_Object_active_particle_system_get\")", "label(\"Active Particle System\")", "description(\"Active particle system being displayed\")", "update(NC_OBJECT | ND_DRAW)"] },
            PropDef { identifier: "active_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Particle System Index"), description: Some("Index of active particle system slot"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_Object_particle_update\""), funcs: Some("\"rna_Object_active_particle_system_index_get\", \"rna_Object_active_particle_system_index_set\", \"rna_Object_active_particle_system_index_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["animatable(false)", "funcs(\"rna_Object_active_particle_system_index_get\", \"rna_Object_active_particle_system_index_set\", \"rna_Object_active_particle_system_index_range\")", "label(\"Active Particle System Index\")", "description(\"Index of active particle system slot\")", "update(NC_OBJECT | ND_DRAW, \"rna_Object_particle_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "VertexGroup", parent: None, sdna: Some("bDeformGroup"), label: Some("Vertex Group"), description: Some("Group of vertices, used for armature deform and other purposes"), icon: Some("ICON_GROUP_VERTEX"),
        extra: &["animate_sdna(false)", "sdna(\"bDeformGroup\")", "label(\"Vertex Group\")", "description(\"Group of vertices, used for armature deform and other purposes\")", "icon(ICON_GROUP_VERTEX)"],
        properties: &[
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Vertex group name"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_GEOM | ND_DATA | NA_RENAME, \"rna_Object_internal_update_data_dependency\""), funcs: Some("nullptr, nullptr, \"rna_VertexGroup_name_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["label(\"Name\")", "description(\"Vertex group name\")", "name_property()", "funcs(nullptr, nullptr, \"rna_VertexGroup_name_set\")", "update(NC_GEOM | ND_DATA | NA_RENAME, \"rna_Object_internal_update_data_dependency\")"] },
            PropDef { identifier: "lock_weight", kind: "bool", subtype: None, label: Some(""), description: Some("Maintain the relative weights for the group"), sdna: Some("flag"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_GEOM | ND_DATA | NA_RENAME, \"rna_Object_internal_update_data\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["label(\"\")", "description(\"Maintain the relative weights for the group\")", "sdna(\"flag\")", "update(NC_GEOM | ND_DATA | NA_RENAME, \"rna_Object_internal_update_data\")"] },
            PropDef { identifier: "index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Index"), description: Some("Index number of the vertex group"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_VertexGroup_index_get\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["editable(false)", "funcs(\"rna_VertexGroup_index_get\")", "label(\"Index\")", "description(\"Index number of the vertex group\")"] },
        ],
        functions: &[
            FuncDef { identifier: "add", callback: "rna_VertexGroup_vertex_add", description: Some("Add vertices to the group"),
                extra: &["description(\"Add vertices to the group\")", "use_reports()", "use_self_id()"],
                params: &[
                    PropDef { identifier: "index", kind: "int_array", subtype: Some("1"), label: Some(""), description: Some("List of indices"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 0.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["dynamic()", "label(\"\")", "description(\"List of indices\")", "soft_range(0, 0)", "required()"] },
                    PropDef { identifier: "weight", kind: "float", subtype: None, label: Some(""), description: Some("Vertex weight"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Vertex weight\")", "range(0.0f, 1.0f)", "step(1)", "required()"] },
                    PropDef { identifier: "type", kind: "enum", subtype: None, label: Some(""), description: Some("Vertex assign mode"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: Some("assign_mode_items"), struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Vertex assign mode\")", "items(assign_mode_items)", "required()"] },
                ] },
            FuncDef { identifier: "remove", callback: "rna_VertexGroup_vertex_remove", description: Some("Remove vertices from the group"),
                extra: &["description(\"Remove vertices from the group\")", "use_reports()", "use_self_id()"],
                params: &[
                    PropDef { identifier: "index", kind: "int_array", subtype: Some("1"), label: Some(""), description: Some("List of indices"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 0.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["dynamic()", "label(\"\")", "description(\"List of indices\")", "soft_range(0, 0)", "required()"] },
                ] },
            FuncDef { identifier: "weight", callback: "rna_VertexGroup_weight", description: Some("Get a vertex weight from the group"),
                extra: &["description(\"Get a vertex weight from the group\")", "use_reports()", "use_self_id()"],
                params: &[
                    PropDef { identifier: "index", kind: "int", subtype: None, label: Some("Index"), description: Some("The index of the vertex"), sdna: None, sdna_flag: None, range: Some((0.0, 2147483647.0)), range_raw: Some("0, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Index\")", "description(\"The index of the vertex\")", "range(0, INT_MAX)", "required()"] },
                    PropDef { identifier: "weight", kind: "float", subtype: None, label: Some(""), description: Some("Vertex weight"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"\")", "description(\"Vertex weight\")", "range(0.0f, 1.0f)", "step(1)", "function_return()"] },
                ] },
        ],
    },
    StructDef {
        name: "MaterialSlot", parent: None, sdna: None, label: Some("Material Slot"), description: Some("Material slot in an object"), icon: Some("ICON_MATERIAL_DATA"),
        extra: &["label(\"Material Slot\")", "description(\"Material slot in an object\")", "icon(ICON_MATERIAL_DATA)", "path_func(\"rna_MaterialSlot_path\")"],
        properties: &[
            PropDef { identifier: "link", kind: "enum", subtype: None, label: Some("Link"), description: Some("Link material to object or the object's data"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_MaterialSlot_update\""), funcs: Some("\"rna_MaterialSlot_link_get\", \"rna_MaterialSlot_link_set\""), items: Some("link_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(link_items)", "funcs(\"rna_MaterialSlot_link_get\", \"rna_MaterialSlot_link_set\")", "label(\"Link\")", "description(\"Link material to object or the object's data\")", "update(NC_OBJECT | ND_DRAW, \"rna_MaterialSlot_update\")"] },
            PropDef { identifier: "material", kind: "pointer", subtype: None, label: Some("Material"), description: Some("Material data-block used by this material slot"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_MaterialSlot_update\""), funcs: Some("\"rna_MaterialSlot_material_get\", \"rna_MaterialSlot_material_set\", nullptr, \"rna_MaterialSlot_material_poll\""), items: None, struct_type: Some("Material"), lib_overridable: Some(true), extra: &["struct_type(\"Material\")", "editable()", "id_refcount()", "editable_func(\"rna_MaterialSlot_material_editable\")", "funcs(\"rna_MaterialSlot_material_get\", \"rna_MaterialSlot_material_set\", nullptr, \"rna_MaterialSlot_material_poll\")", "label(\"Material\")", "description(\"Material data-block used by this material slot\")", "update(NC_OBJECT | ND_DRAW, \"rna_MaterialSlot_update\")"] },
            PropDef { identifier: "slot_index", kind: "int", subtype: None, label: None, description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_MaterialSlot_index_get\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["editable(false)", "funcs(\"rna_MaterialSlot_index_get\")"] },
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Material slot name"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_MaterialSlot_name_get\", \"rna_MaterialSlot_name_length\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_MaterialSlot_name_get\", \"rna_MaterialSlot_name_length\")", "label(\"Name\")", "description(\"Material slot name\")", "editable(false)", "override_ignore()", "overridable_library(false)", "name_property()"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ObjectDisplay", parent: None, sdna: Some("Object"), label: Some("Object Display"), description: Some("Object display settings for 3D viewport"), icon: None,
        extra: &["label(\"Object Display\")", "description(\"Object display settings for 3D viewport\")", "sdna(\"Object\")", "nested(brna, \"Object\")", "path_func(\"rna_ObjectDisplay_path\")"],
        properties: &[
            PropDef { identifier: "show_shadows", kind: "bool", subtype: None, label: Some("Shadow"), description: Some("Object cast shadows in the 3D viewport"), sdna: Some("dtx"), sdna_flag: Some("OB_DRAW_NO_SHADOW_CAST [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"dtx\", OB_DRAW_NO_SHADOW_CAST)", "label(\"Shadow\")", "description(\"Object cast shadows in the 3D viewport\")", "update(NC_OBJECT | ND_DRAW)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ObjectLineArt", parent: None, sdna: Some("ObjectLineArt"), label: Some("Object Line Art"), description: Some("Object Line Art settings"), icon: None,
        extra: &["label(\"Object Line Art\")", "description(\"Object Line Art settings\")", "sdna(\"ObjectLineArt\")", "path_func(\"rna_ObjectLineArt_path\")"],
        properties: &[
            PropDef { identifier: "usage", kind: "enum", subtype: None, label: Some("Usage"), description: Some("How to use this object in Line Art calculation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_object_lineart_update\""), funcs: None, items: Some("prop_feature_line_usage_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(prop_feature_line_usage_items)", "label(\"Usage\")", "description(\"How to use this object in Line Art calculation\")", "update(\"rna_object_lineart_update\")"] },
            PropDef { identifier: "use_crease_override", kind: "bool", subtype: None, label: Some("Use Crease"), description: Some("Use this object's crease setting to overwrite scene global"), sdna: Some("flags"), sdna_flag: Some("OBJECT_LRT_OWN_CREASE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_object_lineart_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", OBJECT_LRT_OWN_CREASE)", "label(\"Use Crease\")", "description(\"Use this object's crease setting to overwrite scene global\")", "update(\"rna_object_lineart_update\")"] },
            PropDef { identifier: "crease_threshold", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Crease"), description: Some("Angles smaller than this will be treated as creases"), sdna: None, sdna_flag: None, range: None, range_raw: Some("0, DEG2RAD(180.0f)"), soft_range: None, step: Some(0.01), precision: Some(1), default_value: None, update: Some("\"rna_object_lineart_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0, DEG2RAD(180.0f))", "step(0.01f)", "precision(1)", "label(\"Crease\")", "description(\"Angles smaller than this will be treated as creases\")", "update(\"rna_object_lineart_update\")"] },
            PropDef { identifier: "use_intersection_priority_override", kind: "bool", subtype: None, label: Some("Use Intersection Priority"), description: Some("Use this object's intersection priority to override collection setting"), sdna: Some("flags"), sdna_flag: Some("OBJECT_LRT_OWN_INTERSECTION_PRIORITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_object_lineart_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", OBJECT_LRT_OWN_INTERSECTION_PRIORITY)", "label(\"Use Intersection Priority\")", "description(\"Use this object's intersection priority to override collection setting\")", "update(\"rna_object_lineart_update\")"] },
            PropDef { identifier: "intersection_priority", kind: "int", subtype: None, label: Some("Intersection Priority"), description: Some("The intersection line will be included into the object with the higher intersection priority value"), sdna: None, sdna_flag: None, range: Some((0.0, 255.0)), range_raw: Some("0, 255"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_GPENCIL | ND_SHADING, \"rna_object_lineart_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0, 255)", "label(\"Intersection Priority\")", "description(\"The intersection line will be included into the object with the \" \"higher intersection priority value\")", "update(NC_GPENCIL | ND_SHADING, \"rna_object_lineart_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ObjectLightLinking", parent: None, sdna: Some("Object"), label: Some("Object Light Linking"), description: None, icon: None,
        extra: &["label(\"Object Light Linking\")", "sdna(\"Object\")", "nested(brna, \"Object\")", "path_func(\"rna_ObjectLightLinking_path\")"],
        properties: &[
            PropDef { identifier: "receiver_collection", kind: "pointer", subtype: None, label: Some("Receiver Collection"), description: Some("Collection which defines light linking relation of this emitter"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_LightLinking_collection_update\""), funcs: Some("\"rna_LightLinking_receiver_collection_get\", \"rna_LightLinking_receiver_collection_set\""), items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["struct_type(\"Collection\")", "editable()", "id_refcount()", "funcs(\"rna_LightLinking_receiver_collection_get\", \"rna_LightLinking_receiver_collection_set\")", "label(\"Receiver Collection\")", "description(\"Collection which defines light linking relation of this emitter\")", "update(NC_OBJECT | ND_DRAW, \"rna_LightLinking_collection_update\")"] },
            PropDef { identifier: "blocker_collection", kind: "pointer", subtype: None, label: Some("Blocker Collection"), description: Some("Collection which defines objects which block light from this emitter"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_DRAW, \"rna_LightLinking_collection_update\""), funcs: Some("\"rna_LightLinking_blocker_collection_get\", \"rna_LightLinking_blocker_collection_set\""), items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["struct_type(\"Collection\")", "editable()", "id_refcount()", "funcs(\"rna_LightLinking_blocker_collection_get\", \"rna_LightLinking_blocker_collection_set\")", "label(\"Blocker Collection\")", "description(\"Collection which defines objects which block light from this emitter\")", "update(NC_OBJECT | ND_DRAW, \"rna_LightLinking_collection_update\")"] },
        ],
        functions: &[
        ],
    },
];


// ---------------------------------------------------------------------------
// Hand-written accessor logic over a local stand-in for the Object DNA
// struct and its sub-collections. Depsgraph tags and notifiers are returned
// as `ObjectUpdate` effects instead of being emitted into a real Main.
// Matrices use Blender's column-major layout (`m[col][row]`, translation in
// column 3). Quaternions are `(w, x, y, z)`.
// ---------------------------------------------------------------------------

/// Object types (`OB_*` in DNA_object_types.h).
pub mod object_type {
    pub const EMPTY: i32 = 0;
    pub const MESH: i32 = 1;
    pub const CURVES_LEGACY: i32 = 2;
    pub const SURF: i32 = 3;
    pub const FONT: i32 = 4;
    pub const MBALL: i32 = 5;
    pub const LAMP: i32 = 10;
    pub const CAMERA: i32 = 11;
    pub const SPEAKER: i32 = 12;
    pub const LIGHTPROBE: i32 = 13;
    pub const LATTICE: i32 = 22;
    pub const ARMATURE: i32 = 25;
    pub const GPENCIL_LEGACY: i32 = 26;
    pub const CURVES: i32 = 27;
    pub const POINTCLOUD: i32 = 28;
    pub const VOLUME: i32 = 29;
    pub const GREASE_PENCIL: i32 = 30;
}

/// Parent types (`PAR*`).
pub mod parent_type {
    pub const OBJECT: i32 = 0;
    pub const SKELETON: i32 = 4; // PARSKEL, also used for lattice parenting
    pub const VERTEX: i32 = 5;
    pub const VERTEX_3: i32 = 6;
    pub const BONE: i32 = 7;
}

/// Rotation modes (`ROT_MODE_*` in DNA_action_types.h).
pub mod rot_mode {
    pub const AXISANGLE: i32 = -1;
    pub const QUAT: i32 = 0;
    pub const XYZ: i32 = 1;
    pub const XZY: i32 = 2;
    pub const YXZ: i32 = 3;
    pub const YZX: i32 = 4;
    pub const ZXY: i32 = 5;
    pub const ZYX: i32 = 6;
    pub const MIN: i32 = AXISANGLE;
    pub const MAX: i32 = ZYX;
}

/// Transform lock bits (`OB_LOCK_*`).
pub mod lock {
    pub const LOCX: i32 = 1 << 0;
    pub const LOCY: i32 = 1 << 1;
    pub const LOCZ: i32 = 1 << 2;
    pub const ROTX: i32 = 1 << 3;
    pub const ROTY: i32 = 1 << 4;
    pub const ROTZ: i32 = 1 << 5;
    pub const SCALEX: i32 = 1 << 6;
    pub const SCALEY: i32 = 1 << 7;
    pub const SCALEZ: i32 = 1 << 8;
    pub const ROTW: i32 = 1 << 9;
    pub const ROT4D: i32 = 1 << 10;
}

/// Visibility flag bits (`OB_HIDE_*`).
pub mod hide {
    pub const VIEWPORT: i32 = 1 << 0;
    pub const SELECT: i32 = 1 << 1;
    pub const RENDER: i32 = 1 << 2;
    pub const PROBE_VOLUME: i32 = 1 << 11;
    pub const PROBE_CUBEMAP: i32 = 1 << 12;
    pub const PROBE_PLANAR: i32 = 1 << 13;
}

/// Mesh symmetry bits (`ME_SYMMETRY_*`).
pub mod symmetry {
    pub const X: i32 = 1 << 0;
    pub const Y: i32 = 1 << 1;
    pub const Z: i32 = 1 << 2;
}

pub const OB_MODE_EDIT: i32 = 1 << 0;
pub const OB_MODE_WEIGHT_PAINT: i32 = 1 << 3;
pub const ME_EDIT_MIRROR_VERTEX_GROUPS: i32 = 1 << 0;
/// Flag set on a copied constraint (`CONSTRAINT_OVERRIDE_LIBRARY_LOCAL`).
pub const CONSTRAINT_OVERRIDE_LIBRARY_LOCAL: i32 = 1 << 11;

/// Side effects the upstream update callbacks would trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectUpdate {
    RecalcTransform,
    RecalcShading,
    RecalcGeometry,
    RecalcSyncToEval,
    Relations,
    DrawNotifier,
    ParentNotifier,
    TransformNotifier,
    ShadingNotifier,
    MaterialLinksNotifier,
    VertexGroupNotifier,
    ConstraintAddedNotifier,
    ConstraintRemovedNotifier,
    ConstraintNotifier,
    ModifierAddedNotifier,
    ModifierRemovedNotifier,
    ModifierNotifier,
    GreasePencilEditedNotifier,
    CollectionSyncRemap,
    ParentSortReset,
}

/// The plain update-callback effect lists.
pub fn internal_update() -> Vec<ObjectUpdate> {
    vec![ObjectUpdate::RecalcTransform]
}
pub fn internal_update_draw() -> Vec<ObjectUpdate> {
    vec![ObjectUpdate::RecalcShading, ObjectUpdate::DrawNotifier]
}
pub fn hide_update() -> Vec<ObjectUpdate> {
    vec![
        ObjectUpdate::CollectionSyncRemap,
        ObjectUpdate::RecalcSyncToEval,
        ObjectUpdate::Relations,
        ObjectUpdate::DrawNotifier,
    ]
}
pub fn duplicator_visibility_update() -> Vec<ObjectUpdate> {
    vec![ObjectUpdate::RecalcGeometry]
}
pub fn internal_update_data() -> Vec<ObjectUpdate> {
    vec![ObjectUpdate::RecalcGeometry, ObjectUpdate::DrawNotifier]
}
pub fn internal_update_data_dependency() -> Vec<ObjectUpdate> {
    let mut out = vec![ObjectUpdate::Relations];
    out.extend(internal_update_data());
    out
}
pub fn dependency_update() -> Vec<ObjectUpdate> {
    vec![
        ObjectUpdate::RecalcTransform,
        ObjectUpdate::Relations,
        ObjectUpdate::ParentNotifier,
        ObjectUpdate::ParentSortReset,
    ]
}
pub fn vertex_groups_update() -> Vec<ObjectUpdate> {
    let mut out = vec![ObjectUpdate::VertexGroupNotifier];
    out.extend(internal_update_data());
    out
}
pub fn material_slot_update() -> Vec<ObjectUpdate> {
    vec![
        ObjectUpdate::RecalcTransform,
        ObjectUpdate::ShadingNotifier,
        ObjectUpdate::MaterialLinksNotifier,
        ObjectUpdate::Relations,
    ]
}
pub fn lineart_update() -> Vec<ObjectUpdate> {
    vec![ObjectUpdate::RecalcGeometry, ObjectUpdate::ModifierNotifier]
}
pub fn light_linking_collection_update() -> Vec<ObjectUpdate> {
    vec![
        ObjectUpdate::RecalcShading,
        ObjectUpdate::Relations,
        ObjectUpdate::DrawNotifier,
    ]
}
/// Grease-pencil update only fires for grease-pencil objects with data.
pub fn grease_pencil_update(object_type_value: i32, has_data: bool) -> Vec<ObjectUpdate> {
    if object_type_value == object_type::GREASE_PENCIL && has_data {
        vec![
            ObjectUpdate::RecalcGeometry,
            ObjectUpdate::GreasePencilEditedNotifier,
        ]
    } else {
        Vec::new()
    }
}

// --- small vector / quaternion / matrix helpers ---------------------------

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // (w, x, y, z)
pub type Mat4 = [[f32; 4]; 4]; // column-major: m[col][row]

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

/// Matrix product `a * b` (apply `b` first, then `a`).
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_mul_point(m: &Mat4, v: Vec3) -> Vec3 {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row];
    }
    out
}

/// Invert a 4x4 matrix (Gauss-Jordan); `None` when singular.
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap()
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for j in 0..8 {
            a[col][j] /= d;
        }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for j in 0..8 {
                    a[row][j] -= f * a[col][j];
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    Some(out)
}

pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len < 1e-12 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    }
}

/// Quaternion product `a * b` (apply `b` first, then `a`).
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

pub fn quat_from_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len < 1e-12 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let s = (angle * 0.5).sin() / len;
    [(angle * 0.5).cos(), axis[0] * s, axis[1] * s, axis[2] * s]
}

pub fn quat_to_axis_angle(q: Quat) -> (Vec3, f32) {
    let q = quat_normalize(q);
    let angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    let s = (1.0 - q[0] * q[0]).max(0.0).sqrt();
    if s < 1e-8 {
        ([0.0, 1.0, 0.0], 0.0)
    } else {
        ([q[1] / s, q[2] / s, q[3] / s], angle)
    }
}

pub fn quat_to_mat4(q: Quat) -> Mat4 {
    let [w, x, y, z] = quat_normalize(q);
    let mut m = mat4_identity();
    m[0][0] = 1.0 - 2.0 * (y * y + z * z);
    m[0][1] = 2.0 * (x * y + w * z);
    m[0][2] = 2.0 * (x * z - w * y);
    m[1][0] = 2.0 * (x * y - w * z);
    m[1][1] = 1.0 - 2.0 * (x * x + z * z);
    m[1][2] = 2.0 * (y * z + w * x);
    m[2][0] = 2.0 * (x * z + w * y);
    m[2][1] = 2.0 * (y * z - w * x);
    m[2][2] = 1.0 - 2.0 * (x * x + y * y);
    m
}

/// Quaternion from the upper 3x3 of a matrix (assumed rotation-like).
pub fn quat_from_mat4(m: &Mat4) -> Quat {
    // R[row][col] = m[col][row].
    let (r00, r01, r02) = (m[0][0], m[1][0], m[2][0]);
    let (r10, r11, r12) = (m[0][1], m[1][1], m[2][1]);
    let (r20, r21, r22) = (m[0][2], m[1][2], m[2][2]);
    let trace = r00 + r11 + r22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (r21 - r12) / s, (r02 - r20) / s, (r10 - r01) / s]
    } else if r00 > r11 && r00 > r22 {
        let s = (1.0 + r00 - r11 - r22).max(0.0).sqrt() * 2.0;
        [(r21 - r12) / s, 0.25 * s, (r01 + r10) / s, (r02 + r20) / s]
    } else if r11 > r22 {
        let s = (1.0 + r11 - r00 - r22).max(0.0).sqrt() * 2.0;
        [(r02 - r20) / s, (r01 + r10) / s, 0.25 * s, (r12 + r21) / s]
    } else {
        let s = (1.0 + r22 - r00 - r11).max(0.0).sqrt() * 2.0;
        [(r10 - r01) / s, (r02 + r20) / s, (r12 + r21) / s, 0.25 * s]
    };
    quat_normalize(q)
}

/// Axis order (first, middle, last) for an euler rotation mode.
fn euler_axes(mode: i32) -> Option<[usize; 3]> {
    match mode {
        rot_mode::XYZ => Some([0, 1, 2]),
        rot_mode::XZY => Some([0, 2, 1]),
        rot_mode::YXZ => Some([1, 0, 2]),
        rot_mode::YZX => Some([1, 2, 0]),
        rot_mode::ZXY => Some([2, 0, 1]),
        rot_mode::ZYX => Some([2, 1, 0]),
        _ => None,
    }
}

/// Euler angles (stored per axis) to quaternion for the given mode.
/// The first axis is applied first (extrinsic), matching Blender's
/// `XYZ` meaning R = Rz * Ry * Rx.
pub fn euler_to_quat(mode: i32, eul: Vec3) -> Quat {
    let axes = euler_axes(mode).unwrap_or([0, 1, 2]);
    let mut q = [1.0, 0.0, 0.0, 0.0];
    for &axis in axes.iter() {
        let mut unit = [0.0; 3];
        unit[axis] = 1.0;
        q = quat_mul(quat_from_axis_angle(unit, eul[axis]), q);
    }
    quat_normalize(q)
}

/// Quaternion to euler angles for the given mode (Tait-Bryan extraction).
pub fn quat_to_euler(mode: i32, q: Quat) -> Vec3 {
    let axes = euler_axes(mode).unwrap_or([0, 1, 2]);
    let (first, middle, last) = (axes[0], axes[1], axes[2]);
    // Parity of the (last, middle, first) permutation.
    let perm = [last, middle, first];
    let inversions = (0..3)
        .flat_map(|i| (i + 1..3).map(move |j| (i, j)))
        .filter(|&(i, j)| perm[i] > perm[j])
        .count();
    let s = if inversions % 2 == 0 { 1.0 } else { -1.0 };
    let m = quat_to_mat4(q);
    // R[row][col] = m[col][row].
    let sin_middle = (s * m[first][last]).clamp(-1.0, 1.0);
    let middle_angle = sin_middle.asin();
    let mut eul = [0.0; 3];
    if middle_angle.cos().abs() > 1e-6 {
        eul[last] = (-s * m[first][middle]).atan2(m[first][first]);
        eul[first] = (-s * m[middle][last]).atan2(m[last][last]);
    } else {
        // Gimbal lock: fold the first-axis angle into the last axis.
        eul[first] = 0.0;
        eul[last] = (-s * m[middle][first]).atan2(m[middle][middle]);
    }
    eul[middle] = middle_angle;
    eul
}

/// Compose a basis matrix from location, quaternion rotation and scale.
pub fn compose_mat4(loc: Vec3, quat: Quat, scale: Vec3) -> Mat4 {
    let mut m = quat_to_mat4(quat);
    for col in 0..3 {
        for row in 0..3 {
            m[col][row] *= scale[col];
        }
    }
    m[3][0] = loc[0];
    m[3][1] = loc[1];
    m[3][2] = loc[2];
    m
}

/// Decompose a matrix into location, quaternion and scale. A negative
/// determinant is folded into the X scale, as Blender's decomposition does.
pub fn decompose_mat4(m: &Mat4) -> (Vec3, Quat, Vec3) {
    let loc = [m[3][0], m[3][1], m[3][2]];
    let mut scale = [0.0; 3];
    for col in 0..3 {
        scale[col] =
            (m[col][0] * m[col][0] + m[col][1] * m[col][1] + m[col][2] * m[col][2]).sqrt();
    }
    // Determinant of the 3x3 part.
    let det = m[0][0] * (m[1][1] * m[2][2] - m[2][1] * m[1][2])
        - m[1][0] * (m[0][1] * m[2][2] - m[2][1] * m[0][2])
        + m[2][0] * (m[0][1] * m[1][2] - m[1][1] * m[0][2]);
    if det < 0.0 {
        scale[0] = -scale[0];
    }
    let mut rot = *m;
    for col in 0..3 {
        if scale[col].abs() > 1e-12 {
            for row in 0..3 {
                rot[col][row] /= scale[col];
            }
        }
    }
    (loc, quat_from_mat4(&rot), scale)
}

/// A named list entry (constraint / modifier / shader-fx stand-in).
#[derive(Debug, Clone, PartialEq)]
pub struct NamedItem {
    pub name: String,
    pub type_id: i32,
    pub flag: i32,
    pub active: bool,
}

impl NamedItem {
    pub fn new(name: &str, type_id: i32) -> Self {
        Self {
            name: name.to_string(),
            type_id,
            flag: 0,
            active: false,
        }
    }
}

/// Make `name` unique within a named list by appending `.001`, ...
pub fn unique_item_name(items: &[NamedItem], name: &str) -> String {
    if !items.iter().any(|i| i.name == name) {
        return name.to_string();
    }
    for n in 1..1000 {
        let candidate = format!("{name}.{n:03}");
        if !items.iter().any(|i| i.name == candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Move a list entry; `false` when either index is out of range.
pub fn list_move<T>(items: &mut Vec<T>, from: i32, to: i32) -> bool {
    if from == to {
        return true;
    }
    if from < 0 || to < 0 || from as usize >= items.len() || to as usize >= items.len() {
        return false;
    }
    let item = items.remove(from as usize);
    items.insert(to as usize, item);
    true
}

/// One vertex group with sparse vertex weights.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VertexGroup {
    pub name: String,
    pub weights: Vec<(i32, f32)>,
}

/// Weight assignment modes (`WEIGHT_*`).
pub mod weight_mode {
    pub const REPLACE: i32 = 1;
    pub const ADD: i32 = 2;
    pub const SUBTRACT: i32 = 3;
}

impl VertexGroup {
    pub fn weight_of(&self, index: i32) -> Option<f32> {
        self.weights.iter().find(|(i, _)| *i == index).map(|(_, w)| *w)
    }

    /// Add vertices with replace/add/subtract semantics, clamped to 0..=1.
    pub fn vertex_add(&mut self, indices: &[i32], weight: f32, assign_mode: i32) {
        for &index in indices {
            let current = self.weight_of(index).unwrap_or(0.0);
            let new = match assign_mode {
                weight_mode::ADD => current + weight,
                weight_mode::SUBTRACT => current - weight,
                _ => weight,
            }
            .clamp(0.0, 1.0);
            match self.weights.iter_mut().find(|(i, _)| *i == index) {
                Some(entry) => entry.1 = new,
                None => self.weights.push((index, new)),
            }
        }
    }

    pub fn vertex_remove(&mut self, indices: &[i32]) {
        self.weights.retain(|(i, _)| !indices.contains(i));
    }
}

/// One material slot: material name plus the object/data link bit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialSlot {
    pub material: Option<String>,
    pub material_is_gp: bool,
    /// Link to object (true) or to data (false): `matbits`.
    pub link_object: bool,
}

impl MaterialSlot {
    /// `link` enum value: 1 = OBJECT, 0 = DATA.
    pub fn link(&self) -> i32 {
        if self.link_object {
            1
        } else {
            0
        }
    }
    pub fn set_link(&mut self, value: i32) {
        self.link_object = value != 0;
    }
    pub fn name(&self) -> &str {
        self.material.as_deref().unwrap_or("")
    }
    pub fn path(index: usize) -> String {
        format!("material_slots[{index}]")
    }
}

/// Material poll: grease-pencil objects take GP materials only, everything
/// else takes non-GP materials only.
pub fn material_poll(object_type_value: i32, material_is_gp: bool) -> bool {
    if object_type_value == object_type::GREASE_PENCIL {
        material_is_gp
    } else {
        !material_is_gp
    }
}

/// Whether an object type supports vertex groups
/// (`OB_TYPE_SUPPORT_VGROUP`: mesh, lattice, grease pencil).
pub fn supports_vertex_groups(object_type_value: i32) -> bool {
    matches!(
        object_type_value,
        object_type::MESH | object_type::LATTICE | object_type::GREASE_PENCIL
    )
}

/// Whether vertex parenting is offered for a parent type
/// (`OB_TYPE_SUPPORT_PARVERT`: mesh, font, curve, lattice, armature,
/// grease pencil).
pub fn supports_vertex_parent(object_type_value: i32) -> bool {
    matches!(
        object_type_value,
        object_type::MESH
            | object_type::FONT
            | object_type::CURVES_LEGACY
            | object_type::LATTICE
            | object_type::ARMATURE
            | object_type::GREASE_PENCIL
    )
}

/// RNA struct name for the `data` pointer of an object type
/// (`rna_Object_data_typef`).
pub fn data_type_name(object_type_value: i32) -> &'static str {
    match object_type_value {
        object_type::EMPTY => "Image",
        object_type::MESH => "Mesh",
        object_type::CURVES_LEGACY | object_type::SURF | object_type::FONT => "Curve",
        object_type::MBALL => "MetaBall",
        object_type::LAMP => "Light",
        object_type::CAMERA => "Camera",
        object_type::LATTICE => "Lattice",
        object_type::ARMATURE => "Armature",
        object_type::SPEAKER => "Speaker",
        object_type::LIGHTPROBE => "LightProbe",
        object_type::GPENCIL_LEGACY => "Annotation",
        object_type::GREASE_PENCIL => "GreasePencil",
        object_type::CURVES => "Curves",
        object_type::POINTCLOUD => "PointCloud",
        object_type::VOLUME => "Volume",
        _ => "ID",
    }
}

/// Generic object-type poll functions.
pub fn object_poll(expected_type: i32, candidate_type: i32) -> bool {
    expected_type == candidate_type
}

/// Parent-type enum items offered for a parent of the given type
/// (`rna_Object_parent_type_itemf`). `None` parent offers OBJECT only.
pub fn parent_type_items_for(parent: Option<i32>) -> Vec<&'static EnumItem> {
    let mut out = Vec::new();
    let mut push_value = |value: i32, skip: usize| {
        if let Some(item) = PARENT_TYPE_ITEMS.iter().skip(skip).find(|i| i.value == value) {
            out.push(item);
        }
    };
    push_value(parent_type::OBJECT, 0);
    if let Some(par_type) = parent {
        if par_type == object_type::LATTICE {
            // Skipping the first two entries makes PARSKEL resolve to the
            // LATTICE item instead of ARMATURE.
            push_value(parent_type::SKELETON, 2);
        } else if par_type == object_type::ARMATURE {
            push_value(parent_type::SKELETON, 1);
            push_value(parent_type::BONE, 0);
        }
        if supports_vertex_parent(par_type) {
            push_value(parent_type::VERTEX, 0);
            push_value(parent_type::VERTEX_3, 0);
        }
    }
    out
}

/// Instance-type enum items by object type (`rna_Object_instance_type_itemf`).
pub fn instance_type_items_for(object_type_value: i32) -> &'static [EnumItem] {
    match object_type_value {
        object_type::EMPTY => INSTANCE_ITEMS_EMPTY,
        object_type::FONT => INSTANCE_ITEMS_FONT,
        _ => INSTANCE_ITEMS_NOGROUP,
    }
}

/// Local model of the Object fields the accessors in this file touch.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub name: String,
    pub object_type: i32,
    pub mode: i32,
    pub loc: Vec3,
    pub rot_euler: Vec3,
    pub quat: Quat,
    pub rot_axis: Vec3,
    pub rot_angle: f32,
    pub rot_mode: i32,
    pub scale: Vec3,
    pub parent_name: Option<String>,
    pub parent_type_value: i32,
    pub parent_bone: String,
    pub parent_inverse: Mat4,
    pub matrix_world: Mat4,
    pub protect_flag: i32,
    pub visibility_flag: i32,
    pub empty_draw_type: i32,
    pub data_name: Option<String>,
    pub data_is_image: bool,
    pub evaluated: bool,
    pub instance_collection: Option<String>,
    pub vertex_groups: Vec<VertexGroup>,
    /// 1-based active vertex-group index (0 = none), as stored upstream.
    pub active_vertex_group: i32,
    pub material_slots: Vec<MaterialSlot>,
    /// 1-based active material index (0 = none).
    pub active_material: i32,
    pub particle_system_names: Vec<String>,
    pub active_particle_system: i32,
    pub shape_key_names: Vec<String>,
    /// 1-based active shape-key index.
    pub active_shape_key: i32,
    pub constraints: Vec<NamedItem>,
    pub modifiers: Vec<NamedItem>,
    pub shader_fx: Vec<NamedItem>,
    pub bound_box: Option<(Vec3, Vec3)>,
    pub mesh_symmetry: i32,
    pub mesh_edit_flag: i32,
    pub lightgroup: String,
    pub light_linking_receiver: Option<String>,
    pub light_linking_blocker: Option<String>,
    pub uv_layer_names: Vec<String>,
    pub color_layer_names: Vec<String>,
    pub has_field_settings: bool,
    pub has_collision_settings: bool,
}

impl Default for Object {
    fn default() -> Self {
        Self {
            name: String::new(),
            object_type: object_type::EMPTY,
            mode: 0,
            loc: [0.0; 3],
            rot_euler: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            rot_axis: [0.0, 1.0, 0.0],
            rot_angle: 0.0,
            rot_mode: rot_mode::XYZ,
            scale: [1.0; 3],
            parent_name: None,
            parent_type_value: parent_type::OBJECT,
            parent_bone: String::new(),
            parent_inverse: mat4_identity(),
            matrix_world: mat4_identity(),
            protect_flag: 0,
            visibility_flag: 0,
            empty_draw_type: 2,
            data_name: None,
            data_is_image: false,
            evaluated: false,
            instance_collection: None,
            vertex_groups: Vec::new(),
            active_vertex_group: 0,
            material_slots: Vec::new(),
            active_material: 0,
            particle_system_names: Vec::new(),
            active_particle_system: 0,
            shape_key_names: Vec::new(),
            active_shape_key: 0,
            constraints: Vec::new(),
            modifiers: Vec::new(),
            shader_fx: Vec::new(),
            bound_box: None,
            mesh_symmetry: 0,
            mesh_edit_flag: 0,
            lightgroup: String::new(),
            light_linking_receiver: None,
            light_linking_blocker: None,
            uv_layer_names: Vec::new(),
            color_layer_names: Vec::new(),
            has_field_settings: false,
            has_collision_settings: false,
        }
    }
}

impl Object {
    /// Quaternion for the current rotation mode.
    pub fn rotation_quat(&self) -> Quat {
        match self.rot_mode {
            rot_mode::QUAT => quat_normalize(self.quat),
            rot_mode::AXISANGLE => quat_from_axis_angle(self.rot_axis, self.rot_angle),
            mode => euler_to_quat(mode, self.rot_euler),
        }
    }

    fn store_quat_in_mode(&mut self, q: Quat) {
        match self.rot_mode {
            rot_mode::QUAT => self.quat = quat_normalize(q),
            rot_mode::AXISANGLE => {
                let (axis, angle) = quat_to_axis_angle(q);
                self.rot_axis = axis;
                self.rot_angle = angle;
            }
            mode => self.rot_euler = quat_to_euler(mode, q),
        }
        // Keep the other representations in sync as well.
        self.quat = quat_normalize(q);
        if self.rot_mode != rot_mode::AXISANGLE {
            let (axis, angle) = quat_to_axis_angle(q);
            self.rot_axis = axis;
            self.rot_angle = angle;
        }
        if euler_axes(self.rot_mode).is_none() {
            self.rot_euler = quat_to_euler(rot_mode::XYZ, q);
        }
    }

    /// `rotation_mode` setter: convert the stored rotation to the new
    /// mode, then clamp the mode into range.
    pub fn set_rotation_mode(&mut self, value: i32) {
        let q = self.rotation_quat();
        self.rot_mode = value.clamp(rot_mode::MIN, rot_mode::MAX);
        self.store_quat_in_mode(q);
    }

    /// `rotation_axis_angle` get/set: `[angle, axis_x, axis_y, axis_z]`.
    pub fn rotation_axis_angle(&self) -> [f32; 4] {
        [self.rot_angle, self.rot_axis[0], self.rot_axis[1], self.rot_axis[2]]
    }
    pub fn set_rotation_axis_angle(&mut self, value: [f32; 4]) {
        self.rot_angle = value[0];
        self.rot_axis = [value[1], value[2], value[3]];
    }

    /// `matrix_basis`: local transform from loc/rot/scale.
    pub fn matrix_basis(&self) -> Mat4 {
        compose_mat4(self.loc, self.rotation_quat(), self.scale)
    }

    /// Apply a matrix as the new basis (`BKE_object_apply_mat4` without
    /// parenting): decompose into loc/rot/scale.
    pub fn apply_matrix_basis(&mut self, m: &Mat4) {
        let (loc, quat, scale) = decompose_mat4(m);
        self.loc = loc;
        self.scale = scale;
        self.store_quat_in_mode(quat);
    }

    pub fn set_matrix_basis(&mut self, m: &Mat4) {
        self.apply_matrix_basis(m);
    }

    /// `matrix_local`: parent-inverse combined with the basis matrix.
    pub fn matrix_local(&self) -> Mat4 {
        mat4_mul(&self.parent_inverse, &self.matrix_basis())
    }

    /// `matrix_local` setter: undo the parent inverse before applying.
    pub fn set_matrix_local(&mut self, m: &Mat4) {
        let local = if self.parent_name.is_some() {
            match mat4_invert(&self.parent_inverse) {
                Some(inv) => mat4_mul(&inv, m),
                None => *m,
            }
        } else {
            *m
        };
        self.apply_matrix_basis(&local);
    }

    /// `matrix_world` get/set: the evaluated world matrix is stored
    /// directly; its update callback decomposes it back into loc/rot/scale
    /// (with parenting) and tags a transform recalc.
    pub fn set_matrix_world(&mut self, m: &Mat4) {
        self.matrix_world = *m;
    }
    pub fn matrix_world_update(&mut self) -> Vec<ObjectUpdate> {
        let world = self.matrix_world;
        self.apply_matrix_basis(&world);
        internal_update()
    }

    /// `dimensions`: bound-box size scaled by absolute scale.
    pub fn dimensions(&self) -> Vec3 {
        match self.bound_box {
            Some((min, max)) => [
                (max[0] - min[0]) * self.scale[0].abs(),
                (max[1] - min[1]) * self.scale[1].abs(),
                (max[2] - min[2]) * self.scale[2].abs(),
            ],
            None => [0.0; 3],
        }
    }

    /// `dimensions` setter: rescale so the bound box reaches the size,
    /// keeping the sign of each scale axis.
    pub fn set_dimensions(&mut self, dims: Vec3) {
        if let Some((min, max)) = self.bound_box {
            for axis in 0..3 {
                let size = max[axis] - min[axis];
                if size.abs() > 1e-12 {
                    let sign = if self.scale[axis] < 0.0 { -1.0 } else { 1.0 };
                    self.scale[axis] = sign * dims[axis] / size;
                }
            }
        }
    }

    /// `bound_box` corners (8), or all zeros without bounds.
    pub fn bound_box_corners(&self) -> [Vec3; 8] {
        match self.bound_box {
            Some((min, max)) => [
                [min[0], min[1], min[2]],
                [min[0], max[1], min[2]],
                [max[0], max[1], min[2]],
                [max[0], min[1], min[2]],
                [min[0], min[1], max[2]],
                [min[0], max[1], max[2]],
                [max[0], max[1], max[2]],
                [max[0], min[1], max[2]],
            ],
            None => [[0.0; 3]; 8],
        }
    }

    // -- editability (transform locks) --

    pub fn location_editable(&self, index: usize) -> bool {
        let bit = [lock::LOCX, lock::LOCY, lock::LOCZ][index.min(2)];
        self.protect_flag & bit == 0
    }
    pub fn scale_editable(&self, index: usize) -> bool {
        let bit = [lock::SCALEX, lock::SCALEY, lock::SCALEZ][index.min(2)];
        self.protect_flag & bit == 0
    }
    pub fn rotation_euler_editable(&self, index: usize) -> bool {
        let bit = [lock::ROTX, lock::ROTY, lock::ROTZ][index.min(2)];
        self.protect_flag & bit == 0
    }
    pub fn rotation_4d_editable(&self, index: usize) -> bool {
        if self.protect_flag & lock::ROT4D == 0 {
            return true;
        }
        let bit = [lock::ROTW, lock::ROTX, lock::ROTY, lock::ROTZ][index.min(3)];
        self.protect_flag & bit == 0
    }

    // -- data pointer --

    /// `data` setter rules: no assignment in edit mode; null only for
    /// empties; evaluated/original must match; empties only take images.
    /// Returns an error message when rejected.
    pub fn set_data(
        &mut self,
        data: Option<&str>,
        data_is_image: bool,
        data_evaluated: bool,
    ) -> Result<(), &'static str> {
        if self.mode & OB_MODE_EDIT != 0 {
            return Ok(());
        }
        if data.is_none() && self.object_type != object_type::EMPTY {
            return Ok(());
        }
        if data.is_some() && data_evaluated != self.evaluated {
            return Err(
                "Can only assign evaluated data to evaluated object, or original data to original object",
            );
        }
        if self.object_type == object_type::EMPTY {
            self.data_name = None;
            self.data_is_image = false;
            if data.is_none() || data_is_image {
                self.data_name = data.map(|s| s.to_string());
                self.data_is_image = data_is_image;
            }
        } else {
            self.data_name = data.map(|s| s.to_string());
            self.data_is_image = data_is_image;
        }
        Ok(())
    }

    // -- parenting --

    /// Parent setter (the editor's parent_set also recomputes the parent
    /// inverse; here clearing the parent resets it to identity).
    pub fn set_parent(&mut self, parent: Option<&str>) {
        self.parent_name = parent.map(|s| s.to_string());
        if parent.is_none() {
            self.parent_inverse = mat4_identity();
        }
    }

    /// Parent-type setter: a no-op when unchanged (preserving the parent
    /// inverse), otherwise stored. Returns whether it changed.
    pub fn set_parent_type(&mut self, value: i32) -> bool {
        if self.parent_type_value == value {
            return false;
        }
        self.parent_type_value = value;
        true
    }

    pub fn set_parent_bone(&mut self, value: &str) {
        self.parent_bone = value.to_string();
    }

    pub fn set_empty_display_type(&mut self, value: i32) {
        self.empty_draw_type = value;
    }

    /// Instance-collection setter with the cycle guard as an input flag.
    pub fn set_instance_collection(
        &mut self,
        collection: Option<&str>,
        would_cycle: bool,
    ) -> Result<(), &'static str> {
        if would_cycle {
            return Err(
                "Cannot set instance-collection as object belongs (directly or indirectly) in collection being instanced, thus causing a dependency cycle",
            );
        }
        if self.object_type == object_type::EMPTY {
            self.instance_collection = collection.map(|s| s.to_string());
            Ok(())
        } else {
            Err("Only empty objects support collection instances")
        }
    }

    // -- vertex groups --

    pub fn vertex_group_index(&self, name: &str) -> i32 {
        if !supports_vertex_groups(self.object_type) {
            return -1;
        }
        self.vertex_groups
            .iter()
            .position(|g| g.name == name)
            .map(|i| i as i32)
            .unwrap_or(-1)
    }

    /// Rename a group, uniquifying against the others.
    pub fn vertex_group_set_name(&mut self, index: usize, value: &str) {
        if !supports_vertex_groups(self.object_type) || index >= self.vertex_groups.len() {
            return;
        }
        let others: Vec<NamedItem> = self
            .vertex_groups
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, g)| NamedItem::new(&g.name, 0))
            .collect();
        self.vertex_groups[index].name = unique_item_name(&others, value);
    }

    pub fn active_vertex_group_index(&self) -> i32 {
        if !supports_vertex_groups(self.object_type) {
            return -1;
        }
        self.active_vertex_group - 1
    }
    pub fn set_active_vertex_group_index(&mut self, value: i32) {
        if supports_vertex_groups(self.object_type) {
            self.active_vertex_group = value + 1;
        }
    }
    pub fn active_vertex_group_index_range(&self) -> (i32, i32) {
        if !supports_vertex_groups(self.object_type) {
            return (0, 0);
        }
        (0, (self.vertex_groups.len() as i32 - 1).max(0))
    }
    pub fn active_vertex_group(&self) -> Option<&VertexGroup> {
        if !supports_vertex_groups(self.object_type) {
            return None;
        }
        let idx = self.active_vertex_group - 1;
        if idx < 0 {
            None
        } else {
            self.vertex_groups.get(idx as usize)
        }
    }
    /// Set active group by name; error mirrors the upstream report.
    pub fn set_active_vertex_group(&mut self, name: &str) -> Result<(), String> {
        if !supports_vertex_groups(self.object_type) {
            return Ok(());
        }
        let index = self.vertex_group_index(name);
        if index == -1 {
            return Err(format!(
                "VertexGroup '{name}' not found in object '{}'",
                self.name
            ));
        }
        self.active_vertex_group = index + 1;
        Ok(())
    }

    /// Name at a 1-based group index (empty when missing/unsupported).
    pub fn vgroup_name_at(&self, index: i32) -> String {
        if !supports_vertex_groups(self.object_type) || index < 1 {
            return String::new();
        }
        self.vertex_groups
            .get((index - 1) as usize)
            .map(|g| g.name.clone())
            .unwrap_or_default()
    }
    /// 1-based index for a name, 0 when unknown, -1 when unsupported.
    pub fn vgroup_name_index(&self, value: &str) -> i32 {
        if !supports_vertex_groups(self.object_type) {
            return -1;
        }
        self.vertex_group_index(value) + 1
    }
    /// Keep a group name only when it exists.
    pub fn vgroup_name_validated(&self, value: &str) -> String {
        if supports_vertex_groups(self.object_type)
            && self.vertex_groups.iter().any(|g| g.name == value)
        {
            value.to_string()
        } else {
            String::new()
        }
    }
    pub fn uv_layer_name_validated(&self, value: &str) -> String {
        if self.object_type == object_type::MESH
            && self.data_name.is_some()
            && self.uv_layer_names.iter().any(|n| n == value)
        {
            value.to_string()
        } else {
            String::new()
        }
    }
    pub fn color_layer_name_validated(&self, value: &str) -> String {
        if self.object_type == object_type::MESH
            && self.data_name.is_some()
            && self.color_layer_names.iter().any(|n| n == value)
        {
            value.to_string()
        } else {
            String::new()
        }
    }

    /// `vertex_groups.new(name)`.
    pub fn vgroup_new(&mut self, name: &str) -> Result<usize, String> {
        if !supports_vertex_groups(self.object_type) {
            return Err(format!(
                "VertexGroups.new() is not supported for '{}' objects",
                enum_by_value(RNA_ENUM_OBJECT_TYPE_ITEMS, self.object_type)
                    .map(|i| i.name)
                    .unwrap_or("Unknown")
            ));
        }
        let items: Vec<NamedItem> = self
            .vertex_groups
            .iter()
            .map(|g| NamedItem::new(&g.name, 0))
            .collect();
        let unique = unique_item_name(&items, name);
        self.vertex_groups.push(VertexGroup {
            name: unique,
            weights: Vec::new(),
        });
        Ok(self.vertex_groups.len() - 1)
    }

    pub fn vgroup_remove(&mut self, name: &str) -> Result<(), String> {
        if !supports_vertex_groups(self.object_type) {
            return Err("VertexGroups.remove() is not supported for this object".into());
        }
        match self.vertex_groups.iter().position(|g| g.name == name) {
            Some(i) => {
                self.vertex_groups.remove(i);
                Ok(())
            }
            None => Err(format!(
                "DeformGroup '{name}' not in object '{}'",
                self.name
            )),
        }
    }

    pub fn vgroup_clear(&mut self) -> Result<(), String> {
        if !supports_vertex_groups(self.object_type) {
            return Err("VertexGroups.clear() is not supported for this object".into());
        }
        self.vertex_groups.clear();
        self.active_vertex_group = 0;
        Ok(())
    }

    /// `VertexGroup.add/remove/weight` with edit-mode and bounds checks.
    pub fn vertex_group_add(
        &mut self,
        group: usize,
        indices: &[i32],
        weight: f32,
        assign_mode: i32,
    ) -> Result<(), &'static str> {
        if self.mode & OB_MODE_EDIT != 0 {
            return Err("VertexGroup.add(): cannot be called while object is in edit mode");
        }
        if let Some(g) = self.vertex_groups.get_mut(group) {
            g.vertex_add(indices, weight, assign_mode);
        }
        Ok(())
    }
    pub fn vertex_group_remove(
        &mut self,
        group: usize,
        indices: &[i32],
        vertex_count: i32,
    ) -> Result<(), String> {
        if self.mode & OB_MODE_EDIT != 0 {
            return Err(
                "VertexGroup.remove(): cannot be called while object is in edit mode".into(),
            );
        }
        for &index in indices {
            if index < 0 || index >= vertex_count {
                return Err(format!(
                    "VertexGroup.remove(): list contains invalid index {index} (expected between 0 and {vertex_count})"
                ));
            }
        }
        if let Some(g) = self.vertex_groups.get_mut(group) {
            g.vertex_remove(indices);
        }
        Ok(())
    }
    pub fn vertex_group_weight(&self, group: usize, index: i32) -> Result<f32, &'static str> {
        match self
            .vertex_groups
            .get(group)
            .and_then(|g| g.weight_of(index))
        {
            Some(w) => Ok(w),
            None => Err("Vertex not in group"),
        }
    }

    // -- materials --

    pub fn active_material_index(&self) -> i32 {
        (self.active_material - 1).max(0)
    }
    pub fn set_active_material_index(&mut self, value: i32) {
        let clamped = value.min(self.material_slots.len() as i32 - 1).max(0);
        self.active_material = clamped + 1;
    }
    pub fn active_material_index_range(&self) -> (i32, i32) {
        (0, (self.material_slots.len() as i32 - 1).max(0))
    }
    pub fn active_material(&self) -> Option<&str> {
        if self.material_slots.is_empty() || self.active_material < 1 {
            return None;
        }
        self.material_slots
            .get((self.active_material - 1) as usize)
            .and_then(|s| s.material.as_deref())
    }
    /// Assign a material to the active slot.
    pub fn set_active_material(&mut self, material: Option<&str>) {
        if self.active_material >= 1 {
            if let Some(slot) = self
                .material_slots
                .get_mut((self.active_material - 1) as usize)
            {
                slot.material = material.map(|s| s.to_string());
            }
        }
    }
    /// Editability of the active material / a slot, given ID editability
    /// of the object and its data.
    pub fn material_editable(
        &self,
        index: usize,
        object_editable: bool,
        data_editable: bool,
        has_main: bool,
    ) -> bool {
        if !has_main {
            return false;
        }
        match self.material_slots.get(index) {
            Some(slot) if slot.link_object => object_editable,
            Some(_) => self.data_name.is_some() && data_editable,
            None => object_editable,
        }
    }

    // -- particle systems / shape keys --

    pub fn active_particle_system_index_range(&self) -> (i32, i32) {
        (0, (self.particle_system_names.len() as i32 - 1).max(0))
    }
    pub fn active_particle_system(&self) -> Option<&str> {
        self.particle_system_names
            .get(self.active_particle_system.max(0) as usize)
            .map(|s| s.as_str())
    }

    pub fn active_shape_key_index(&self) -> i32 {
        (self.active_shape_key - 1).max(0)
    }
    pub fn set_active_shape_key_index(&mut self, value: i32) {
        self.active_shape_key = value + 1;
    }
    pub fn active_shape_key_index_range(&self) -> (i32, i32) {
        (0, (self.shape_key_names.len() as i32 - 1).max(0))
    }
    pub fn active_shape_key(&self) -> Option<&str> {
        if self.active_shape_key < 1 {
            return None;
        }
        self.shape_key_names
            .get((self.active_shape_key - 1) as usize)
            .map(|s| s.as_str())
    }

    // -- constraints / modifiers / shader fx --

    pub fn active_constraint(&self) -> Option<&NamedItem> {
        self.constraints.iter().find(|c| c.active)
    }
    pub fn set_active_constraint(&mut self, name: Option<&str>) {
        for c in &mut self.constraints {
            c.active = Some(c.name.as_str()) == name;
        }
    }
    pub fn constraint_new(&mut self, name: &str, type_id: i32) -> usize {
        let unique = unique_item_name(&self.constraints, name);
        self.constraints.push(NamedItem::new(&unique, type_id));
        self.constraints.len() - 1
    }
    pub fn constraint_remove(&mut self, name: &str) -> Result<Vec<ObjectUpdate>, String> {
        match self.constraints.iter().position(|c| c.name == name) {
            Some(i) => {
                self.constraints.remove(i);
                self.set_active_constraint(None);
                Ok(vec![ObjectUpdate::ConstraintRemovedNotifier])
            }
            None => Err(format!(
                "Constraint '{name}' not found in object '{}'",
                self.name
            )),
        }
    }
    /// Remove by indices; an empty list removes all.
    pub fn constraints_remove(&mut self, indices: &[i32]) {
        if indices.is_empty() {
            self.constraints.clear();
        } else {
            let mut sorted: Vec<i32> = indices.to_vec();
            sorted.sort_unstable_by(|a, b| b.cmp(a));
            for i in sorted {
                if i >= 0 && (i as usize) < self.constraints.len() {
                    self.constraints.remove(i as usize);
                }
            }
        }
        self.set_active_constraint(None);
    }
    pub fn constraints_clear(&mut self) -> Vec<ObjectUpdate> {
        self.constraints.clear();
        vec![ObjectUpdate::ConstraintRemovedNotifier]
    }
    pub fn constraint_move(&mut self, from: i32, to: i32) -> Result<Vec<ObjectUpdate>, String> {
        if from == to {
            return Ok(Vec::new());
        }
        if list_move(&mut self.constraints, from, to) {
            Ok(vec![ObjectUpdate::ConstraintNotifier])
        } else {
            Err(format!("Could not move constraint from index '{from}' to '{to}'"))
        }
    }
    /// Copy a constraint; the copy is flagged override-library-local.
    pub fn constraint_copy(&mut self, name: &str) -> Option<usize> {
        let src = self.constraints.iter().find(|c| c.name == name)?.clone();
        let unique = unique_item_name(&self.constraints, &src.name);
        let mut copy = src;
        copy.name = unique;
        copy.flag |= CONSTRAINT_OVERRIDE_LIBRARY_LOCAL;
        copy.active = false;
        self.constraints.push(copy);
        Some(self.constraints.len() - 1)
    }

    pub fn modifier_new(&mut self, name: &str, type_id: i32) -> usize {
        let unique = unique_item_name(&self.modifiers, name);
        self.modifiers.push(NamedItem::new(&unique, type_id));
        self.modifiers.len() - 1
    }
    pub fn modifier_remove(&mut self, name: &str) -> bool {
        match self.modifiers.iter().position(|m| m.name == name) {
            Some(i) => {
                self.modifiers.remove(i);
                true
            }
            None => false,
        }
    }
    pub fn modifiers_clear(&mut self) {
        self.modifiers.clear();
    }
    pub fn modifier_move(&mut self, from: i32, to: i32) -> Result<(), String> {
        if from < 0 || from as usize >= self.modifiers.len() {
            return Err(format!("Invalid original modifier index '{from}'"));
        }
        if list_move(&mut self.modifiers, from, to) {
            Ok(())
        } else {
            Err(format!("Could not move modifier from index '{from}' to '{to}'"))
        }
    }
    pub fn active_modifier(&self) -> Option<&NamedItem> {
        self.modifiers.iter().find(|m| m.active)
    }
    pub fn set_active_modifier(&mut self, name: Option<&str>) -> Result<(), String> {
        if let Some(name) = name {
            if !self.modifiers.iter().any(|m| m.name == name) {
                return Err(format!(
                    "Modifier \"{name}\" is not in the object's modifier list"
                ));
            }
        }
        for m in &mut self.modifiers {
            m.active = Some(m.name.as_str()) == name;
        }
        Ok(())
    }

    pub fn shaderfx_new(&mut self, name: &str, type_id: i32) -> usize {
        let unique = unique_item_name(&self.shader_fx, name);
        self.shader_fx.push(NamedItem::new(&unique, type_id));
        self.shader_fx.len() - 1
    }
    pub fn shaderfx_remove(&mut self, name: &str) -> bool {
        match self.shader_fx.iter().position(|m| m.name == name) {
            Some(i) => {
                self.shader_fx.remove(i);
                true
            }
            None => false,
        }
    }
    pub fn shaderfx_clear(&mut self) {
        self.shader_fx.clear();
    }

    // -- mesh symmetry --

    pub fn mesh_symmetry(&self, bit: i32) -> bool {
        self.object_type == object_type::MESH && self.mesh_symmetry & bit != 0
    }
    pub fn set_mesh_symmetry(&mut self, bit: i32, value: bool) {
        if self.object_type != object_type::MESH {
            return;
        }
        if value {
            self.mesh_symmetry |= bit;
        } else {
            self.mesh_symmetry &= !bit;
        }
    }
    /// Y/Z symmetry is not editable in weight-paint mode with mirrored
    /// vertex groups (only X is).
    pub fn mesh_symmetry_yz_editable(&self) -> bool {
        if self.object_type != object_type::MESH {
            return false;
        }
        !(self.mode == OB_MODE_WEIGHT_PAINT
            && self.mesh_edit_flag & ME_EDIT_MIRROR_VERTEX_GROUPS != 0)
    }

    // -- misc pointers / paths --

    /// `field` pointer exists when field settings are allocated;
    /// `collision` only on meshes.
    pub fn field_settings_present(&self) -> bool {
        self.has_field_settings
    }
    pub fn collision_settings_present(&self) -> bool {
        self.object_type == object_type::MESH && self.has_collision_settings
    }
    pub fn display_path() -> &'static str {
        "display"
    }
    pub fn lineart_path() -> &'static str {
        "lineart"
    }
    pub fn light_linking_path() -> &'static str {
        "light_linking"
    }
}

/// Library-override apply for the parent pointer: unchanged returns
/// `false`; clearing goes through the normal parent setter (matrix
/// reset), replacing only swaps the pointer.
pub fn parent_override_apply(
    object: &mut Object,
    new_parent: Option<&str>,
) -> bool {
    if object.parent_name.as_deref() == new_parent {
        return false;
    }
    match new_parent {
        None => object.set_parent(None),
        Some(name) => object.parent_name = Some(name.to_string()),
    }
    true
}

pub fn parent_type_override_apply(object: &mut Object, new_type: i32) -> bool {
    if object.parent_type_value == new_type {
        return false;
    }
    object.parent_type_value = new_type;
    true
}

pub fn parent_bone_override_apply(object: &mut Object, new_bone: &str) -> bool {
    if object.parent_bone == new_bone {
        return false;
    }
    object.parent_bone = new_bone.to_string();
    true
}

/// Insert-after override apply for named collections (constraints /
/// modifiers): copy the source item after the anchor (head when no
/// anchor), uniquifying its name. `false` when the source is missing.
pub fn named_insert_after_override(
    dst: &mut Vec<NamedItem>,
    anchor_name: Option<&str>,
    src: Option<&NamedItem>,
) -> bool {
    let Some(src) = src else {
        return false;
    };
    let mut item = src.clone();
    item.name = unique_item_name(dst, &item.name);
    item.active = false;
    let pos = match anchor_name {
        Some(anchor) => dst
            .iter()
            .position(|i| i.name == anchor)
            .map(|i| i + 1)
            .unwrap_or(0),
        None => 0,
    };
    dst.insert(pos, item);
    true
}

/// Light-linking override apply, modelled on the two collection slots.
/// Returns whether anything changed.
pub fn light_linking_override_apply(
    dst: &mut Object,
    src_receiver: Option<&str>,
    src_blocker: Option<&str>,
    src_has_linking: bool,
) -> bool {
    let dst_has = dst.light_linking_receiver.is_some() || dst.light_linking_blocker.is_some();
    if !dst_has && !src_has_linking {
        return false;
    }
    if !dst_has && src_has_linking {
        dst.light_linking_receiver = src_receiver.map(|s| s.to_string());
        dst.light_linking_blocker = src_blocker.map(|s| s.to_string());
        return true;
    }
    if dst_has && !src_has_linking {
        dst.light_linking_receiver = None;
        dst.light_linking_blocker = None;
        return true;
    }
    if src_receiver.is_some() {
        dst.light_linking_receiver = src_receiver.map(|s| s.to_string());
    }
    if src_blocker.is_some() {
        dst.light_linking_blocker = src_blocker.map(|s| s.to_string());
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn structs_present() {
        for name in [
            "VertexGroup",
            "MaterialSlot",
            "ObjectConstraints",
            "ObjectModifiers",
            "ObjectShaderFx",
            "ParticleSystems",
            "VertexGroups",
            "ObjectDisplay",
            "ObjectLineArt",
            "Object",
            "ObjectLightLinking",
        ] {
            assert!(find_struct(name).is_some(), "{name}");
        }
        let ob = find_struct("Object").unwrap();
        assert_eq!(ob.parent, Some("ID"));
        assert!(ob.properties.len() > 100);
        // Visibility helper properties are inlined into Object.
        assert!(ob.property("hide_viewport").is_some());
        assert!(ob.property("matrix_world").is_some());
    }

    #[test]
    fn euler_quat_round_trip_all_modes() {
        for mode in [
            rot_mode::XYZ,
            rot_mode::XZY,
            rot_mode::YXZ,
            rot_mode::YZX,
            rot_mode::ZXY,
            rot_mode::ZYX,
        ] {
            let eul = [0.3, -0.5, 0.9];
            let q = euler_to_quat(mode, eul);
            let back = quat_to_euler(mode, q);
            for i in 0..3 {
                assert!(approx(back[i], eul[i]), "mode {mode} axis {i}: {back:?}");
            }
        }
    }

    #[test]
    fn rotation_mode_conversion_preserves_orientation() {
        let mut ob = Object {
            rot_euler: [0.3, -0.5, 0.9],
            ..Default::default()
        };
        let q0 = ob.rotation_quat();
        ob.set_rotation_mode(rot_mode::QUAT);
        assert_eq!(ob.rot_mode, rot_mode::QUAT);
        for i in 0..4 {
            assert!(approx(ob.quat[i].abs(), q0[i].abs()));
        }
        ob.set_rotation_mode(rot_mode::AXISANGLE);
        let q1 = ob.rotation_quat();
        for i in 0..4 {
            assert!(approx(q1[i].abs(), q0[i].abs()));
        }
        ob.set_rotation_mode(99);
        assert_eq!(ob.rot_mode, rot_mode::MAX);
    }

    #[test]
    fn matrix_basis_and_local_round_trip() {
        let mut ob = Object {
            loc: [1.0, 2.0, 3.0],
            rot_euler: [0.1, 0.2, 0.3],
            scale: [2.0, 1.0, 0.5],
            ..Default::default()
        };
        let basis = ob.matrix_basis();
        let mut ob2 = Object::default();
        ob2.set_matrix_basis(&basis);
        for i in 0..3 {
            assert!(approx(ob2.loc[i], ob.loc[i]));
            assert!(approx(ob2.scale[i], ob.scale[i]));
        }
        // With a parent inverse, local = parent_inverse * basis, and the
        // setter undoes it again.
        ob.parent_name = Some("Parent".into());
        let mut inv = mat4_identity();
        inv[3][0] = -5.0;
        ob.parent_inverse = inv;
        let local = ob.matrix_local();
        let mut ob3 = ob.clone();
        ob3.loc = [0.0; 3];
        ob3.set_matrix_local(&local);
        for i in 0..3 {
            assert!(approx(ob3.loc[i], ob.loc[i]), "axis {i}");
        }
    }

    #[test]
    fn dimensions_and_bound_box() {
        let mut ob = Object {
            bound_box: Some(([-1.0, -2.0, 0.0], [1.0, 2.0, 4.0])),
            scale: [2.0, 1.0, 1.0],
            ..Default::default()
        };
        assert_eq!(ob.dimensions(), [4.0, 4.0, 4.0]);
        ob.set_dimensions([2.0, 8.0, 4.0]);
        assert_eq!(ob.scale, [1.0, 2.0, 1.0]);
        assert_eq!(ob.bound_box_corners()[6], [1.0, 2.0, 4.0]);
        let empty = Object::default();
        assert_eq!(empty.dimensions(), [0.0; 3]);
        assert_eq!(empty.bound_box_corners(), [[0.0; 3]; 8]);
    }

    #[test]
    fn data_assignment_rules() {
        let mut empty = Object::default();
        empty.set_data(Some("Img"), true, false).unwrap();
        assert_eq!(empty.data_name.as_deref(), Some("Img"));
        empty.set_data(Some("Mesh"), false, false).unwrap();
        assert_eq!(empty.data_name, None);
        let mut mesh = Object {
            object_type: object_type::MESH,
            ..Default::default()
        };
        assert!(mesh.set_data(Some("M"), false, true).is_err());
        mesh.set_data(None, false, false).unwrap();
        assert_eq!(data_type_name(object_type::MESH), "Mesh");
        assert_eq!(data_type_name(object_type::EMPTY), "Image");
        assert_eq!(data_type_name(999), "ID");
    }

    #[test]
    fn parent_type_items_filtering() {
        let none: Vec<&str> = parent_type_items_for(None)
            .iter()
            .map(|i| i.identifier)
            .collect();
        assert_eq!(none, ["OBJECT"]);
        let armature: Vec<&str> = parent_type_items_for(Some(object_type::ARMATURE))
            .iter()
            .map(|i| i.identifier)
            .collect();
        assert_eq!(armature, ["OBJECT", "ARMATURE", "BONE", "VERTEX", "VERTEX_3"]);
        let lattice: Vec<&str> = parent_type_items_for(Some(object_type::LATTICE))
            .iter()
            .map(|i| i.identifier)
            .collect();
        assert_eq!(lattice, ["OBJECT", "LATTICE", "VERTEX", "VERTEX_3"]);
        assert_eq!(
            instance_type_items_for(object_type::EMPTY),
            INSTANCE_ITEMS_EMPTY
        );
        assert_eq!(
            instance_type_items_for(object_type::MESH),
            INSTANCE_ITEMS_NOGROUP
        );
    }

    #[test]
    fn vertex_groups_and_weights() {
        let mut ob = Object {
            name: "Cube".into(),
            object_type: object_type::MESH,
            ..Default::default()
        };
        ob.vgroup_new("Group").unwrap();
        ob.vgroup_new("Group").unwrap();
        assert_eq!(ob.vertex_groups[1].name, "Group.001");
        ob.set_active_vertex_group("Group.001").unwrap();
        assert_eq!(ob.active_vertex_group_index(), 1);
        assert!(ob.set_active_vertex_group("Nope").is_err());
        ob.vertex_group_add(0, &[1, 2], 0.5, weight_mode::REPLACE).unwrap();
        ob.vertex_group_add(0, &[1], 0.75, weight_mode::ADD).unwrap();
        assert_eq!(ob.vertex_group_weight(0, 1).unwrap(), 1.0);
        assert!(ob.vertex_group_weight(0, 9).is_err());
        assert!(ob.vertex_group_remove(0, &[99], 10).is_err());
        ob.vertex_group_remove(0, &[1], 10).unwrap();
        assert!(ob.vertex_group_weight(0, 1).is_err());
        let mut cam = Object {
            object_type: object_type::CAMERA,
            ..Default::default()
        };
        assert!(cam.vgroup_new("G").is_err());
        assert_eq!(cam.active_vertex_group_index(), -1);
    }

    #[test]
    fn material_slots_and_active_index() {
        let mut ob = Object {
            object_type: object_type::MESH,
            material_slots: vec![
                MaterialSlot { material: Some("A".into()), ..Default::default() },
                MaterialSlot::default(),
            ],
            active_material: 1,
            ..Default::default()
        };
        ob.set_active_material_index(99);
        assert_eq!(ob.active_material_index(), 1);
        ob.set_active_material(Some("B"));
        assert_eq!(ob.active_material(), Some("B"));
        assert_eq!(ob.material_slots[1].link(), 0);
        ob.material_slots[1].set_link(1);
        assert_eq!(ob.material_slots[1].link(), 1);
        assert!(material_poll(object_type::GREASE_PENCIL, true));
        assert!(!material_poll(object_type::MESH, true));
    }

    #[test]
    fn constraint_modifier_list_ops() {
        let mut ob = Object { name: "Ob".into(), ..Default::default() };
        ob.constraint_new("Copy", 1);
        ob.constraint_new("Limit", 2);
        ob.set_active_constraint(Some("Limit"));
        assert_eq!(ob.active_constraint().unwrap().name, "Limit");
        let copy = ob.constraint_copy("Copy").unwrap();
        assert_eq!(ob.constraints[copy].name, "Copy.001");
        assert!(ob.constraints[copy].flag & CONSTRAINT_OVERRIDE_LIBRARY_LOCAL != 0);
        ob.constraint_move(0, 1).unwrap();
        assert_eq!(ob.constraints[1].name, "Copy");
        assert!(ob.constraint_remove("Missing").is_err());
        ob.constraints_remove(&[]);
        assert!(ob.constraints.is_empty());

        ob.modifier_new("Subdiv", 1);
        assert!(ob.set_active_modifier(Some("Nope")).is_err());
        ob.set_active_modifier(Some("Subdiv")).unwrap();
        assert_eq!(ob.active_modifier().unwrap().name, "Subdiv");
        assert!(ob.modifier_move(5, 0).is_err());
    }

    #[test]
    fn locks_symmetry_and_override_apply() {
        let mut ob = Object {
            object_type: object_type::MESH,
            protect_flag: lock::LOCX | lock::ROT4D | lock::ROTW,
            ..Default::default()
        };
        assert!(!ob.location_editable(0));
        assert!(ob.location_editable(1));
        assert!(!ob.rotation_4d_editable(0));
        assert!(ob.rotation_4d_editable(1));
        ob.set_mesh_symmetry(symmetry::X, true);
        assert!(ob.mesh_symmetry(symmetry::X));
        ob.mode = OB_MODE_WEIGHT_PAINT;
        ob.mesh_edit_flag = ME_EDIT_MIRROR_VERTEX_GROUPS;
        assert!(!ob.mesh_symmetry_yz_editable());

        assert!(parent_override_apply(&mut ob, Some("P")));
        assert!(!parent_override_apply(&mut ob, Some("P")));
        assert!(parent_type_override_apply(&mut ob, parent_type::BONE));
        assert!(!parent_bone_override_apply(&mut ob, ""));
    }
}
