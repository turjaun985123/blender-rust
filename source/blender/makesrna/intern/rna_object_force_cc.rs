// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_object_force.cc";
pub const ORIGINAL_LINES: u32 = 2324;
pub const STATUS: &str = "written-partial: all 7 structs (point-cache common block inlined into PointCache and PointCacheItem), 13 enum tables, cache change/disk-cache/rename/index/path logic, soft-body flag and vertex-group accessors, field type/shape/update/dependency logic and effector shape item filter ported; omissions: locating caches/fields inside a real Main (owner kind and location are inputs), disk-cache file movement and external-cache loading, depsgraph tagging/notifiers (returned as ForceUpdate effects), RNA runtime registration and Python binding";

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


/// Enum item table `effector_shape_items` (5 items).
pub const EFFECTOR_SHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PFIELD_SHAPE_POINT", identifier: "POINT", icon: "0", name: "Point", description: "Field originates from the object center" },
    EnumItem { value: 4, value_expr: "PFIELD_SHAPE_LINE", identifier: "LINE", icon: "0", name: "Line", description: "Field originates from the local Z axis of the object" },
    EnumItem { value: 1, value_expr: "PFIELD_SHAPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "Field originates from the local XY plane of the object" },
    EnumItem { value: 2, value_expr: "PFIELD_SHAPE_SURFACE", identifier: "SURFACE", icon: "0", name: "Surface", description: "Field originates from the surface of the object" },
    EnumItem { value: 3, value_expr: "PFIELD_SHAPE_POINTS", identifier: "POINTS", icon: "0", name: "Every Point", description: "Field originates from all of the vertices of the object" },
];

/// Enum item table `curve_shape_items` (4 items).
pub const CURVE_SHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PFIELD_SHAPE_POINT", identifier: "POINT", icon: "0", name: "Point", description: "Field originates from the object center" },
    EnumItem { value: 4, value_expr: "PFIELD_SHAPE_LINE", identifier: "LINE", icon: "0", name: "Line", description: "Field originates from the local Z axis of the object" },
    EnumItem { value: 1, value_expr: "PFIELD_SHAPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "Field originates from the local XY plane of the object" },
    EnumItem { value: 2, value_expr: "PFIELD_SHAPE_SURFACE", identifier: "SURFACE", icon: "0", name: "Curve", description: "Field originates from the curve itself" },
];

/// Enum item table `empty_shape_items` (3 items).
pub const EMPTY_SHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PFIELD_SHAPE_POINT", identifier: "POINT", icon: "0", name: "Point", description: "Field originates from the object center" },
    EnumItem { value: 4, value_expr: "PFIELD_SHAPE_LINE", identifier: "LINE", icon: "0", name: "Line", description: "Field originates from the local Z axis of the object" },
    EnumItem { value: 1, value_expr: "PFIELD_SHAPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "Field originates from the local XY plane of the object" },
];

/// Enum item table `vortex_shape_items` (4 items).
pub const VORTEX_SHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PFIELD_SHAPE_POINT", identifier: "POINT", icon: "0", name: "Point", description: "" },
    EnumItem { value: 1, value_expr: "PFIELD_SHAPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "" },
    EnumItem { value: 2, value_expr: "PFIELD_SHAPE_SURFACE", identifier: "SURFACE", icon: "0", name: "Surface", description: "" },
    EnumItem { value: 3, value_expr: "PFIELD_SHAPE_POINTS", identifier: "POINTS", icon: "0", name: "Every Point", description: "" },
];

/// Enum item table `curve_vortex_shape_items` (3 items).
pub const CURVE_VORTEX_SHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PFIELD_SHAPE_POINT", identifier: "POINT", icon: "0", name: "Point", description: "" },
    EnumItem { value: 1, value_expr: "PFIELD_SHAPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "" },
    EnumItem { value: 2, value_expr: "PFIELD_SHAPE_SURFACE", identifier: "SURFACE", icon: "0", name: "Curve", description: "" },
];

/// Enum item table `empty_vortex_shape_items` (2 items).
pub const EMPTY_VORTEX_SHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PFIELD_SHAPE_POINT", identifier: "POINT", icon: "0", name: "Point", description: "" },
    EnumItem { value: 1, value_expr: "PFIELD_SHAPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "" },
];

/// Enum item table `field_type_items` (14 items).
pub const FIELD_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "ICON_BLANK1", name: "None", description: "" },
    EnumItem { value: 10, value_expr: "PFIELD_BOID", identifier: "BOID", icon: "ICON_FORCE_BOID", name: "Boid", description: "Create a force that acts as a boid's predators or target" },
    EnumItem { value: 8, value_expr: "PFIELD_CHARGE", identifier: "CHARGE", icon: "ICON_FORCE_CHARGE", name: "Charge", description: "Spherical forcefield based on the charge of particles, only influences other charge force fields" },
    EnumItem { value: 5, value_expr: "PFIELD_GUIDE", identifier: "GUIDE", icon: "ICON_FORCE_CURVE", name: "Curve Guide", description: "Create a force along a curve object" },
    EnumItem { value: 12, value_expr: "PFIELD_DRAG", identifier: "DRAG", icon: "ICON_FORCE_DRAG", name: "Drag", description: "Create a force that dampens motion" },
    EnumItem { value: 13, value_expr: "PFIELD_FLUIDFLOW", identifier: "FLUID_FLOW", icon: "ICON_FORCE_FLUIDFLOW", name: "Fluid Flow", description: "Create a force based on fluid simulation velocities" },
    EnumItem { value: 1, value_expr: "PFIELD_FORCE", identifier: "FORCE", icon: "ICON_FORCE_FORCE", name: "Force", description: "Radial field toward the center of object" },
    EnumItem { value: 7, value_expr: "PFIELD_HARMONIC", identifier: "HARMONIC", icon: "ICON_FORCE_HARMONIC", name: "Harmonic", description: "The source of this force field is the zero point of a harmonic oscillator" },
    EnumItem { value: 9, value_expr: "PFIELD_LENNARDJ", identifier: "LENNARDJ", icon: "ICON_FORCE_LENNARDJONES", name: "Lennard-Jones", description: "Forcefield based on the Lennard-Jones potential" },
    EnumItem { value: 3, value_expr: "PFIELD_MAGNET", identifier: "MAGNET", icon: "ICON_FORCE_MAGNETIC", name: "Magnetic", description: "Forcefield depends on the speed of the particles" },
    EnumItem { value: 6, value_expr: "PFIELD_TEXTURE", identifier: "TEXTURE", icon: "ICON_FORCE_TEXTURE", name: "Texture", description: "Force field based on a texture" },
    EnumItem { value: 11, value_expr: "PFIELD_TURBULENCE", identifier: "TURBULENCE", icon: "ICON_FORCE_TURBULENCE", name: "Turbulence", description: "Create turbulence with a noise field" },
    EnumItem { value: 2, value_expr: "PFIELD_VORTEX", identifier: "VORTEX", icon: "ICON_FORCE_VORTEX", name: "Vortex", description: "Spiraling force that twists the force object's local Z axis" },
    EnumItem { value: 4, value_expr: "PFIELD_WIND", identifier: "WIND", icon: "ICON_FORCE_WIND", name: "Wind", description: "Constant force along the force object's local Z axis" },
];

/// Enum item table `falloff_items` (3 items).
pub const FALLOFF_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "PFIELD_FALL_CONE", identifier: "CONE", icon: "0", name: "Cone", description: "" },
    EnumItem { value: 0, value_expr: "PFIELD_FALL_SPHERE", identifier: "SPHERE", icon: "0", name: "Sphere", description: "" },
    EnumItem { value: 1, value_expr: "PFIELD_FALL_TUBE", identifier: "TUBE", icon: "0", name: "Tube", description: "" },
];

/// Enum item table `texture_items` (3 items).
pub const TEXTURE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "PFIELD_TEX_CURL", identifier: "CURL", icon: "0", name: "Curl", description: "" },
    EnumItem { value: 1, value_expr: "PFIELD_TEX_GRAD", identifier: "GRADIENT", icon: "0", name: "Gradient", description: "" },
    EnumItem { value: 0, value_expr: "PFIELD_TEX_RGB", identifier: "RGB", icon: "0", name: "RGB", description: "" },
];

/// Enum item table `zdirection_items` (3 items).
pub const ZDIRECTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "PFIELD_Z_POS", identifier: "POSITIVE", icon: "0", name: "+Z", description: "" },
    EnumItem { value: 2, value_expr: "PFIELD_Z_NEG", identifier: "NEGATIVE", icon: "0", name: "-Z", description: "" },
    EnumItem { value: 0, value_expr: "PFIELD_Z_BOTH", identifier: "BOTH", icon: "0", name: "Both Z", description: "" },
];

/// Enum item table `guide_kink_items` (7 items).
pub const GUIDE_KINK_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 4, value_expr: "4", identifier: "BRAID", icon: "0", name: "Braid", description: "" },
    EnumItem { value: 1, value_expr: "1", identifier: "CURL", icon: "0", name: "Curl", description: "" },
    EnumItem { value: 2, value_expr: "2", identifier: "RADIAL", icon: "0", name: "Radial", description: "" },
    EnumItem { value: 6, value_expr: "6", identifier: "ROLL", icon: "0", name: "Roll", description: "" },
    EnumItem { value: 5, value_expr: "5", identifier: "ROTATION", icon: "0", name: "Rotation", description: "" },
    EnumItem { value: 3, value_expr: "3", identifier: "WAVE", icon: "0", name: "Wave", description: "" },
];

/// Enum item table `collision_type_items` (5 items).
pub const COLLISION_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SBC_MODE_MANUAL", identifier: "MANUAL", icon: "0", name: "Manual", description: "Manual adjust" },
    EnumItem { value: 1, value_expr: "SBC_MODE_AVG", identifier: "AVERAGE", icon: "0", name: "Average", description: "Average Spring length * Ball Size" },
    EnumItem { value: 2, value_expr: "SBC_MODE_MIN", identifier: "MINIMAL", icon: "0", name: "Minimal", description: "Minimal Spring length * Ball Size" },
    EnumItem { value: 3, value_expr: "SBC_MODE_MAX", identifier: "MAXIMAL", icon: "0", name: "Maximal", description: "Maximal Spring length * Ball Size" },
    EnumItem { value: 4, value_expr: "SBC_MODE_AVGMINMAX", identifier: "MINMAX", icon: "0", name: "AvMinMax", description: "(Min+Max)/2 * Ball Size" },
];

/// Enum item table `aerodynamics_type` (2 items).
pub const AERODYNAMICS_TYPE: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "SIMPLE", icon: "0", name: "Simple", description: "Edges receive a drag force from surrounding media" },
    EnumItem { value: 1, value_expr: "1", identifier: "LIFT_FORCE", icon: "0", name: "Lift Force", description: "Edges receive a lift force when passing through surrounding media" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "PointCache", parent: None, sdna: None, label: Some("Active Point Cache"), description: Some("Active point cache for physics simulations"), icon: Some("ICON_PHYSICS"),
        extra: &["label(\"Active Point Cache\")", "description(\"Active point cache for physics simulations\")", "icon(ICON_PHYSICS)", "path_func(\"rna_PointCache_path\")"],
        properties: &[
            PropDef { identifier: "frame_start", kind: "int", subtype: Some("PROP_TIME"), label: Some("Start"), description: Some("Frame on which the simulation starts"), sdna: Some("startframe"), sdna_flag: None, range: Some((-1048574.0, 1048574.0)), range_raw: Some("-MAXFRAME, MAXFRAME"), soft_range: Some((0.0, 1048574.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"startframe\")", "range(-MAXFRAME, MAXFRAME)", "soft_range(0, MAXFRAME)", "label(\"Start\")", "description(\"Frame on which the simulation starts\")"] },
            PropDef { identifier: "frame_end", kind: "int", subtype: Some("PROP_TIME"), label: Some("End"), description: Some("Frame on which the simulation stops"), sdna: Some("endframe"), sdna_flag: None, range: Some((1.0, 1048574.0)), range_raw: Some("1, MAXFRAME"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"endframe\")", "range(1, MAXFRAME)", "label(\"End\")", "description(\"Frame on which the simulation stops\")"] },
            PropDef { identifier: "frame_step", kind: "int", subtype: None, label: Some("Cache Step"), description: Some("Number of frames between cached frames"), sdna: Some("step"), sdna_flag: None, range: Some((1.0, 20.0)), range_raw: Some("1, 20"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_change\""), funcs: Some("nullptr, nullptr, \"rna_PointCache_frame_step_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"step\")", "range(1, 20)", "funcs(nullptr, nullptr, \"rna_PointCache_frame_step_range\")", "label(\"Cache Step\")", "description(\"Number of frames between cached frames\")", "update(NC_OBJECT, \"rna_Cache_change\")"] },
            PropDef { identifier: "index", kind: "int", subtype: None, label: Some("Cache Index"), description: Some("Index number of cache files"), sdna: Some("index"), sdna_flag: None, range: Some((-1.0, 100.0)), range_raw: Some("-1, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"index\")", "range(-1, 100)", "label(\"Cache Index\")", "description(\"Index number of cache files\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "is_baked", kind: "bool", subtype: None, label: Some(""), description: Some("The cache is baked"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_BAKED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_BAKED)", "editable(false)", "label(\"\")", "description(\"The cache is baked\")"] },
            PropDef { identifier: "is_baking", kind: "bool", subtype: None, label: Some(""), description: Some("The cache is being baked"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_BAKING"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_BAKING)", "editable(false)", "label(\"\")", "description(\"The cache is being baked\")"] },
            PropDef { identifier: "use_disk_cache", kind: "bool", subtype: None, label: Some("Disk Cache"), description: Some("Save cache files to disk (.blend file must be saved first)"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_DISK_CACHE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_toggle_disk_cache\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_DISK_CACHE)", "editable_func(\"rna_Cache_use_disk_cache_editable\")", "label(\"Disk Cache\")", "description(\"Save cache files to disk (.blend file must be saved first)\")", "update(NC_OBJECT, \"rna_Cache_toggle_disk_cache\")", "override_funcs(nullptr, nullptr, \"rna_Cache_use_disk_cache_override_apply\")"] },
            PropDef { identifier: "is_outdated", kind: "bool", subtype: None, label: Some("Cache Is Outdated"), description: None, sdna: Some("flag"), sdna_flag: Some("PTCACHE_OUTDATED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_OUTDATED)", "editable(false)", "label(\"Cache Is Outdated\")"] },
            PropDef { identifier: "is_frame_skip", kind: "bool", subtype: None, label: Some(""), description: Some("Some frames were skipped while baking/saving that cache"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_FRAMES_SKIPPED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_FRAMES_SKIPPED)", "editable(false)", "label(\"\")", "description(\"Some frames were skipped while baking/saving that cache\")"] },
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Cache name"), sdna: Some("name"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"name\")", "label(\"Name\")", "description(\"Cache name\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")", "name_property()"] },
            PropDef { identifier: "filepath", kind: "string", subtype: Some("PROP_DIRPATH"), label: Some("File Path"), description: Some("Cache file path"), sdna: Some("path"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"path\")", "path_supports_blend_relative()", "label(\"File Path\")", "description(\"Cache file path\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "use_quick_cache", kind: "bool", subtype: None, label: Some("Quick Cache"), description: Some("Update simulation with cache steps"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_QUICK_CACHE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_QUICK_CACHE)", "label(\"Quick Cache\")", "description(\"Update simulation with cache steps\")", "update(NC_OBJECT, \"rna_Cache_change\")"] },
            PropDef { identifier: "info", kind: "string", subtype: None, label: Some("Cache Info"), description: Some("Info on current cache status"), sdna: Some("info"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("nullptr, \"rna_Cache_info_length\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"info\")", "editable(false)", "override_no_comparison()", "funcs(nullptr, \"rna_Cache_info_length\")", "maxlength(sizeof(PointCache::info) / sizeof(*PointCache::info))", "label(\"Cache Info\")", "description(\"Info on current cache status\")"] },
            PropDef { identifier: "use_external", kind: "bool", subtype: None, label: Some("External"), description: Some("Read cache from an external location"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_EXTERNAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_EXTERNAL)", "label(\"External\")", "description(\"Read cache from an external location\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "use_library_path", kind: "bool", subtype: None, label: Some("Library Path"), description: Some("Use this file's path for the disk cache when library linked into another file (for local bakes per scene file, disable this option)"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_IGNORE_LIBPATH [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"flag\", PTCACHE_IGNORE_LIBPATH)", "label(\"Library Path\")", "description(\"Use this file's path for the disk cache when library linked into another file \" \"(for local bakes per scene file, disable this option)\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "point_caches", kind: "collection", subtype: None, label: Some("Point Cache List"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Cache_list_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_iterator_listbase_get\""), items: None, struct_type: Some("PointCacheItem"), lib_overridable: Some(true), extra: &["funcs(\"rna_Cache_list_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_iterator_listbase_get\")", "struct_type(\"PointCacheItem\")", "label(\"Point Cache List\")", "overridable_library()"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PointCaches", parent: None, sdna: Some("PointCache"), label: Some("Point Caches"), description: Some("Collection of point caches"), icon: None,
        extra: &["cprop.srna(\"PointCaches\")", "sdna(\"PointCache\")", "label(\"Point Caches\")", "description(\"Collection of point caches\")"],
        properties: &[
            PropDef { identifier: "active_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Point Cache Index"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_change\""), funcs: Some("\"rna_Cache_active_point_cache_index_get\", \"rna_Cache_active_point_cache_index_set\", \"rna_Cache_active_point_cache_index_range\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_Cache_active_point_cache_index_get\", \"rna_Cache_active_point_cache_index_set\", \"rna_Cache_active_point_cache_index_range\")", "label(\"Active Point Cache Index\")", "update(NC_OBJECT, \"rna_Cache_change\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PointCacheItem", parent: None, sdna: Some("PointCache"), label: Some("Point Cache"), description: Some("Point cache for physics simulations"), icon: Some("ICON_PHYSICS"),
        extra: &["sdna(\"PointCache\")", "label(\"Point Cache\")", "description(\"Point cache for physics simulations\")", "icon(ICON_PHYSICS)", "path_func(\"rna_PointCache_path\")"],
        properties: &[
            PropDef { identifier: "frame_start", kind: "int", subtype: Some("PROP_TIME"), label: Some("Start"), description: Some("Frame on which the simulation starts"), sdna: Some("startframe"), sdna_flag: None, range: Some((-1048574.0, 1048574.0)), range_raw: Some("-MAXFRAME, MAXFRAME"), soft_range: Some((0.0, 1048574.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"startframe\")", "range(-MAXFRAME, MAXFRAME)", "soft_range(0, MAXFRAME)", "label(\"Start\")", "description(\"Frame on which the simulation starts\")"] },
            PropDef { identifier: "frame_end", kind: "int", subtype: Some("PROP_TIME"), label: Some("End"), description: Some("Frame on which the simulation stops"), sdna: Some("endframe"), sdna_flag: None, range: Some((1.0, 1048574.0)), range_raw: Some("1, MAXFRAME"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"endframe\")", "range(1, MAXFRAME)", "label(\"End\")", "description(\"Frame on which the simulation stops\")"] },
            PropDef { identifier: "frame_step", kind: "int", subtype: None, label: Some("Cache Step"), description: Some("Number of frames between cached frames"), sdna: Some("step"), sdna_flag: None, range: Some((1.0, 20.0)), range_raw: Some("1, 20"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_change\""), funcs: Some("nullptr, nullptr, \"rna_PointCache_frame_step_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"step\")", "range(1, 20)", "funcs(nullptr, nullptr, \"rna_PointCache_frame_step_range\")", "label(\"Cache Step\")", "description(\"Number of frames between cached frames\")", "update(NC_OBJECT, \"rna_Cache_change\")"] },
            PropDef { identifier: "index", kind: "int", subtype: None, label: Some("Cache Index"), description: Some("Index number of cache files"), sdna: Some("index"), sdna_flag: None, range: Some((-1.0, 100.0)), range_raw: Some("-1, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"index\")", "range(-1, 100)", "label(\"Cache Index\")", "description(\"Index number of cache files\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "is_baked", kind: "bool", subtype: None, label: Some(""), description: Some("The cache is baked"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_BAKED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_BAKED)", "editable(false)", "label(\"\")", "description(\"The cache is baked\")"] },
            PropDef { identifier: "is_baking", kind: "bool", subtype: None, label: Some(""), description: Some("The cache is being baked"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_BAKING"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_BAKING)", "editable(false)", "label(\"\")", "description(\"The cache is being baked\")"] },
            PropDef { identifier: "use_disk_cache", kind: "bool", subtype: None, label: Some("Disk Cache"), description: Some("Save cache files to disk (.blend file must be saved first)"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_DISK_CACHE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_toggle_disk_cache\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_DISK_CACHE)", "editable_func(\"rna_Cache_use_disk_cache_editable\")", "label(\"Disk Cache\")", "description(\"Save cache files to disk (.blend file must be saved first)\")", "update(NC_OBJECT, \"rna_Cache_toggle_disk_cache\")", "override_funcs(nullptr, nullptr, \"rna_Cache_use_disk_cache_override_apply\")"] },
            PropDef { identifier: "is_outdated", kind: "bool", subtype: None, label: Some("Cache Is Outdated"), description: None, sdna: Some("flag"), sdna_flag: Some("PTCACHE_OUTDATED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_OUTDATED)", "editable(false)", "label(\"Cache Is Outdated\")"] },
            PropDef { identifier: "is_frame_skip", kind: "bool", subtype: None, label: Some(""), description: Some("Some frames were skipped while baking/saving that cache"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_FRAMES_SKIPPED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_FRAMES_SKIPPED)", "editable(false)", "label(\"\")", "description(\"Some frames were skipped while baking/saving that cache\")"] },
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Cache name"), sdna: Some("name"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"name\")", "label(\"Name\")", "description(\"Cache name\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")", "name_property()"] },
            PropDef { identifier: "filepath", kind: "string", subtype: Some("PROP_DIRPATH"), label: Some("File Path"), description: Some("Cache file path"), sdna: Some("path"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"path\")", "path_supports_blend_relative()", "label(\"File Path\")", "description(\"Cache file path\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "use_quick_cache", kind: "bool", subtype: None, label: Some("Quick Cache"), description: Some("Update simulation with cache steps"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_QUICK_CACHE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_QUICK_CACHE)", "label(\"Quick Cache\")", "description(\"Update simulation with cache steps\")", "update(NC_OBJECT, \"rna_Cache_change\")"] },
            PropDef { identifier: "info", kind: "string", subtype: None, label: Some("Cache Info"), description: Some("Info on current cache status"), sdna: Some("info"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("nullptr, \"rna_Cache_info_length\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"info\")", "editable(false)", "override_no_comparison()", "funcs(nullptr, \"rna_Cache_info_length\")", "maxlength(sizeof(PointCache::info) / sizeof(*PointCache::info))", "label(\"Cache Info\")", "description(\"Info on current cache status\")"] },
            PropDef { identifier: "use_external", kind: "bool", subtype: None, label: Some("External"), description: Some("Read cache from an external location"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_EXTERNAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PTCACHE_EXTERNAL)", "label(\"External\")", "description(\"Read cache from an external location\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
            PropDef { identifier: "use_library_path", kind: "bool", subtype: None, label: Some("Library Path"), description: Some("Use this file's path for the disk cache when library linked into another file (for local bakes per scene file, disable this option)"), sdna: Some("flag"), sdna_flag: Some("PTCACHE_IGNORE_LIBPATH [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT, \"rna_Cache_idname_change\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_negative(\"flag\", PTCACHE_IGNORE_LIBPATH)", "label(\"Library Path\")", "description(\"Use this file's path for the disk cache when library linked into another file \" \"(for local bakes per scene file, disable this option)\")", "update(NC_OBJECT, \"rna_Cache_idname_change\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CollisionSettings", parent: None, sdna: Some("PartDeflect"), label: Some("Collision Settings"), description: Some("Collision settings for object in physics simulation"), icon: None,
        extra: &["sdna(\"PartDeflect\")", "path_func(\"rna_CollisionSettings_path\")", "label(\"Collision Settings\")", "description(\"Collision settings for object in physics simulation\")"],
        properties: &[
            PropDef { identifier: "use", kind: "bool", subtype: None, label: Some("Enabled"), description: Some("Enable this object as a collider for physics systems"), sdna: Some("deflect"), sdna_flag: Some("1"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_dependency_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"deflect\", 1)", "label(\"Enabled\")", "description(\"Enable this object as a collider for physics systems\")", "update(\"rna_CollisionSettings_dependency_update\")"] },
            PropDef { identifier: "damping_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Damping Factor"), description: Some("Amount of damping during particle collision"), sdna: Some("pdef_damp"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_damp\")", "range(0.0f, 1.0f)", "label(\"Damping Factor\")", "description(\"Amount of damping during particle collision\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "damping_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Damping"), description: Some("Random variation of damping"), sdna: Some("pdef_rdamp"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_rdamp\")", "range(0.0f, 1.0f)", "label(\"Random Damping\")", "description(\"Random variation of damping\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "friction_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Friction Factor"), description: Some("Amount of friction during particle collision"), sdna: Some("pdef_frict"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_frict\")", "range(0.0f, 1.0f)", "label(\"Friction Factor\")", "description(\"Amount of friction during particle collision\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "friction_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Friction"), description: Some("Random variation of friction"), sdna: Some("pdef_rfrict"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_rfrict\")", "range(0.0f, 1.0f)", "label(\"Random Friction\")", "description(\"Random variation of friction\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "permeability", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Permeability"), description: Some("Chance that the particle will pass through the mesh"), sdna: Some("pdef_perm"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_perm\")", "range(0.0f, 1.0f)", "label(\"Permeability\")", "description(\"Chance that the particle will pass through the mesh\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "use_particle_kill", kind: "bool", subtype: None, label: Some("Kill Particles"), description: Some("Kill collided particles"), sdna: Some("flag"), sdna_flag: Some("PDEFLE_KILL_PART"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PDEFLE_KILL_PART)", "label(\"Kill Particles\")", "description(\"Kill collided particles\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "stickiness", kind: "float", subtype: None, label: Some("Stickiness"), description: Some("Amount of stickiness to surface collision"), sdna: Some("pdef_stickness"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_stickness\")", "range(0.0f, 10.0f)", "label(\"Stickiness\")", "description(\"Amount of stickiness to surface collision\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "thickness_inner", kind: "float", subtype: None, label: Some("Inner Thickness"), description: Some("Inner face thickness (only used by softbodies)"), sdna: Some("pdef_sbift"), sdna_flag: None, range: Some((0.001, 1.0)), range_raw: Some("0.001f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_sbift\")", "range(0.001f, 1.0f)", "label(\"Inner Thickness\")", "description(\"Inner face thickness (only used by softbodies)\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "thickness_outer", kind: "float", subtype: None, label: Some("Outer Thickness"), description: Some("Outer face thickness"), sdna: Some("pdef_sboft"), sdna_flag: None, range: Some((0.001, 1.0)), range_raw: Some("0.001f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_sboft\")", "range(0.001f, 1.0f)", "label(\"Outer Thickness\")", "description(\"Outer face thickness\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "damping", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Damping"), description: Some("Amount of damping during collision"), sdna: Some("pdef_sbdamp"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_sbdamp\")", "range(0.0f, 1.0f)", "label(\"Damping\")", "description(\"Amount of damping during collision\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "absorption", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Absorption"), description: Some("How much of effector force gets lost during collision with this object (in percent)"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(1.0), precision: Some(2), default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, 1.0f)", "step(1)", "precision(2)", "label(\"Absorption\")", "description(\"How much of effector force gets lost during collision with this object (in percent)\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "cloth_friction", kind: "float", subtype: None, label: Some("Friction"), description: Some("Friction for cloth collisions"), sdna: Some("pdef_cfrict"), sdna_flag: None, range: Some((0.0, 80.0)), range_raw: Some("0.0f, 80.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pdef_cfrict\")", "range(0.0f, 80.0f)", "label(\"Friction\")", "description(\"Friction for cloth collisions\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "use_culling", kind: "bool", subtype: None, label: Some("Single Sided"), description: Some("Cloth collision acts with respect to the collider normals (improves penetration recovery)"), sdna: Some("flag"), sdna_flag: Some("PFIELD_CLOTH_USE_CULLING"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_CLOTH_USE_CULLING)", "label(\"Single Sided\")", "description(\"Cloth collision acts with respect to the collider normals (improves penetration \" \"recovery)\")", "update(\"rna_CollisionSettings_update\")"] },
            PropDef { identifier: "use_normal", kind: "bool", subtype: None, label: Some("Override Normals"), description: Some("Cloth collision impulses act in the direction of the collider normals (more reliable in some cases)"), sdna: Some("flag"), sdna_flag: Some("PFIELD_CLOTH_USE_NORMAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_CollisionSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_CLOTH_USE_NORMAL)", "label(\"Override Normals\")", "description(\"Cloth collision impulses act in the direction of the collider normals \" \"(more reliable in some cases)\")", "update(\"rna_CollisionSettings_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "EffectorWeights", parent: None, sdna: Some("EffectorWeights"), label: Some("Effector Weights"), description: Some("Effector weights for physics simulation"), icon: Some("ICON_PHYSICS"),
        extra: &["sdna(\"EffectorWeights\")", "path_func(\"rna_EffectorWeight_path\")", "label(\"Effector Weights\")", "description(\"Effector weights for physics simulation\")", "icon(ICON_PHYSICS)"],
        properties: &[
            PropDef { identifier: "apply_to_hair_growing", kind: "bool", subtype: None, label: Some("Use For Growing Hair"), description: Some("Use force fields when growing hair"), sdna: Some("flag"), sdna_flag: Some("EFF_WEIGHT_DO_HAIR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", EFF_WEIGHT_DO_HAIR)", "label(\"Use For Growing Hair\")", "description(\"Use force fields when growing hair\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "collection", kind: "pointer", subtype: None, label: Some("Effector Collection"), description: Some("Limit effectors to this collection"), sdna: Some("group"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_EffectorWeight_dependency_update\""), funcs: None, items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["struct_type(\"Collection\")", "sdna(\"group\")", "editable()", "id_refcount()", "label(\"Effector Collection\")", "description(\"Limit effectors to this collection\")", "update(\"rna_EffectorWeight_dependency_update\")"] },
            PropDef { identifier: "gravity", kind: "float", subtype: None, label: Some("Gravity"), description: Some("Global gravity weight"), sdna: Some("global_gravity"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"global_gravity\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Gravity\")", "description(\"Global gravity weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "all", kind: "float", subtype: None, label: Some("All"), description: Some("All effector's weight"), sdna: Some("weight[0]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[0]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"All\")", "description(\"All effector's weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "force", kind: "float", subtype: None, label: Some("Force"), description: Some("Force effector weight"), sdna: Some("weight[1]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[1]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Force\")", "description(\"Force effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "vortex", kind: "float", subtype: None, label: Some("Vortex"), description: Some("Vortex effector weight"), sdna: Some("weight[2]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[2]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Vortex\")", "description(\"Vortex effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "magnetic", kind: "float", subtype: None, label: Some("Magnetic"), description: Some("Magnetic effector weight"), sdna: Some("weight[3]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[3]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Magnetic\")", "description(\"Magnetic effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "wind", kind: "float", subtype: None, label: Some("Wind"), description: Some("Wind effector weight"), sdna: Some("weight[4]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[4]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Wind\")", "description(\"Wind effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "curve_guide", kind: "float", subtype: None, label: Some("Curve Guide"), description: Some("Curve guide effector weight"), sdna: Some("weight[5]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[5]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Curve Guide\")", "description(\"Curve guide effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "texture", kind: "float", subtype: None, label: Some("Texture"), description: Some("Texture effector weight"), sdna: Some("weight[6]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[6]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Texture\")", "description(\"Texture effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "harmonic", kind: "float", subtype: None, label: Some("Harmonic"), description: Some("Harmonic effector weight"), sdna: Some("weight[7]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[7]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Harmonic\")", "description(\"Harmonic effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "charge", kind: "float", subtype: None, label: Some("Charge"), description: Some("Charge effector weight"), sdna: Some("weight[8]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[8]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Charge\")", "description(\"Charge effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "lennardjones", kind: "float", subtype: None, label: Some("Lennard-Jones"), description: Some("Lennard-Jones effector weight"), sdna: Some("weight[9]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[9]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Lennard-Jones\")", "description(\"Lennard-Jones effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "boid", kind: "float", subtype: None, label: Some("Boid"), description: Some("Boid effector weight"), sdna: Some("weight[10]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[10]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Boid\")", "description(\"Boid effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "turbulence", kind: "float", subtype: None, label: Some("Turbulence"), description: Some("Turbulence effector weight"), sdna: Some("weight[11]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[11]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Turbulence\")", "description(\"Turbulence effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "drag", kind: "float", subtype: None, label: Some("Drag"), description: Some("Drag effector weight"), sdna: Some("weight[12]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[12]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Drag\")", "description(\"Drag effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
            PropDef { identifier: "smokeflow", kind: "float", subtype: None, label: Some("Fluid Flow"), description: Some("Fluid Flow effector weight"), sdna: Some("weight[13]"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_EffectorWeight_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"weight[13]\")", "range(-200.0f, 200.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Fluid Flow\")", "description(\"Fluid Flow effector weight\")", "update(\"rna_EffectorWeight_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "FieldSettings", parent: None, sdna: Some("PartDeflect"), label: Some("Field Settings"), description: Some("Field settings for an object in physics simulation"), icon: Some("ICON_PHYSICS"),
        extra: &["sdna(\"PartDeflect\")", "path_func(\"rna_FieldSettings_path\")", "label(\"Field Settings\")", "description(\"Field settings for an object in physics simulation\")", "icon(ICON_PHYSICS)"],
        properties: &[
            PropDef { identifier: "type", kind: "enum", subtype: None, label: Some("Type"), description: Some("Type of field"), sdna: Some("forcefield"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_dependency_update\""), funcs: Some("nullptr, \"rna_FieldSettings_type_set\""), items: Some("field_type_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"forcefield\")", "items(field_type_items)", "funcs(nullptr, \"rna_FieldSettings_type_set\")", "label(\"Type\")", "description(\"Type of field\")", "update(\"rna_FieldSettings_dependency_update\")"] },
            PropDef { identifier: "shape", kind: "enum", subtype: None, label: Some("Shape"), description: Some("Which direction is used to calculate the effector force"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_shape_update\""), funcs: Some("nullptr, nullptr, \"rna_Effector_shape_itemf\""), items: Some("effector_shape_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(effector_shape_items)", "funcs(nullptr, nullptr, \"rna_Effector_shape_itemf\")", "label(\"Shape\")", "description(\"Which direction is used to calculate the effector force\")", "update(\"rna_FieldSettings_shape_update\")"] },
            PropDef { identifier: "falloff_type", kind: "enum", subtype: None, label: Some("Falloff"), description: None, sdna: Some("falloff"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: Some("falloff_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"falloff\")", "items(falloff_items)", "label(\"Falloff\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "texture_mode", kind: "enum", subtype: None, label: Some("Texture Mode"), description: Some("How the texture effect is calculated (RGB and Curl need a RGB texture, else Gradient will be used instead)"), sdna: Some("tex_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: Some("texture_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"tex_mode\")", "items(texture_items)", "label(\"Texture Mode\")", "description(\"How the texture effect is calculated (RGB and Curl need a RGB texture, \" \"else Gradient will be used instead)\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "z_direction", kind: "enum", subtype: None, label: Some("Z Direction"), description: Some("Effect in full or only positive/negative Z direction"), sdna: Some("zdir"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: Some("zdirection_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"zdir\")", "items(zdirection_items)", "label(\"Z Direction\")", "description(\"Effect in full or only positive/negative Z direction\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "strength", kind: "float", subtype: None, label: Some("Strength"), description: Some("Strength of force field"), sdna: Some("f_strength"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_strength\")", "soft_range(-FLT_MAX, FLT_MAX)", "label(\"Strength\")", "description(\"Strength of force field\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "linear_drag", kind: "float", subtype: None, label: Some("Linear Drag"), description: Some("Drag component proportional to velocity"), sdna: Some("f_strength"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-2.0, 2.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_strength\")", "soft_range(-2.0f, 2.0f)", "label(\"Linear Drag\")", "description(\"Drag component proportional to velocity\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "harmonic_damping", kind: "float", subtype: None, label: Some("Harmonic Damping"), description: Some("Damping of the harmonic force"), sdna: Some("f_damp"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 10.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_damp\")", "soft_range(0.0f, 10.0f)", "label(\"Harmonic Damping\")", "description(\"Damping of the harmonic force\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "quadratic_drag", kind: "float", subtype: None, label: Some("Quadratic Drag"), description: Some("Drag component proportional to the square of velocity"), sdna: Some("f_damp"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-2.0, 2.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_damp\")", "soft_range(-2.0f, 2.0f)", "label(\"Quadratic Drag\")", "description(\"Drag component proportional to the square of velocity\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "flow", kind: "float", subtype: None, label: Some("Flow"), description: Some("Convert effector force into air flow velocity"), sdna: Some("f_flow"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 10.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_flow\")", "soft_range(0.0f, 10.0f)", "label(\"Flow\")", "description(\"Convert effector force into air flow velocity\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "wind_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Wind Factor"), description: Some("How much the force is reduced when acting parallel to a surface, e.g. cloth"), sdna: Some("f_wind_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_wind_factor\")", "range(0.0f, 1.0f)", "label(\"Wind Factor\")", "description(\"How much the force is reduced when acting parallel to a surface, e.g. cloth\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "inflow", kind: "float", subtype: None, label: Some("Inflow"), description: Some("Inwards component of the vortex force"), sdna: Some("f_flow"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-10.0, 10.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_flow\")", "soft_range(-10.0f, 10.0f)", "label(\"Inflow\")", "description(\"Inwards component of the vortex force\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "size", kind: "float", subtype: None, label: Some("Size"), description: Some("Size of the turbulence"), sdna: Some("f_size"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_size\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 10.0f)", "step(1.0f)", "label(\"Size\")", "description(\"Size of the turbulence\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "rest_length", kind: "float", subtype: None, label: Some("Rest Length"), description: Some("Rest length of the harmonic force"), sdna: Some("f_size"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 1000.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_size\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 1000.0f)", "label(\"Rest Length\")", "description(\"Rest length of the harmonic force\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "falloff_power", kind: "float", subtype: None, label: Some("Falloff Power"), description: Some("How quickly strength falls off with distance from the force field"), sdna: Some("f_power"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_power\")", "range(0.0f, 10.0f)", "label(\"Falloff Power\")", "description(\"How quickly strength falls off with distance from the force field\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "distance_min", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Minimum Distance"), description: Some("Minimum distance for the field's falloff"), sdna: Some("mindist"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"mindist\")", "range(0.0f, 1000.0f)", "label(\"Minimum Distance\")", "description(\"Minimum distance for the field's falloff\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "distance_max", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Maximum Distance"), description: Some("Maximum distance for the field to work"), sdna: Some("maxdist"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 1000.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"maxdist\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 1000.0f)", "step(1.0f)", "label(\"Maximum Distance\")", "description(\"Maximum distance for the field to work\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "radial_min", kind: "float", subtype: None, label: Some("Minimum Radial Distance"), description: Some("Minimum radial distance for the field's falloff"), sdna: Some("minrad"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"minrad\")", "range(0.0f, 1000.0f)", "label(\"Minimum Radial Distance\")", "description(\"Minimum radial distance for the field's falloff\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "radial_max", kind: "float", subtype: None, label: Some("Maximum Radial Distance"), description: Some("Maximum radial distance for the field to work"), sdna: Some("maxrad"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"maxrad\")", "range(0.0f, 1000.0f)", "label(\"Maximum Radial Distance\")", "description(\"Maximum radial distance for the field to work\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "radial_falloff", kind: "float", subtype: None, label: Some("Radial Falloff Power"), description: Some("Radial falloff power (real gravitational falloff = 2)"), sdna: Some("f_power_r"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_power_r\")", "range(0.0f, 10.0f)", "label(\"Radial Falloff Power\")", "description(\"Radial falloff power (real gravitational falloff = 2)\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "texture_nabla", kind: "float", subtype: None, label: Some("Nabla"), description: Some("Defines size of derivative offset used for calculating gradient and curl"), sdna: Some("tex_nabla"), sdna_flag: None, range: Some((0.0001, 1.0)), range_raw: Some("0.0001f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"tex_nabla\")", "range(0.0001f, 1.0f)", "label(\"Nabla\")", "description(\"Defines size of derivative offset used for calculating gradient and curl\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "noise", kind: "float", subtype: None, label: Some("Noise"), description: Some("Amount of noise for the force strength"), sdna: Some("f_noise"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_noise\")", "range(0.0f, 10.0f)", "label(\"Noise\")", "description(\"Amount of noise for the force strength\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "seed", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Seed"), description: Some("Seed of the noise"), sdna: None, sdna_flag: None, range: Some((1.0, 128.0)), range_raw: Some("1, 128"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(1, 128)", "label(\"Seed\")", "description(\"Seed of the noise\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_min_distance", kind: "bool", subtype: None, label: Some("Use Min"), description: Some("Use a minimum distance for the field's falloff"), sdna: Some("flag"), sdna_flag: Some("PFIELD_USEMIN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_USEMIN)", "label(\"Use Min\")", "description(\"Use a minimum distance for the field's falloff\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_max_distance", kind: "bool", subtype: None, label: Some("Use Max"), description: Some("Use a maximum distance for the field to work"), sdna: Some("flag"), sdna_flag: Some("PFIELD_USEMAX"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_USEMAX)", "label(\"Use Max\")", "description(\"Use a maximum distance for the field to work\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_radial_min", kind: "bool", subtype: None, label: Some("Use Min"), description: Some("Use a minimum radial distance for the field's falloff"), sdna: Some("flag"), sdna_flag: Some("PFIELD_USEMINR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_USEMINR)", "label(\"Use Min\")", "description(\"Use a minimum radial distance for the field's falloff\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_radial_max", kind: "bool", subtype: None, label: Some("Use Max"), description: Some("Use a maximum radial distance for the field to work"), sdna: Some("flag"), sdna_flag: Some("PFIELD_USEMAXR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_USEMAXR)", "label(\"Use Max\")", "description(\"Use a maximum radial distance for the field to work\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_object_coords", kind: "bool", subtype: None, label: Some("Use Coordinates"), description: Some("Use object/global coordinates for texture"), sdna: Some("flag"), sdna_flag: Some("PFIELD_TEX_OBJECT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_TEX_OBJECT)", "label(\"Use Coordinates\")", "description(\"Use object/global coordinates for texture\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_global_coords", kind: "bool", subtype: None, label: Some("Use Global Coordinates"), description: Some("Use effector/global coordinates for turbulence"), sdna: Some("flag"), sdna_flag: Some("PFIELD_GLOBAL_CO"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_GLOBAL_CO)", "label(\"Use Global Coordinates\")", "description(\"Use effector/global coordinates for turbulence\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_2d_force", kind: "bool", subtype: None, label: Some("2D"), description: Some("Apply force only in 2D"), sdna: Some("flag"), sdna_flag: Some("PFIELD_TEX_2D"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_TEX_2D)", "label(\"2D\")", "description(\"Apply force only in 2D\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_root_coords", kind: "bool", subtype: None, label: Some("Root Texture Coordinates"), description: Some("Texture coordinates from root particle locations"), sdna: Some("flag"), sdna_flag: Some("PFIELD_TEX_ROOTCO"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_TEX_ROOTCO)", "label(\"Root Texture Coordinates\")", "description(\"Texture coordinates from root particle locations\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "apply_to_location", kind: "bool", subtype: None, label: Some("Location"), description: Some("Affect particle's location"), sdna: Some("flag"), sdna_flag: Some("PFIELD_DO_LOCATION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_DO_LOCATION)", "label(\"Location\")", "description(\"Affect particle's location\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "apply_to_rotation", kind: "bool", subtype: None, label: Some("Rotation"), description: Some("Affect particle's dynamic rotation"), sdna: Some("flag"), sdna_flag: Some("PFIELD_DO_ROTATION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_DO_ROTATION)", "label(\"Rotation\")", "description(\"Affect particle's dynamic rotation\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_absorption", kind: "bool", subtype: None, label: Some("Absorption"), description: Some("Force gets absorbed by collision objects"), sdna: Some("flag"), sdna_flag: Some("PFIELD_VISIBILITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_dependency_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_VISIBILITY)", "label(\"Absorption\")", "description(\"Force gets absorbed by collision objects\")", "update(\"rna_FieldSettings_dependency_update\")"] },
            PropDef { identifier: "use_multiple_springs", kind: "bool", subtype: None, label: Some("Multiple Springs"), description: Some("Every point is affected by multiple springs"), sdna: Some("flag"), sdna_flag: Some("PFIELD_MULTIPLE_SPRINGS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_MULTIPLE_SPRINGS)", "label(\"Multiple Springs\")", "description(\"Every point is affected by multiple springs\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_smoke_density", kind: "bool", subtype: None, label: Some("Apply Density"), description: Some("Adjust force strength based on smoke density"), sdna: Some("flag"), sdna_flag: Some("PFIELD_SMOKE_DENSITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_SMOKE_DENSITY)", "label(\"Apply Density\")", "description(\"Adjust force strength based on smoke density\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_gravity_falloff", kind: "bool", subtype: None, label: Some("Gravity Falloff"), description: Some("Multiply force by 1/distance²"), sdna: Some("flag"), sdna_flag: Some("PFIELD_GRAVITATION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_GRAVITATION)", "label(\"Gravity Falloff\")", "description(\"Multiply force by 1/distance²\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "texture", kind: "pointer", subtype: None, label: Some("Texture"), description: Some("Texture to use as force"), sdna: Some("tex"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"tex\")", "editable()", "label(\"Texture\")", "description(\"Texture to use as force\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "source_object", kind: "pointer", subtype: None, label: Some("Domain Object"), description: Some("Select domain object of the smoke simulation"), sdna: Some("f_source"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_source\")", "label(\"Domain Object\")", "description(\"Select domain object of the smoke simulation\")", "editable()", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_minimum", kind: "float", subtype: None, label: Some("Minimum Distance"), description: Some("The distance from which particles are affected fully"), sdna: Some("f_strength"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1000.0)), step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"f_strength\")", "soft_range(0.0f, 1000.0f)", "label(\"Minimum Distance\")", "description(\"The distance from which particles are affected fully\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_free", kind: "float", subtype: None, label: Some("Free"), description: Some("Guide-free time from particle life's end"), sdna: Some("free_end"), sdna_flag: None, range: Some((0.0, 0.99)), range_raw: Some("0.0f, 0.99f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"free_end\")", "range(0.0f, 0.99f)", "label(\"Free\")", "description(\"Guide-free time from particle life's end\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_guide_path_add", kind: "bool", subtype: None, label: Some("Additive"), description: Some("Based on distance/falloff it adds a portion of the entire path"), sdna: Some("flag"), sdna_flag: Some("PFIELD_GUIDE_PATH_ADD"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_GUIDE_PATH_ADD)", "label(\"Additive\")", "description(\"Based on distance/falloff it adds a portion of the entire path\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "use_guide_path_weight", kind: "bool", subtype: None, label: Some("Weights"), description: Some("Use curve weights to influence the particle influence along the curve"), sdna: Some("flag"), sdna_flag: Some("PFIELD_GUIDE_PATH_WEIGHT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PFIELD_GUIDE_PATH_WEIGHT)", "label(\"Weights\")", "description(\"Use curve weights to influence the particle influence along the curve\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_clump_amount", kind: "float", subtype: None, label: Some("Amount"), description: Some("Amount of clumping"), sdna: Some("clump_fac"), sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"clump_fac\")", "range(-1.0f, 1.0f)", "label(\"Amount\")", "description(\"Amount of clumping\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_clump_shape", kind: "float", subtype: None, label: Some("Shape"), description: Some("Shape of clumping"), sdna: Some("clump_pow"), sdna_flag: None, range: Some((-0.999, 0.999)), range_raw: Some("-0.999f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"clump_pow\")", "range(-0.999f, 0.999f)", "label(\"Shape\")", "description(\"Shape of clumping\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_kink_type", kind: "enum", subtype: None, label: Some("Kink"), description: Some("Type of periodic offset on the curve"), sdna: Some("kink"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: Some("guide_kink_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"kink\")", "items(guide_kink_items)", "label(\"Kink\")", "description(\"Type of periodic offset on the curve\")", "translation_context(BLT_I18NCONTEXT_ID_PARTICLESETTINGS)", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_kink_axis", kind: "enum", subtype: None, label: Some("Axis"), description: Some("Which axis to use for offset"), sdna: Some("kink_axis"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: Some("rna_enum_axis_xyz_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"kink_axis\")", "items(rna_enum_axis_xyz_items)", "label(\"Axis\")", "description(\"Which axis to use for offset\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_kink_frequency", kind: "float", subtype: None, label: Some("Frequency"), description: Some("The frequency of the offset (1/total length)"), sdna: Some("kink_freq"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"kink_freq\")", "range(0.0f, 10.0f)", "label(\"Frequency\")", "description(\"The frequency of the offset (1/total length)\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_kink_shape", kind: "float", subtype: None, label: Some("Shape"), description: Some("Adjust the offset to the beginning/end"), sdna: Some("kink_shape"), sdna_flag: None, range: Some((-0.999, 0.999)), range_raw: Some("-0.999f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"kink_shape\")", "range(-0.999f, 0.999f)", "label(\"Shape\")", "description(\"Adjust the offset to the beginning/end\")", "update(\"rna_FieldSettings_update\")"] },
            PropDef { identifier: "guide_kink_amplitude", kind: "float", subtype: None, label: Some("Amplitude"), description: Some("The amplitude of the offset"), sdna: Some("kink_amp"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_FieldSettings_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"kink_amp\")", "range(0.0f, 10.0f)", "label(\"Amplitude\")", "description(\"The amplitude of the offset\")", "update(\"rna_FieldSettings_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SoftBodySettings", parent: None, sdna: Some("SoftBody"), label: Some("Soft Body Settings"), description: Some("Soft body simulation settings for an object"), icon: None,
        extra: &["sdna(\"SoftBody\")", "path_func(\"rna_SoftBodySettings_path\")", "label(\"Soft Body Settings\")", "description(\"Soft body simulation settings for an object\")"],
        properties: &[
            PropDef { identifier: "friction", kind: "float", subtype: None, label: Some("Friction"), description: Some("General media friction for point movements"), sdna: Some("mediafrict"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mediafrict\")", "range(0.0f, 50.0f)", "label(\"Friction\")", "description(\"General media friction for point movements\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "mass", kind: "float", subtype: Some("PROP_MASS"), label: Some("Mass"), description: Some("General Mass value"), sdna: Some("nodemass"), sdna_flag: None, range: Some((0.0, 50000.0)), range_raw: Some("0.0f, 50000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"nodemass\")", "range(0.0f, 50000.0f)", "label(\"Mass\")", "description(\"General Mass value\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "vertex_group_mass", kind: "string", subtype: None, label: Some("Mass Vertex Group"), description: Some("Control point mass values"), sdna: Some("namedVG_Mass"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("nullptr, nullptr, \"rna_SoftBodySettings_mass_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"namedVG_Mass\")", "label(\"Mass Vertex Group\")", "description(\"Control point mass values\")", "funcs(nullptr, nullptr, \"rna_SoftBodySettings_mass_vgroup_set\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "gravity", kind: "float", subtype: Some("PROP_ACCELERATION"), label: Some("Gravitation"), description: Some("Apply gravitation to point movement"), sdna: Some("grav"), sdna_flag: None, range: Some((-10.0, 10.0)), range_raw: Some("-10.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"grav\")", "range(-10.0f, 10.0f)", "label(\"Gravitation\")", "description(\"Apply gravitation to point movement\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "speed", kind: "float", subtype: None, label: Some("Speed"), description: Some("Tweak timing for physics to control frequency and speed"), sdna: Some("physics_speed"), sdna_flag: None, range: Some((0.01, 100.0)), range_raw: Some("0.01f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"physics_speed\")", "range(0.01f, 100.0f)", "label(\"Speed\")", "description(\"Tweak timing for physics to control frequency and speed\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "vertex_group_goal", kind: "string", subtype: None, label: Some("Goal Vertex Group"), description: Some("Control point weight values"), sdna: Some("vertgroup"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_SoftBodySettings_goal_vgroup_get\", \"rna_SoftBodySettings_goal_vgroup_length\", \"rna_SoftBodySettings_goal_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"vertgroup\")", "animatable(false)", "funcs(\"rna_SoftBodySettings_goal_vgroup_get\", \"rna_SoftBodySettings_goal_vgroup_length\", \"rna_SoftBodySettings_goal_vgroup_set\")", "label(\"Goal Vertex Group\")", "description(\"Control point weight values\")"] },
            PropDef { identifier: "goal_min", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Goal Minimum"), description: Some("Goal minimum, vertex weights are scaled to match this range"), sdna: Some("mingoal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mingoal\")", "range(0.0f, 1.0f)", "label(\"Goal Minimum\")", "description(\"Goal minimum, vertex weights are scaled to match this range\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "goal_max", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Goal Maximum"), description: Some("Goal maximum, vertex weights are scaled to match this range"), sdna: Some("maxgoal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"maxgoal\")", "range(0.0f, 1.0f)", "label(\"Goal Maximum\")", "description(\"Goal maximum, vertex weights are scaled to match this range\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "goal_default", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Goal Default"), description: Some("Default Goal (vertex target position) value"), sdna: Some("defgoal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"defgoal\")", "animatable(false)", "range(0.0f, 1.0f)", "label(\"Goal Default\")", "description(\"Default Goal (vertex target position) value\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "goal_spring", kind: "float", subtype: None, label: Some("Goal Stiffness"), description: Some("Goal (vertex target position) spring stiffness"), sdna: Some("goalspring"), sdna_flag: None, range: Some((0.0, 0.999)), range_raw: Some("0.0f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"goalspring\")", "range(0.0f, 0.999f)", "label(\"Goal Stiffness\")", "description(\"Goal (vertex target position) spring stiffness\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "goal_friction", kind: "float", subtype: None, label: Some("Goal Damping"), description: Some("Goal (vertex target position) friction"), sdna: Some("goalfrict"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"goalfrict\")", "range(0.0f, 50.0f)", "label(\"Goal Damping\")", "description(\"Goal (vertex target position) friction\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "pull", kind: "float", subtype: None, label: Some("Pull"), description: Some("Edge spring stiffness when longer than rest length"), sdna: Some("inspring"), sdna_flag: None, range: Some((0.0, 0.999)), range_raw: Some("0.0f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"inspring\")", "range(0.0f, 0.999f)", "label(\"Pull\")", "description(\"Edge spring stiffness when longer than rest length\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "push", kind: "float", subtype: None, label: Some("Push"), description: Some("Edge spring stiffness when shorter than rest length"), sdna: Some("inpush"), sdna_flag: None, range: Some((0.0, 0.999)), range_raw: Some("0.0f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"inpush\")", "range(0.0f, 0.999f)", "label(\"Push\")", "description(\"Edge spring stiffness when shorter than rest length\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "damping", kind: "float", subtype: None, label: Some("Damp"), description: Some("Edge spring friction"), sdna: Some("infrict"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"infrict\")", "range(0.0f, 50.0f)", "label(\"Damp\")", "description(\"Edge spring friction\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "spring_length", kind: "int", subtype: None, label: Some("Spring Length"), description: Some("Alter spring length to shrink/blow up (unit %) 0 to disable"), sdna: Some("springpreload"), sdna_flag: None, range: Some((0.0, 200.0)), range_raw: Some("0.0f, 200.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"springpreload\")", "range(0.0f, 200.0f)", "label(\"Spring Length\")", "description(\"Alter spring length to shrink/blow up (unit %) 0 to disable\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "aero", kind: "int", subtype: None, label: Some("Aero"), description: Some("Make edges 'sail'"), sdna: Some("aeroedge"), sdna_flag: None, range: Some((0.0, 30000.0)), range_raw: Some("0.0f, 30000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"aeroedge\")", "range(0.0f, 30000.0f)", "label(\"Aero\")", "description(\"Make edges 'sail'\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "plastic", kind: "int", subtype: None, label: Some("Plasticity"), description: Some("Permanent deform"), sdna: Some("plastic"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"plastic\")", "range(0.0f, 100.0f)", "label(\"Plasticity\")", "description(\"Permanent deform\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "bend", kind: "float", subtype: None, label: Some("Bending"), description: Some("Bending Stiffness"), sdna: Some("secondspring"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"secondspring\")", "range(0.0f, 10.0f)", "label(\"Bending\")", "description(\"Bending Stiffness\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "shear", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shear"), description: Some("Shear Stiffness"), sdna: Some("shearstiff"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"shearstiff\")", "range(0.0f, 1.0f)", "label(\"Shear\")", "description(\"Shear Stiffness\")"] },
            PropDef { identifier: "vertex_group_spring", kind: "string", subtype: None, label: Some("Spring Vertex Group"), description: Some("Control point spring strength values"), sdna: Some("namedVG_Spring_K"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("nullptr, nullptr, \"rna_SoftBodySettings_spring_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"namedVG_Spring_K\")", "label(\"Spring Vertex Group\")", "description(\"Control point spring strength values\")", "funcs(nullptr, nullptr, \"rna_SoftBodySettings_spring_vgroup_set\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "collision_type", kind: "enum", subtype: None, label: Some("Collision Type"), description: Some("Choose Collision Type"), sdna: Some("sbc_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: Some("collision_type_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"sbc_mode\")", "items(collision_type_items)", "animatable(false)", "label(\"Collision Type\")", "description(\"Choose Collision Type\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "ball_size", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Ball Size"), description: Some("Absolute ball size or factor if not manually adjusted"), sdna: Some("colball"), sdna_flag: None, range: Some((-10.0, 10.0)), range_raw: Some("-10.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"colball\")", "animatable(false)", "range(-10.0f, 10.0f)", "label(\"Ball Size\")", "description(\"Absolute ball size or factor if not manually adjusted\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "ball_stiff", kind: "float", subtype: None, label: Some("Stiffness"), description: Some("Ball inflating pressure"), sdna: Some("ballstiff"), sdna_flag: None, range: Some((0.001, 100.0)), range_raw: Some("0.001f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"ballstiff\")", "range(0.001f, 100.0f)", "label(\"Stiffness\")", "description(\"Ball inflating pressure\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "ball_damp", kind: "float", subtype: None, label: Some("Dampening"), description: Some("Blending to inelastic collision"), sdna: Some("balldamp"), sdna_flag: None, range: Some((0.001, 1.0)), range_raw: Some("0.001f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"balldamp\")", "range(0.001f, 1.0f)", "label(\"Dampening\")", "description(\"Blending to inelastic collision\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "error_threshold", kind: "float", subtype: None, label: Some("Error Limit"), description: Some("The Runge-Kutta ODE solver error limit, low value gives more precision, high values speed"), sdna: Some("rklimit"), sdna_flag: None, range: Some((0.001, 10.0)), range_raw: Some("0.001f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rklimit\")", "range(0.001f, 10.0f)", "label(\"Error Limit\")", "description(\"The Runge-Kutta ODE solver error limit, low value gives more precision, \" \"high values speed\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "step_min", kind: "int", subtype: None, label: Some("Min Step"), description: Some("Minimal # solver steps/frame"), sdna: Some("minloops"), sdna_flag: None, range: Some((0.0, 30000.0)), range_raw: Some("0, 30000"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"minloops\")", "range(0, 30000)", "label(\"Min Step\")", "description(\"Minimal # solver steps/frame\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "step_max", kind: "int", subtype: None, label: Some("Max Step"), description: Some("Maximal # solver steps/frame"), sdna: Some("maxloops"), sdna_flag: None, range: Some((0.0, 30000.0)), range_raw: Some("0, 30000"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"maxloops\")", "range(0, 30000)", "label(\"Max Step\")", "description(\"Maximal # solver steps/frame\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "choke", kind: "int", subtype: None, label: Some("Choke"), description: Some("'Viscosity' inside collision target"), sdna: Some("choke"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"choke\")", "range(0, 100)", "label(\"Choke\")", "description(\"'Viscosity' inside collision target\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "fuzzy", kind: "int", subtype: None, label: Some("Fuzzy"), description: Some("Fuzziness while on collision, high values make collision handling faster but less stable"), sdna: Some("fuzzyness"), sdna_flag: None, range: Some((1.0, 100.0)), range_raw: Some("1, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"fuzzyness\")", "range(1, 100)", "label(\"Fuzzy\")", "description(\"Fuzziness while on collision, high values make collision handling faster \" \"but less stable\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_auto_step", kind: "bool", subtype: None, label: Some("V"), description: Some("Use velocities for automagic step sizes"), sdna: Some("solverflags"), sdna_flag: Some("SBSO_OLDERR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"solverflags\", SBSO_OLDERR)", "label(\"V\")", "description(\"Use velocities for automagic step sizes\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_diagnose", kind: "bool", subtype: None, label: Some("Print Performance to Console"), description: Some("Turn on SB diagnose console prints"), sdna: Some("solverflags"), sdna_flag: Some("SBSO_MONITOR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"solverflags\", SBSO_MONITOR)", "label(\"Print Performance to Console\")", "description(\"Turn on SB diagnose console prints\")"] },
            PropDef { identifier: "use_estimate_matrix", kind: "bool", subtype: None, label: Some("Estimate Transforms"), description: Some("Store the estimated transforms in the soft body settings"), sdna: Some("solverflags"), sdna_flag: Some("SBSO_ESTIMATEIPO"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"solverflags\", SBSO_ESTIMATEIPO)", "label(\"Estimate Transforms\")", "description(\"Store the estimated transforms in the soft body settings\")"] },
            PropDef { identifier: "location_mass_center", kind: "float_array", subtype: Some("3"), label: Some("Center of Mass"), description: Some("Location of center of mass"), sdna: Some("lcom"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-3.4028235e+38, 3.4028235e+38)), step: Some(1.0), precision: Some(3), default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["add_args(PROP_TRANSLATION)", "sdna(\"lcom\")", "label(\"Center of Mass\")", "description(\"Location of center of mass\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(1)", "precision(RNA_TRANSLATION_PREC_DEFAULT)"] },
            PropDef { identifier: "rotation_estimate", kind: "float_array", subtype: Some("{3, 3}"), label: Some("Rotation Matrix"), description: Some("Estimated rotation matrix"), sdna: Some("lrot"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["add_args(PROP_MATRIX)", "sdna(\"lrot\")", "label(\"Rotation Matrix\")", "description(\"Estimated rotation matrix\")"] },
            PropDef { identifier: "scale_estimate", kind: "float_array", subtype: Some("{3, 3}"), label: Some("Scale Matrix"), description: Some("Estimated scale matrix"), sdna: Some("lscale"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["add_args(PROP_MATRIX)", "sdna(\"lscale\")", "label(\"Scale Matrix\")", "description(\"Estimated scale matrix\")"] },
            PropDef { identifier: "use_goal", kind: "bool", subtype: None, label: Some("Use Goal"), description: Some("Define forces for vertices to stick to animated position"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_use_goal_get\", \"rna_SoftBodySettings_use_goal_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_SoftBodySettings_use_goal_get\", \"rna_SoftBodySettings_use_goal_set\")", "animatable(false)", "label(\"Use Goal\")", "description(\"Define forces for vertices to stick to animated position\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_edges", kind: "bool", subtype: None, label: Some("Use Edges"), description: Some("Use Edges as springs"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_use_edges_get\", \"rna_SoftBodySettings_use_edges_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_SoftBodySettings_use_edges_get\", \"rna_SoftBodySettings_use_edges_set\")", "animatable(false)", "label(\"Use Edges\")", "description(\"Use Edges as springs\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_stiff_quads", kind: "bool", subtype: None, label: Some("Stiff Quads"), description: Some("Add diagonal springs on 4-gons"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_stiff_quads_get\", \"rna_SoftBodySettings_stiff_quads_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_SoftBodySettings_stiff_quads_get\", \"rna_SoftBodySettings_stiff_quads_set\")", "animatable(false)", "label(\"Stiff Quads\")", "description(\"Add diagonal springs on 4-gons\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_edge_collision", kind: "bool", subtype: None, label: Some("Edge Collision"), description: Some("Edges collide too"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_edge_collision_get\", \"rna_SoftBodySettings_edge_collision_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_SoftBodySettings_edge_collision_get\", \"rna_SoftBodySettings_edge_collision_set\")", "label(\"Edge Collision\")", "description(\"Edges collide too\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_face_collision", kind: "bool", subtype: None, label: Some("Face Collision"), description: Some("Faces collide too, can be very slow"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_face_collision_get\", \"rna_SoftBodySettings_face_collision_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_SoftBodySettings_face_collision_get\", \"rna_SoftBodySettings_face_collision_set\")", "label(\"Face Collision\")", "description(\"Faces collide too, can be very slow\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "aerodynamics_type", kind: "enum", subtype: None, label: Some("Aerodynamics Type"), description: Some("Method of calculating aerodynamic interaction"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_new_aero_get\", \"rna_SoftBodySettings_new_aero_set\""), items: Some("aerodynamics_type"), struct_type: None, lib_overridable: Some(false), extra: &["items(aerodynamics_type)", "funcs(\"rna_SoftBodySettings_new_aero_get\", \"rna_SoftBodySettings_new_aero_set\")", "label(\"Aerodynamics Type\")", "description(\"Method of calculating aerodynamic interaction\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "use_self_collision", kind: "bool", subtype: None, label: Some("Self Collision"), description: Some("Enable naive vertex ball self collision"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_update\""), funcs: Some("\"rna_SoftBodySettings_self_collision_get\", \"rna_SoftBodySettings_self_collision_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_SoftBodySettings_self_collision_get\", \"rna_SoftBodySettings_self_collision_set\")", "animatable(false)", "label(\"Self Collision\")", "description(\"Enable naive vertex ball self collision\")", "update(\"rna_softbody_update\")"] },
            PropDef { identifier: "collision_collection", kind: "pointer", subtype: None, label: Some("Collision Collection"), description: Some("Limit colliders to this collection"), sdna: Some("collision_group"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_softbody_dependency_update\""), funcs: None, items: None, struct_type: Some("Collection"), lib_overridable: Some(false), extra: &["struct_type(\"Collection\")", "sdna(\"collision_group\")", "editable()", "label(\"Collision Collection\")", "description(\"Limit colliders to this collection\")", "update(\"rna_softbody_dependency_update\")"] },
            PropDef { identifier: "effector_weights", kind: "pointer", subtype: None, label: Some("Effector Weights"), description: None, sdna: Some("effector_weights"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("EffectorWeights"), lib_overridable: Some(true), extra: &["sdna(\"effector_weights\")", "struct_type(\"EffectorWeights\")", "editable(false)", "overridable_library()", "label(\"Effector Weights\")"] },
        ],
        functions: &[
        ],
    },
];


// ---------------------------------------------------------------------------
// Hand-written accessor logic over local stand-ins for the point-cache,
// collision, effector-weight, field and soft-body settings. Depsgraph tags
// and notifiers are returned as `ForceUpdate` effects instead of being
// emitted into a real Main/depsgraph.
// ---------------------------------------------------------------------------

/// Side effects the upstream update callbacks would trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForceUpdate {
    RecalcTransform,
    RecalcGeometry,
    RecalcAnimation,
    PsysReset,
    Relations,
    DrawNotifier,
    ModifierNotifier,
    PointCacheNotifier,
    ResetScenePointCaches,
    CheckForceModifiers,
    AddCollisionModifier,
}

/// Point-cache flag bits (`PTCACHE_*` in DNA_object_force_types.h).
pub mod ptcache_flag {
    pub const OUTDATED: i32 = 1 << 1;
    pub const DISK_CACHE: i32 = 1 << 6;
    pub const EXTERNAL: i32 = 1 << 9;
    pub const FLAG_INFO_DIRTY: i32 = 1 << 14;
}

/// Cache owner kinds (`PTCACHE_TYPE_*` in BKE_pointcache.h).
pub mod ptcache_type {
    pub const SMOKE_DOMAIN: i32 = 3;
    pub const RIGIDBODY: i32 = 6;
}

/// Force-field types used by the update logic (`PFIELD_*`).
pub mod pfield {
    pub const FORCE: i32 = 1;
    pub const VORTEX: i32 = 2;
    pub const WIND: i32 = 4;
    pub const GUIDE: i32 = 5;
    pub const TEXTURE: i32 = 6;
    pub const SHAPE_SURFACE: i32 = 2;
    pub const SHAPE_POINTS: i32 = 3;
}

/// Soft-body flag bits on the object (`OB_SB_*`).
pub mod ob_sb {
    pub const GOAL: i32 = 1 << 1;
    pub const EDGES: i32 = 1 << 2;
    pub const QUADS: i32 = 1 << 3;
    pub const SELF: i32 = 1 << 9;
    pub const FACECOLL: i32 = 1 << 10;
    pub const EDGECOLL: i32 = 1 << 11;
    pub const AERO_ANGLE: i32 = 1 << 14;
}

/// Object types the shape-item filter distinguishes.
pub mod object_type {
    pub const MESH: i32 = 1;
    pub const CURVES_LEGACY: i32 = 2;
    pub const SURF: i32 = 3;
    pub const FONT: i32 = 4;
}

/// Escape a name for embedding in an RNA path string (`BLI_str_escape`):
/// backslash and double-quote get a backslash prefix.
pub fn escape_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '\\' || c == '"' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Local model of one PointCache.
#[derive(Debug, Clone, PartialEq)]
pub struct PointCache {
    pub name: String,
    pub prev_name: String,
    pub flag: i32,
    pub startframe: i32,
    pub endframe: i32,
    pub step: i32,
    pub index: i32,
    pub info: String,
    /// Owner kind, when the cache could be located in a Main.
    pub owner_type: Option<i32>,
    /// Maximum step the owner allows (`pid.max_step`).
    pub max_step: i32,
}

impl Default for PointCache {
    fn default() -> Self {
        Self {
            name: String::new(),
            prev_name: String::new(),
            flag: 0,
            startframe: 1,
            endframe: 250,
            step: 1,
            index: 0,
            info: String::new(),
            owner_type: None,
            max_step: 20,
        }
    }
}

impl PointCache {
    pub fn use_disk_cache(&self) -> bool {
        self.flag & ptcache_flag::DISK_CACHE != 0
    }

    /// `rna_Cache_change`: mark outdated; smoke domains are forced to
    /// step 1; a located cache also gets its info marked dirty.
    pub fn change(&mut self) -> Vec<ForceUpdate> {
        self.flag |= ptcache_flag::OUTDATED;
        if self.owner_type == Some(ptcache_type::SMOKE_DOMAIN) {
            self.step = 1;
        }
        if self.owner_type.is_some() {
            self.flag |= ptcache_flag::FLAG_INFO_DIRTY;
        }
        vec![ForceUpdate::RecalcGeometry]
    }

    /// Editability of `use_disk_cache`, with the upstream reason strings.
    /// Returns `(editable, info)`.
    pub fn use_disk_cache_editable(&self) -> (bool, Option<&'static str>) {
        match self.owner_type {
            None => (true, None),
            Some(t) if t == ptcache_type::RIGIDBODY && !self.use_disk_cache() => {
                (false, Some("Rigid body worlds only support memory cache"))
            }
            Some(t) if t == ptcache_type::SMOKE_DOMAIN && self.use_disk_cache() => {
                (false, Some("Smoke domains only support disk cache"))
            }
            _ => (true, None),
        }
    }

    /// `rna_Cache_toggle_disk_cache` update callback. For an unlocated
    /// cache the bit simply flips; rigid-body forces it off, smoke-domain
    /// forces it on. For other located caches the upstream code moves the
    /// cache between memory and disk (`BKE_ptcache_toggle_disk_cache`),
    /// modelled here as flipping the bit; the file movement itself is an
    /// omission named in STATUS.
    pub fn toggle_disk_cache(&mut self) {
        match self.owner_type {
            Some(t) if t == ptcache_type::RIGIDBODY => {
                self.flag &= !ptcache_flag::DISK_CACHE;
            }
            Some(t) if t == ptcache_type::SMOKE_DOMAIN => {
                self.flag |= ptcache_flag::DISK_CACHE;
            }
            _ => {
                self.flag ^= ptcache_flag::DISK_CACHE;
            }
        }
    }

    /// `frame_step` range callback: 1..=20, narrowed by the owner.
    pub fn frame_step_range(&self) -> (i32, i32) {
        if self.owner_type.is_some() {
            (1, self.max_step)
        } else {
            (1, 20)
        }
    }

    /// Length of the `info` string; a dirty info flag means the caller is
    /// expected to refresh `info` first (upstream regenerates it).
    pub fn info_length(&self) -> usize {
        self.info.len()
    }

    pub fn info_dirty(&self) -> bool {
        self.flag & ptcache_flag::FLAG_INFO_DIRTY != 0
    }
}

/// Make a cache name safe as a filename: path separators and other unsafe
/// characters become underscores (`BLI_path_make_safe_filename`).
pub fn make_safe_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Outcome of the cache rename update callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheRename {
    /// External cache: reload from disk and tag for redraw.
    ReloadExternal,
    /// Name collided with a sibling cache; previous name restored.
    RejectedDuplicate,
    /// Accepted; `disk_rename` carries (old, new) when a disk cache
    /// directory must be renamed too.
    Accepted { disk_rename: Option<(String, String)> },
}

/// `rna_Cache_idname_change` over a list of sibling caches. `this` is the
/// index of the renamed cache within `caches`.
pub fn cache_idname_change(caches: &mut [PointCache], this: usize) -> CacheRename {
    if caches[this].flag & ptcache_flag::EXTERNAL != 0 {
        return CacheRename::ReloadExternal;
    }
    let new_name = caches[this].name.clone();
    let duplicate = caches.iter().enumerate().any(|(i, c)| {
        i != this && !new_name.is_empty() && c.name == new_name
    });
    if duplicate {
        caches[this].name = caches[this].prev_name.clone();
        return CacheRename::RejectedDuplicate;
    }
    let safe = make_safe_filename(&new_name);
    caches[this].name = safe.clone();
    let disk_rename = if caches[this].flag & ptcache_flag::DISK_CACHE != 0 {
        Some((caches[this].prev_name.clone(), safe.clone()))
    } else {
        None
    };
    caches[this].prev_name = safe;
    CacheRename::Accepted { disk_rename }
}

/// Active-cache index helpers over a cache list (`point_caches` collection):
/// the active cache is identified by index, range clamps to the list.
pub fn active_point_cache_index_range(count: usize) -> (i32, i32) {
    (0, (count as i32 - 1).max(0))
}

/// Resolve the cache a `rna_Cache_active_point_cache_index_set` selects;
/// out-of-range yields `None` (the upstream pointer becomes null).
pub fn active_point_cache_select(count: usize, value: i32) -> Option<usize> {
    if value >= 0 && (value as usize) < count {
        Some(value as usize)
    } else {
        None
    }
}

/// Where a point cache hangs, for `rna_PointCache_path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheLocation {
    SceneRigidBody,
    ParticleSystem { modifier: String },
    DynamicPaintSurface { modifier: String, surface: String },
    Modifier { modifier: String },
}

pub fn point_cache_path(location: &CacheLocation) -> String {
    match location {
        CacheLocation::SceneRigidBody => "rigidbody_world.point_cache".to_string(),
        CacheLocation::ParticleSystem { modifier } => {
            format!("modifiers[\"{}\"].particle_system.point_cache", escape_name(modifier))
        }
        CacheLocation::DynamicPaintSurface { modifier, surface } => format!(
            "modifiers[\"{}\"].canvas_settings.canvas_surfaces[\"{}\"].point_cache",
            escape_name(modifier),
            escape_name(surface)
        ),
        CacheLocation::Modifier { modifier } => {
            format!("modifiers[\"{}\"].point_cache", escape_name(modifier))
        }
    }
}

/// Local model of SoftBodySettings plus the object-level `softflag` bits and
/// vertex-group name slots its accessors operate on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoftBodySettings {
    pub softflag: i32,
    /// 1-based vertex-group index for the goal group (0 = none, -1 invalid).
    pub vertgroup: i16,
    pub named_vg_mass: String,
    pub named_vg_spring_k: String,
}

macro_rules! sb_flag_accessors {
    ($get:ident, $set:ident, $bit:expr) => {
        pub fn $get(&self) -> bool {
            self.softflag & $bit != 0
        }
        pub fn $set(&mut self, value: bool) {
            if value {
                self.softflag |= $bit;
            } else {
                self.softflag &= !$bit;
            }
        }
    };
}

impl SoftBodySettings {
    sb_flag_accessors!(use_edges, set_use_edges, ob_sb::EDGES);
    sb_flag_accessors!(use_goal, set_use_goal, ob_sb::GOAL);
    sb_flag_accessors!(stiff_quads, set_stiff_quads, ob_sb::QUADS);
    sb_flag_accessors!(self_collision, set_self_collision, ob_sb::SELF);
    sb_flag_accessors!(face_collision, set_face_collision, ob_sb::FACECOLL);
    sb_flag_accessors!(edge_collision, set_edge_collision, ob_sb::EDGECOLL);

    /// `aerodynamics_type` enum: 1 when the angle-based aero bit is set.
    pub fn aerodynamics_type(&self) -> i32 {
        if self.softflag & ob_sb::AERO_ANGLE != 0 {
            1
        } else {
            0
        }
    }
    pub fn set_aerodynamics_type(&mut self, value: i32) {
        if value == 1 {
            self.softflag |= ob_sb::AERO_ANGLE;
        } else {
            self.softflag &= !ob_sb::AERO_ANGLE;
        }
    }

    /// `vertex_group_goal` get: name of the group at `vertgroup - 1`.
    pub fn goal_vgroup_get(&self, groups: &[String]) -> String {
        if self.vertgroup > 0 {
            groups
                .get((self.vertgroup - 1) as usize)
                .cloned()
                .unwrap_or_default()
        } else {
            String::new()
        }
    }

    /// `vertex_group_goal` set: store the 1-based index, 0 when unknown
    /// (upstream stores find-index + 1, so unknown becomes 0 here; the
    /// object-level helper stores -1 only for unsupported object types).
    pub fn goal_vgroup_set(&mut self, groups: &[String], value: &str) {
        self.vertgroup = groups
            .iter()
            .position(|g| g == value)
            .map(|i| (i + 1) as i16)
            .unwrap_or(0);
    }

    /// Named vertex-group setters keep the name only when it exists.
    pub fn mass_vgroup_set(&mut self, groups: &[String], value: &str) {
        self.named_vg_mass = if groups.iter().any(|g| g == value) {
            value.to_string()
        } else {
            String::new()
        };
    }
    pub fn spring_vgroup_set(&mut self, groups: &[String], value: &str) {
        self.named_vg_spring_k = if groups.iter().any(|g| g == value) {
            value.to_string()
        } else {
            String::new()
        };
    }

    /// RNA path via the soft-body modifier name.
    pub fn path(modifier_name: &str) -> String {
        format!("modifiers[\"{}\"].settings", escape_name(modifier_name))
    }
}

/// Who owns a FieldSettings/EffectorWeights block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOwner {
    ParticleSettings,
    Object,
    Scene,
}

/// Local model of PartDeflect (FieldSettings).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FieldSettings {
    pub forcefield: i32,
    pub shape: i32,
    pub has_texture: bool,
    /// Empty draw type of the owning object, adjusted by the type setter.
    pub empty_drawtype: i32,
}

impl FieldSettings {
    /// `type` setter: for object-owned fields, wind/vortex switch the
    /// empty display to a single arrow, everything else to plain axes.
    pub fn set_type(&mut self, owner: FieldOwner, value: i32) {
        self.forcefield = value;
        if owner == FieldOwner::Object {
            self.empty_drawtype = if value == pfield::WIND || value == pfield::VORTEX {
                4 // OB_SINGLE_ARROW
            } else {
                2 // OB_PLAINAXES
            };
        }
    }

    /// General update: a stale texture pointer is dropped when the field
    /// is not texture-driven; surface/points shapes and curve guides also
    /// need geometry recalculation on objects.
    pub fn update(&mut self, owner: FieldOwner) -> Vec<ForceUpdate> {
        if self.forcefield != pfield::TEXTURE {
            self.has_texture = false;
        }
        match owner {
            FieldOwner::ParticleSettings => vec![
                ForceUpdate::RecalcTransform,
                ForceUpdate::RecalcGeometry,
                ForceUpdate::RecalcAnimation,
                ForceUpdate::PsysReset,
                ForceUpdate::DrawNotifier,
            ],
            _ => {
                let mut out = Vec::new();
                if self.shape == pfield::SHAPE_SURFACE
                    || self.shape == pfield::SHAPE_POINTS
                    || self.forcefield == pfield::GUIDE
                {
                    out.push(ForceUpdate::RecalcGeometry);
                }
                out.push(ForceUpdate::RecalcTransform);
                out.push(ForceUpdate::DrawNotifier);
                out
            }
        }
    }

    /// Shape update only applies to object-owned fields.
    pub fn shape_update(&self, owner: FieldOwner) -> Vec<ForceUpdate> {
        if owner == FieldOwner::ParticleSettings {
            return Vec::new();
        }
        vec![
            ForceUpdate::CheckForceModifiers,
            ForceUpdate::RecalcTransform,
            ForceUpdate::DrawNotifier,
            ForceUpdate::ModifierNotifier,
        ]
    }

    /// Dependency update: relations always; curve-guide objects also get
    /// geometry/animation tags.
    pub fn dependency_update(
        &self,
        owner: FieldOwner,
        object_type: i32,
    ) -> Vec<ForceUpdate> {
        let mut out = vec![ForceUpdate::Relations];
        match owner {
            FieldOwner::ParticleSettings => {
                out.extend([
                    ForceUpdate::RecalcTransform,
                    ForceUpdate::RecalcGeometry,
                    ForceUpdate::RecalcAnimation,
                    ForceUpdate::PsysReset,
                ]);
            }
            _ => {
                out.extend(self.shape_update(owner));
                if object_type == object_type::CURVES_LEGACY
                    && self.forcefield == pfield::GUIDE
                {
                    out.extend([
                        ForceUpdate::RecalcTransform,
                        ForceUpdate::RecalcGeometry,
                        ForceUpdate::RecalcAnimation,
                    ]);
                } else {
                    out.push(ForceUpdate::RecalcTransform);
                }
                out.push(ForceUpdate::DrawNotifier);
            }
        }
        out
    }

    /// RNA path given which slot holds this block.
    pub fn path(owner: FieldOwner, slot: usize) -> Option<&'static str> {
        match (owner, slot) {
            (FieldOwner::ParticleSettings, 0) => Some("force_field_1"),
            (FieldOwner::ParticleSettings, 1) => Some("force_field_2"),
            (FieldOwner::Object, 0) => Some("field"),
            _ => None,
        }
    }
}

/// `shape` enum item filter (`rna_Effector_shape_itemf`).
pub fn effector_shape_items_for(
    owner: FieldOwner,
    object_type: i32,
    forcefield: i32,
) -> &'static [EnumItem] {
    if owner == FieldOwner::ParticleSettings {
        return EMPTY_SHAPE_ITEMS;
    }
    if object_type == object_type::CURVES_LEGACY {
        if forcefield == pfield::VORTEX {
            CURVE_VORTEX_SHAPE_ITEMS
        } else {
            CURVE_SHAPE_ITEMS
        }
    } else if matches!(
        object_type,
        object_type::MESH | object_type::SURF | object_type::FONT
    ) {
        if forcefield == pfield::VORTEX {
            VORTEX_SHAPE_ITEMS
        } else {
            EFFECTOR_SHAPE_ITEMS
        }
    } else if forcefield == pfield::VORTEX {
        EMPTY_VORTEX_SHAPE_ITEMS
    } else {
        EMPTY_SHAPE_ITEMS
    }
}

/// Effector-weights update effects by owner.
pub fn effector_weight_update(owner: FieldOwner) -> Vec<ForceUpdate> {
    match owner {
        FieldOwner::Scene => vec![ForceUpdate::ResetScenePointCaches],
        _ => vec![
            ForceUpdate::RecalcGeometry,
            ForceUpdate::PsysReset,
            ForceUpdate::DrawNotifier,
        ],
    }
}

pub fn effector_weight_dependency_update() -> Vec<ForceUpdate> {
    vec![
        ForceUpdate::Relations,
        ForceUpdate::RecalcGeometry,
        ForceUpdate::PsysReset,
        ForceUpdate::DrawNotifier,
    ]
}

/// Collision-settings dependency update: enabling deflection without a
/// collision modifier adds one.
pub fn collision_dependency_update(deflect: bool, has_modifier: bool) -> Vec<ForceUpdate> {
    let mut out = Vec::new();
    if deflect && !has_modifier {
        out.push(ForceUpdate::AddCollisionModifier);
    }
    out.extend([
        ForceUpdate::RecalcTransform,
        ForceUpdate::RecalcGeometry,
        ForceUpdate::DrawNotifier,
    ]);
    out
}

pub fn collision_update() -> Vec<ForceUpdate> {
    vec![
        ForceUpdate::RecalcTransform,
        ForceUpdate::RecalcGeometry,
        ForceUpdate::DrawNotifier,
    ]
}

pub fn softbody_update() -> Vec<ForceUpdate> {
    vec![ForceUpdate::RecalcGeometry, ForceUpdate::ModifierNotifier]
}

pub fn softbody_dependency_update() -> Vec<ForceUpdate> {
    let mut out = vec![ForceUpdate::Relations];
    out.extend(softbody_update());
    out
}

/// Collision settings always report the short path.
pub fn collision_settings_path() -> &'static str {
    "collision"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structs_and_common_pointcache_props() {
        for name in [
            "PointCache",
            "PointCaches",
            "PointCacheItem",
            "CollisionSettings",
            "EffectorWeights",
            "FieldSettings",
            "SoftBodySettings",
        ] {
            assert!(find_struct(name).is_some(), "{name}");
        }
        // The common point-cache block is inlined into both structs.
        assert!(find_struct("PointCache").unwrap().property("frame_start").is_some());
        assert!(find_struct("PointCacheItem").unwrap().property("frame_start").is_some());
        let fs = find_struct("FieldSettings").unwrap();
        assert_eq!(fs.property("type").unwrap().items, Some("field_type_items"));
    }

    #[test]
    fn disk_cache_rules() {
        let mut rb = PointCache {
            owner_type: Some(ptcache_type::RIGIDBODY),
            ..Default::default()
        };
        assert!(!rb.use_disk_cache_editable().0);
        rb.flag |= ptcache_flag::DISK_CACHE;
        assert!(rb.use_disk_cache_editable().0);
        rb.toggle_disk_cache();
        assert!(!rb.use_disk_cache());

        let mut smoke = PointCache {
            owner_type: Some(ptcache_type::SMOKE_DOMAIN),
            step: 5,
            ..Default::default()
        };
        smoke.toggle_disk_cache();
        assert!(smoke.use_disk_cache());
        assert!(!smoke.use_disk_cache_editable().0);
        smoke.change();
        assert_eq!(smoke.step, 1);
        assert!(smoke.flag & ptcache_flag::OUTDATED != 0);
        assert!(smoke.info_dirty());
    }

    #[test]
    fn cache_rename_duplicate_and_safe_name() {
        let mut caches = vec![
            PointCache { name: "a/b".into(), prev_name: "old".into(), ..Default::default() },
            PointCache { name: "taken".into(), ..Default::default() },
        ];
        match cache_idname_change(&mut caches, 0) {
            CacheRename::Accepted { disk_rename } => assert!(disk_rename.is_none()),
            other => panic!("{other:?}"),
        }
        assert_eq!(caches[0].name, "a_b");
        assert_eq!(caches[0].prev_name, "a_b");
        caches[0].name = "taken".into();
        assert_eq!(cache_idname_change(&mut caches, 0), CacheRename::RejectedDuplicate);
        assert_eq!(caches[0].name, "a_b");
    }

    #[test]
    fn softbody_flags_and_vgroups() {
        let mut sb = SoftBodySettings::default();
        sb.set_use_edges(true);
        sb.set_self_collision(true);
        assert!(sb.use_edges() && sb.self_collision() && !sb.use_goal());
        sb.set_aerodynamics_type(1);
        assert_eq!(sb.aerodynamics_type(), 1);
        sb.set_aerodynamics_type(0);
        assert_eq!(sb.aerodynamics_type(), 0);
        let groups = vec!["Group".to_string(), "Goal".to_string()];
        sb.goal_vgroup_set(&groups, "Goal");
        assert_eq!(sb.vertgroup, 2);
        assert_eq!(sb.goal_vgroup_get(&groups), "Goal");
        sb.mass_vgroup_set(&groups, "Missing");
        assert_eq!(sb.named_vg_mass, "");
    }

    #[test]
    fn field_type_and_shape_items() {
        let mut f = FieldSettings { has_texture: true, ..Default::default() };
        f.set_type(FieldOwner::Object, pfield::WIND);
        assert_eq!(f.empty_drawtype, 4);
        f.set_type(FieldOwner::Object, pfield::FORCE);
        assert_eq!(f.empty_drawtype, 2);
        f.update(FieldOwner::Object);
        assert!(!f.has_texture);
        assert_eq!(
            effector_shape_items_for(FieldOwner::ParticleSettings, object_type::MESH, pfield::WIND),
            EMPTY_SHAPE_ITEMS
        );
        assert_eq!(
            effector_shape_items_for(FieldOwner::Object, object_type::MESH, pfield::VORTEX),
            VORTEX_SHAPE_ITEMS
        );
        assert_eq!(
            effector_shape_items_for(FieldOwner::Object, object_type::CURVES_LEGACY, pfield::GUIDE),
            CURVE_SHAPE_ITEMS
        );
    }

    #[test]
    fn paths_escape_names() {
        assert_eq!(
            point_cache_path(&CacheLocation::Modifier { modifier: "Cloth \"A\"".into() }),
            "modifiers[\"Cloth \\\"A\\\"\"].point_cache"
        );
        assert_eq!(collision_settings_path(), "collision");
        assert_eq!(active_point_cache_index_range(0), (0, 0));
        assert_eq!(active_point_cache_select(3, 2), Some(2));
        assert_eq!(active_point_cache_select(3, 3), None);
    }
}
